use crate::{config::AppConfig, updater};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

slint::include_modules!();

pub fn self_check() -> Result<(), slint::PlatformError> {
    let _window = MainWindow::new()?;
    Ok(())
}

pub fn run() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    let config = AppConfig::from_environment();

    let connect_weak = window.as_weak();
    window.on_connect_clicked(move || {
        let message = if config.has_discord_client_id() {
            "Client ID encontrado. O login OAuth2 será implementado na próxima etapa."
        } else {
            "Configure DISCORD_CLIENT_ID. Consulte o README para instruções."
        };

        if let Some(window) = connect_weak.upgrade() {
            window.set_status_text(message.into());
        }
    });

    let pending_update = Arc::new(Mutex::new(None::<updater::AvailableUpdate>));
    let update_weak = window.as_weak();
    let update_state = Arc::clone(&pending_update);
    let build_id = option_env!("GUILDDESK_BUILD_SHA")
        .unwrap_or("development")
        .to_owned();
    let executable = std::env::current_exe().ok();
    let click_build_id = build_id.clone();

    window.on_update_clicked(move || {
        let available = update_state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();

        if let Some(update) = available {
            let weak = update_weak.clone();
            let executable = executable.clone();
            if let Some(executable) = executable {
                if let Some(window) = weak.upgrade() {
                    window.set_update_status("Baixando e verificando a atualização...".into());
                    window.set_update_button_text("Preparando...".into());
                }

                thread::spawn(
                    move || match updater::download_and_prepare(&update, &executable) {
                        Ok(()) => std::process::exit(0),
                        Err(error) => {
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(window) = weak.upgrade() {
                                    window.set_update_status(
                                        format!("Falha na atualização: {error}").into(),
                                    );
                                    window.set_update_button_text("Tentar novamente".into());
                                }
                            });
                        }
                    },
                );
            } else if let Some(window) = weak.upgrade() {
                window
                    .set_update_status("Não foi possível localizar o executável instalado.".into());
            }
            return;
        }

        let weak = update_weak.clone();
        let state = Arc::clone(&update_state);
        let build = click_build_id.clone();
        if let Some(window) = weak.upgrade() {
            window.set_update_status("Verificando a versão publicada no GitHub...".into());
            window.set_update_button_text("Verificando...".into());
        }

        thread::spawn(move || {
            let result = updater::check_for_update(&build);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    match result {
                        Ok(Some(update)) => {
                            let short = update.commit.chars().take(7).collect::<String>();
                            *state
                                .lock()
                                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(update);
                            window.set_update_status(
                                format!("Nova compilação disponível ({short}).").into(),
                            );
                            window.set_update_button_text("Baixar e instalar".into());
                        }
                        Ok(None) => {
                            window.set_update_status(
                                "Você já está usando a compilação publicada mais recente.".into(),
                            );
                            window.set_update_button_text("Verificar novamente".into());
                        }
                        Err(error) => {
                            window.set_update_status(
                                format!("Não foi possível verificar atualizações: {error}").into(),
                            );
                            window.set_update_button_text("Tentar novamente".into());
                        }
                    }
                }
            });
        });
    });

    let startup_weak = window.as_weak();
    let startup_state = Arc::clone(&pending_update);
    let startup_build = build_id.clone();
    thread::spawn(move || {
        let result = updater::check_for_update(&startup_build);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(window) = startup_weak.upgrade() {
                match result {
                    Ok(Some(update)) => {
                        let short = update.commit.chars().take(7).collect::<String>();
                        *startup_state
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(update);
                        window.set_update_status(
                            format!("Nova compilação disponível ({short}).").into(),
                        );
                        window.set_update_button_text("Baixar e instalar".into());
                    }
                    Ok(None) => {
                        window.set_update_status("GuildDesk atualizado.".into());
                        window.set_update_button_text("Verificar atualizações".into());
                    }
                    Err(_) => {
                        window.set_update_status(
                            "Não foi possível consultar atualizações agora.".into(),
                        );
                        window.set_update_button_text("Tentar novamente".into());
                    }
                }
            }
        });
    });

    let polling_weak = window.as_weak();
    let polling_state = Arc::clone(&pending_update);
    let polling_build = build_id.clone();
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(15 * 60));
        if let Ok(Some(update)) = updater::check_for_update(&polling_build) {
            let short = update.commit.chars().take(7).collect::<String>();
            *polling_state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(update);
            let weak = polling_weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    window
                        .set_update_status(format!("Nova compilação disponível ({short}).").into());
                    window.set_update_button_text("Baixar e instalar".into());
                }
            });
        }
    });

    window.run()
}
