use crate::config::AppConfig;

slint::include_modules!();

pub fn run() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    let config = AppConfig::from_environment();

    let weak_window = window.as_weak();
    window.on_connect_clicked(move || {
        let message = if config.has_discord_client_id() {
            "Client ID encontrado. O login OAuth2 será implementado na próxima etapa."
        } else {
            "Configure DISCORD_CLIENT_ID. Consulte o README para instruções."
        };

        if let Some(window) = weak_window.upgrade() {
            window.set_status_text(message.into());
        }
    });

    window.run()
}
