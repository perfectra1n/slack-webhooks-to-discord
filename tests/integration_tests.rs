use serde_json::json;

#[test]
fn test_deserialize_minimal_slack_webhook() {
    let json_str = r#"{}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(result.is_ok(), "Should deserialize empty JSON to default");
}

#[test]
fn test_deserialize_slack_webhook_with_text() {
    let json_str = r#"{"text": "Hello World"}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(result.is_ok());
    let webhook = result.unwrap();
    assert_eq!(webhook.text, Some("Hello World".to_string()));
}

#[test]
fn test_deserialize_slack_webhook_with_missing_fields() {
    let json_str = r#"{"username": "Bot"}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(result.is_ok(), "Should handle missing optional fields");
    let webhook = result.unwrap();
    assert_eq!(webhook.username, Some("Bot".to_string()));
    assert_eq!(webhook.text, None);
}

#[test]
fn test_deserialize_slack_attachment_with_defaults() {
    let json_str = r#"{"attachments": [{}]}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(
        result.is_ok(),
        "Should deserialize empty attachment with defaults"
    );
}

#[test]
fn test_deserialize_slack_field_with_missing_title() {
    let json_str = r#"{"attachments": [{"fields": [{"value": "test"}]}]}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(
        result.is_ok(),
        "Should handle field with missing title using defaults"
    );
}

#[test]
fn test_deserialize_slack_field_with_missing_value() {
    let json_str = r#"{"attachments": [{"fields": [{"title": "test"}]}]}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(
        result.is_ok(),
        "Should handle field with missing value using defaults"
    );
}

#[test]
fn test_deserialize_complex_slack_webhook() {
    let json_str = json!({
        "text": "Main message",
        "username": "TestBot",
        "icon_url": "https://example.com/icon.png",
        "attachments": [
            {
                "color": "good",
                "title": "Test Attachment",
                "text": "Attachment text",
                "fields": [
                    {
                        "title": "Field 1",
                        "value": "Value 1",
                        "short": true
                    }
                ],
                "image_url": "https://example.com/image.png"
            }
        ]
    })
    .to_string();

    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(&json_str);
    assert!(result.is_ok(), "Should deserialize complex webhook");

    let webhook = result.unwrap();
    assert_eq!(webhook.text, Some("Main message".to_string()));
    assert_eq!(webhook.username, Some("TestBot".to_string()));
    assert!(webhook.attachments.is_some());

    let attachments = webhook.attachments.unwrap();
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0].color, Some("good".to_string()));
    assert_eq!(
        attachments[0].title,
        Some("Test Attachment".to_string())
    );

    assert!(attachments[0].fields.is_some());
    let fields = attachments[0].fields.as_ref().unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].title, Some("Field 1".to_string()));
    assert_eq!(fields[0].value, Some("Value 1".to_string()));
}

#[test]
fn test_deserialize_malformed_but_lenient() {
    // Test with extra unknown fields - should be ignored
    let json_str = r#"{
        "text": "Test",
        "unknown_field": "should be ignored",
        "another_unknown": 123
    }"#;

    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(
        result.is_ok(),
        "Should ignore unknown fields and deserialize successfully"
    );
    let webhook = result.unwrap();
    assert_eq!(webhook.text, Some("Test".to_string()));
}

#[test]
fn test_deserialize_with_null_values() {
    let json_str = r#"{
        "text": "Test",
        "username": null,
        "icon_url": null
    }"#;

    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(result.is_ok(), "Should handle null values as None");
    let webhook = result.unwrap();
    assert_eq!(webhook.text, Some("Test".to_string()));
    assert_eq!(webhook.username, None);
    assert_eq!(webhook.icon_url, None);
}

#[test]
fn test_deserialize_attachment_with_invalid_timestamp() {
    // Very large timestamp that might overflow
    let json_str = r#"{"attachments": [{"ts": 99999999999999}]}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(result.is_ok(), "Should handle large timestamps");
}

#[test]
fn test_deserialize_empty_arrays() {
    let json_str = r#"{"attachments": []}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(result.is_ok(), "Should handle empty attachments array");
    let webhook = result.unwrap();
    assert!(webhook.attachments.is_some());
    assert_eq!(webhook.attachments.unwrap().len(), 0);
}

#[test]
fn test_deserialize_unicode_and_emoji() {
    let json_str = r#"{"text": "Hello 👋 世界 🌍"}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(result.is_ok(), "Should handle unicode and emoji");
    let webhook = result.unwrap();
    assert_eq!(webhook.text, Some("Hello 👋 世界 🌍".to_string()));
}

#[test]
fn test_deserialize_very_long_text() {
    let long_text = "a".repeat(10000);
    let json_str = format!(r#"{{"text": "{}"}}"#, long_text);
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(&json_str);
    assert!(result.is_ok(), "Should handle very long text");
}

#[test]
fn test_deserialize_with_escape_sequences() {
    let json_str = r#"{"text": "Line 1\nLine 2\tTabbed\r\nWindows"}"#;
    let result: Result<slack_to_discord_webhooks::slack::SlackWebhook, _> =
        serde_json::from_str(json_str);
    assert!(result.is_ok(), "Should handle escape sequences");
}
