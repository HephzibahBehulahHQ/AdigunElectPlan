//! Product-owned display branding. Original catalogue keys and file data stay intact.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub fn display(text: &'static str) -> &'static str {
    if !text.contains("OpenECraft") { return text; }
    static TEXTS: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let mut cache = TEXTS.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|error| error.into_inner());
    *cache.entry(text).or_insert_with(|| Box::leak(text.replace("OpenECraft", "AdigunElectPlan").into_boxed_str()))
}


/// Apply owned display branding only where this product explicitly requests it.
pub fn tr(text: &'static str) -> &'static str {
    display(crate::tr(text))
}

/// Brand the catalogue template before filling it; user argument text is preserved.
pub fn tr_args(text: &'static str, args: &[&dyn std::fmt::Display]) -> String {
    crate::fill(tr(text), args)
}

#[macro_export]
macro_rules! product_tr_fmt {
    ($text:literal $(, $arg:expr)* $(,)?) => {
        $crate::product_tr_args($text, &[$(&$arg as &dyn ::std::fmt::Display),*])
    };
}

#[cfg(test)]
mod tests;
