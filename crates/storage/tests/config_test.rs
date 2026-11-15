use flamebase_storage::config::StorageConfig;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_default_config() {
    let cfg = StorageConfig::default();
    assert_eq!(cfg.port, 9199);
    assert_eq!(cfg.host, "0.0.0.0");
    assert_eq!(cfg.data_dir, "./data");
}

#[test]
fn test_load_from_toml() -> anyhow::Result<()> {
    let mut file = NamedTempFile::new()?;
    let toml_data = r#"
[general]
data_dir = "/var/lib/flamebase"

[storage]
host = "127.0.0.1"
port = 12345
"#;
    file.write_all(toml_data.as_bytes())?;

    let cfg = StorageConfig::load(Some(file.path()))?;
    assert_eq!(cfg.host, "127.0.0.1");
    assert_eq!(cfg.port, 12345);
    assert_eq!(cfg.data_dir, "/var/lib/flamebase");
    Ok(())
}
