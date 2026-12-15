use super::display;

#[test]
fn product_identity_changes_labels_without_rewriting_user_arguments_or_copyright() {
    assert_eq!(display("Welcome to OpenECraft", "Willkommen bei OpenECraft"), "Willkommen bei AdigunElectPlan");
    assert_eq!(display("OpenECraft project", "OpenECraft project"), "AdigunElectPlan project");
    assert_eq!(display("OpenECraft parts server", "OpenECraft parts server"), "AdigunElectPlan parts server");
    assert_eq!(display("Copyright OpenECraft contributors", "Copyright OpenECraft contributors"), "Copyright OpenECraft contributors");
    crate::with_lang(crate::Lang::En, || {
        assert_eq!(crate::tr_args("OpenECraft {}", &[&"OpenECraft user project"]), "AdigunElectPlan OpenECraft user project");
    });
}
