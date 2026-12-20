use super::*;

fn ticket() -> String { format!("{}.{}", "a".repeat(24), "b".repeat(64)) }
fn member(user: &str) -> Value { json!({"step":"signed-in","userId":user,"privateIdentityReady":true,"serverNow":1000,"expiresAt":61000,"remainingMs":60000,"ticketUpdates":{"challenge":null,"session":ticket()}}) }
const A: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const B: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";

#[test]
fn registration_never_signs_in_and_wrong_mode_cannot_adopt_a_session() {
    let mut client = ManagedAccount::default();
    client.apply(Action::Begin(Mode::Register), &json!({"step":"verify","ticketUpdates":{"challenge":ticket()}}), Duration::ZERO).unwrap();
    client.apply(Action::Verify(Mode::Register), &json!({"step":"registered","ticketUpdates":{"challenge":null}}), Duration::ZERO).unwrap();
    assert_eq!(client.state(), State::Registered); assert!(client.owner().is_none());
    assert!(client.apply(Action::Verify(Mode::Register), &member(A), Duration::ZERO).is_err());
}

#[test]
fn only_explicit_verified_sign_in_may_claim_guest_continuity() {
    let mut client = ManagedAccount::default();
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    assert_eq!(client.owner(), Some(A)); assert_eq!(client.provenance(), Some(Provenance::ExplicitSignIn));
    assert_eq!(client.owner_store_key().as_deref(), Some("adigunelectplan.owner.aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"));
    client.apply(Action::Status, &member(A), Duration::ZERO).unwrap();
    assert_eq!(client.provenance(), Some(Provenance::Revalidated));
    assert!(client.apply(Action::Status, &member(B), Duration::ZERO).is_err());
}

#[test]
fn malformed_identity_deadlines_and_raw_provider_session_shapes_fail_closed() {
    for (field, value) in [("userId",json!("typed-user-name")),("privateIdentityReady",json!(false)),("remainingMs",json!(28_800_001)),("expiresAt",json!(0))] {
        let mut body = member(A); body[field] = value;
        let mut client = ManagedAccount::default();
        assert!(client.apply(Action::Verify(Mode::SignIn), &body, Duration::ZERO).is_err()); assert!(client.owner().is_none());
    }
    let mut client = ManagedAccount::default();
    assert!(client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::from_secs(60)).is_err());
    let mut body = member(A); body["ticketUpdates"]["session"] = json!("provider-jwt");
    assert!(client.apply(Action::Verify(Mode::SignIn), &body, Duration::ZERO).is_err());
}

#[test]
fn stale_a_reply_is_ignored_even_after_an_explicit_a_to_b_to_a_transition() {
    let mut client = ManagedAccount::default(); client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    let old = client.operation; client.pending = true; client.invalidate();
    client.apply(Action::Verify(Mode::SignIn), &member(B), Duration::ZERO).unwrap(); client.invalidate();
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    client.pending = true;
    client.accept(Answer { operation:old,action:Action::Status,started:Instant::now(),result:Ok(Reply {status:200,body:member(B)}) });
    assert_eq!(client.owner(), Some(A)); assert_eq!(client.owner_epoch(), 2);
}

#[test]
fn guest_deadlines_deduct_latency_and_never_grant_a_private_owner() {
    let mut client = ManagedAccount::default();
    client.apply(Action::Trial, &json!({"step":"guest","remainingMs":240000,"ticketUpdates":{"trial":ticket()}}), Duration::from_secs(5)).unwrap();
    assert!(client.owner().is_none()); assert!(client.guest_remaining() <= Duration::from_secs(235));
    assert!(client.apply(Action::Trial, &json!({"step":"guest","remainingMs":240001,"ticketUpdates":{}}), Duration::ZERO).is_err());
}

#[test]
fn invalidation_cannot_restore_an_old_member_and_revocation_failure_stays_truthful() {
    let mut client = ManagedAccount::default();
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    client.revoking = client.session.clone();
    client.invalidate();
    assert!(client.owner().is_none()); assert!(client.session.is_none());
    client.fail("account-unavailable".into(), Action::SignOut);
    assert!(client.revocation_pending()); assert_eq!(client.state(), State::Error);
    client.apply(Action::SignOut, &json!({"step":"signed-out","ticketUpdates":{"session":null}}), Duration::ZERO).unwrap();
    assert!(!client.revocation_pending()); assert!(client.owner().is_none());
}

#[test]
fn remembered_ticket_is_revalidated_without_mail_trial_start_or_guest_claim() {
    let mut client = ManagedAccount::default();
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    let old_epoch = client.owner_epoch();
    let request = client.prepare_restore(&ticket()).unwrap();
    assert_eq!(request["step"], "guest"); assert_eq!(request["allowStart"], false);
    assert!(request.get("email").is_none()); assert!(request.get("password").is_none());
    assert!(client.owner().is_none()); assert!(client.ticket_for_remembering().is_none());
    assert!(client.owner_epoch() > old_epoch);
    client.apply(Action::Status, &member(B), Duration::ZERO).unwrap();
    assert_eq!(client.owner(), Some(B)); assert_eq!(client.provenance(), Some(Provenance::Revalidated));
    assert!(client.prepare_restore("typed-user-name").is_err());
}

