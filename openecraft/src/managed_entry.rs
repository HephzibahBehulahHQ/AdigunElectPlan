//! Account-first application host. Never construct the native editor against the
//! unqualified recovery store while checking a managed identity.
use crate::app::App;
use eframe::Storage;
use openecraft_remote::{managed_account::{panel::AccountPanel, ManagedAccount}, startup::ServerProject, stored::with_verified_workspace};

/// Kept off in the public build until the independent provider, native lifecycle
/// and two-owner acceptance are complete. No query parameter enables this path.
pub fn enabled() -> bool {
    option_env!("ADIGUNELECTPLAN_MANAGED_STUDIO") == Some("enabled")
}

#[cfg(target_arch = "wasm32")]
const PENDING: &str = "adigunelectplan.account.pending.v1";

#[cfg(target_arch = "wasm32")]
fn tab() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

fn initial_account() -> ManagedAccount {
    #[cfg(target_arch = "wasm32")]
    if let Some(store) = tab() {
        let mut account = ManagedAccount::default();
        let Ok(Some(record)) = store.get_item(PENDING) else { return account };
        if account.resume_code(&record) { return account; }
        let _ = store.remove_item(PENDING);
    }
    ManagedAccount::default()
}

struct PrivateStore<'a> {
    prefix: &'a str,
    base: &'a mut dyn Storage,
}

impl Storage for PrivateStore<'_> {
    fn get_string(&self, key: &str) -> Option<String> {
        self.base.get_string(&format!("{}/{key}", self.prefix))
    }
    fn set_string(&mut self, key: &str, value: String) {
        self.base.set_string(&format!("{}/{key}", self.prefix), value);
    }
    fn remove_string(&mut self, key: &str) {
        self.base.remove_string(&format!("{}/{key}", self.prefix));
    }
    fn flush(&mut self) { self.base.flush(); }
}

struct Start {
    wiring: bool,
    system_title_bar: bool,
    file: Option<String>,
    linked: Option<Result<ServerProject, String>>,
    shared: Option<String>,
}

pub struct Entry {
    start: Option<Start>,
    account: ManagedAccount,
    panel: AccountPanel,
    editor: Option<(String, Box<App>)>,
    account_open: bool,
    was_active: bool,
}

impl Entry {
    pub fn new(wiring: bool, system_title_bar: bool, file: Option<String>, linked: Option<Result<ServerProject,String>>, shared: Option<String>) -> Self {
        Self {
            start: Some(Start { wiring, system_title_bar, file, linked, shared }),
            account: initial_account(),
            panel: AccountPanel::default(),
            editor: None,
            account_open: false,
            was_active: false,
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn sync_code(&self) {
        if self.account.busy() { return; }
        let Some(store) = tab() else { return };
        let next = self.account.pending_code();
        if store.get_item(PENDING).ok().flatten() == next { return; }
        if let Some(record) = next {
            let _ = store.set_item(PENDING, &record);
        } else {
            let _ = store.remove_item(PENDING);
        }
    }

    fn mount(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let Some(owner) = self.account.owner_store_key() else { return };
        if self.editor.is_some() { return; }
        let editor = with_verified_workspace(&self.account, || {
            let store = frame.storage_mut().map(|base| PrivateStore { prefix: &owner, base });
            let app = App::from_workspace(ctx, store.as_ref().map(|s| s as &dyn Storage));
            if let Some(start) = self.start.take() {
                app.link(ctx, start.linked).start(start.wiring, start.system_title_bar, start.file)
                    .open_shared(ctx, start.shared.as_deref()).open_workspace_of_command_line(ctx)
            } else {
                app.link(ctx, None).start(false, false, None)
            }
        });
        if let Some(app) = editor {
            self.editor = Some((owner, Box::new(app)));
            self.panel.close();
        }
    }

    fn access(&mut self, run: impl FnOnce(&mut App)) {
        let Some((owner, app)) = &mut self.editor else { return };
        if self.account.owner_store_key().as_ref() == Some(owner) {
            with_verified_workspace(&self.account, || run(app));
        }
    }
}

impl eframe::App for Entry {
    fn persist_egui_memory(&self) -> bool { false }

    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if !self.account_open { self.access(|app| app.raw_input_hook(ctx, input)); }
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.account.poll();
        #[cfg(target_arch = "wasm32")]
        self.sync_code();
        if self.was_active && self.account.owner().is_none() {
            openecraft_ui::io::set_title(ctx, "AdigunElectPlan");
            self.account_open = false;
            self.panel.close();
        }
        self.was_active = self.account.owner().is_some();
        self.mount(ctx, frame);
        self.access(|app| app.logic(ctx, frame));
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let lang = match openecraft_i18n::lang().code() { "de" => 1, "yo" => 2, "pcm" => 3, _ => 0 };
        let label = ["Account","Konto","Àkọọ́lẹ̀","Account"][lang];
        let authenticated = self.account.owner().is_some();
        if authenticated {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            egui::Panel::top("electplan-managed-account").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("AdigunElectPlan");
                    if ui.button(label).clicked() {
                        self.account_open = !self.account_open;
                        if self.account_open {
                            if let Some(base) = frame.storage_mut() { self.save(base); }
                        }
                    }
                });
            });
        }
        let mismatch = authenticated && self.editor.as_ref().is_some_and(|(key,_)| self.account.owner_store_key().as_ref()!=Some(key));
        if !authenticated || self.account_open || mismatch {

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_max_width(360.0);
                ui.heading(label);
                if mismatch {
                    ui.label(["A different workspace is suspended. Sign out and reopen the Studio.", "Ein anderer Arbeitsbereich ist gesperrt. Abmelden und Studio neu öffnen.", "Ibi iṣẹ́ mìíràn wà ní ìdádúró. Jáde kí o tún ṣí Studio.", "Another workspace dey locked. Sign out and open Studio again."][lang]);
                }
                if authenticated && !mismatch {
                    ui.label(["Save changes to a file before signing out.", "Änderungen vor dem Abmelden in einer Datei speichern.", "Fi iṣẹ́ pamọ́ sínú fáìlì kí o tó jáde.", "Save your work for file before you sign out."][lang]);
                }
                self.panel.show(ui, &mut self.account);
                #[cfg(target_arch = "wasm32")]
                self.sync_code();
            });
            if authenticated && self.account.owner().is_none() {
                self.account_open = false;
                self.editor = None;
                openecraft_ui::io::set_title(ui.ctx(), "AdigunElectPlan");
                ui.ctx().memory_mut(|memory| *memory = egui::Memory::default());
            }
            return;
        }
        self.access(|app| app.ui(ui, frame));
    }

    fn save(&mut self, storage: &mut dyn Storage) {
        if let Some(prefix) = self.account.owner_store_key() {
            self.access(|app| app.save(&mut PrivateStore { prefix: &prefix, base: storage }));
        }
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.access(|app| app.on_exit(gl));
    }
}

#[cfg(test)]
mod tests;
