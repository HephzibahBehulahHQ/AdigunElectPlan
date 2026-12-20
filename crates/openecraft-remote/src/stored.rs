//! The app's store of the editor (`openecraft_ui::io::Store`), shared by the link to a
//! project server and the editor's panes.

thread_local! {
    static WORKSPACE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Only a currently verified account may choose a store. Handles created by the
/// editor retain that exact location even when an asynchronous operation finishes.
pub fn with_verified_workspace<T>(client: &crate::managed_account::ManagedAccount, run: impl FnOnce() -> T) -> Option<T> {
    let owner = client.owner_store_key()?;
    Some(scoped(owner,run))
}

/// A guest never reuses a signed-in workspace or the legacy global store.
pub fn with_guest_workspace<T>(lease: &str, run: impl FnOnce() -> T) -> T {
    scoped(format!("adigunelectplan.guest.{lease}"),run)
}

fn scoped<T>(owner:String,run:impl FnOnce()->T)->T {
    struct Restore(Option<String>);
    impl Drop for Restore {
        fn drop(&mut self) { WORKSPACE.with(|slot| { slot.replace(self.0.take()); }); }
    }
    let _restore = Restore(WORKSPACE.with(|slot| slot.replace(Some(owner))));
    run()
}

/// The app's store: the autosaved project, chats, sign-ins and kept changes. The tests
/// get one of their own per test (thread), never the user's: those of this crate, and
/// those of the crates above it, which turn on the feature `test-support` for their tests.
pub fn app_store() -> openecraft_ui::io::Store {
    let workspace = WORKSPACE.with(|slot| slot.borrow().clone());
    if cfg!(any(test, feature = "test-support")) {
        thread_local!(static EMPTIED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
        let dir = std::env::temp_dir().join(format!("openecraft-test-support-{}-{:?}", std::process::id(), std::thread::current().id()));
        // Process ids come again: what an earlier run left in the folder is not this test's.
        if !EMPTIED.with(|emptied| emptied.replace(true)) {
            let _ = std::fs::remove_dir_all(&dir);
        }
        let dir = workspace.map_or_else(|| dir.clone(), |name| dir.join(name));
        openecraft_ui::io::Store::at(dir.display().to_string())
    } else {
        openecraft_ui::io::Store::new(workspace.as_deref().unwrap_or("OpenECraft"))
    }
}
