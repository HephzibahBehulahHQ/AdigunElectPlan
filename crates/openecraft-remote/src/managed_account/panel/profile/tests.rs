use super::*;

#[test]
fn conflict_retains_edits_without_overwriting_another_revision() {
    let mut profile = Profile::default();
    profile.receive(Ok(json!({"name":"Earlier","revision":2})));
    profile.draft = "My new name".into();
    profile.saving = true;
    profile.receive(Err("revision-conflict".into()));
    assert_eq!(profile.draft, "My new name");
    assert!(profile.revision.is_none());
    assert_eq!(profile.notice, Some(CONFLICT));
}

#[test]
fn wrong_revision_does_not_confirm_a_save() {
    let mut profile = Profile::default();
    profile.receive(Ok(json!({"name":"Earlier","revision":2})));
    profile.saving = true;
    profile.receive(Ok(json!({"name":"Earlier","revision":2})));
    assert_eq!(profile.notice, Some(OFFLINE));
    profile.saving = true;
    profile.receive(Ok(json!({"name":"Earlier","revision":3})));
    assert_eq!(profile.notice, Some(SAVED));
}
