use flamebase_common::{init_telemetry, NoAdminAuth, Unlimited};
use flamebase_storage::config::StorageConfig;
use clap::Parser;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(name = "flamebase-storage", about = "Flamebase Storage server")]
struct Opts {
    #[arg(short, long, help = "Path to TOML configuration file")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opts = Opts::parse();
    init_telemetry("flamebase-storage");

    let cfg = StorageConfig::load(opts.config.as_deref())?;
    let quota = Arc::new(Unlimited);
    let admin_auth = Arc::new(NoAdminAuth);

    flamebase_storage::run(cfg, quota, admin_auth).await
}
