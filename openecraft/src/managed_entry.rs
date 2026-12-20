//! Account-first application host. Never construct the native editor against the
//! unqualified recovery store while checking a managed identity.
mod files;
#[cfg(target_arch="wasm32")]
mod device;
mod picture;
mod guest;
#[cfg(target_arch="wasm32")]
mod browser;
use guest::Guest;
pub(crate) fn guest_active(ctx:&egui::Context)->bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("electplan-trial")).unwrap_or_default())
}

use crate::app::App;

pub(crate) fn private_enabled() -> bool {
    enabled() && option_env!("ADIGUNELECTPLAN_PRIVATE_UI") == Some("enabled")
}

fn request_id() -> egui::Id { egui::Id::unique("electplan-managed-panel") }

pub(crate) fn request_panel(ctx: &egui::Context, projects: bool) {
    ctx.data_mut(|data|data.insert_temp(request_id(),projects));
    ctx.request_repaint();
}

// Only an invalidation counter crosses tabs. A login never grants access to a peer.
#[cfg(target_arch="wasm32")]
fn generation(advance: bool) -> Option<u64> {
    let store = web_sys::window()?.local_storage().ok()??;
    let key = "adigunelectplan.workspace.generation";
    let current = store.get_item(key).ok()?.unwrap_or_else(||"0".into()).parse::<u64>().ok()?;
    if !advance { return Some(current); }
    let next = current.checked_add(1)?;
    store.set_item(key,&next.to_string()).ok()?;
    Some(next)
}

#[cfg(not(target_arch="wasm32"))]
fn generation(_: bool) -> Option<u64> { Some(0) }

use eframe::Storage;
use openecraft_remote::{managed_account::{panel::AccountPanel, ManagedAccount}, startup::ServerProject, stored::with_verified_workspace};

