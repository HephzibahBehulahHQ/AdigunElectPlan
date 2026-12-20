use super::{App,ManagedAccount};
use openecraft_remote::stored::with_guest_workspace;

#[derive(Default)]
pub(super) struct Guest {
    editor: Option<Box<App>>,
    key: String,
    downloaded: Option<bool>,
}

#[cfg(target_arch="wasm32")]
fn installation() -> Option<String> {
    let win = web_sys::window()?;
    let store = win.local_storage().ok()??;
    let key="adigunelectplan.trial.installation";
    if let Some(id) = store.get_item(key).ok()? { return Some(id); }
    let id=win.crypto().ok()?.random_uuid();
    store.set_item(key,&id).ok()?;
    Some(id)
}

impl Guest {
    pub(super) fn update(&mut self, ctx:&egui::Context, client:&ManagedAccount) -> bool {
        if client.guest_remaining().is_zero() { return false; }
        #[cfg(target_arch="wasm32")]
        if self.editor.is_none() {
            let Some(crypto)=web_sys::window().and_then(|w|w.crypto().ok()) else {return false};
            self.key=crypto.random_uuid();
            self.editor=Some(with_guest_workspace(&self.key,|| Box::new(
                App::from_workspace(ctx,None).link(ctx,None).start(false,false,None))));
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
        self.editor.is_some()
    }

    pub(super) fn run(&mut self, run:impl FnOnce(&mut App)) {
        if let Some(app)=self.editor.as_mut() {
            with_guest_workspace(&self.key,||run(app));
        }
    }

    pub(super) fn controls(&mut self,ui:&mut egui::Ui,client:&mut ManagedAccount,lang:usize)->bool {
        if let Some(app)=self.editor.as_ref() {
            if ui.button(["Download guest project","Gastprojekt herunterladen","Gba iṣẹ́ àlejò","Download guest project"][lang]).clicked() {
                self.downloaded=Some(matches!(app.account_export("AdigunElectPlan-Guest"),Ok(Some(_))));
            }
            ui.label(["Signing in switches workspaces. Download your drawing first.","Vor der Anmeldung die Zeichnung herunterladen. Der Arbeitsbereich wechselt.","Gba àwòrán rẹ kí o tó wọlé. Ibi iṣẹ́ yóò yí padà.","Download your drawing before you sign in and change workspace."][lang]);
            if let Some(ok)=self.downloaded {
                ui.label(if ok {["Check Downloads","Downloads prüfen","Ṣàyẹ̀wò àgbàsílẹ̀","Check Downloads"]} else {["Download failed","Download fehlgeschlagen","Àgbàsílẹ̀ kùnà","Download fail"]}[lang]);
            }
        }
        #[cfg(target_arch="wasm32")]
        if self.editor.is_none() && !client.busy() && client.state()==openecraft_remote::managed_account::State::SignedOut &&
            ui.button(["Try Studio · 4 min","Studio testen · 4 Min.","Dán Studio wò · ìṣẹ́jú 4","Try Studio · 4 min"][lang]).clicked() {
            if let Some(id)=installation() { return client.start_trial(ui.ctx(),&id).is_ok(); }
        }
        let _ = client;
        false
    }
}
