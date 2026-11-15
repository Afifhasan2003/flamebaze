use flamebase_console::config::{AdminMode, ConsoleConfig};
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_default_console_config() {
    let cfg = ConsoleConfig::default();
    assert_eq!(cfg.port, 4000);
    assert_eq!(cfg.host, "0.0.0.0");
    assert_eq!(cfg.admin_mode, AdminMode::Password);
    assert!(!cfg.secure_cookie);
    assert_eq!(cfg.session_ttl_secs, 86400);
}

#[test]
fn test_admin_mode_none_rejection() {
    let mut cfg = ConsoleConfig::default();
    cfg.host = "0.0.0.0".to_string();
    cfg.admin_mode = AdminMode::None;
    assert!(cfg.validate().is_err());

    cfg.host = "127.0.0.1".to_string();
    assert!(cfg.validate().is_ok());
}

#[test]
fn test_load_console_toml() -> anyhow::Result<()> {
    let mut file = NamedTempFile::new()?;
    let toml_data = r#"
[console]
host = "127.0.0.1"
port = 4500
secure_cookie = true
session_ttl_secs = 3600
"#;
    file.write_all(toml_data.as_bytes())?;

    let cfg = ConsoleConfig::load(Some(file.path()))?;
    assert_eq!(cfg.host, "127.0.0.1");
    assert_eq!(cfg.port, 4500);
    assert!(cfg.secure_cookie);
    assert_eq!(cfg.session_ttl_secs, 3600);
    Ok(())
}
