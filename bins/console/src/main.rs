use clap::Parser;
use flamebaze_common::{init_telemetry, NoAdminAuth, Unlimited};
use flamebaze_console::cli::{run_cli_command, Cli};
use flamebaze_console::config::ConsoleConfig;
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    init_telemetry("flamebaze-console");

    let cfg = ConsoleConfig::load(cli.config.as_deref())?;

    if run_cli_command(&cli, &cfg)? {
        return Ok(());
    }

    let quota = Arc::new(Unlimited);
    let admin_auth = Arc::new(NoAdminAuth);

    flamebaze_console::run(cfg, quota, admin_auth).await
}
