#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod config;

#[cfg(feature = "discord-api")]
mod discord;

fn main() -> Result<(), slint::PlatformError> {
    app::run()
}
