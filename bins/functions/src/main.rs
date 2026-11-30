use clap::Parser;
use flamebase_common::{init_telemetry, NoAdminAuth, Unlimited};
use flamebase_functions_gateway::config::FunctionsConfig;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(
    name = "flamebase-functions",
    about = "Flamebase Functions Gateway server"
)]
struct Opts {
    #[arg(short, long, help = "Path to TOML configuration file")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opts = Opts::parse();
    init_telemetry("flamebase-functions");

    let cfg = FunctionsConfig::load(opts.config.as_deref())?;
    let quota = Arc::new(Unlimited);
    let admin_auth = Arc::new(NoAdminAuth);

    flamebase_functions_gateway::run(cfg, quota, admin_auth).await
}
