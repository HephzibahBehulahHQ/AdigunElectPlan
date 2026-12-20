//! Native ElectPlan account controls. The optional project server keeps its own protocol.
//! No fields in this form are serialized or used to select an owner's storage.
use super::{ManagedAccount, Mode, State};
mod profile;
use egui::{Key, TextEdit, Ui};

type Text = [&'static str; 4];
const LOGIN: Text = ["Sign in", "Anmelden", "Wọlé", "Sign in"];
const CREATE: Text = ["Create account", "Konto erstellen", "Ṣẹ̀dá àkọọ́lẹ̀", "Create account"];
const RESET: Text = ["Reset password", "Passwort zurücksetzen", "Tún ọ̀rọ̀ aṣínà ṣe", "Reset password"];
const BACK: Text = ["Back", "Zurück", "Padà", "Go back"];
const EXIT: Text = ["Sign out", "Abmelden", "Jáde", "Sign out"];
const CODE: Text = ["Email verification code", "Bestätigungscode aus der E-Mail", "Kóòdù ìmúdájú ímeèlì", "Code wey enter your email"];
const PASSWORD: Text = ["Password", "Passwort", "Ọ̀rọ̀ aṣínà", "Password"];
const NEW_PASSWORD: Text = ["New password (12–256 characters)", "Neues Passwort (12–256 Zeichen)", "Ọ̀rọ̀ aṣínà tuntun (àmì 12–256)", "New password (12–256 characters)"];
const OFFLINE: Text = ["Account service unavailable. Try again.", "Kontodienst nicht erreichbar. Erneut versuchen.", "Kò sí ìsopọ̀. Gbìyànjú lẹ́ẹ̀kan sí i.", "Account service no dey available. Try again."];
const AGAIN: Text = ["Too many attempts. Try later.", "Zu viele Versuche. Später versuchen.", "Ìgbìyànjú ti pọ̀. Dúró díẹ̀.", "Too many tries. Wait small."];
const INVALID: Text = ["Check your email and password.", "E-Mail und Passwort prüfen.", "Ṣàyẹ̀wò ímeèlì àti ọ̀rọ̀ aṣínà.", "Check your email and password."];
const INVALID_CODE: Text = ["Check the code or request a new one.", "Code prüfen oder neu anfordern.", "Ṣàyẹ̀wò kóòdù tàbí béèrè fún tuntun.", "Check di code or ask for new one."];
const UNCONFIRMED: Text = ["Signed out here. Retry server sign-out.", "Lokal abgemeldet. Serverabmeldung erneut versuchen.", "O ti jáde níbí. Gbìyànjú láti jáde lórí ẹ̀rọ ìsìn.", "You don sign out here. Retry server sign-out."];
const REGISTERED: Text = ["Account created. Sign in with a fresh code.", "Konto erstellt. Mit neuem Code anmelden.", "Àkọọ́lẹ̀ ti ṣetán. Wọlé pẹ̀lú kóòdù tuntun.", "Account don ready. Sign in with fresh code."];
const UPDATED: Text = ["Password reset. Sign in again.", "Passwort geändert. Erneut anmelden.", "Ọ̀rọ̀ aṣínà ti yí padà. Wọlé lẹ́ẹ̀kan sí i.", "Password don change. Sign in again."];

fn mode_label(mode: Mode) -> Text {
    match mode { Mode::Register => CREATE, Mode::SignIn => LOGIN, Mode::ResetPassword => RESET }
}

fn message(error: &str) -> Text {
    match error {
        "wait-and-retry" => AGAIN,
        "invalid-email-or-password" | "invalid-product-credentials" | "invalid-request" => INVALID,
        "invalid-email-code" | "invalid-or-expired-email-code" | "email-code-request-required" => INVALID_CODE,
        "sign-out-pending" => UNCONFIRMED,
        _ => OFFLINE,
    }
}

/// Keep one panel with the product session. Closing the view clears text fields,
/// while the managed client retains its outstanding encrypted challenge in memory.
#[derive(Default)]
pub struct AccountPanel {
    profile: profile::Profile,
    mode: Option<Mode>,
    email: String,
    password: String,
    code: String,
    reveal: bool,
    focus: bool,
    error: Option<Text>,
}

impl AccountPanel {
    pub fn close(&mut self) { *self = Self::default(); }

    fn choose(&mut self, mode: Mode) {
        self.close();
        self.mode = Some(mode);
        self.focus = true;
    }

    fn submit(&mut self, ctx: &egui::Context, client: &mut ManagedAccount) {
        if client.busy() { return; }
        let result = if matches!(client.state(), State::Verify(_)) {
            client.verify(ctx, self.code.trim()).map_err(|_| INVALID_CODE)
        } else if let Some(mode) = self.mode {
            client.begin(ctx, mode, &self.email, &self.password).map_err(message)
        } else { return };
        self.error = result.err();
        if result.is_ok() {
            self.password.clear();
            self.code.clear();
            self.reveal = false;
            self.focus = true;
        }
    }

    fn fields(&mut self, ui: &mut Ui, client: &mut ManagedAccount, lang: usize) {
        let verifying = matches!(client.state(), State::Verify(_));
        let mode = self.mode.unwrap_or(Mode::SignIn);
        let width = ui.available_width();
        let response = if verifying {
            let caption = ui.label(CODE[lang]);
            ui.add(TextEdit::singleline(&mut self.code).char_limit(10).desired_width(width)).labelled_by(caption.id)
        } else {
            let caption = ui.label(["Email", "E-Mail", "Ímeèlì", "Email"][lang]);
            let email = ui.add(TextEdit::singleline(&mut self.email).char_limit(254).desired_width(width)).labelled_by(caption.id);
            let name = if mode == Mode::SignIn { PASSWORD } else { NEW_PASSWORD };
            let caption = ui.label(name[lang]);
            let password = ui.add(TextEdit::singleline(&mut self.password).password(!self.reveal).char_limit(256).desired_width(width)).labelled_by(caption.id);
            ui.checkbox(&mut self.reveal, ["Show password", "Passwort anzeigen", "Fi ọ̀rọ̀ aṣínà hàn", "Show password"][lang]);
            if self.focus { email } else { password }
        };
        if std::mem::take(&mut self.focus) { response.request_focus(); }
        let action = if verifying { ["Verify code", "Code bestätigen", "Jẹ́rìí kóòdù", "Confirm code"] } else { mode_label(mode) };
        let ready = client.retry_seconds().is_none();
        let primary = egui::RichText::new(action[lang]).strong().color(egui::Color32::from_rgb(25, 21, 5));
        if ui.add_enabled(ready, egui::Button::new(primary).fill(egui::Color32::from_rgb(218, 179, 60))).clicked()
            || (ready && response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
            self.submit(ui.ctx(), client);
        }
        if mode == Mode::SignIn && !verifying {
            ui.horizontal_wrapped(|ui| {
                if ui.button(CREATE[lang]).clicked() { self.choose(Mode::Register); }
                if ui.button(["Forgot password?", "Passwort vergessen?", "Ṣé o gbàgbé ọ̀rọ̀ aṣínà?", "Forget password?"][lang]).clicked() {
                    self.choose(Mode::ResetPassword);
                }
            });
        } else if !client.busy() && (ui.button(BACK[lang]).clicked() || ui.input(|i| i.key_pressed(Key::Escape))) {
            client.invalidate();
            self.close();
        }
    }

    /// The host must also poll while the view is closed, retire private editor
    /// realms on authority loss, and mount them only after a verified owner.
    pub fn show(&mut self, ui: &mut Ui, client: &mut ManagedAccount) {
        let lang = match openecraft_i18n::lang().code() { "de" => 1, "yo" => 2, "pcm" => 3, _ => 0 };
        client.poll();
        if client.busy() {
            ui.label(["Checking…", "Prüfung…", "Àyẹ̀wò…", "We dey check…"][lang]);
            ui.spinner();
            return;
        }
        if client.revocation_pending() || client.owner().is_some() {
            if client.revocation_pending() {
                self.close();
                ui.label(UNCONFIRMED[lang]);
            } else if option_env!("ADIGUNELECTPLAN_PRIVATE_UI") == Some("enabled") {
                self.profile.show(ui, client, lang);
                if client.owner().is_none() {
                    self.close();
                    return;
                }
            }
            if ui.button(EXIT[lang]).clicked() {
                self.close();
                self.error = client.sign_out(ui.ctx()).err().map(message);
            }
            return;
        }
        if matches!(client.state(), State::Registered | State::PasswordReset) {
            let notice = if client.state() == State::Registered { REGISTERED } else { UPDATED };
            ui.label(notice[lang]);
            self.close();
            if ui.button(LOGIN[lang]).clicked() {
                client.invalidate();
                self.choose(Mode::SignIn);
            }
            return;
        }
        if let Some(seconds) = client.retry_seconds() {
            let wait = ["Try again in", "Erneut versuchen in", "Gbìyànjú lẹ́ẹ̀kan sí i ní", "Try again in"][lang];
            ui.label(format!("{wait} {seconds} s"));
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        } else if let Some(text) = self.error.or_else(|| client.error().map(message)) {
            ui.label(text[lang]);
        }
        if let State::Verify(mode) = client.state() { self.mode = Some(mode); }
        let mode = *self.mode.get_or_insert(Mode::SignIn);
        if mode == Mode::SignIn && !matches!(client.state(), State::Verify(_)) {
            ui.label(["Use your AdigunElectPlan password and an email code to sign in.",
                "Mit AdigunElectPlan-Passwort und E-Mail-Code anmelden.",
                "Lo ọ̀rọ̀ aṣínà AdigunElectPlan àti kóòdù ímeèlì láti wọlé.",
                "Use your AdigunElectPlan password and email code to sign in."][lang]);
        } else {
            ui.strong(mode_label(mode)[lang]);
        }
        self.fields(ui, client, lang);
    }
}

#[cfg(test)]
mod tests;