#[test]
fn the_native_store_is_chosen_only_for_a_live_verified_owner() {
    use crate::stored::with_verified_workspace;
    let mut client = ManagedAccount::default();
    assert_eq!(with_verified_workspace(&client, || true), None);
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    let first = client.owner_store_key().unwrap();
    assert_eq!(with_verified_workspace(&client, || true), Some(true));
    client.invalidate();
    assert_eq!(with_verified_workspace(&client, || true), None);
    client.apply(Action::Verify(Mode::SignIn), &member(B), Duration::ZERO).unwrap();
    assert_ne!(client.owner_store_key().unwrap(), first);
    client.invalidate();
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    assert_eq!(client.owner_store_key().unwrap(), first);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn real_editor_store_roundtrips_only_beneath_the_verified_owner() {
    use crate::stored::{app_store, with_verified_workspace};
    let mut client = ManagedAccount::default();
    let ctx = egui::Context::default();
    let load = |store: &openecraft_ui::io::Store| {
        store.load(&ctx, "project");
        store.poll().unwrap().1
    };
    let unclaimed = app_store();
    unclaimed.store("project", b"legacy".to_vec());
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    let first = with_verified_workspace(&client, app_store).unwrap();
    assert_eq!(load(&first), None);
    first.store("project", b"first native project".to_vec());
    assert!(first.works());
    client.invalidate();
    client.apply(Action::Verify(Mode::SignIn), &member(B), Duration::ZERO).unwrap();
    let second = with_verified_workspace(&client, app_store).unwrap();
    assert_eq!(load(&second), None);
    second.store("project", b"second native project".to_vec());
    client.invalidate();
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    assert_eq!(load(&with_verified_workspace(&client, app_store).unwrap()), Some(b"first native project".to_vec()));
    assert_eq!(load(&second), Some(b"second native project".to_vec()));
    assert_eq!(load(&unclaimed), Some(b"legacy".to_vec()));
}

#[test]
fn refresh_restores_only_the_pending_step_and_never_renews_its_age() {
    for mode in [Mode::Register, Mode::ResetPassword, Mode::SignIn] {
        let mut before = ManagedAccount::default();
        before.apply(Action::Begin(mode), &json!({"step":"verify","ticketUpdates":{"challenge":ticket()}}), Duration::ZERO).unwrap();
        let record = before.pending_code().unwrap();
        let mut after = ManagedAccount::default();
        assert!(after.resume_code(&record));
        assert_eq!(after.pending_code().as_deref(), Some(record.as_str()));
        assert_eq!(after.state(), State::Verify(mode));
        assert!(!after.busy());
        assert!(after.owner_store_key().is_none());
        assert!(after.ticket_for_remembering().is_none());
        after.fail("email-code-request-required".into(), Action::Verify(mode));
        assert!(after.pending_code().is_none());
        after.invalidate();
        assert!(after.pending_code().is_none());
    }
}

#[test]
fn tampered_or_expired_records_and_active_session_replacement_are_rejected() {
    let now = now_seconds();
    let seal = ticket();
    let mut client = ManagedAccount::default();
    for invalid in [format!("{}:register:{seal}", now - 601),format!("{}:register:{seal}",now + 60),
        format!("{now}:admin:{seal}"),format!("{now}:sign-in:123456")] {
        assert!(!client.resume_code(&invalid));
        assert_eq!(client.state(), State::SignedOut);
    }
    client.apply(Action::Verify(Mode::SignIn), &member(A), Duration::ZERO).unwrap();
    assert!(!client.resume_code(&format!("{now}:sign-in:{seal}")));
    assert_eq!(client.owner(), Some(A));
}

#[test]
fn only_bounded_server_delays_pause_verification_and_cleared_codes_do_not_resume() {
    for delay in [json!(31),json!(0),json!(86401),json!(-1),json!("60"),Value::Null] {
        let mut client = ManagedAccount::default();
        client.apply(Action::Begin(Mode::SignIn), &json!({"step":"verify","ticketUpdates":{"challenge":ticket()}}), Duration::ZERO).unwrap();
        client.pending = true;
        client.accept(Answer {
            operation:client.operation, action:Action::Verify(Mode::SignIn), started:Instant::now(),
            result:Ok(Reply {status:429,body:json!({"error":"wait-and-retry","retryAfterSeconds":delay})}),
        });
        assert_eq!(client.retry_seconds().is_some(),delay==json!(31));
        assert!(client.pending_code().is_some());
        assert!(client.owner().is_none());
        client.invalidate();
        assert_eq!(client.retry_seconds(),None);
    }
    let mut client = ManagedAccount::default();
    client.apply(Action::Begin(Mode::Register), &json!({"step":"verify","ticketUpdates":{"challenge":ticket()}}), Duration::ZERO).unwrap();
    client.pending = true;
    client.accept(Answer {
        operation:client.operation, action:Action::Verify(Mode::Register), started:Instant::now(),
        result:Ok(Reply {status:409,body:json!({"error":"product-account-not-authorized","ticketUpdates":{"challenge":null}})}),
    });
    assert!(client.pending_code().is_none());
    assert_eq!(client.state(),State::Error);
}
