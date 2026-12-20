use super::{tab,ManagedAccount};
use openecraft_remote::managed_account::State;
const KEY:&str="adigunelectplan.session.v1";

pub(super) fn resume(ctx:&egui::Context,account:&mut ManagedAccount,generation:Option<u64>){
    let Some(store)=tab() else {return};
    let Ok(Some(value))=store.get_item(KEY) else {return};
    if let Some((epoch,ticket))=value.split_once(':') {
        if generation.is_some() && epoch.parse::<u64>().ok()==generation &&
            account.state()==State::SignedOut && account.restore(ctx,ticket).is_ok() {return;}
    }
    let _=store.remove_item(KEY);
}

pub(super) fn remember(store:&web_sys::Storage,account:&ManagedAccount,generation:Option<u64>){
    let next=generation.zip(account.ticket_for_remembering()).map(|(epoch,ticket)|format!("{epoch}:{ticket}"));
    if store.get_item(KEY).ok().flatten()!=next {
        if let Some(value)=next {let _=store.set_item(KEY,&value);}
        else {let _=store.remove_item(KEY);}
    }
}

pub(super) fn forget(){
    if let Some(store)=tab(){let _=store.remove_item(KEY);}
}

pub(super) fn home(){
    let Some(window)=web_sys::window() else {return};
    if let (Ok(Some(parent)),Ok(origin))=(window.parent(),window.location().origin()) {
        let _=parent.post_message(&"electplan-product-home".into(),&origin);
    }
}
