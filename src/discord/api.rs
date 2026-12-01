use reqwest::Client;

use super::models::{DiscordGuild, DiscordUser};

const API_BASE: &str = "https://discord.com/api/v10";

/// REST client for OAuth2 access tokens obtained through an authorized flow.
/// It deliberately does not accept tokens copied from a personal Discord client.
#[derive(Clone, Debug)]
pub struct DiscordApi {
    http: Client,
}

impl DiscordApi {
    pub fn new() -> Result<Self, reqwest::Error> {
        let http = Client::builder()
            .user_agent(concat!("GuildDesk/", env!("CARGO_PKG_VERSION")))
            .build()?;

        Ok(Self { http })
    }

    /// Fetches the basic profile. Requires the OAuth2 identify scope.
    pub async fn current_user(
        &self,
        access_token: &str,
    ) -> Result<DiscordUser, reqwest::Error> {
        self.http
            .get(format!("{API_BASE}/users/@me"))
            .bearer_auth(access_token)
            .send()
            .await?
            .error_for_status()?
            .json::<DiscordUser>()
            .await
    }

    /// Lists the user's guilds. Requires the OAuth2 guilds scope.
    /// This route does not grant channel history or message-send access.
    pub async fn current_user_guilds(
        &self,
        access_token: &str,
    ) -> Result<Vec<DiscordGuild>, reqwest::Error> {
        self.http
            .get(format!("{API_BASE}/users/@me/guilds"))
            .bearer_auth(access_token)
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<DiscordGuild>>()
            .await
    }
}
