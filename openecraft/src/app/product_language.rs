//! Synchronise the actual native language with this product's same-origin shell.
use openecraft_i18n::Lang;
use wasm_bindgen::{closure::Closure, JsCast};

const KEY: &str = "AdigunElectPlan.language";

fn selector() -> Option<web_sys::HtmlSelectElement> {
    let element = web_sys::window()?.parent().ok().flatten()?.document()?.get_element_by_id("language")?;
    // Parent elements belong to another JS realm: instanceof-based casts fail.
    (element.tag_name() == "SELECT").then(|| element.unchecked_into())
}

fn value(element: &web_sys::HtmlSelectElement) -> Option<Lang> {
    Lang::from_code(&element.value()).filter(|lang| Lang::PRODUCT_PRIMARY.contains(lang))
}

pub(super) fn init(ctx: &egui::Context) {
    let language = web_sys::window().and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(KEY).ok().flatten())
        .and_then(|code| Lang::from_code(&code))
        .filter(|lang| Lang::PRODUCT_PRIMARY.contains(lang));
    if let Some(lang) = language {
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
    element.set_value(lang.code());
    if let Ok(event) = web_sys::Event::new("change") {
        let _ = element.dispatch_event(&event);
    }
}
