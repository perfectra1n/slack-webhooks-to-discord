# Slack to Discord Webhooks

A Rust application that receives incoming webhooks in Slack's format and converts them to Discord's format before forwarding them to a Discord webhook URL.

## Features

- Receives Slack-formatted webhook messages via HTTP POST
- Converts Slack message format to Discord embed format with rich styling
- Forwards converted messages to a configured Discord webhook
- Supports Slack attachments, colors, fields, images, and more
- Fully configurable via environment variables (username, avatar, colors, footer, etc.)
- Automatic timestamp addition and footer branding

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

All configuration is done via environment variables. See `.env.example` for a complete list.

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DISCORD_WEBHOOK_URL` | ✅ Yes | - | Your Discord webhook URL |
| `LISTEN_ADDR` | No | `0.0.0.0:3000` | Address and port to listen on |
| `DEFAULT_USERNAME` | No | `Slack Bridge` | Default username for Discord messages (Slack's `username` takes precedence) |
| `DEFAULT_AVATAR_URL` | No | - | Default avatar URL for Discord bot (Slack's `icon_url` takes precedence) |
| `EMBED_COLOR` | No | `#4A154B` | Default embed color in hex format (Slack attachment colors take precedence) |
| `SHOW_FOOTER` | No | `true` | Show footer on embeds (`true` or `false`) |
| `FOOTER_TEXT` | No | `via Slack Bridge` | Footer text displayed on embeds |
| `FOOTER_ICON_URL` | No | Slack favicon | Footer icon URL |
| `RUST_LOG` | No | `slack_to_discord_webhooks=info` | Logging level |

### Configuration Examples

**Minimal setup:**
```bash
DISCORD_WEBHOOK_URL=https://discord.com/api/webhooks/123/abc
```

**Customized appearance:**
```bash
DISCORD_WEBHOOK_URL=https://discord.com/api/webhooks/123/abc
DEFAULT_USERNAME=My Custom Bot
DEFAULT_AVATAR_URL=https://example.com/avatar.png
EMBED_COLOR=#FF5733
FOOTER_TEXT=Forwarded from Slack
SHOW_FOOTER=true
```

**No footer:**
```bash
DISCORD_WEBHOOK_URL=https://discord.com/api/webhooks/123/abc
SHOW_FOOTER=false
```

## How It Works

1. The server receives a POST request with a Slack-formatted payload
2. The payload is parsed into Slack message structures
3. The converter transforms Slack attachments into Discord embeds
4. The Discord-formatted message is sent to the configured webhook URL
5. Success/error status is returned to the caller

## Conversion Details

**Basic Fields:**
- Slack `text` → Discord embed `description` (for better formatting)
- Slack `username` → Discord `username` (with `DEFAULT_USERNAME` fallback)
- Slack `icon_url` → Discord `avatar_url` (with `DEFAULT_AVATAR_URL` fallback)
- Slack `attachments` → Discord `embeds`

**Attachment Conversion:**
- Slack attachment `title` → Discord embed `title`
- Slack attachment `text` and `pretext` → Discord embed `description`
- Slack attachment `color` → Discord embed `color`
  - "good" → Green (#2eb886)
  - "warning" → Orange (#daa038)
  - "danger" → Red (#a30200)
  - Hex colors (e.g., "#FF5733") are parsed directly
  - Falls back to `EMBED_COLOR` config
- Slack `fields` → Discord embed `fields` (with inline support)
- Slack `author_name`, `author_link`, `author_icon` → Discord embed `author`
- Slack `image_url` → Discord embed `image`
- Slack `thumb_url` → Discord embed `thumbnail`
- Slack `footer` and `footer_icon` → Discord embed `footer`
- Slack `ts` (timestamp) → Discord embed `timestamp` (converted to ISO 8601)

**Enhancements:**
- All embeds include timestamps (from Slack or current time)
- Configurable footer with branding
- Empty field titles/values use zero-width space to prevent errors
- Pretext is bolded for emphasis in Discord
