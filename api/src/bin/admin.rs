use anyhow::Context;
use clap::{Parser, Subcommand};
use sqlx::postgres::PgPoolOptions;

/// Admin tool for the wedding invitation. Connects directly to the database;
/// in production, reach it through `kubectl port-forward`.
#[derive(Parser)]
#[command(about, version)]
struct Cli {
    #[arg(long, env = "DATABASE_URL", hide_env_values = true, global = true)]
    database_url: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check that the database is reachable.
    Ping,
    /// Apply pending database migrations.
    Migrate,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let url = cli
        .database_url
        .context("DATABASE_URL is not set (use --database-url or the environment)")?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .context("connecting to the database")?;

    match cli.command {
        Command::Ping => {
            sqlx::query("SELECT 1").execute(&pool).await?;
            println!("database ok");
        }
        Command::Migrate => {
            wedding::MIGRATOR.run(&pool).await?;
            println!("migrations applied");
        }
    }
    Ok(())
}
