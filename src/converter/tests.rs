use super::*;
use crate::AppState;

fn create_test_config() -> AppState {
    AppState {
        discord_webhook_url: "https://discord.com/api/webhooks/test".to_string(),
        default_username: Some("Test Bot".to_string()),
        default_avatar_url: Some("https://example.com/avatar.png".to_string()),
        embed_color: Some(0x4A154B),
        show_footer: true,
        footer_text: "via Test Bridge".to_string(),
        footer_icon_url: Some("https://example.com/icon.png".to_string()),
        discord_prefix_message: None,
    }
}

#[cfg(test)]
mod text_processing_tests {
    use super::*;

    #[test]
    fn test_truncate_text_short() {
        let text = "Short text";
        let result = truncate_text(text, 100);
        assert_eq!(result, "Short text");
    }

    #[test]
    fn test_truncate_text_exact_limit() {
        let text = "12345";
        let result = truncate_text(text, 5);
        assert_eq!(result, "12345");
    }

    #[test]
    fn test_truncate_text_long() {
        let text = "This is a very long text that should be truncated";
        let result = truncate_text(text, 20);
        assert!(result.ends_with("...(truncated)"));
        assert!(result.len() <= 20);
    }

    #[test]
    fn test_sanitize_text_normal() {
        let text = "  Normal text  ";
        let result = sanitize_text(text);
        assert_eq!(result, "Normal text");
    }

    #[test]
    fn test_sanitize_text_with_newlines() {
        let text = "Line 1\nLine 2\tTabbed";
        let result = sanitize_text(text);
        assert_eq!(result, "Line 1\nLine 2\tTabbed");
    }

    #[test]
    fn test_sanitize_text_removes_control_chars() {
        let text = "Text\x00with\x01control\x02chars";
        let result = sanitize_text(text);
        assert_eq!(result, "Textwithcontrolchars");
    }

    #[test]
    fn test_sanitize_text_preserves_unicode() {
        let text = "  Hello 👋 世界  ";
        let result = sanitize_text(text);
        assert_eq!(result, "Hello 👋 世界");
    }
}

#[cfg(test)]
mod url_validation_tests {
    use super::*;

    #[test]
    fn test_valid_https_url() {
        let url = "https://example.com/image.png";
        assert!(is_valid_url(url));
    }

    #[test]
    fn test_valid_http_url() {
        let url = "http://example.com/image.png";
        assert!(is_valid_url(url));
    }

    #[test]
    fn test_invalid_url_no_protocol() {
        let url = "example.com/image.png";
        assert!(!is_valid_url(url));
    }

    #[test]
    fn test_invalid_url_empty() {
        let url = "";
        assert!(!is_valid_url(url));
    }

    #[test]
    fn test_invalid_url_with_spaces() {
        let url = "https://example.com/image with spaces.png";
        assert!(!is_valid_url(url));
    }

    #[test]
    fn test_invalid_url_only_protocol() {
        let url = "https://";
        assert!(!is_valid_url(url));
    }

    #[test]
    fn test_validate_url_some_valid() {
        let url = Some("https://example.com/test.png".to_string());
        let result = validate_url(url);
        assert!(result.is_some());
    }

    #[test]
    fn test_validate_url_some_invalid() {
        let url = Some("not a url".to_string());
        let result = validate_url(url);
        assert!(result.is_none());
    }

    #[test]
    fn test_validate_url_none() {
        let url: Option<String> = None;
        let result = validate_url(url);
        assert!(result.is_none());
    }
}

#[cfg(test)]
mod color_parsing_tests {
    use super::*;

    #[test]
    fn test_parse_slack_color_good() {
        let result = parse_slack_color("good");
        assert_eq!(result, Some(0x2eb886));
    }

    #[test]
    fn test_parse_slack_color_warning() {
        let result = parse_slack_color("warning");
        assert_eq!(result, Some(0xdaa038));
    }

    #[test]
    fn test_parse_slack_color_danger() {
        let result = parse_slack_color("danger");
        assert_eq!(result, Some(0xa30200));
    }

