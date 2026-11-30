use crate::admin_store::AdminStore;
use crate::config::ConsoleConfig;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "flamebase-console", about = "Flamebase Console Service & CLI")]
pub struct Cli {
    #[arg(short, long, help = "Path to configuration file")]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(about = "Start the console HTTP server (default)")]
    Serve,

    #[command(subcommand, about = "Manage administrator accounts")]
    Admin(AdminCommands),
}

#[derive(Subcommand, Debug)]
pub enum AdminCommands {
    #[command(about = "Create a new administrator account")]
    Create {
        #[arg(help = "Username for the administrator")]
        username: String,

        #[arg(short, long, default_value = "superadmin", help = "Role")]
        role: String,
    },

    #[command(about = "Reset an administrator's password")]
    ResetPassword {
        #[arg(help = "Username to reset")]
        username: String,
    },

    #[command(about = "List all registered administrators")]
    List,
}

pub fn run_cli_command(cli: &Cli, cfg: &ConsoleConfig) -> anyhow::Result<bool> {
    let db_path = cfg.data_dir.join("admin.db");
    let store = AdminStore::new(&db_path)?;

    match &cli.command {
        None | Some(Commands::Serve) => Ok(false),
        Some(Commands::Admin(AdminCommands::Create { username, role })) => {
            println!("Creating administrator: {}", username);
            let p1 = rpassword::prompt_password("Enter password (min 10 characters): ")?;
            if p1.len() < 10 {
                anyhow::bail!("Password must be at least 10 characters long");
            }
            let p2 = rpassword::prompt_password("Confirm password: ")?;
            if p1 != p2 {
                anyhow::bail!("Passwords do not match");
            }
            let rec = store.create_admin(username, &p1, role)?;
            println!(
                "Successfully created admin '{}' (ID: {}).",
                rec.username, rec.id
            );
            Ok(true)
        }
        Some(Commands::Admin(AdminCommands::ResetPassword { username })) => {
            println!("Resetting password for: {}", username);
            let p1 = rpassword::prompt_password("Enter new password (min 10 characters): ")?;
            if p1.len() < 10 {
                anyhow::bail!("Password must be at least 10 characters long");
            }
            let p2 = rpassword::prompt_password("Confirm new password: ")?;
            if p1 != p2 {
                anyhow::bail!("Passwords do not match");
            }
            store.reset_password(username, &p1)?;
            println!(
                "Password for '{}' successfully reset. Existing sessions revoked.",
                username
            );
            Ok(true)
        }
        Some(Commands::Admin(AdminCommands::List)) => {
            let admins = store.list_admins()?;
            if admins.is_empty() {
                println!("No administrators registered yet.");
                println!("Run: flamebase-console admin create <username>");
            } else {
                println!(
                    "{:<24} {:<16} {:<12} {:<8}",
                    "ID", "USERNAME", "ROLE", "DISABLED"
                );
                println!("{}", "-".repeat(64));
                for a in admins {
                    println!(
                        "{:<24} {:<16} {:<12} {:<8}",
                        a.id, a.username, a.role, a.disabled
                    );
                }
            }
            Ok(true)
        }
    }
}
