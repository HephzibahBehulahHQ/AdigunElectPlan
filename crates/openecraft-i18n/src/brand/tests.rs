use super::*;

#[test]
fn brands_display_text_and_reuses_the_bounded_static_translation() {
    assert_eq!(display("About OpenECraft"), "About AdigunElectPlan");
    assert!(std::ptr::eq(display("About OpenECraft"), display("About OpenECraft")));
    assert_eq!(display("Voltage"), "Voltage");
}
