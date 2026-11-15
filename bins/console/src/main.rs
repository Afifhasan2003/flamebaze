use flamebase_common::{init_telemetry, NoAdminAuth, Unlimited};
use flamebase_console::cli::{run_cli_command, Cli};
use flamebase_console::config::ConsoleConfig;
use clap::Parser;
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    init_telemetry("flamebase-console");

    let cfg = ConsoleConfig::load(cli.config.as_deref())?;

    if run_cli_command(&cli, &cfg)? {
        return Ok(());
    }

    let quota = Arc::new(Unlimited);
    let admin_auth = Arc::new(NoAdminAuth);

    flamebase_console::run(cfg, quota, admin_auth).await
}
