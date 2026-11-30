use clap::Parser;
use flamebaze_auth::config::AuthConfig;
use flamebaze_common::{init_telemetry, NoAdminAuth, Unlimited};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(name = "flamebaze-auth", about = "Flamebaze Auth server")]
struct Opts {
    #[arg(short, long, help = "Path to TOML configuration file")]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opts = Opts::parse();
    init_telemetry("flamebaze-auth");

    let cfg = AuthConfig::load(opts.config.as_deref())?;
    let quota = Arc::new(Unlimited);
    let admin_auth = Arc::new(NoAdminAuth);

    flamebaze_auth::run(cfg, quota, admin_auth).await
}
