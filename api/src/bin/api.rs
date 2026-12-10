use std::net::SocketAddr;

use anyhow::Context;
use clap::Parser;
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(about = "Wedding invitation API")]
struct Args {
    #[arg(long, env = "DATABASE_URL", hide_env_values = true)]
    database_url: String,
    #[arg(long, env = "BIND_ADDR", default_value = "127.0.0.1:3000")]
    bind: SocketAddr,
    /// Requests per client a token endpoint accepts in a burst.
    #[arg(long, env = "RATE_LIMIT_BURST", default_value_t = 30)]
    rate_limit_burst: u32,
    /// Apply pending migrations before serving.
    #[arg(long, env = "RUN_MIGRATIONS", default_value_t = false)]
    migrate: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // One JSON object per line for VictoriaLogs. The current span carries the
    // request's method and route template on errors logged while handling it.
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_current_span(true)
        .with_span_list(false)
        .with_target(false)
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let args = Args::parse();
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect_lazy(&args.database_url)
        .context("invalid DATABASE_URL")?;

    if args.migrate {
        wedding::MIGRATOR
            .run(&pool)
            .await
            .context("running migrations")?;
    }

    let listener = tokio::net::TcpListener::bind(args.bind)
        .await
        .with_context(|| format!("binding {}", args.bind))?;
    tracing::info!(addr = %args.bind, "listening");

    axum::serve(
        listener,
        wedding::http::router(
            pool,
            wedding::http::RateLimit {
                burst: args.rate_limit_burst,
                ..wedding::http::RateLimit::default()
            },
        )
        .into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
