mod app;
mod config;

#[cfg(feature = "discord-api")]
mod discord;

fn main() -> Result<(), slint::PlatformError> {
    app::run()
}
