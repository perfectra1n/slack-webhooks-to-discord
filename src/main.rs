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
    pub default_username: Option<String>,
    pub default_avatar_url: Option<String>,
    pub embed_color: Option<u32>,
    pub show_footer: bool,
    pub footer_text: String,
    pub footer_icon_url: Option<String>,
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

    // Get optional configuration from environment variables
    let default_username = env::var("DEFAULT_USERNAME").ok();
    let default_avatar_url = env::var("DEFAULT_AVATAR_URL").ok();

    // Parse embed color from hex string
    let embed_color = env::var("EMBED_COLOR").ok().and_then(|color| {
        let color = color.trim_start_matches('#');
        u32::from_str_radix(color, 16).ok()
    });

    // Footer configuration
    let show_footer = env::var("SHOW_FOOTER")
        .unwrap_or_else(|_| "true".to_string())
        .parse()
        .unwrap_or(true);

    let footer_text = env::var("FOOTER_TEXT")
        .unwrap_or_else(|_| "via Slack Bridge".to_string());

    let footer_icon_url = env::var("FOOTER_ICON_URL").ok();

    // Create application state
    let state = AppState {
        discord_webhook_url,
        default_username,
        default_avatar_url,
        embed_color,
        show_footer,
        footer_text,
        footer_icon_url,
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
