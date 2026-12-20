//! ElectPlan's managed account protocol, separate from optional self-hosted `/api/v1`.
//! Tickets remain opaque and in memory. This client never adopts or restores a CAD
//! document: App must enforce verified-owner namespaces before mounting its UI.

pub mod panel;
pub mod workspace;

use openecraft_ui::io::managed_account::{self as transport, Reply};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Register, SignIn, ResetPassword }
impl Mode {
    fn name(self) -> &'static str { match self { Self::Register => "register", Self::SignIn => "sign-in", Self::ResetPassword => "reset-password" } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State { #[default] SignedOut, Working, Verify(Mode), Registered, PasswordReset, SignedIn, Guest, Error }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provenance { ExplicitSignIn, Revalidated }

struct Identity { user: String, deadline: Instant, provenance: Provenance }
#[derive(Clone, Copy)]
enum Action { Begin(Mode), Verify(Mode), Status, Trial, SignOut }
struct Answer { operation: u64, action: Action, started: Instant, result: Result<Reply, transport::Error> }

#[derive(Default)]
pub struct ManagedAccount {
    state: State,
    identity: Option<Identity>,
    session: Option<String>,
    revoking: Option<String>,
    challenge: Option<String>,
    challenge_issued: u64,
    trial: Option<String>,
    guest_deadline: Option<Instant>,
    operation: u64,
    owner_epoch: u64,
    pending: bool,
    error: Option<String>,
    retry_at: Option<Instant>,
    answers: Arc<Mutex<Vec<Answer>>>,
}

fn uuid(value: &str) -> bool {
    value.len() == 36 && value.bytes().enumerate().all(|(i,b)| if [8,13,18,23].contains(&i) { b == b'-' } else { b.is_ascii_hexdigit() })
}
fn sealed(value: &str) -> bool {
    let Some((nonce, body)) = value.split_once('.') else { return false; };
    nonce.len() == 24 && (34..=2048).contains(&body.len()) && body.len().is_multiple_of(2)
        && nonce.bytes().chain(body.bytes()).all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn error_code(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).filter(|s| !s.is_empty() && s.len() <= 60 && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'))
        .unwrap_or("account-unavailable").into()
}

fn now_seconds() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).unwrap_or_default().as_secs()
}

impl ManagedAccount {
    /// Browser tab recovery only. This record never grants access to the editor.
    pub fn pending_code(&self) -> Option<String> {
        let State::Verify(mode) = self.state else { return None };
        let ticket = self.challenge.as_ref()?;
        Some(format!("{}:{}:{ticket}", self.challenge_issued, mode.name()))
    }

    pub fn resume_code(&mut self, record: &str) -> bool {
        if record.len() > 2200 || self.busy() || self.state != State::SignedOut || self.revocation_pending() {
            return false;
        }
        let mut fields = record.splitn(3, ':');
        let Some(issued) = fields.next().and_then(|s| s.parse::<u64>().ok()) else { return false };
        if !matches!(now_seconds().checked_sub(issued), Some(0..600)) { return false; }
        let mode = match fields.next() {
            Some("sign-in") => Mode::SignIn,
            Some("register") => Mode::Register,
            Some("reset-password") => Mode::ResetPassword,
            _ => return false,
        };
        let Some(ticket) = fields.next().filter(|s| sealed(s)) else { return false };
        self.challenge_issued = issued;
        self.challenge = Some(ticket.to_owned());
        self.state = State::Verify(mode);
        true
    }

    pub fn state(&self) -> State { self.state }
    pub fn error(&self) -> Option<&str> { self.error.as_deref() }
    pub fn retry_seconds(&self) -> Option<u64> {
        let left = self.retry_at?.checked_duration_since(Instant::now())?;
        (!left.is_zero()).then(|| left.as_secs() + u64::from(left.subsec_nanos() > 0))
    }
    pub fn busy(&self) -> bool { self.pending }
    pub fn revocation_pending(&self) -> bool { self.revoking.is_some() }
    pub fn owner_epoch(&self) -> u64 { self.owner_epoch }
    pub fn owner(&self) -> Option<&str> {
        self.identity.as_ref().filter(|i| self.state == State::SignedIn && i.deadline > Instant::now()).map(|i| i.user.as_str())
    }
    pub fn provenance(&self) -> Option<Provenance> { self.owner().and_then(|_| self.identity.as_ref().map(|i| i.provenance)) }
    pub fn owner_store_key(&self) -> Option<String> { self.owner().map(|id| format!("adigunelectplan.owner.{id}")) }
    pub fn guest_remaining(&self) -> Duration { if self.state != State::Guest { return Duration::ZERO; } self.guest_deadline.and_then(|d| d.checked_duration_since(Instant::now())).unwrap_or_default() }

