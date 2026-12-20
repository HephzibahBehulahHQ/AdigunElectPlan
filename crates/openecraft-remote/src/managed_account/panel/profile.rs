use super::{ManagedAccount, Text, OFFLINE};
use crate::managed_account::workspace::Workspace;
use serde_json::{json, Value};

const LOAD: Text = ["Load profile", "Profil laden", "Gba àkọsílẹ̀ mi", "Load my profile"];
const NAME: Text = ["Display name", "Anzeigename", "Orúkọ ìfihàn", "Name to show"];
const SAVE: Text = ["Save name", "Namen speichern", "Fi orúkọ pamọ́", "Save my name"];
const SAVED: Text = ["Name saved.", "Name gespeichert.", "A ti fi orúkọ pamọ́.", "Name don save."];
const CONFLICT: Text = [
    "Profile changed elsewhere. Copy your edit before reloading.",
    "Profil wurde geändert. Eingabe vor dem Neuladen kopieren.",
    "Àkọsílẹ̀ ti yí padà. Ṣe ẹ̀dà kí o tó tún gbà á.",
    "Profile don change. Copy your edit before you reload.",
];

#[derive(Default)]
pub(super) struct Profile {
    scope: Option<(String, u64)>,
    workspace: Workspace,
    draft: String,
    revision: Option<u64>,
    notice: Option<Text>,
    saving: bool,
}

impl Profile {
    fn bind(&mut self, client: &ManagedAccount) {
        let next = client.owner().map(|member| (member.to_owned(), client.owner_epoch()));
        if next != self.scope {
            *self = Self { scope: next, ..Self::default() };
        }
    }

    fn receive(&mut self, result: Result<Value, String>) {
        let saving = std::mem::take(&mut self.saving);
        let Ok(value) = result else {
            if result.as_ref().err().map(String::as_str) == Some("revision-conflict") {
                self.revision = None;
                self.notice = Some(CONFLICT);
            } else {
                self.notice = Some(OFFLINE);
            }
            return;
        };
        let (Some(name), Some(revision)) = (value["name"].as_str(), value["revision"].as_u64()) else {
            self.notice = Some(OFFLINE);
            return;
        };
        if name.chars().count() > 80 || name.chars().any(char::is_control) ||
            (saving && (self.revision.and_then(|v| v.checked_add(1)) != Some(revision) || name != self.draft.trim())) {
            self.notice = Some(OFFLINE);
            return;
        }
        self.draft = name.into();
        self.revision = Some(revision);
        self.notice = saving.then_some(SAVED);
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, client: &mut ManagedAccount, lang: usize) {
        self.bind(client);
        if let Some(result) = self.workspace.poll(client) {
            if client.owner().is_none() {
                self.bind(client);
                return;
            }
            self.receive(result);
        }
        if self.workspace.busy() {
            ui.spinner();
            return;
        }
        let mut operation = None;
        if let Some(revision) = self.revision {
            let caption = ui.label(NAME[lang]);
            let input = egui::TextEdit::singleline(&mut self.draft).char_limit(80);
            if ui.add(input).labelled_by(caption.id).changed() { self.notice = None; }
            if ui.add_enabled(!self.draft.trim().is_empty(), egui::Button::new(SAVE[lang])).clicked() {
                operation = Some(json!({"action":"set-profile","name":self.draft.trim(),"revision":revision}));
            }
        } else {
            if !self.draft.is_empty() { ui.label(self.draft.as_str()); }
            if ui.button(LOAD[lang]).clicked() { operation = Some(json!({"action":"profile"})); }
        }
        if let Some(body) = operation {
            self.saving = body["action"] == "set-profile";
            self.notice = self.workspace.request(ui.ctx(), client, &body).err().map(|_| OFFLINE);
        }
        if let Some(notice) = self.notice { ui.label(notice[lang]); }
    }
}

#[cfg(test)]
mod tests {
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
}
