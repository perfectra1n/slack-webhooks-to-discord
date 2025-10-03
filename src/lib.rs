//! Slack to Discord Webhook Bridge
//!
//! This library provides functionality to receive Slack-formatted webhook messages
//! and convert them to Discord webhook format with proper handling of malformed data,
//! text truncation, and URL validation.
//!
//! # Features
//!
//! - **Robust parsing**: Handles malformed/incomplete Slack webhook data gracefully
//! - **Text sanitization**: Removes control characters and validates text content
//! - **Automatic truncation**: Respects Discord's character limits for all fields
//! - **URL validation**: Validates image URLs, links, and icons before sending
//! - **Color conversion**: Converts Slack's named colors to Discord hex colors
//! - **Empty message handling**: Generates fallback messages for empty/invalid payloads
//! - **Error recovery**: Catches panics and sends error embeds instead of failing
//!
//! # Example
//!
//! ```rust
//! use slack_to_discord_webhooks::{SlackWebhook, AppState, convert_slack_to_discord};
//!
//! // Create a configuration
//! let config = AppState {
//!     discord_webhook_url: "https://discord.com/api/webhooks/123/abc".to_string(),
//!     default_username: Some("Slack Bridge".to_string()),
//!     default_avatar_url: None,
//!     embed_color: Some(0x4A154B),
//!     show_footer: true,
//!     footer_text: "via Slack Bridge".to_string(),
//!     footer_icon_url: None,
//!     discord_prefix_message: None,
//! };
//!
//! // Create a Slack webhook message
//! let slack_msg = SlackWebhook {
//!     text: Some("Hello from Slack!".to_string()),
//!     username: Some("TestBot".to_string()),
//!     ..Default::default()
//! };
//!
//! // Convert to Discord format
//! let discord_msg = convert_slack_to_discord(slack_msg, &config);
//!
//! assert_eq!(discord_msg.username, Some("TestBot".to_string()));
//! assert!(discord_msg.embeds.is_some());
//! ```
//!
//! # Modules
//!
//! - [`converter`]: Message conversion logic from Slack to Discord format
//! - [`discord`]: Discord webhook message data structures
//! - [`handler`]: HTTP request handler for the webhook endpoint
//! - [`slack`]: Slack webhook message data structures

pub mod converter;
pub mod discord;
pub mod handler;
pub mod slack;

pub use crate::converter::convert_slack_to_discord;
pub use crate::discord::*;
pub use crate::handler::*;
pub use crate::slack::*;

/// Application configuration state
///
/// This struct holds all the configuration needed to convert and forward
/// Slack webhooks to Discord. All values can be set via environment variables.
///
/// # Example
///
/// ```rust
/// use slack_to_discord_webhooks::AppState;
///
/// let config = AppState {
///     discord_webhook_url: "https://discord.com/api/webhooks/123/abc".to_string(),
///     default_username: Some("My Bot".to_string()),
///     default_avatar_url: Some("https://example.com/avatar.png".to_string()),
///     embed_color: Some(0xFF5733),
///     show_footer: true,
///     footer_text: "Powered by Slack Bridge".to_string(),
///     footer_icon_url: Some("https://example.com/icon.png".to_string()),
///     discord_prefix_message: None,
/// };
/// ```
#[derive(Clone)]
pub struct AppState {
    /// Discord webhook URL to send messages to
    pub discord_webhook_url: String,

    /// Default username if Slack message doesn't provide one
    pub default_username: Option<String>,

    /// Default avatar URL if Slack message doesn't provide one
    pub default_avatar_url: Option<String>,

    /// Default embed color (as hex integer, e.g., 0xFF5733)
    pub embed_color: Option<u32>,

    /// Whether to show footer on embeds
    pub show_footer: bool,

    /// Footer text to display
    pub footer_text: String,

    /// Optional icon URL for the footer
    pub footer_icon_url: Option<String>,

    /// Optional prefix message sent outside of the embed
    pub discord_prefix_message: Option<String>,
}
