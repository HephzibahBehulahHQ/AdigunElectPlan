//! AdigunElectPlan identity at the presentation boundary. Catalog keys, imported
//! data, user arguments, format descriptions and original attribution stay intact.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub(crate) fn display(key: &'static str, text: &'static str) -> &'static str {
    if !text.contains("OpenECraft") || key.to_ascii_lowercase().contains("copyright") {
        return text;
    }
    static CACHE: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let mut cache = CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock().expect("product label cache");
    cache.entry(text).or_insert_with(|| Box::leak(text.replace("OpenECraft", "AdigunElectPlan").into_boxed_str()))
}

#[cfg(test)]
mod tests;