    /// Invalidate immediately on logout, cross-window identity changes or untrusted
    /// page restore. Replies from all prior operations are ignored, including A→B→A.
    pub fn invalidate(&mut self) {
        self.operation = self.operation.checked_add(1).expect("account operation exhausted");
        self.owner_epoch = self.owner_epoch.checked_add(1).expect("account owner epoch exhausted");
        self.identity = None; self.challenge = None; self.session = None; self.guest_deadline = None; self.pending = false;
        self.state = State::SignedOut; self.error = None; self.retry_at = None;
    }
    fn launch(&mut self, ctx: &egui::Context, action: Action, body: Value) -> Result<(), &'static str> {
        if self.pending { return Err("account-busy"); }
        self.operation = self.operation.checked_add(1).ok_or("account-unavailable")?;
        let operation = self.operation; let started = Instant::now();
        self.pending = true; self.state = State::Working; self.error = None; self.retry_at = None;
        let answers = self.answers.clone(); let ctx = ctx.clone();
        transport::send(body, move |result| { if let Ok(mut answers) = answers.lock() { answers.push(Answer { operation, action, started, result }); } ctx.request_repaint(); });
        Ok(())
    }
    pub fn begin(&mut self, ctx: &egui::Context, mode: Mode, email: &str, password: &str) -> Result<(), &'static str> {
        if self.owner().is_some() { return Err("sign-out-first"); }
        if self.revoking.is_some() { return Err("sign-out-pending"); }
        if self.pending { return Err("account-busy"); }
        let email = email.trim().to_lowercase();
        if !email.contains('@') || email.len() > 254 || !(12..=256).contains(&password.encode_utf16().count()) { return Err("invalid-request"); }
        self.invalidate();
        self.launch(ctx, Action::Begin(mode), json!({"step":"begin","mode":mode.name(),"email":email,"password":password,"tickets":{}}))
    }
    pub fn verify(&mut self, ctx: &egui::Context, code: &str) -> Result<(), &'static str> {
        let State::Verify(mode) = self.state else { return Err("verification-required"); };
        if !(6..=10).contains(&code.len()) || !code.bytes().all(|b| b.is_ascii_digit()) { return Err("invalid-request"); }
        let challenge = self.challenge.as_ref().ok_or("verification-required")?;
        self.launch(ctx, Action::Verify(mode), json!({"step":"verify","code":code,"tickets":{"challenge":challenge}}))
    }
    /// Only an opaque product ticket may be remembered, using the platform's
    /// credential store (or the browser tab's session storage). Never persist a
    /// password, email code, guessed user ID or native document here.
    pub fn ticket_for_remembering(&self) -> Option<&str> { self.owner().and(self.session.as_deref()) }
    fn prepare_restore(&mut self, ticket: &str) -> Result<Value, &'static str> {
        if !sealed(ticket) { return Err("invalid-session-ticket"); }
        if self.revoking.is_some() { return Err("sign-out-pending"); }
        self.invalidate(); self.session = Some(ticket.into());
        Ok(json!({"step":"guest","allowStart":false,"tickets":{"session":ticket}}))
    }
    /// A remembered ticket is not a trusted identity. The old owner is hidden
    /// immediately and only the server response may establish its current owner.
    /// Restoring never sends mail or starts a new guest lease.
    pub fn restore(&mut self, ctx: &egui::Context, ticket: &str) -> Result<(), &'static str> {
        if self.pending { return Err("account-busy"); }
        let body = self.prepare_restore(ticket)?;
        self.launch(ctx, Action::Status, body)
    }
    pub fn revalidate(&mut self, ctx: &egui::Context) -> Result<(), &'static str> {
        if self.pending { return Err("account-busy"); }
        let mut tickets = serde_json::Map::new();
        if let Some(session) = &self.session { tickets.insert("session".into(), json!(session)); }
        if let Some(trial) = &self.trial { tickets.insert("trial".into(), json!(trial)); }
        self.launch(ctx, Action::Status, json!({"step":"guest","allowStart":false,"tickets":tickets}))
    }
    /// A trial starts only at the explicit native Studio-entry action.
    pub fn start_trial(&mut self, ctx: &egui::Context, installation_id: &str) -> Result<(), &'static str> {
        if !uuid(installation_id) { return Err("invalid-request"); }
        let mut tickets = serde_json::Map::new();
        if let Some(session) = &self.session { tickets.insert("session".into(), json!(session)); }
        if let Some(trial) = &self.trial { tickets.insert("trial".into(), json!(trial)); }
        self.launch(ctx, Action::Trial, json!({"step":"guest","allowStart":true,"installationId":installation_id,"tickets":tickets}))
    }
    pub fn sign_out(&mut self, ctx: &egui::Context) -> Result<(), &'static str> {
        let session = self.session.take().or_else(|| self.revoking.clone()); self.invalidate();
        self.revoking = session.clone();
        self.launch(ctx, Action::SignOut, json!({"step":"sign-out","tickets":session.map(|s| json!({"session":s})).unwrap_or_else(|| json!({}))}))
    }
    pub fn poll(&mut self) {
        let answers = self.answers.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
        for answer in answers { self.accept(answer); }
        if self.state == State::SignedIn && self.owner().is_none() { self.invalidate(); }
    }
    fn fail(&mut self, error: String, action: Action) {
        if error == "email-code-request-required" { self.challenge = None; }
        self.pending = false; self.identity = None; self.error = Some(error);
        self.state = match action { Action::Verify(mode) if self.challenge.is_some() => State::Verify(mode), _ => State::Error };
    }
    fn accept(&mut self, answer: Answer) {
        if !self.pending || answer.operation != self.operation { return; }
        let response = match answer.result { Ok(reply) => reply, Err(_) => { self.fail("account-unavailable".into(), answer.action); return; } };
        if response.status != 200 {
            let code = error_code(response.body.get("error"));
            if response.status == 429 && code == "wait-and-retry" {
                self.retry_at = response.body.get("retryAfterSeconds")
                    .and_then(Value::as_u64)
                    .filter(|seconds| (1..=86400).contains(seconds))
                    .and_then(|seconds| Instant::now().checked_add(Duration::from_secs(seconds)));
            }
            if response.body.pointer("/ticketUpdates/challenge") == Some(&Value::Null) {
                self.challenge = None;
            }
            self.fail(code, answer.action);
            return;
        }
        if self.apply(answer.action, &response.body, answer.started.elapsed()).is_err() { self.fail("account-unavailable".into(), answer.action); return; }
        self.pending = false; self.error = None;
    }
    fn apply(&mut self, action: Action, body: &Value, elapsed: Duration) -> Result<(), ()> {
        let step = body.get("step").and_then(Value::as_str).ok_or(())?;
        let updates = body.get("ticketUpdates").and_then(Value::as_object).ok_or(())?;
        for (kind, value) in updates {
            if !matches!(kind.as_str(), "challenge" | "session" | "trial") || (!value.is_null() && !value.as_str().is_some_and(sealed)) { return Err(()); }
        }
        let update = |kind: &str| updates.get(kind).and_then(Value::as_str).map(str::to_owned);
        match (action, step) {
            (Action::Begin(mode), "verify") => { self.challenge = Some(update("challenge").ok_or(())?); self.challenge_issued = now_seconds(); self.state = State::Verify(mode); }
            (Action::Verify(Mode::Register), "registered") => { if updates.get("challenge") != Some(&Value::Null) || update("session").is_some() { return Err(()); } self.challenge = None; self.state = State::Registered; }
            (Action::Verify(Mode::ResetPassword), "password-reset") => { if updates.get("challenge") != Some(&Value::Null) { return Err(()); } self.challenge = None; self.session = None; self.state = State::PasswordReset; }
            (Action::SignOut, "signed-out") => { if updates.get("session") != Some(&Value::Null) { return Err(()); } self.session = None; self.revoking = None; self.state = State::SignedOut; }
            (Action::Verify(Mode::SignIn) | Action::Status | Action::Trial, "signed-in") => {
                let user = body.get("userId").and_then(Value::as_str).filter(|s| uuid(s)).ok_or(())?.to_lowercase();
                if body.get("privateIdentityReady") != Some(&Value::Bool(true)) { return Err(()); }
                let now = body.get("serverNow").and_then(Value::as_u64).ok_or(())?;
                let expiry = body.get("expiresAt").and_then(Value::as_u64).ok_or(())?;
                let remaining = body.get("remainingMs").and_then(Value::as_u64).ok_or(())?;
                if remaining == 0 || remaining > 28_800_000 || expiry.checked_sub(now).ok_or(())? < remaining { return Err(()); }
                let duration = Duration::from_millis(remaining).checked_sub(elapsed).filter(|d| !d.is_zero()).ok_or(())?;
                let explicit = matches!(action, Action::Verify(Mode::SignIn));
                if explicit && (updates.get("challenge") != Some(&Value::Null) || update("session").is_none()) { return Err(()); }
                if !explicit && self.identity.as_ref().is_some_and(|i| i.user != user) { return Err(()); }
                let session = update("session").or_else(|| self.session.clone()).ok_or(())?;
                self.identity = Some(Identity { user, deadline: Instant::now() + duration, provenance: if explicit { Provenance::ExplicitSignIn } else { Provenance::Revalidated } });
                self.session = Some(session); self.challenge = None; self.state = State::SignedIn;
            }
            (Action::Status | Action::Trial, "guest") => {
                let remaining = body.get("remainingMs").and_then(Value::as_u64).ok_or(())?;
                if remaining > 240_000 { return Err(()); }
                self.identity = None; self.session = None;
                self.guest_deadline = Duration::from_millis(remaining).checked_sub(elapsed).map(|d| Instant::now() + d);
                if let Some(trial) = update("trial") { self.trial = Some(trial); }
                self.state = State::Guest;
            }
            _ => return Err(()),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
