//! Slack to Discord Webhook Bridge
//!
//! This application provides an HTTP server that receives Slack-formatted webhook messages
//! and converts them to Discord webhook format before forwarding them to a Discord webhook URL.
//!
//! # Configuration
//!
//! All configuration is done via environment variables:
//!
//! ## Required
//! - `DISCORD_WEBHOOK_URL`: The Discord webhook URL to forward messages to
//!
//! ## Optional
//! - `LISTEN_ADDR`: Server listen address (default: `0.0.0.0:3000`)
//! - `DEFAULT_USERNAME`: Default username for Discord messages (default: `Slack Bridge`)
//! - `DEFAULT_AVATAR_URL`: Default avatar URL for Discord bot
//! - `EMBED_COLOR`: Default embed color in hex format (default: `#4A154B`)
//! - `SHOW_FOOTER`: Show footer on embeds (default: `true`)
//! - `FOOTER_TEXT`: Footer text (default: `via Slack Bridge`)
//! - `FOOTER_ICON_URL`: Footer icon URL
//! - `DISCORD_PREFIX_MESSAGE`: Optional message sent outside of the embed
//! - `RUST_LOG`: Logging level (default: `slack_to_discord_webhooks=info`)
//!
//! # Example
//!
//! ```bash
//! DISCORD_WEBHOOK_URL=https://discord.com/api/webhooks/123/abc cargo run
//! ```

use axum::{routing::post, Router};
use slack_to_discord_webhooks::{handler, AppState};
use std::env;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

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

    let footer_text = env::var("FOOTER_TEXT").unwrap_or_else(|_| "via Slack Bridge".to_string());

    let footer_icon_url = env::var("FOOTER_ICON_URL").ok();

    let discord_prefix_message = env::var("DISCORD_PREFIX_MESSAGE").ok();

    // Create application state
    let state = AppState {
        discord_webhook_url,
        default_username,
        default_avatar_url,
        embed_color,
        show_footer,
        footer_text,
        footer_icon_url,
        discord_prefix_message,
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
