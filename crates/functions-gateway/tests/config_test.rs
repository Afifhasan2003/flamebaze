use flamebaze_functions_gateway::config::FunctionsConfig;
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_default_config() {
    let cfg = FunctionsConfig::default();
    assert_eq!(cfg.port, 5001);
    assert_eq!(cfg.host, "0.0.0.0");
    assert_eq!(cfg.data_dir, "./data");
}

#[test]
fn test_load_from_toml() -> anyhow::Result<()> {
    let mut file = NamedTempFile::new()?;
    let toml_data = r#"
[general]
data_dir = "/var/lib/flamebaze"

[functions_gateway]
host = "127.0.0.1"
port = 12345
"#;
    file.write_all(toml_data.as_bytes())?;

    let cfg = FunctionsConfig::load(Some(file.path()))?;
    assert_eq!(cfg.host, "127.0.0.1");
    assert_eq!(cfg.port, 12345);
    assert_eq!(cfg.data_dir, "/var/lib/flamebaze");
    Ok(())
}
