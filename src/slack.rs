//! Slack webhook message structures
//!
//! This module defines the data structures for parsing Slack-formatted webhook messages.
//! All fields are optional to handle malformed or partial data gracefully.

pub use serde::{Deserialize, Serialize};

/// Represents a Slack webhook message
///
/// This is the top-level structure for incoming Slack webhook payloads.
/// All fields are optional and use `#[serde(default)]` to gracefully handle
/// missing or malformed data.
///
/// # Example
///
/// ```json
/// {
///   "text": "Hello from Slack!",
///   "username": "Slack Bot",
///   "icon_url": "https://example.com/icon.png",
///   "attachments": [...]
/// }
/// ```
#[derive(Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct SlackWebhook {
    /// The main message text
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,

    /// Username to display for this message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// Emoji to use as the icon (e.g., `:ghost:`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_emoji: Option<String>,

    /// URL of an image to use as the icon
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,

    /// Channel to post to (not used in webhook bridge)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,

    /// Rich message attachments
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<SlackAttachment>>,
}

/// Represents a Slack message attachment
///
/// Attachments provide rich formatting with colors, fields, images, and more.
/// These are converted to Discord embeds during the transformation process.
#[derive(Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct SlackAttachment {
    /// Plain text summary for clients that don't support rich formatting
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,

    /// Color of the attachment sidebar (e.g., "good", "warning", "danger", or hex like "#ff0000")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,

    /// Optional text that appears above the attachment block
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pretext: Option<String>,

    /// Name of the author
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_name: Option<String>,

    /// URL to link the author name to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_link: Option<String>,

    /// URL of a small icon for the author
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_icon: Option<String>,

    /// Title of the attachment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// URL to link the title to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_link: Option<String>,

    /// Main text content of the attachment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,

    /// Structured field data to display
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<SlackField>>,

    /// URL of an image to display in the attachment
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,

    /// URL of a thumbnail image to display
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumb_url: Option<String>,

    /// Footer text to display at the bottom
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<String>,

    /// URL of a small icon for the footer
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer_icon: Option<String>,

    /// Unix timestamp to display
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ts: Option<i64>,
}

/// Represents a field within a Slack attachment
///
/// Fields are displayed in a table-like format and can be shown inline or stacked.
#[derive(Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct SlackField {
    /// The field title/label
    #[serde(default)]
    pub title: Option<String>,

    /// The field value/content
    #[serde(default)]
    pub value: Option<String>,

    /// Whether this field should be displayed inline (side-by-side with other short fields)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short: Option<bool>,
}
