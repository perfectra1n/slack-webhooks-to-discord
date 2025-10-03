//! Slack to Discord message conversion
//!
//! This module handles the conversion of Slack webhook messages to Discord webhook format.
//! It includes text truncation to respect Discord's character limits and color parsing
//! for Slack's named colors ("good", "warning", "danger").

use crate::discord::{
    DiscordEmbed, DiscordEmbedAuthor, DiscordEmbedField, DiscordEmbedFooter, DiscordEmbedImage,
    DiscordEmbedThumbnail, DiscordWebhook,
};
use crate::slack::SlackWebhook;
use crate::AppState;
use tracing::warn;

#[cfg(test)]
mod tests;

/// Discord embed description character limit
const DISCORD_EMBED_DESCRIPTION_LIMIT: usize = 4096;

/// Discord embed field name character limit
const DISCORD_EMBED_FIELD_NAME_LIMIT: usize = 256;

/// Discord embed field value character limit
const DISCORD_EMBED_FIELD_VALUE_LIMIT: usize = 1024;

/// Discord embed author name character limit
const DISCORD_EMBED_AUTHOR_NAME_LIMIT: usize = 256;

/// Discord embed title character limit
const DISCORD_EMBED_TITLE_LIMIT: usize = 256;

/// Discord embed footer text character limit
const DISCORD_EMBED_FOOTER_LIMIT: usize = 2048;

/// Truncates text to a maximum length, adding a suffix if truncated
///
/// # Arguments
///
/// * `text` - The text to truncate
/// * `max_len` - Maximum allowed length
///
/// # Returns
///
/// Truncated string with "...(truncated)" appended if it exceeded the limit
fn truncate_text(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        text.to_string()
    } else {
        let truncate_suffix = "...(truncated)";
        let available = max_len.saturating_sub(truncate_suffix.len());
        format!("{}{}", &text[..available], truncate_suffix)
    }
}

/// Sanitizes text by trimming whitespace and removing control characters
///
/// Preserves newlines and tabs while filtering out other control characters
/// that might cause issues in Discord.
///
/// # Arguments
///
/// * `text` - The text to sanitize
///
/// # Returns
///
/// Sanitized string with control characters removed
fn sanitize_text(text: &str) -> String {
    text.trim()
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}

/// Validates if a string looks like a reasonable URL
///
/// Performs basic validation to avoid obvious invalid URLs that Discord would reject.
///
/// # Arguments
///
/// * `url` - The URL string to validate
///
/// # Returns
///
/// `true` if the URL appears valid, `false` otherwise
fn is_valid_url(url: &str) -> bool {
    if url.is_empty() {
        return false;
    }

    // Basic URL validation - must start with http:// or https://
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return false;
    }

    // Must have something after the protocol
    if url.len() <= 8 {
        return false;
    }

    // Reject URLs with spaces or other obviously invalid characters
    if url.contains(' ') || url.contains('\n') || url.contains('\r') {
        return false;
    }

    true
}

/// Validates and sanitizes a URL, returning None if invalid
///
/// # Arguments
///
/// * `url` - Optional URL string to validate
///
/// # Returns
///
/// The original URL if valid, or `None` if invalid (logs a warning)
fn validate_url(url: Option<String>) -> Option<String> {
    url.and_then(|u| {
        if is_valid_url(&u) {
            Some(u)
        } else {
            warn!("Invalid URL rejected: {}", u);
            None
        }
    })
}

/// Converts a Slack color string to a Discord color integer
///
/// Handles Slack's named colors ("good", "warning", "danger") and hex color codes.
///
/// # Arguments
///
/// * `color` - Slack color string (e.g., "good", "warning", "danger", "#FF5733", or "FF5733")
///
/// # Returns
///
/// Discord color as a u32 decimal value, or None if parsing fails
///
/// # Color Mappings
///
/// - "good" → Green (0x2eb886)
/// - "warning" → Orange (0xdaa038)
/// - "danger" → Red (0xa30200)
/// - Hex codes are parsed directly
fn parse_slack_color(color: &str) -> Option<u32> {
    match color {
        "good" => Some(0x2eb886),
        "warning" => Some(0xdaa038),
        "danger" => Some(0xa30200),
        _ => {
            // Try to parse hex color
            if let Some(stripped) = color.strip_prefix('#') {
                u32::from_str_radix(stripped, 16).ok()
            } else {
                u32::from_str_radix(color, 16).ok()
            }
        }
    }
}

