use clap::Parser;
use flamebase_common::{init_telemetry, NoAdminAuth, Unlimited};
use flamebase_flamestore::config::FlamestoreConfig;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(
    name = "flamebase-flamestore",
    about = "Flamebase Flamestore database server"
)]
struct Opts {
    #[arg(short, long, help = "Path to TOML configuration file")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opts = Opts::parse();
    init_telemetry("flamebase-flamestore");

    let cfg = FlamestoreConfig::load(opts.config.as_deref())?;
    let quota = Arc::new(Unlimited);
    let admin_auth = Arc::new(NoAdminAuth);

    flamebase_flamestore::run(cfg, quota, admin_auth).await
}
