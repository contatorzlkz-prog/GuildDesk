#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod config;
mod updater;

#[cfg(feature = "discord-api")]
mod discord;

fn main() {
    std::panic::set_hook(Box::new(|info| {
        show_startup_error(&info.to_string());
    }));

    if std::env::args().any(|arg| arg == "--self-check") {
        if let Err(error) = app::self_check() {
            show_startup_error(&error.to_string());
            std::process::exit(1);
        }
        return;
    }

    if let Err(error) = app::run() {
        show_startup_error(&error.to_string());
        std::process::exit(1);
    }
}

fn show_startup_error(message: &str) {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let title: Vec<u16> = "GuildDesk - Erro ao iniciar\0".encode_utf16().collect();
        let body: Vec<u16> = format!(
            "O GuildDesk não conseguiu iniciar.\n\n{}\n\nSe o problema continuar, envie esta mensagem para o suporte.",
            message
        )
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                body.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }

    #[cfg(not(target_os = "windows"))]
    eprintln!("GuildDesk: {message}");
}
