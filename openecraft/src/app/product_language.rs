//! Synchronise the actual native language with this product's same-origin shell.
use openecraft_i18n::Lang;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};

const KEY: &str = "AdigunElectPlan.language";

fn selector() -> Option<web_sys::Element> {
    web_sys::window()?.parent().ok().flatten()?.document()?.get_element_by_id("language")
}

fn value(element: &web_sys::Element) -> Option<Lang> {
    let code = js_sys::Reflect::get(element.as_ref(), &JsValue::from_str("value")).ok()?.as_string()?;
    Lang::from_code(&code).filter(|lang| Lang::PRODUCT_PRIMARY.contains(lang))
}

pub(super) fn init(ctx: &egui::Context) {
    if let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        && let Some(lang) = storage.get_item(KEY).ok().flatten().and_then(|code| Lang::from_code(&code)).filter(|lang| Lang::PRODUCT_PRIMARY.contains(lang)) {
        openecraft_i18n::set_lang(lang);
    }
    let Some(element) = selector() else { return };
    let target = element.clone();
    let ctx = ctx.clone();
    let listener = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        if let Some(lang) = value(&target) {
            openecraft_i18n::set_lang(lang);
            openecraft_ui::fonts::follow_language(&ctx);
            ctx.request_repaint();
        }
    });
    if element.add_event_listener_with_callback("change", listener.as_ref().unchecked_ref()).is_ok() {
        listener.forget();
    }
}

pub(super) fn changed(lang: Lang) {
    if !Lang::PRODUCT_PRIMARY.contains(&lang) {
        if let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok().flatten()) {
            let _ = storage.remove_item(KEY);
        }
        return;
    }
    let Some(element) = selector() else { return };
    if js_sys::Reflect::set(element.as_ref(), &JsValue::from_str("value"), &JsValue::from_str(lang.code())).is_ok()
        && let Ok(event) = web_sys::Event::new("change") {
        let _ = element.dispatch_event(&event);
    }
}
