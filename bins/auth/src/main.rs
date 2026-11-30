use clap::Parser;
use flamebase_auth::config::AuthConfig;
use flamebase_common::{init_telemetry, NoAdminAuth, Unlimited};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(name = "flamebase-auth", about = "Flamebase Auth server")]
struct Opts {
    #[arg(short, long, help = "Path to TOML configuration file")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opts = Opts::parse();
    init_telemetry("flamebase-auth");

    let cfg = AuthConfig::load(opts.config.as_deref())?;
    let quota = Arc::new(Unlimited);
    let admin_auth = Arc::new(NoAdminAuth);

    flamebase_auth::run(cfg, quota, admin_auth).await
}
