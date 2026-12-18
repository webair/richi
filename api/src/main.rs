mod api;
mod auth;
mod config;
mod error;
mod mqtt;

use anyhow::{Error, Result};
use poem::listener::TcpListener;
use poem::middleware::Cors;
use poem::{EndpointExt, Route, Server};
use poem_openapi::OpenApiService;
use tracing::Level;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::writer::MakeWriterExt;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer, fmt};

#[tokio::main]
async fn main() -> Result<()> {
    init_logging()?;
    config::init_config()?;
    start_webserver().await
}

fn init_logging() -> Result<()> {
    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("richi_remote_lock")
        .filename_suffix("log")
        .build("logs")?;
    tracing_subscriber::registry()
        .with(fmt::layer().with_writer(std::io::stdout))
        .with(
            fmt::layer()
                .with_ansi(false)
                .with_target(false)
                .with_level(false)
                .with_writer(
                    file_appender
                        .with_min_level(Level::INFO)
                        .with_max_level(Level::INFO),
                )
                .with_filter(EnvFilter::new("richi_lock_api")),
        )
        .init();
    Ok(())
}

async fn start_webserver() -> Result<()> {
    let api = OpenApiService::new(api::Api, "Richi Remote Lock API", "1.0")
        .server(&config::config().api_url);
    let docs = api.swagger_ui();
    let app = Route::new()
        .nest("/api", api)
        .nest("/api/docs", docs)
        .with(Cors::new().allow_origin(&config::config().app_url));
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(app)
        .await
        .map_err(Error::from)
}
