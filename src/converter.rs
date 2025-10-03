use crate::discord::{
    DiscordEmbed, DiscordEmbedAuthor, DiscordEmbedField, DiscordEmbedFooter, DiscordEmbedImage,
    DiscordEmbedThumbnail, DiscordWebhook,
};
use crate::slack::SlackWebhook;
use crate::AppState;

/// Converts a Slack color string to a Discord color integer
fn parse_slack_color(color: &str) -> Option<u32> {
    match color {
        "good" => Some(0x2eb886),
        "warning" => Some(0xdaa038),
        "danger" => Some(0xa30200),
        _ => {
            // Try to parse hex color
            if color.starts_with('#') {
                u32::from_str_radix(&color[1..], 16).ok()
            } else {
                u32::from_str_radix(color, 16).ok()
            }
        }
    }
}

/// Converts a Slack webhook message to Discord webhook format with enhanced styling
pub fn convert_slack_to_discord(slack: SlackWebhook, config: &AppState) -> DiscordWebhook {
    let mut discord = DiscordWebhook {
        content: slack.text.clone(),
        username: slack.username.or(config.default_username.clone()).or(Some("Slack Bridge".to_string())),
        avatar_url: slack.icon_url.or(config.default_avatar_url.clone()),
        embeds: None,
    };

    let default_color = config.embed_color.unwrap_or(0x4A154B);

    // If there's no attachments but we have text, create a nice embed
    if slack.attachments.is_none() && slack.text.is_some() {
        let embed = DiscordEmbed {
            title: None,
            description: slack.text.clone(),
            url: None,
            color: Some(default_color),
            author: None,
            fields: None,
            thumbnail: None,
            image: None,
            footer: if config.show_footer {
                Some(DiscordEmbedFooter {
                    text: config.footer_text.clone(),
                    icon_url: config.footer_icon_url.clone().or(Some("https://slack.com/favicon.ico".to_string())),
                })
            } else {
                None
            },
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };
        discord.embeds = Some(vec![embed]);
        discord.content = None; // Move text to embed for better formatting
    }

    // Convert Slack attachments to Discord embeds
    if let Some(attachments) = slack.attachments {
        let mut embeds = Vec::new();

        for attachment in attachments {
            let mut embed = DiscordEmbed {
                title: attachment.title.clone(),
                description: None,
                url: attachment.title_link.clone(),
                color: attachment.color.as_ref().and_then(|c| parse_slack_color(c)).or(Some(default_color)),
                author: None,
                fields: None,
                thumbnail: None,
                image: None,
                footer: None,
                timestamp: None,
            };

            // Build description from pretext, fallback, and text
            let mut description_parts = Vec::new();
            if let Some(pretext) = &attachment.pretext {
                description_parts.push(format!("**{}**", pretext));
            }
            if let Some(text) = &attachment.text {
                description_parts.push(text.clone());
            } else if let Some(fallback) = &attachment.fallback {
                description_parts.push(fallback.clone());
            }
            if !description_parts.is_empty() {
                embed.description = Some(description_parts.join("\n\n"));
            }

            // Convert author information
            if let Some(author_name) = &attachment.author_name {
                embed.author = Some(DiscordEmbedAuthor {
                    name: author_name.clone(),
                    url: attachment.author_link.clone(),
                    icon_url: attachment.author_icon.clone(),
                });
            }

            // Convert fields with better formatting
            if let Some(slack_fields) = attachment.fields {
                embed.fields = Some(
                    slack_fields
                        .into_iter()
                        .map(|f| DiscordEmbedField {
                            name: if f.title.is_empty() { "​".to_string() } else { f.title },
                            value: if f.value.is_empty() { "​".to_string() } else { f.value },
                            inline: f.short,
                        })
                        .collect(),
                );
            }

            // Convert thumbnail
            if let Some(thumb_url) = &attachment.thumb_url {
                embed.thumbnail = Some(DiscordEmbedThumbnail {
                    url: thumb_url.clone(),
                });
            }

            // Convert image
            if let Some(image_url) = &attachment.image_url {
                embed.image = Some(DiscordEmbedImage {
                    url: image_url.clone(),
                });
            }

            // Convert footer with enhanced info
            if let Some(footer_text) = &attachment.footer {
                embed.footer = Some(DiscordEmbedFooter {
                    text: footer_text.clone(),
                    icon_url: attachment.footer_icon.clone(),
                });
            } else if config.show_footer {
                // Add default footer if none exists
                embed.footer = Some(DiscordEmbedFooter {
                    text: config.footer_text.clone(),
                    icon_url: config.footer_icon_url.clone().or(Some("https://slack.com/favicon.ico".to_string())),
                });
            }

            // Convert timestamp or use current time
            if let Some(ts) = attachment.ts {
                embed.timestamp = Some(
                    chrono::DateTime::from_timestamp(ts, 0)
                        .unwrap_or_else(|| chrono::Utc::now())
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
