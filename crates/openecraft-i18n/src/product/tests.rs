use super::display;

#[test]
fn product_identity_is_displayed_without_rewriting_provider_or_format_names() {
    assert_eq!(display("Welcome to OpenECraft", "Willkommen bei OpenECraft"), "Willkommen bei AdigunElectPlan");
    assert_eq!(display("OpenECraft project", "OpenECraft project"), "OpenECraft project");
    assert_eq!(display("OpenECraft parts server", "OpenECraft parts server"), "OpenECraft parts server");
    assert_eq!(display("OpenECraft", "OpenECraft"), "AdigunElectPlan");
}
