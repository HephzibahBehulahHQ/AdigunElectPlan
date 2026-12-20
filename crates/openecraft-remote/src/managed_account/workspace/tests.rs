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
