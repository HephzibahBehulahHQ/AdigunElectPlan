use super::*;
use std::collections::BTreeMap;

#[derive(Default)]
struct Memory(BTreeMap<String,String>);
impl Storage for Memory {
    fn get_string(&self,key:&str)->Option<String>{self.0.get(key).cloned()}
    fn set_string(&mut self,key:&str,value:String){self.0.insert(key.to_owned(),value);}
    fn remove_string(&mut self,key:&str){self.0.remove(key);}
    fn flush(&mut self){}
}

#[test]
fn native_recovery_never_falls_back_to_unqualified_or_other_owner_keys() {
    let mut memory=Memory::default();
    for key in ["project_packed","project","file_name","project_database","recent","parts_db","vault_user","project_server_url","assistant"] {
        memory.set_string(key,"legacy".to_string());
        let mut first=PrivateStore{prefix:"adigunelectplan.owner.a",base:&mut memory};
        assert_eq!(first.get_string(key),None);
        first.set_string(key,"first".into());
        let mut second=PrivateStore{prefix:"adigunelectplan.owner.b",base:&mut memory};
        assert_eq!(second.get_string(key),None);
        second.set_string(key,"second".into());
        second.remove_string(key);
        assert_eq!(memory.get_string(key).as_deref(),Some("legacy"));
        let first=PrivateStore{prefix:"adigunelectplan.owner.a",base:&mut memory};
        assert_eq!(first.get_string(key).as_deref(),Some("first"));
    }
}

#[test]
fn unresolved_account_cannot_invoke_the_editor_or_store() {
    use eframe::App as _;
    let mut entry=Entry::new(false,false,None,None,None);
    let mut memory=Memory::default();
    entry.save(&mut memory);
    assert!(memory.0.is_empty());
    assert!(entry.editors.by_owner.is_empty());
    assert_eq!(with_verified_workspace(&entry.account,||true),None);
    assert!(!entry.persist_egui_memory());
}

#[test]
fn suspended_draft_survives_another_owners_visit_and_explicit_logout() {
    let mut editors = Workspaces::new();
    editors.mount("a".into(), || String::from("first draft"));
    // Expiry hides A without a write to any other scope.
    assert!(editors.current("b").is_none());
    editors.mount("b".into(), String::new);
    let b = editors.current("b").unwrap();
    assert!(b.is_empty());
    b.push_str("different draft");
    editors.forget("b");
    editors.mount("a".into(), || panic!("existing draft must not be replaced"));
    assert_eq!(editors.current("a").unwrap().as_str(), "first draft");
    editors.forget("a");
    editors.mount("a".into(), String::new);
    assert!(editors.current("a").unwrap().is_empty());
}

#[test]
fn browser_save_open_rename_and_stale_edit() {
    use serde_json::json;
    use files::operate;
    let mut rows = vec![];
    let packed = openecraft_core::archive::pack(&openecraft_core::model::Project::default());
    let saved = operate(&mut rows,"create",&json!({"name":"A","packed":packed})).unwrap();
    let mut rename = saved.clone();
    rename["name"] = json!("B");
    operate(&mut rows,"rename",&rename).unwrap();
    assert!(operate(&mut rows,"save",&saved).is_err());
    let restored = operate(&mut rows,"open",&saved).unwrap();
    assert_eq!(restored["name"],"B");
    let actual = restored["packed"].as_str().unwrap();
    assert_eq!(actual,packed);
    assert!(openecraft_core::archive::unpack(actual).is_ok());
    assert!(operate(&mut vec![],"open",&saved).is_err());
}
