use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/managed_entry/device.js")]
extern "C" {
    #[wasm_bindgen(js_name = supportsPicker)]
    pub(super) fn available() -> bool;
    #[wasm_bindgen(catch, js_name = saveDrawing)]
    async fn save(name: String, drawing: String) -> Result<JsValue, JsValue>;
}

pub(super) fn write(ctx: egui::Context, name: String, drawing: String) -> std::sync::mpsc::Receiver<Option<bool>> {
    let (send, receive) = std::sync::mpsc::channel();
    wasm_bindgen_futures::spawn_local(async move {
        let reply = save(name, drawing).await.ok().and_then(|v| v.as_string());
        let status = match reply.as_deref() {
            Some("saved") => Some(true),
            Some("cancelled") => None,
            _ => Some(false),
        };
        let _ = send.send(status);
        ctx.request_repaint();
    });
    receive
}
