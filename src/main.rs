mod converter;
mod discord;
mod handler;
mod slack;

use axum::{routing::post, Router};
use std::env;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
pub struct AppState {
    pub discord_webhook_url: String,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "slack_to_discord_webhooks=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Get Discord webhook URL from environment variable
    let discord_webhook_url =
        env::var("DISCORD_WEBHOOK_URL").expect("DISCORD_WEBHOOK_URL must be set");

    // Get listen address from environment variable or use default
    let listen_addr = env::var("LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());

    // Create application state
    let state = AppState {
        discord_webhook_url,
    };

    // Build our application with a route
    let app = Router::new()
        .route("/webhook", post(handler::handle_webhook))
        .with_state(state);

    // Run the server
    let listener = tokio::net::TcpListener::bind(&listen_addr)
        .await
        .expect("Failed to bind to address");

    info!("Listening on {}", listen_addr);

    axum::serve(listener, app)
        .await
        .expect("Server failed to start");
}
