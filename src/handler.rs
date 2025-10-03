use axum::{extract::State, http::StatusCode, Json};
use tracing::{error, info};

use crate::converter::convert_slack_to_discord;
use crate::slack::SlackWebhook;
use crate::AppState;

pub async fn handle_webhook(
    State(state): State<AppState>,
    Json(payload): Json<SlackWebhook>,
) -> Result<StatusCode, (StatusCode, String)> {
    info!("Received Slack webhook");

    // Convert Slack format to Discord format
    let discord_payload = convert_slack_to_discord(payload, &state);

    // Send to Discord webhook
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
        Err((
            StatusCode::BAD_GATEWAY,
            format!("Discord API error {}: {}", status, error_text),
        ))
    }
}
