use super::*;
use crate::{CJK, YORUBA};

fn names(order: &[Fallback<&'static str>]) -> Vec<&'static str> {
    order
        .iter()
        .map(|f| match f {
            Fallback::Bundled(b) => b.lang,
            Fallback::System(s) => s,
        })
        .collect()
}

#[test]
fn the_font_of_the_language_comes_before_the_system_fonts() {
    assert_eq!(names(&fallback_order("ja", ["sys"])), ["ja", "sys", "zh", "ko", "yo"]);
    assert_eq!(names(&fallback_order("ko", ["a", "b"])), ["ko", "a", "b", "zh", "ja", "yo"]);
    assert_eq!(names(&fallback_order("de", ["sys"])), ["sys", "zh", "ja", "ko", "yo"]);
    assert_eq!(names(&fallback_order::<&str>("zh", [])), ["zh", "ja", "ko", "yo"]);
}

#[test]
fn the_fonts_are_truetype() {
    assert_eq!(names(&fallback_order("yo", ["sys"])), ["yo", "sys", "zh", "ja", "ko"]);
    for f in CJK.iter().chain(std::iter::once(&YORUBA)) {
        assert_eq!(&f.data[..4], &[0, 1, 0, 0], "{} is no TrueType font", f.name);
    }
}
