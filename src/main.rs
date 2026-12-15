#![warn(clippy::pedantic)]

mod config;
mod discord;
mod downloads;
mod lastfm;
mod util;

use std::sync::{Arc, LazyLock};

use axum::{Router, routing::get};
use reqwest::{
    StatusCode,
    header::{HeaderMap, USER_AGENT},
};
use tokio::signal::unix::{SignalKind, signal};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing::Level;
use tracing_subscriber::EnvFilter;

use crate::{config::EnvCfg, util::AppError};

const VERSION: &str = env!("CARGO_PKG_VERSION");

static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    let mut headers = HeaderMap::new();
    headers.insert(
        USER_AGENT,
        format!("uku3lig/api-rs/{VERSION}").parse().unwrap(),
    );

    reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .unwrap()
});

struct AppState {
    config: EnvCfg,
}

type RouteResponse<T> = Result<T, AppError>;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if let Err(e) = dotenvy::dotenv() {
        eprintln!("Failed to load .env file: {e}");
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(Level::INFO.into())
                .from_env_lossy(),
        )
        .init();

    let config = envy::from_env::<EnvCfg>()?;
    let state = Arc::new(AppState { config });

    discord::init_bot(&state.config).await?;

    let app = Router::new()
        .route("/health", get("OK (probably)"))
        .merge(downloads::router())
        .route("/generate_invite", get(discord::generate_invite))
        .route("/now_playing", get(lastfm::now_playing))
        .fallback(|| async { (StatusCode::NOT_FOUND, "Not Found") })
        .layer(TraceLayer::new_for_http().on_request(|_: &_, _: &_| {}))
        .layer(CorsLayer::permissive())
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind(&state.config.socket_addr).await?;
    tracing::info!("main app listening on {}", listener.local_addr()?);

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            signal(SignalKind::terminate()).unwrap().recv().await;
            tracing::info!("shutting down!");
        })
        .await
        .map_err(anyhow::Error::from)
}
