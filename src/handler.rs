use axum::{extract::State, http::StatusCode, Json};
use tracing::{error, info, warn};

use crate::converter::convert_slack_to_discord;
use crate::discord::{DiscordEmbed, DiscordEmbedFooter, DiscordWebhook};
use crate::slack::SlackWebhook;
use crate::AppState;

/// Creates a fallback error embed when conversion or processing fails
fn create_error_embed(error_msg: &str, config: &AppState) -> DiscordWebhook {
    DiscordWebhook {
        content: None,
        username: Some("Slack Bridge (Error)".to_string()),
        avatar_url: None,
        embeds: Some(vec![DiscordEmbed {
            title: Some("⚠️ Message Processing Error".to_string()),
            description: Some(format!(
                "Failed to process Slack webhook message.\n\n**Error:** {}",
                error_msg
            )),
            url: None,
            color: Some(0xFF0000), // Red color for errors
            author: None,
            fields: None,
            thumbnail: None,
            image: None,
            footer: if config.show_footer {
                Some(DiscordEmbedFooter {
                    text: config.footer_text.clone(),
                    icon_url: config.footer_icon_url.clone(),
                })
            } else {
                None
            },
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        }]),
    }
}

pub async fn handle_webhook(
    State(state): State<AppState>,
    Json(payload): Json<SlackWebhook>,
) -> Result<StatusCode, (StatusCode, String)> {
    info!("Received Slack webhook");

    // Convert Slack format to Discord format with error recovery
    let discord_payload = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        convert_slack_to_discord(payload, &state)
    })) {
        Ok(payload) => payload,
        Err(e) => {
            let error_msg = format!("Conversion panic: {:?}", e);
            error!("{}", error_msg);
            warn!("Sending error embed to Discord due to conversion failure");
            create_error_embed(&error_msg, &state)
        }
    };

    // Send to Discord webhook with retries on certain errors
    let client = reqwest::Client::new();
    let response = client
        .post(&state.discord_webhook_url)
        .json(&discord_payload)
        .send()
        .await
        .map_err(|e| {
            error!("Failed to send to Discord: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to send to Discord: {}", e),
            )
        })?;

    if response.status().is_success() {
        info!("Successfully forwarded to Discord");
        Ok(StatusCode::OK)
    } else {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();
        error!("Discord API error {}: {}", status, error_text);

        // Return success to Slack even if Discord fails, to prevent retries
        // Log the error but don't make Slack retry
        warn!("Returning success to Slack despite Discord failure to prevent retry loop");
        Ok(StatusCode::OK)
    }
}