/// Converts a Slack webhook message to Discord webhook format with enhanced styling
///
/// This is the main conversion function that transforms Slack messages into Discord embeds.
/// It handles text sanitization, URL validation, color conversion, and applies Discord's
/// character limits with truncation.
///
/// # Arguments
///
/// * `slack` - The incoming Slack webhook message
/// * `config` - Application configuration (username, colors, footer settings, etc.)
///
/// # Returns
///
/// A Discord webhook message ready to be sent to Discord's API
///
/// # Conversion Details
///
/// - Slack text → Discord embed description (with fallback to config defaults)
/// - Slack attachments → Discord embeds (with color conversion and field mapping)
/// - All text fields are sanitized and truncated to Discord limits
/// - URLs are validated before being sent to Discord
/// - Empty messages create a minimal valid embed
pub fn convert_slack_to_discord(slack: SlackWebhook, config: &AppState) -> DiscordWebhook {
    // Try Slack's icon_url first, then fall back to default if invalid
    let avatar_url = validate_url(slack.icon_url.clone())
        .or_else(|| validate_url(config.default_avatar_url.clone()));

    let mut discord = DiscordWebhook {
        content: config.discord_prefix_message.clone(),
        username: slack
            .username
            .or(config.default_username.clone())
            .or(Some("Slack Bridge".to_string())),
        avatar_url,
        embeds: None,
    };

    let default_color = config.embed_color.unwrap_or(0x4A154B);

    // Check if message is completely empty
    let has_content = slack
        .text
        .as_ref()
        .map(|t| !t.trim().is_empty())
        .unwrap_or(false);
    let has_attachments = slack
        .attachments
        .as_ref()
        .map(|a| !a.is_empty())
        .unwrap_or(false);

    // If there's no attachments but we have text, create a nice embed
    if !has_attachments && has_content {
        let sanitized_text = slack
            .text
            .as_ref()
            .map(|t| sanitize_text(t))
            .unwrap_or_default();
        let truncated_text = truncate_text(&sanitized_text, DISCORD_EMBED_DESCRIPTION_LIMIT);

        let embed = DiscordEmbed {
            title: None,
            description: Some(truncated_text),
            url: None,
            color: Some(default_color),
            author: None,
            fields: None,
            thumbnail: None,
            image: None,
            footer: if config.show_footer {
                Some(DiscordEmbedFooter {
                    text: truncate_text(&config.footer_text, DISCORD_EMBED_FOOTER_LIMIT),
                    icon_url: validate_url(config.footer_icon_url.clone())
                        .or(Some("https://slack.com/favicon.ico".to_string())),
                })
            } else {
                None
            },
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };
        discord.embeds = Some(vec![embed]);
        // Keep discord.content as is (contains prefix message if set)
    } else if !has_content && !has_attachments {
        // Handle completely empty message - create a fallback embed
        let embed = DiscordEmbed {
            title: Some("Empty Message".to_string()),
            description: Some("Received an empty message from Slack".to_string()),
            url: None,
            color: Some(0x808080), // Gray color for empty messages
            author: None,
            fields: None,
            thumbnail: None,
            image: None,
            footer: if config.show_footer {
                Some(DiscordEmbedFooter {
                    text: truncate_text(&config.footer_text, DISCORD_EMBED_FOOTER_LIMIT),
                    icon_url: validate_url(config.footer_icon_url.clone())
                        .or(Some("https://slack.com/favicon.ico".to_string())),
                })
            } else {
                None
            },
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };
        discord.embeds = Some(vec![embed]);
        // Keep discord.content as is (contains prefix message if set)
    }

    // Convert Slack attachments to Discord embeds
    if let Some(attachments) = slack.attachments {
        let mut embeds = Vec::new();

        for attachment in attachments {
            // Sanitize and truncate title
            let title = attachment
                .title
                .as_ref()
                .map(|t| truncate_text(&sanitize_text(t), DISCORD_EMBED_TITLE_LIMIT));

            let mut embed = DiscordEmbed {
                title,
                description: None,
                url: validate_url(attachment.title_link.clone()),
                color: attachment
                    .color
                    .as_ref()
                    .and_then(|c| parse_slack_color(c))
                    .or(Some(default_color)),
                author: None,
                fields: None,
                thumbnail: None,
                image: None,
                footer: None,
                timestamp: None,
            };

            // Build description from pretext, fallback, and text with sanitization and truncation
            let mut description_parts = Vec::new();
            if let Some(pretext) = &attachment.pretext {
                let sanitized = sanitize_text(pretext);
                if !sanitized.is_empty() {
                    description_parts.push(format!("**{sanitized}**"));
                }
            }
            if let Some(text) = &attachment.text {
                let sanitized = sanitize_text(text);
                if !sanitized.is_empty() {
                    description_parts.push(sanitized);
                }
            } else if let Some(fallback) = &attachment.fallback {
                let sanitized = sanitize_text(fallback);
                if !sanitized.is_empty() {
                    description_parts.push(sanitized);
                }
            }
            if !description_parts.is_empty() {
                let joined = description_parts.join("\n\n");
                embed.description = Some(truncate_text(&joined, DISCORD_EMBED_DESCRIPTION_LIMIT));
            }

            // Convert author information with sanitization
            if let Some(author_name) = &attachment.author_name {
                let sanitized_name = sanitize_text(author_name);
                if !sanitized_name.is_empty() {
                    embed.author = Some(DiscordEmbedAuthor {
                        name: truncate_text(&sanitized_name, DISCORD_EMBED_AUTHOR_NAME_LIMIT),
                        url: validate_url(attachment.author_link.clone()),
                        icon_url: validate_url(attachment.author_icon.clone()),
                    });
                }
            }

            // Convert fields with better formatting, sanitization, and truncation
            if let Some(slack_fields) = attachment.fields {
                let discord_fields: Vec<DiscordEmbedField> = slack_fields
                    .into_iter()
                    .filter_map(|f| {
                        let title = f
                            .title
                            .as_ref()
                            .map(|t| sanitize_text(t))
                            .unwrap_or_default();
                        let value = f
                            .value
                            .as_ref()
                            .map(|v| sanitize_text(v))
                            .unwrap_or_default();

                        // Skip completely empty fields
                        if title.is_empty() && value.is_empty() {
                            return None;
                        }

                        Some(DiscordEmbedField {
                            name: if title.is_empty() {
                                "\u{200B}".to_string() // Zero-width space
                            } else {
                                truncate_text(&title, DISCORD_EMBED_FIELD_NAME_LIMIT)
                            },
                            value: if value.is_empty() {
                                "\u{200B}".to_string() // Zero-width space
                            } else {
                                truncate_text(&value, DISCORD_EMBED_FIELD_VALUE_LIMIT)
                            },
                            inline: f.short,
                        })
                    })
                    .collect();

                if !discord_fields.is_empty() {
                    embed.fields = Some(discord_fields);
                }
            }

            // Convert thumbnail with URL validation
            if let Some(validated_thumb) = validate_url(attachment.thumb_url.clone()) {
                embed.thumbnail = Some(DiscordEmbedThumbnail {
                    url: validated_thumb,
                });
            }

            // Convert image with URL validation
            if let Some(validated_image) = validate_url(attachment.image_url.clone()) {
                embed.image = Some(DiscordEmbedImage {
                    url: validated_image,
                });
            }

            // Convert footer with enhanced info, sanitization, and truncation
            if let Some(footer_text) = &attachment.footer {
                let sanitized_footer = sanitize_text(footer_text);
                if !sanitized_footer.is_empty() {
                    embed.footer = Some(DiscordEmbedFooter {
                        text: truncate_text(&sanitized_footer, DISCORD_EMBED_FOOTER_LIMIT),
                        icon_url: validate_url(attachment.footer_icon.clone()),
                    });
                }
            } else if config.show_footer {
                // Add default footer if none exists
                embed.footer = Some(DiscordEmbedFooter {
                    text: truncate_text(&config.footer_text, DISCORD_EMBED_FOOTER_LIMIT),
                    icon_url: validate_url(config.footer_icon_url.clone())
                        .or(Some("https://slack.com/favicon.ico".to_string())),
                });
            }

            // Convert timestamp or use current time
            if let Some(ts) = attachment.ts {
                embed.timestamp = Some(
                    chrono::DateTime::from_timestamp(ts, 0)
                        .unwrap_or_else(chrono::Utc::now)
                        .to_rfc3339(),
                );
            } else {
                embed.timestamp = Some(chrono::Utc::now().to_rfc3339());
            }

            embeds.push(embed);
        }

        if !embeds.is_empty() {
            discord.embeds = Some(embeds);
        }
    }

    discord
}
