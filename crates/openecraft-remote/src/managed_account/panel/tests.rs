use super::*;

#[test]
fn closing_or_changing_modes_drops_all_entered_values() {
    let mut panel = AccountPanel::default();
    panel.choose(Mode::SignIn);
    panel.email = "synthetic@example.test".into();
    panel.password = "synthetic fixture".into();
    panel.reveal = true;
    panel.code = "000000".into();
    panel.choose(Mode::ResetPassword);
    assert!(panel.email.is_empty() && panel.password.is_empty() && panel.code.is_empty() && !panel.reveal);
    panel.close();
    assert!(panel.mode.is_none());
}

#[test]
fn invalid_local_input_sends_nothing_and_a_challenge_survives_view_close() {
    let mut client = ManagedAccount::default();
    let mut panel = AccountPanel::default();
    let ctx = egui::Context::default();
    panel.choose(Mode::Register);
    panel.submit(&ctx, &mut client);
    assert_eq!(panel.error, Some(INVALID));
    assert!(!client.busy());
    client.state = State::Verify(Mode::Register);
    panel.submit(&ctx, &mut client);
    assert_eq!(panel.error, Some(INVALID_CODE));
    panel.close();
    assert_eq!(client.state(), State::Verify(Mode::Register));
    assert!(client.owner().is_none());
}

#[test]
fn four_localized_views_render_without_sending_email() {
    let ctx = egui::Context::default();
    let mut panel = AccountPanel::default();
    let mut client = ManagedAccount::default();
    for state in [State::SignedOut,State::Registered,State::PasswordReset,State::Verify(Mode::SignIn)] {
        client.state=state;
        for lang in ["en","de","yo","pcm"] {
            openecraft_i18n::with_lang(openecraft_i18n::Lang::from_code(lang).unwrap(), || {
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| panel.show(ui,&mut client));
                assert!(!out.shapes.is_empty());
                out.textures_delta.clear(); // Headless fixture has no GPU painter.
            });
        }
        assert!(!client.busy());
    }
}