    #[test]
    fn test_parse_slack_color_hex_with_hash() {
        let result = parse_slack_color("#FF5733");
        assert_eq!(result, Some(0xFF5733));
    }

    #[test]
    fn test_parse_slack_color_hex_without_hash() {
        let result = parse_slack_color("FF5733");
        assert_eq!(result, Some(0xFF5733));
    }

    #[test]
    fn test_parse_slack_color_invalid() {
        let result = parse_slack_color("not-a-color");
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_slack_color_lowercase_hex() {
        let result = parse_slack_color("#ff5733");
        assert_eq!(result, Some(0xff5733));
    }
}

#[cfg(test)]
mod basic_conversion_tests {
    use super::*;
    use crate::slack::SlackWebhook;

    #[test]
    fn test_convert_simple_text_message() {
        let config = create_test_config();
        let slack = SlackWebhook {
            text: Some("Hello, Discord!".to_string()),
            username: Some("TestBot".to_string()),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert_eq!(discord.username, Some("TestBot".to_string()));
        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert_eq!(embeds.len(), 1);
        assert_eq!(embeds[0].description, Some("Hello, Discord!".to_string()));
    }

    #[test]
    fn test_convert_uses_default_username() {
        let config = create_test_config();
        let slack = SlackWebhook {
            text: Some("Test".to_string()),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert_eq!(discord.username, Some("Test Bot".to_string()));
    }

    #[test]
    fn test_convert_with_icon_url() {
        let config = create_test_config();
        let slack = SlackWebhook {
            text: Some("Test".to_string()),
            icon_url: Some("https://example.com/custom-icon.png".to_string()),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert_eq!(
            discord.avatar_url,
            Some("https://example.com/custom-icon.png".to_string())
        );
    }

    #[test]
    fn test_convert_invalid_icon_url_rejected() {
        let config = create_test_config();
        let slack = SlackWebhook {
            text: Some("Test".to_string()),
            icon_url: Some("not a url".to_string()),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        // Invalid Slack icon_url is rejected, falls back to valid default avatar URL
        assert_eq!(
            discord.avatar_url,
            Some("https://example.com/avatar.png".to_string())
        );
    }
}

#[cfg(test)]
mod empty_message_tests {
    use super::*;
    use crate::slack::SlackWebhook;

    #[test]
    fn test_convert_completely_empty_message() {
        let config = create_test_config();
        let slack = SlackWebhook::default();

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert_eq!(embeds.len(), 1);
        assert_eq!(embeds[0].title, Some("Empty Message".to_string()));
        assert_eq!(
            embeds[0].description,
            Some("Received an empty message from Slack".to_string())
        );
        assert_eq!(embeds[0].color, Some(0x808080));
    }

    #[test]
    fn test_convert_whitespace_only_message() {
        let config = create_test_config();
        let slack = SlackWebhook {
            text: Some("   \n\t   ".to_string()),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        // Should be treated as empty
        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert_eq!(embeds[0].title, Some("Empty Message".to_string()));
    }
}

#[cfg(test)]
mod attachment_conversion_tests {
    use super::*;
    use crate::slack::{SlackAttachment, SlackField, SlackWebhook};

    #[test]
    fn test_convert_attachment_with_title_and_text() {
        let config = create_test_config();
        let slack = SlackWebhook {
            attachments: Some(vec![SlackAttachment {
                title: Some("Test Title".to_string()),
                text: Some("Test content".to_string()),
                color: Some("good".to_string()),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert_eq!(embeds.len(), 1);
        assert_eq!(embeds[0].title, Some("Test Title".to_string()));
        assert_eq!(embeds[0].description, Some("Test content".to_string()));
        assert_eq!(embeds[0].color, Some(0x2eb886));
    }

    #[test]
    fn test_convert_attachment_with_fields() {
        let config = create_test_config();
        let slack = SlackWebhook {
            attachments: Some(vec![SlackAttachment {
                fields: Some(vec![
                    SlackField {
                        title: Some("Field 1".to_string()),
                        value: Some("Value 1".to_string()),
                        short: Some(true),
                    },
                    SlackField {
                        title: Some("Field 2".to_string()),
                        value: Some("Value 2".to_string()),
                        short: Some(false),
                    },
                ]),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert!(embeds[0].fields.is_some());
        let fields = embeds[0].fields.as_ref().unwrap();
        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].name, "Field 1");
        assert_eq!(fields[0].value, "Value 1");
        assert_eq!(fields[0].inline, Some(true));
    }

    #[test]
    fn test_convert_attachment_with_images() {
        let config = create_test_config();
        let slack = SlackWebhook {
            attachments: Some(vec![SlackAttachment {
                image_url: Some("https://example.com/image.png".to_string()),
                thumb_url: Some("https://example.com/thumb.png".to_string()),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert!(embeds[0].image.is_some());
        assert_eq!(
            embeds[0].image.as_ref().unwrap().url,
            "https://example.com/image.png"
        );
        assert!(embeds[0].thumbnail.is_some());
        assert_eq!(
            embeds[0].thumbnail.as_ref().unwrap().url,
            "https://example.com/thumb.png"
        );
    }

    #[test]
    fn test_convert_attachment_truncates_long_text() {
        let config = create_test_config();
        let long_text = "a".repeat(5000);
        let slack = SlackWebhook {
            attachments: Some(vec![SlackAttachment {
                text: Some(long_text),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        let description = embeds[0].description.as_ref().unwrap();
        assert!(description.len() <= DISCORD_EMBED_DESCRIPTION_LIMIT);
        assert!(description.ends_with("...(truncated)"));
    }
}

#[cfg(test)]
mod malformed_data_tests {
    use super::*;
    use crate::slack::{SlackAttachment, SlackField, SlackWebhook};

    #[test]
    fn test_convert_field_with_missing_title() {
        let config = create_test_config();
        let slack = SlackWebhook {
            attachments: Some(vec![SlackAttachment {
                fields: Some(vec![SlackField {
                    title: None,
                    value: Some("Value only".to_string()),
                    short: None,
                }]),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert!(embeds[0].fields.is_some());
        let fields = embeds[0].fields.as_ref().unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].name, "\u{200B}"); // Zero-width space
        assert_eq!(fields[0].value, "Value only");
    }

    #[test]
    fn test_convert_field_with_missing_value() {
        let config = create_test_config();
        let slack = SlackWebhook {
            attachments: Some(vec![SlackAttachment {
                fields: Some(vec![SlackField {
                    title: Some("Title only".to_string()),
                    value: None,
                    short: None,
                }]),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert!(embeds[0].fields.is_some());
        let fields = embeds[0].fields.as_ref().unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].name, "Title only");
        assert_eq!(fields[0].value, "\u{200B}"); // Zero-width space
    }

    #[test]
    fn test_convert_completely_empty_field_skipped() {
        let config = create_test_config();
        let slack = SlackWebhook {
            attachments: Some(vec![SlackAttachment {
                fields: Some(vec![SlackField {
                    title: None,
                    value: None,
                    short: None,
                }]),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        // Empty field should be filtered out
        assert!(embeds[0].fields.is_none() || embeds[0].fields.as_ref().unwrap().is_empty());
    }

    #[test]
    fn test_convert_invalid_image_urls_rejected() {
        let config = create_test_config();
        let slack = SlackWebhook {
            attachments: Some(vec![SlackAttachment {
                image_url: Some("not a url".to_string()),
                thumb_url: Some("also not a url".to_string()),
                ..Default::default()
            }]),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        assert!(embeds[0].image.is_none());
        assert!(embeds[0].thumbnail.is_none());
    }

    #[test]
    fn test_convert_with_control_characters() {
        let config = create_test_config();
        let slack = SlackWebhook {
            text: Some("Text\x00with\x01bad\x02chars".to_string()),
            ..Default::default()
        };

        let discord = convert_slack_to_discord(slack, &config);

        assert!(discord.embeds.is_some());
        let embeds = discord.embeds.unwrap();
        let description = embeds[0].description.as_ref().unwrap();
        assert!(!description.contains('\x00'));
        assert!(!description.contains('\x01'));
        assert!(!description.contains('\x02'));
    }
}
