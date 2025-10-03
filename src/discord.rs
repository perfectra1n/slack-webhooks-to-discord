//! Discord webhook message structures
//!
//! This module defines the data structures for creating Discord webhook messages.
//! These structures conform to Discord's webhook API format.

use serde::{Deserialize, Serialize};

/// Represents a Discord webhook message
///
/// This is the top-level structure sent to Discord's webhook API.
/// Messages can contain plain text content and/or rich embeds.
#[derive(Debug, Deserialize, Serialize)]
pub struct DiscordWebhook {
    /// Plain text message content
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,

    /// Override the default webhook username
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// Override the default webhook avatar
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,

    /// Rich embeds to display (up to 10)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<DiscordEmbed>>,
}

/// Represents a Discord embed (rich message card)
///
/// Embeds provide rich formatting with titles, descriptions, colors, images, and fields.
/// Discord has strict limits on embed content (e.g., description max 4096 chars).
#[derive(Debug, Deserialize, Serialize)]
pub struct DiscordEmbed {
    /// Embed title (max 256 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Embed description (max 4096 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// URL to make the title a hyperlink
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// Color of the embed sidebar (decimal color value, e.g., 0xFF5733)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,

    /// Author information displayed at the top
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<DiscordEmbedAuthor>,

    /// Fields to display in a table-like format (max 25)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<DiscordEmbedField>>,

    /// Small thumbnail image displayed on the right
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<DiscordEmbedThumbnail>,

    /// Large image displayed in the embed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<DiscordEmbedImage>,

    /// Footer information displayed at the bottom
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<DiscordEmbedFooter>,

    /// Timestamp displayed in the footer (ISO 8601 format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

/// Author information for a Discord embed
#[derive(Debug, Deserialize, Serialize)]
pub struct DiscordEmbedAuthor {
    /// Author name (max 256 characters)
    pub name: String,

    /// URL to make the author name a hyperlink
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,

    /// URL of the author's icon image
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
}

/// Field for a Discord embed
///
/// Fields are displayed in a table-like format and can be shown inline.
#[derive(Debug, Deserialize, Serialize)]
pub struct DiscordEmbedField {
    /// Field name/title (max 256 characters)
    pub name: String,

    /// Field value/content (max 1024 characters)
    pub value: String,

    /// Whether this field should be displayed inline with other fields
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline: Option<bool>,
}

/// Thumbnail image for a Discord embed
#[derive(Debug, Deserialize, Serialize)]
pub struct DiscordEmbedThumbnail {
    /// URL of the thumbnail image
    pub url: String,
}

/// Large image for a Discord embed
#[derive(Debug, Deserialize, Serialize)]
pub struct DiscordEmbedImage {
    /// URL of the image
    pub url: String,
}

/// Footer for a Discord embed
#[derive(Debug, Deserialize, Serialize)]
pub struct DiscordEmbedFooter {
    /// Footer text (max 2048 characters)
    pub text: String,

    /// URL of the footer icon image
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
}
