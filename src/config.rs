/// Minimal runtime configuration.
///
/// The Discord Client ID is public. Client Secrets and access tokens must
/// never be embedded in the executable or committed to the repository.
#[derive(Clone, Debug, Default)]
pub struct AppConfig {
    pub discord_client_id: Option<String>,
}

impl AppConfig {
    pub fn from_environment() -> Self {
        let discord_client_id = std::env::var("DISCORD_CLIENT_ID")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());

        Self { discord_client_id }
    }

    pub fn has_discord_client_id(&self) -> bool {
        self.discord_client_id.is_some()
    }
}
