//! AdigunElectPlan identity at the presentation boundary. Catalog keys, imported
//! data, user arguments, format descriptions and original attribution stay intact.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub(crate) fn display(key: &'static str, text: &'static str) -> &'static str {
    const LABELS: &[&str] = &[
        "OpenECraft", "Welcome to OpenECraft", "About OpenECraft", "Closing OpenECraft",
        "OpenECraft {}", "What's new in OpenECraft {}",
        "You use OpenECraft {}. Each version has a page with its changes.",
    ];
    if !LABELS.contains(&key) || !text.contains("OpenECraft") {
        return text;
    }
    static CACHE: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let mut cache = CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock().expect("product label cache");
    *cache.entry(text).or_insert_with(|| Box::leak(text.replace("OpenECraft", "AdigunElectPlan").into_boxed_str()))
}

#[cfg(test)]
mod tests;
