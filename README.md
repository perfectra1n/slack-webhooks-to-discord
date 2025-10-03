# Slack to Discord Webhooks

A Rust application that receives incoming webhooks in Slack's format and converts them to Discord's format before forwarding them to a Discord webhook URL.

## Features

- Receives Slack-formatted webhook messages via HTTP POST
- Converts Slack message format to Discord embed format
- Forwards converted messages to a configured Discord webhook
- Supports Slack attachments, colors, fields, images, and more

## Setup

1. **Clone the repository**

2. **Configure environment variables**

   Copy `.env.example` to `.env` and update the values:
   ```bash
   cp .env.example .env
   ```

   Set your Discord webhook URL:
   ```
   DISCORD_WEBHOOK_URL=https://discord.com/api/webhooks/YOUR_WEBHOOK_ID/YOUR_WEBHOOK_TOKEN
   ```

3. **Build and run**

   ```bash
   cargo build --release
   cargo run --release
   ```

   Or run directly:
   ```bash
   DISCORD_WEBHOOK_URL=https://discord.com/api/webhooks/... cargo run
   ```

## Usage

The server listens on `0.0.0.0:3000` by default (configurable via `LISTEN_ADDR` environment variable).

Send Slack-formatted webhook payloads to:
```
POST http://localhost:3000/webhook
```

### Example Slack Webhook Payload

```json
{
  "text": "Hello from Slack!",
  "username": "Slack Bot",
  "attachments": [
    {
      "color": "good",
      "title": "Example Attachment",
      "text": "This is an example attachment",
      "fields": [
        {
          "title": "Field 1",
          "value": "Value 1",
          "short": true
        }
      ]
    }
  ]
}
```

The message will be automatically converted and forwarded to Discord.

## Configuration

- `DISCORD_WEBHOOK_URL` (required): Your Discord webhook URL
- `LISTEN_ADDR` (optional): Address to listen on (default: `0.0.0.0:3000`)
- `RUST_LOG` (optional): Logging level (default: `slack_to_discord_webhooks=info`)

## How It Works

1. The server receives a POST request with a Slack-formatted payload
2. The payload is parsed into Slack message structures
3. The converter transforms Slack attachments into Discord embeds
4. The Discord-formatted message is sent to the configured webhook URL
5. Success/error status is returned to the caller

## Conversion Details

- Slack `text` → Discord `content`
- Slack `username` → Discord `username`
- Slack `icon_url` → Discord `avatar_url`
- Slack `attachments` → Discord `embeds`
- Slack attachment colors ("good", "warning", "danger") are converted to appropriate Discord colors
- Slack fields are converted to Discord embed fields
- Images, thumbnails, footers, and timestamps are preserved