/// Select the account workspace once at startup. The existing browser-only
/// editor stays available offline, including for previously saved drawings.
pub fn enabled() -> bool {
    if option_env!("ADIGUNELECTPLAN_MANAGED_STUDIO") != Some("enabled") { return false; }
    #[cfg(target_arch="wasm32")]
    {
        thread_local! {
            static PRIVATE: bool = web_sys::window()
                .and_then(|w| w.location().search().ok()).as_deref() == Some("?account");
        }
        PRIVATE.with(|active| *active)
    }
    #[cfg(not(target_arch="wasm32"))]
    true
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

/// Expiry freezes the original editor in this process only. Neither eframe
/// recovery nor an editor callback may run against a different owner's App.
struct Workspaces<T> {
    by_owner: std::collections::BTreeMap<String, T>,
}

impl<T> Workspaces<T> {
    fn new() -> Self {
        Self { by_owner: std::collections::BTreeMap::new() }
    }

    fn mount(&mut self, owner: String, build: impl FnOnce() -> T) {
        self.by_owner.entry(owner).or_insert_with(build);
    }

    fn current(&mut self, owner: &str) -> Option<&mut T> {
        self.by_owner.get_mut(owner)
    }

    fn forget(&mut self, owner: &str) {
        self.by_owner.remove(owner);
    }
}

fn conceal(ctx: &egui::Context) {
    openecraft_ui::io::set_title(ctx, "AdigunElectPlan");
    ctx.memory_mut(|memory| *memory = egui::Memory::default());
}

pub struct Entry {
    start: Option<Start>,
    account: ManagedAccount,
    panel: AccountPanel,
    editors: Workspaces<Box<App>>,
    account_open: bool,
    files: files::Files,
    guest: Guest,
    picture: picture::Picture,
    projects: bool,
    generation: Option<u64>,
    #[cfg(target_arch="wasm32")]
    first_frame: bool,
    visible_owner: Option<String>,
}

impl Entry {
    pub fn new(wiring: bool, system_title_bar: bool, file: Option<String>, linked: Option<Result<ServerProject,String>>, shared: Option<String>) -> Self {
        Self {
            start: Some(Start { wiring, system_title_bar, file, linked, shared }),
            account: initial_account(),
            panel: AccountPanel::default(),
            editors: Workspaces::new(),
            account_open: false,
            files: files::Files::default(),
            guest: Guest::default(),
            picture: picture::Picture::default(),
            projects: false,
            generation: generation(false),
            #[cfg(target_arch="wasm32")]
            first_frame:true,
            visible_owner: None,
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn sync_code(&self) {
        if self.account.busy() { return; }
        let Some(store) = tab() else { return };
        browser::remember(&store,&self.account,self.generation);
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
        let start = &mut self.start;
        let editors = &mut self.editors;
        with_verified_workspace(&self.account, || {
            editors.mount(owner.clone(), || {
                let store = frame.storage_mut().map(|base| PrivateStore { prefix: &owner, base });
                let app = App::from_workspace(ctx, store.as_ref().map(|s| s as &dyn Storage));
                Box::new(if let Some(start) = start.take() {
                    app.link(ctx, start.linked).start(start.wiring, start.system_title_bar, start.file)
                        .open_shared(ctx, start.shared.as_deref()).open_workspace_of_command_line(ctx)
                } else {
                    app.link(ctx, None).start(false, false, None)
                })
            });
        });
    }

    fn access(&mut self, run: impl FnOnce(&mut App)) {
        let Some(owner) = self.account.owner_store_key() else { return };
        if self.visible_owner.as_ref() != Some(&owner) { return; }
        let Some(app) = self.editors.current(&owner) else { return };
        with_verified_workspace(&self.account, || run(app));
    }
}

impl eframe::App for Entry {
    fn persist_egui_memory(&self) -> bool { false }

    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if !self.account_open { self.access(|app| app.raw_input_hook(ctx, input)); }
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let current = generation(false);
        if current != self.generation {
            self.account.invalidate();
            self.editors = Workspaces::new();
            self.guest = Guest::default();
            self.panel.close();
            self.picture = picture::Picture::default();
            self.files = files::Files::default();
            self.generation = current;
            conceal(ctx);
        }
        #[cfg(target_arch="wasm32")]
        if std::mem::take(&mut self.first_frame) {browser::resume(ctx,&mut self.account,self.generation);}
        self.account.poll();
        if self.account.owner().is_some() && self.visible_owner.is_none() {
            self.guest = Guest::default();
            conceal(ctx);
            if self.account.provenance()==Some(openecraft_remote::managed_account::Provenance::ExplicitSignIn) {
                self.generation = generation(true);
            }
            if self.generation.is_none() { self.account.invalidate(); }
        }
        #[cfg(target_arch = "wasm32")]
        self.sync_code();
        let owner = self.account.owner_store_key();
        if owner != self.visible_owner {
            if self.visible_owner.is_some() { conceal(ctx); }
            self.account_open = false;
            self.panel.close();
            self.picture = picture::Picture::default();
            self.files = files::Files::default();
            if owner.is_some() { self.mount(ctx, frame); }
            self.visible_owner = owner;
        }
        let trial = self.guest.update(ctx, &self.account);
        ctx.data_mut(|d|d.insert_temp(egui::Id::unique("electplan-trial"),trial));
        if trial { self.guest.run(|app|app.logic(ctx,frame)); }
        self.access(|app| app.logic(ctx, frame));
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let lang = match openecraft_i18n::lang().code() { "de" => 1, "yo" => 2, "pcm" => 3, _ => 0 };
        let active = self.account.owner_store_key();
        let authenticated = active.is_some();
        let trial = guest_active(ui.ctx());
        if authenticated || trial {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
            if let Some(projects) = ui.ctx().data_mut(|d| d.remove_temp::<bool>(request_id())) {
                self.projects = projects && authenticated;
                self.account_open = true;
            }
            if trial { self.guest.run(|app|app.ui(ui,frame)); }
            else if !self.account_open { self.access(|app|app.ui(ui,frame)); }
            if !self.account_open { return; }
        }
        let ctx = ui.ctx().clone();
        let size = ctx.content_rect().size();
        let dark = ctx.global_style().visuals.dark_mode;
        let mut card = egui::Frame::popup(&ctx.global_style()).inner_margin(23).corner_radius(12);
        if dark {
            card = card.fill(egui::Color32::from_rgb(11,18,32))
                .stroke(egui::Stroke::new(1.0,egui::Color32::from_rgb(55,99,125)));
        }
        egui::Modal::new(egui::Id::unique("electplan-account-dialog")).frame(card)
            .backdrop_color(egui::Color32::from_rgba_unmultiplied(3,14,24,219)).show(&ctx, |ui| {
            ui.set_width((size.x - 56.0).clamp(180.0, 392.0));
            ui.spacing_mut().item_spacing.y = 9.0;
            ui.spacing_mut().interact_size.y = 34.0;
            let title = ["AdigunElectPlan account","AdigunElectPlan-Konto","Àkọọ́lẹ̀ AdigunElectPlan","AdigunElectPlan account"][lang];
            ui.heading(egui::RichText::new(title).size(24.0).strong());
            ui.spacing_mut().button_padding = egui::vec2(10.0,8.0);
            if dark {
                ui.visuals_mut().extreme_bg_color=egui::Color32::from_rgb(23,36,55);
                ui.visuals_mut().widgets.inactive.bg_fill=egui::Color32::from_rgb(20,33,48);
            }
            if authenticated && private_enabled() {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.projects,false,["Profile","Profil","Àkọsílẹ̀ mi","Profile"][lang]);
                    ui.selectable_value(&mut self.projects,true,["My projects","Meine Projekte","Àwọn iṣẹ́ mi","My projects"][lang]);
                });
            }
            egui::ScrollArea::vertical().max_height((size.y - 190.0).max(100.0)).show(ui, |ui| {
                if self.projects && authenticated && private_enabled() {
                    if let Some(app) = active.as_ref().and_then(|owner|self.editors.current(owner)) {
                        if self.files.show(ui, app, &mut self.account, lang) {
                            self.account_open = false;
                            self.files = files::Files::default();
                        }
                    }
                } else {
                    if authenticated && private_enabled() {self.picture.show(ui,&mut self.account,lang);}
                    if !authenticated || self.account.owner().is_some() {
                        self.panel.show(ui, &mut self.account);
                    }
                }
            });
            if !authenticated && self.guest.controls(ui,&mut self.account,lang) { self.account_open=false; }
            ui.horizontal_wrapped(|ui| {
            if (authenticated || trial) && ui.button(["Close","Schließen","Tì","Close"][lang]).clicked() {
                self.account_open = false;
                self.panel.close();
                self.picture = picture::Picture::default();
                self.files = files::Files::default();
            }
            #[cfg(target_arch = "wasm32")]
            if !authenticated && ui.button(["Back to product page","Zur Produktseite","Padà sí ojú ọja","Back to product page"][lang]).clicked() {
                browser::home();
            }
            });
        });
        #[cfg(target_arch = "wasm32")]
        self.sync_code();
        if authenticated && self.account.owner().is_none() {
            self.generation = generation(true);
            #[cfg(target_arch="wasm32")]
            browser::forget();
            self.account_open = false;
            self.panel.close();
            self.picture = picture::Picture::default();
            self.files = files::Files::default();
            if let Some(owner) = active { self.editors.forget(&owner); }
            self.visible_owner = None;
            conceal(ui.ctx());
        }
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
