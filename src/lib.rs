pub mod converter;
pub mod discord;
pub mod handler;
pub mod slack;

pub use crate::converter::convert_slack_to_discord;
pub use crate::discord::*;
pub use crate::handler::*;
pub use crate::slack::*;

#[derive(Clone)]
pub struct AppState {
    pub discord_webhook_url: String,
    pub default_username: Option<String>,
    pub default_avatar_url: Option<String>,
    pub embed_color: Option<u32>,
    pub show_footer: bool,
    pub footer_text: String,
    pub footer_icon_url: Option<String>,
}
