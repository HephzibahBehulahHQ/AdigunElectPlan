//! Product-owned display branding. Original catalogue keys and file data stay intact.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub fn display(text: &'static str) -> &'static str {
    if !text.contains("OpenECraft") { return text; }
    static TEXTS: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let mut cache = TEXTS.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|error| error.into_inner());
    *cache.entry(text).or_insert_with(|| Box::leak(text.replace("OpenECraft", "AdigunElectPlan").into_boxed_str()))
}

#[cfg(test)]
mod tests;
