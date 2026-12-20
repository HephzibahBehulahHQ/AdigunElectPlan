//! The file picker and preview belong to this verified workspace only.
//! Upload a fixed-size thumbnail rather than a path or the original image.
use super::ManagedAccount;
use openecraft_remote::managed_account::workspace::Workspace;
use openecraft_ui::io::{FileIo,FileKind};
use serde_json::json;

#[derive(Clone,Copy)]
struct Photo;

impl FileKind for Photo {
    fn filter(self) -> (&'static str,&'static [&'static str]) { ("PNG / JPEG",&["png","jpg","jpeg"]) }
}

#[derive(Default)]
pub(super) struct Picture {
    picker: FileIo<Photo>,
    service: Workspace,
    loaded: bool,
    failed: bool,
    preview: Option<egui::TextureHandle>,
}

fn thumbnail(bytes:&[u8])->Option<String> {
    use std::fmt::Write as _;
    if bytes.len()>8*1024*1024 { return None; }
    let format=image::guess_format(bytes).ok()?;
    if !matches!(format,image::ImageFormat::Png|image::ImageFormat::Jpeg) { return None; }
    let mut reader=image::ImageReader::with_format(std::io::Cursor::new(bytes),format);
    let mut limits=image::Limits::default();
    limits.max_image_width=Some(4096);
    limits.max_image_height=Some(4096);
    limits.max_alloc=Some(96*1024*1024);
    reader.limits(limits);
    let rgb=reader.decode().ok()?.resize_to_fill(64,64,image::imageops::FilterType::Triangle).into_rgb8();
    let mut data=String::with_capacity(24576);
    for byte in rgb.as_raw() { write!(data,"{byte:02x}").ok()?; }
    Some(data)
}

fn decode(data:&str)->Option<egui::ColorImage> {
    if data.len()!=24576 || !data.is_ascii() {return None;}
    let rgb=(0..data.len()).step_by(2).map(|i|u8::from_str_radix(&data[i..i+2],16)).collect::<Result<Vec<_>,_>>().ok()?;
    Some(egui::ColorImage::from_rgb([64,64],&rgb))
}

impl Picture {
    pub(super) fn show(&mut self,ui:&mut egui::Ui,client:&mut ManagedAccount,lang:usize) {
        if let Some(result)=self.service.poll(client) {
            match result.as_ref().ok().and_then(|v|v.get("pixels")) {
                Some(serde_json::Value::Null)=>{self.preview=None;self.failed=false;}
                Some(serde_json::Value::String(data))=>{
                    let Some(img)=decode(data) else { self.failed=true;return; };
                    self.preview=Some(ui.ctx().load_texture("electplan-profile",img,egui::TextureOptions::LINEAR));
                    self.failed=false;
                }
                _=>self.failed=true,
            }
        }
        if client.owner().is_none() {return;}
        if self.service.busy() {ui.spinner();return;}
        let mut op=None;
        if !self.loaded {self.loaded=true;op=Some(json!({"action":"picture"}));}
        if self.picker.poll_failed().is_some() {self.failed=true;}
        if let Some(file)=self.picker.poll() {
            if let Some(pixels)=thumbnail(&file.bytes) {
                op=Some(json!({"action":"set-picture","pixels":pixels}));
            } else {self.failed=true;}
        }
        ui.horizontal_wrapped(|ui|{
            if let Some(tex)=&self.preview {ui.image((tex.id(),egui::vec2(64.0,64.0)));}
            if ui.button(["Upload photo","Foto hochladen","Fi àwòrán sí i","Upload photo"][lang]).clicked() {
                self.picker.open(ui.ctx(),Photo);
            }
            if self.preview.is_some() && ui.button(["Remove","Entfernen","Yọ kúrò","Remove"][lang]).clicked() {
                op=Some(json!({"action":"remove-picture"}));
            }
        });
        if let Some(request)=op {self.failed=self.service.request(ui.ctx(),client,&request).is_err();}
        if self.failed {ui.label(["Photo unavailable. Use PNG or JPEG up to 8 MB.","Foto nicht verfügbar. PNG oder JPEG bis 8 MB.","Àwòrán kò sí. Lo PNG tàbí JPEG dé 8 MB.","Photo no load. Use PNG or JPEG up to 8 MB."][lang]);}
    }
}

#[cfg(test)]
mod tests;
