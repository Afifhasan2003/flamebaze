use clap::Parser;
use flamebaze_common::{init_telemetry, NoAdminAuth, Unlimited};
use flamebaze_flamestore::config::FlamestoreConfig;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(
    name = "flamebaze-flamestore",
    about = "Flamebaze Flamestore database server"
)]
struct Opts {
    #[arg(short, long, help = "Path to TOML configuration file")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opts = Opts::parse();
    init_telemetry("flamebaze-flamestore");

    let cfg = FlamestoreConfig::load(opts.config.as_deref())?;
    let quota = Arc::new(Unlimited);
    let admin_auth = Arc::new(NoAdminAuth);

    flamebaze_flamestore::run(cfg, quota, admin_auth).await
}
