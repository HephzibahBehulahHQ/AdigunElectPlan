//! Private operations have a separate queue. Dropping the receiver retires
//! every late response, including when the same member signs in again.
use super::{error_code, transport, ManagedAccount, Reply, Value};
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Default)]
pub struct Workspace {
    pending: Option<Pending>,
}

struct Pending {
    member: String,
    epoch: u64,
    receiver: Receiver<Result<Reply, transport::Error>>,
}

impl Workspace {
    pub fn busy(&self) -> bool { self.pending.is_some() }

    pub fn clear(&mut self) { self.pending = None; }

    pub fn request(&mut self, ctx: &egui::Context, client: &ManagedAccount, operation: &Value) -> Result<(), &'static str> {
        if self.busy() { return Err("workspace-busy"); }
        let member = client.owner().ok_or("sign-in-required")?.to_owned();
        let session = client.ticket_for_remembering().ok_or("sign-in-required")?;
        let (sender, receiver) = mpsc::channel();
        self.pending = Some(Pending { member, epoch: client.owner_epoch(), receiver });
        let ctx = ctx.clone();
        transport::send_workspace(session, operation, move |result| {
            if sender.send(result).is_ok() { ctx.request_repaint(); }
        });
        Ok(())
    }

    pub fn poll(&mut self, client: &mut ManagedAccount) -> Option<Result<Value, String>> {
        let pending = self.pending.take()?;
        if client.owner() != Some(pending.member.as_str()) || client.owner_epoch() != pending.epoch {
            return None;
        }
        let mut reply = match pending.receiver.try_recv() {
            Err(TryRecvError::Empty) => { self.pending = Some(pending); return None; }
            Err(TryRecvError::Disconnected) | Ok(Err(_)) => return Some(Err("workspace-unavailable".into())),
            Ok(Ok(reply)) => reply,
        };
        if reply.status == 401 {
            client.invalidate();
            return Some(Err("sign-in-required".into()));
        }
        if reply.status != 200 { return Some(Err(error_code(reply.body.get("error")))); }
        if reply.body["step"] != "workspace" || !reply.body["result"].is_object() {
            return Some(Err("invalid-response".into()));
        }
        Some(Ok(reply.body["result"].take()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::managed_account::{Action, Mode};
    use serde_json::json;
    use std::time::Duration;

    fn login(client: &mut ManagedAccount, member: &str) {
        client.invalidate();
        client.apply(Action::Verify(Mode::SignIn), &json!({
            "step":"signed-in","userId":member,"privateIdentityReady":true,
            "serverNow":0,"expiresAt":60000,"remainingMs":60000,
            "ticketUpdates":{"session":format!("{}.{}","a".repeat(24),"b".repeat(64)),"challenge":null}
        }), Duration::ZERO).unwrap();
    }

    fn queued(client: &ManagedAccount, status: u16) -> Workspace {
        let (sender, receiver) = mpsc::channel();
        sender.send(Ok(Reply {status,body:json!({"step":"workspace","result":{"name":"A private project"}})})).unwrap();
        Workspace {pending:Some(Pending {member:client.owner().unwrap().into(), epoch:client.owner_epoch(),receiver})}
    }

    #[test]
    fn old_workspace_success_and_revocation_cannot_reach_a_new_login() {
        let mut client = ManagedAccount::default();
        let a = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
        login(&mut client,a);
        let mut old = queued(&client,200);
        let mut revoked = queued(&client,401);
        login(&mut client,"bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb");
        assert!(old.poll(&mut client).is_none());
        login(&mut client,a);
        assert!(revoked.poll(&mut client).is_none());
        assert_eq!(client.owner(),Some(a));
        assert_eq!(queued(&client,200).poll(&mut client).unwrap().unwrap()["name"],"A private project");
        assert_eq!(queued(&client,401).poll(&mut client),Some(Err("sign-in-required".into())));
        assert!(client.owner().is_none());
    }
}
