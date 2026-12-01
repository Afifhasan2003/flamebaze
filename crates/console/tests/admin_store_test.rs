use flamebaze_console::admin_store::AdminStore;
use tempfile::tempdir;

#[test]
fn test_admin_store_crud_and_auth() -> anyhow::Result<()> {
    let dir = tempdir()?;
    let db_path = dir.path().join("admin.db");
    let store = AdminStore::new(&db_path)?;

    assert_eq!(store.count_admins()?, 0);

    let admin = store.create_admin("superadmin", "securepassword123", "superadmin")?;
    assert_eq!(admin.username, "superadmin");
    assert_eq!(store.count_admins()?, 1);

    let auth_ok = store.authenticate("superadmin", "securepassword123")?;
    assert!(auth_ok.is_some());

    let auth_fail = store.authenticate("superadmin", "wrongpassword")?;
    assert!(auth_fail.is_none());

    let session_token = store.create_session(&admin.id, Some("127.0.0.1"), None, 3600)?;
    let verified = store.verify_session(&session_token)?;
    assert!(verified.is_some());
    assert_eq!(verified.unwrap().username, "superadmin");

    store.reset_password("superadmin", "newpassword456")?;
    let old_auth = store.authenticate("superadmin", "securepassword123")?;
    assert!(old_auth.is_none());
    let new_auth = store.authenticate("superadmin", "newpassword456")?;
    assert!(new_auth.is_some());

    let session_after_reset = store.verify_session(&session_token)?;
    assert!(session_after_reset.is_none());

    Ok(())
}
