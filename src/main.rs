mod config;
mod error;
mod handler;
mod heartbeat;
mod message;
mod session;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{Router, routing::get};
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

use crate::config::Config;
use crate::handler::{AppState, websocket_handler};
use crate::heartbeat::start_heartbeat_task;
use crate::session::SessionManager;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    let config = Config::from_env();
    let session_manager = Arc::new(SessionManager::new());

    tokio::spawn(start_heartbeat_task(
        session_manager.clone(),
        config.heartbeat_interval_secs,
    ));

    let app_state = AppState {
        session_manager: session_manager.clone(),
    };

    let app = Router::new()
        .route("/websocket", get(websocket_handler))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(app_state);

    let addr: SocketAddr = format!("0.0.0.0:{}", config.server_port)
        .parse()
        .expect("Invalid address");

    info!("服务器启动，监听 {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
