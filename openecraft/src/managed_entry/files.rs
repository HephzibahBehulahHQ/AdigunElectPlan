//! Named copies are distinct from automatic recovery. Cloud reads require the
//! original verified login to remain current until the reply is consumed.
use super::{App, ManagedAccount};
use openecraft_remote::managed_account::workspace::Workspace;
use serde_json::{Value, json};

type Text = [&'static str; 4];
const FAILED: Text = ["Operation failed. Check storage and reload.", "Fehler. Speicher prüfen und neu laden.", "Àṣìṣe. Ṣàyẹ̀wò ibi ìpamọ́ kí o tún gbà á.", "Check storage and try again."];
const SAVED: Text = ["Saved", "Gespeichert", "A ti fi pamọ́", "Saved"];
const OPEN: Text = ["Open", "Öffnen", "Ṣí", "Open"];
const RENAME: Text = ["Rename", "Umbenennen", "Yí orúkọ padà", "Change name"];
const BROWSER: Text = ["This browser", "Dieser Browser", "Ẹ̀rọ aṣàwákiri yìí", "This browser"];
const CLOUD: Text = ["Private cloud", "Private Cloud", "Àwọsánmà àdáni", "Private cloud"];

#[derive(Default)]
pub(super) struct Files {
    cloud: Workspace,
    action: &'static str,
    name: String,
    items: Vec<Value>,
    local: bool,
    notice: Option<Text>,
    opening: Option<String>,
    overwrite: Option<Value>,
    loaded: bool,
    #[cfg(target_arch="wasm32")]
    device: Option<std::sync::mpsc::Receiver<Option<bool>>>,
}

fn valid(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 120 &&
        !name.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
}

#[cfg(target_arch="wasm32")]
fn browser(owner: &str, action: &str, op: &Value) -> Result<Value, ()> {
    let store = web_sys::window().ok_or(())?.local_storage().map_err(|_| ())?.ok_or(())?;
    let key = format!("{owner}/named-projects-v1");
    let raw = store.get_item(&key).map_err(|_| ())?.unwrap_or_else(|| "[]".into());
    let mut rows: Vec<Value> = serde_json::from_str(&raw).map_err(|_| ())?;
    let result = operate(&mut rows, action, op)?;
    if !matches!(action, "open" | "list") {
        let next = serde_json::to_string(&rows).map_err(|_| ())?;
        store.set_item(&key, &next).map_err(|_| ())?;
        if store.get_item(&key).map_err(|_| ())?.as_ref() != Some(&next) { return Err(()); }
    }
    Ok(result)
}

#[cfg(not(target_arch="wasm32"))]
fn browser(_: &str, _: &str, _: &Value) -> Result<Value, ()> { Err(()) }

#[cfg(any(test,target_arch="wasm32"))]
pub(super) fn operate(rows: &mut Vec<Value>, action: &str, op: &Value) -> Result<Value, ()> {
    if action == "list" {
        return Ok(json!({"projects":rows.iter().map(|r|json!({"id":r["id"],"revision":r["revision"],"name":r["name"]})).collect::<Vec<_>>() }));
    }
    if action == "create" {
        let id = rows.len();
        rows.push(json!({"id":id,"revision":1,"name":op["name"],"packed":op["packed"]}));
        return Ok(json!({"id":id,"revision":1}));
    }
    let row = rows.iter_mut().find(|r|r["id"]==op["id"]).ok_or(())?;
    if action == "open" { return Ok(row.clone()); }
    if row["revision"] != op["revision"] { return Err(()); }
    let rev = row["revision"].as_u64().and_then(|v|v.checked_add(1)).ok_or(())?;
    match action {
        "rename" => row["name"] = op["name"].clone(),
        "save" => row["packed"] = op["packed"].clone(),
        _ => return Err(()),
    }
    row["revision"] = json!(rev);
    Ok(json!({"id":row["id"],"revision":rev}))
}

impl Files {
    fn receive(&mut self, result: Value) {
        self.notice = Some(FAILED);
        match self.action {
            "list" => if let Some(items) = result["projects"].as_array() {
                self.items.clone_from(items);
                if self.items.is_empty() { self.notice = Some(["No projects", "Keine Projekte", "Kò sí iṣẹ́", "No project yet"]); } else { self.notice = None; }
            },
            "open" => if let Some(data) = result["packed"].as_str() {
                self.opening = Some(data.to_owned());
                self.notice = None;
            },
            _ if result["revision"].is_u64() && !result["id"].is_null() => {
                self.items.clear();
                self.loaded = false;
                self.notice = Some(SAVED);
            }
            _ => {}
        }
    }

    fn send(&mut self, ctx: &egui::Context, client: &ManagedAccount, action: &'static str, mut op: Value) {
        self.action = action;
        self.notice = None;
        op["action"] = json!(action);
        if self.local {
            if let Some(result) = client.owner_store_key().and_then(|owner| browser(&owner,action,&op).ok()) {
                self.receive(result);
            } else { self.notice = Some(FAILED); }
        } else if self.cloud.request(ctx, client, &op).is_err() { self.notice = Some(FAILED); }
    }

    fn controls(&mut self, ui: &mut egui::Ui, app: &App, client: &ManagedAccount, lang: usize) {
        ui.label(["Project name","Projektname","Orúkọ iṣẹ́","Project name"][lang]);
        ui.text_edit_singleline(&mut self.name);
        let name = self.name.trim().to_owned();
        ui.horizontal_wrapped(|ui| {
            for (local,title) in [(true,BROWSER),(false,CLOUD)] {
                if local && !cfg!(target_arch="wasm32") { continue; }
                if ui.selectable_label(self.local==local, title[lang]).clicked() {
                    self.local = local;
                    self.items.clear();
                    self.send(ui.ctx(),client,"list",json!({}));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(["Refresh","Aktualisieren","Tún gbà","Refresh"][lang]).clicked() {
                self.send(ui.ctx(),client,"list",json!({}));
            }
            ui.add_enabled_ui(valid(&name), |ui| {
                if ui.button(["Save copy","Kopie speichern","Fi ẹ̀dà pamọ́","Save copy"][lang]).clicked() {
                    self.send(ui.ctx(),client,"create",json!({"name":name,"packed":app.account_pack()}));
                }
                if ui.button(["Device file","Gerätedatei","Fáìlì ẹ̀rọ","Device file"][lang]).clicked() {
                    #[cfg(target_arch="wasm32")]
                    if super::device::available() {
                        self.device = Some(super::device::write(ui.ctx().clone(), name.clone(), app.account_json()));
                        self.notice = None;
                        return;
                    }
                    self.notice = match app.account_export(&name) {
                        Ok(Some(_)) if cfg!(target_arch="wasm32") => Some(["Download requested. Check Downloads.", "Download angefordert. Downloads prüfen.", "Ṣàyẹ̀wò àwọn àgbàsílẹ̀.", "Check Downloads."]),
                        Ok(Some(_)) => Some(SAVED),
                        Ok(None) => None,
                        Err(_) => Some(FAILED),
                    };
                }
            });
        });
        for i in 0..self.items.len() {
            let item = &self.items[i];
            ui.strong(item["name"].as_str().unwrap_or_default());
            let mut op = json!({"id":item["id"],"revision":item["revision"]});
            let mut action = "";
            ui.horizontal_wrapped(|ui| {
                if ui.button(OPEN[lang]).clicked() { action="open";op=json!({"id":item["id"]}); }
                if ui.add_enabled(valid(&name),egui::Button::new(RENAME[lang])).clicked() { action="rename";op["name"]=json!(name); }
                if ui.button(["Overwrite","Überschreiben","Kọ sí orí","Overwrite"][lang]).clicked() {
                    self.overwrite=Some(item.clone());
                }
            });
            if !action.is_empty() { self.send(ui.ctx(),client,action,op);break; }
        }
    }

    pub(super) fn show(&mut self, ui: &mut egui::Ui, app: &mut App, client: &mut ManagedAccount, lang: usize) -> bool {
        #[cfg(target_arch="wasm32")]
        if let Some(rx) = &self.device {
            self.notice = match rx.try_recv() {
                Ok(Some(true)) => Some(SAVED),
                Ok(None) => None,
                Err(std::sync::mpsc::TryRecvError::Empty) => { ui.spinner(); return false; }
                _ => Some(FAILED),
            };
            self.device = None;
        }
        if let Some(reply) = self.cloud.poll(client) {
            match reply {
                Ok(data) => {
                    let saved = self.notice == Some(SAVED) && self.action == "list";
                    self.receive(data);
                    if saved && self.notice.is_none() { self.notice = Some(SAVED); }
                }
                Err(_) => self.notice = Some(FAILED),
            }
        }
        if client.owner().is_none() { return false; }
        if !self.loaded && !self.cloud.busy() {
            self.loaded = true;
            let saved = self.notice == Some(SAVED);
            self.send(ui.ctx(), client, "list", json!({}));
            if saved && self.notice.is_none() { self.notice = Some(SAVED); }
        }
        if self.cloud.busy() { ui.spinner();return false; }
        if let Some(item) = &self.overwrite {
            ui.label(["Overwrite this saved project?", "Gespeichertes Projekt überschreiben?", "Kọ sí orí iṣẹ́ yìí?", "Replace this saved project?"][lang]);
            ui.strong(item["name"].as_str().unwrap_or_default());
            if ui.button(["Overwrite","Überschreiben","Kọ sí orí","Overwrite"][lang]).clicked() {
                let op = json!({"id":item["id"],"revision":item["revision"],"packed":app.account_pack()});
                self.overwrite = None;
                self.send(ui.ctx(),client,"save",op);
            }
            if ui.button(["Cancel","Abbrechen","Fagilé","Cancel"][lang]).clicked() { self.overwrite=None; }
            return false;
        }
        if let Some(data) = &self.opening {
            ui.label(["Replace the current drawing? Save changes first.","Zeichnung ersetzen? Vorher speichern.","Rọ́pò àwòrán? Fi iṣẹ́ pamọ́ kọ́kọ́.","Replace drawing? Save first."][lang]);
            if ui.button(OPEN[lang]).clicked() {
                let success = super::with_verified_workspace(client, || app.account_open(data)).is_some_and(|result| result.is_ok());
                self.opening = None;
                self.notice = (!success).then_some(FAILED);
                return success;
            }
            if ui.button(["Cancel","Abbrechen","Fagilé","Cancel"][lang]).clicked() { self.opening=None; }
        } else {
            self.controls(ui,app,client,lang);
        }
        if let Some(msg) = self.notice { ui.label(msg[lang]); }
        false
    }
}
