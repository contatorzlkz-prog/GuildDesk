use std::path::PathBuf;

/// Runtime configuration.
///
/// The Discord Client ID is public. Never load client secrets, bot tokens,
/// or user tokens from this file.
#[derive(Clone, Debug, Default)]
pub struct AppConfig {
    pub discord_client_id: Option<String>,
}

impl AppConfig {
    pub fn from_environment() -> Self {
        let discord_client_id = std::env::var("DISCORD_CLIENT_ID")
            .ok()
            .and_then(normalize_client_id)
            .or_else(load_client_id_from_file);

        Self { discord_client_id }
    }

    pub fn has_discord_client_id(&self) -> bool {
        self.discord_client_id.is_some()
    }
}

fn normalize_client_id(value: String) -> Option<String> {
    let value = value.trim().trim_matches('"').trim_matches('\'').trim();

    if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()) {
        Some(value.to_owned())
    } else {
        None
    }
}

/// Reads only DISCORD_CLIENT_ID from a .env file next to the executable.
/// This keeps the packaged Windows app configurable without a terminal.
fn load_client_id_from_file() -> Option<String> {
    let executable = std::env::current_exe().ok()?;
    let directory = executable.parent()?;
    let env_path: PathBuf = directory.join(".env");
    let contents = std::fs::read_to_string(env_path).ok()?;
    parse_client_id(&contents)
}

fn parse_client_id(contents: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            return None;
        }

        let (key, value) = line.split_once('=')?;
        if key.trim() != "DISCORD_CLIENT_ID" {
            return None;
        }

        normalize_client_id(value.to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::parse_client_id;

    #[test]
    fn reads_only_a_numeric_public_client_id() {
        let config = r#"
            # Public Discord application ID
            SOME_OTHER_VALUE=ignored
            DISCORD_CLIENT_ID="123456789012345678"
        "#;

        assert_eq!(
            parse_client_id(config).as_deref(),
            Some("123456789012345678")
        );
    }

    #[test]
    fn ignores_invalid_or_empty_client_ids() {
        assert_eq!(parse_client_id("DISCORD_CLIENT_ID="), None);
        assert_eq!(parse_client_id("DISCORD_CLIENT_ID=not-a-number"), None);
        assert_eq!(parse_client_id("BOT_TOKEN=secret"), None);
    }
}
