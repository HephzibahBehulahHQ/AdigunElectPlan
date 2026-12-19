use super::*;

#[test]
fn brands_display_text_and_reuses_the_bounded_static_translation() {
    assert_eq!(display("About OpenECraft"), "About AdigunElectPlan");
    assert!(std::ptr::eq(display("About OpenECraft"), display("About OpenECraft")));
    assert_eq!(display("Voltage"), "Voltage");
}

#[test]
fn product_display_does_not_change_catalogue_values_or_project_arguments() {
    assert_eq!(crate::translate("OpenECraft", crate::Lang::En), "OpenECraft");
    let template = display("OpenECraft: {}");
    assert_eq!(crate::fill(template, &[&"My OpenECraft project"]), "AdigunElectPlan: My OpenECraft project");
}
