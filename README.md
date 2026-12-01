# GuildDesk

A lightweight Discord companion desktop app built with Rust and Slint. It integrates only through Discord's documented APIs and explicit authorization.

GuildDesk is an independent companion app, not a modified Discord client. It does not use copied user tokens, private endpoints, or self-bot automation.

## Status — 0.1.0

- [x] Rust + Slint desktop shell
- [x] Modular application and configuration structure
- [x] Optional typed Discord REST client
- [ ] OAuth2 Authorization Code + PKCE flow
- [ ] Local OAuth callback and secure credential storage
- [ ] Render authorized profile and guild list
- [ ] Optional bot integration for server messages and events

## Requirements

- Windows 10/11 x64
- Rust and Cargo
- For memory-constrained machines, build with one job

Check your toolchain:

    rustc --version
    cargo --version

The current Slint 1.19 toolchain requires a recent Rust stable toolchain. See the Slint documentation if Cargo reports an unsupported compiler version.

## Run

Open PowerShell in the repository folder:

    cargo run --jobs 1

Or double-click run-windows.bat.

The first build downloads and compiles dependencies. Keep --jobs 1 on PCs with limited RAM.

## Discord application setup

1. Create an application in the Discord Developer Portal:
   https://discord.com/developers/applications
2. Copy its Application ID / Client ID.
3. Set the public Client ID for the current PowerShell session:

    $env:DISCORD_CLIENT_ID="YOUR_CLIENT_ID"
    cargo run --jobs 1

The initial Connect button only checks whether the Client ID is configured. OAuth2 is not implemented yet.

Never put a Client Secret, bot token, or user token in source code, .env files committed to Git, or issue comments.

## API permissions and limits

The planned first OAuth2 flow requests only:

- identify — basic profile of the user who authorizes the app.
- guilds — list of guilds the user belongs to.

These scopes do not grant access to channel history or permission to send messages as a user.

For server messages and real-time events, GuildDesk will use a separate bot installed into a server with the required permissions and Gateway intents. Bot credentials must be stored securely and never committed.

See docs/API_SCOPE.md for the integration boundaries.

## Project layout

    Cargo.toml
    build.rs
    docs/
      API_SCOPE.md
    src/
      main.rs
      app.rs
      config.rs
      discord/
        mod.rs
        api.rs
        models.rs
    ui/
      app.slint

## Optional REST feature

The HTTP client is isolated behind a feature to keep the initial UI build lighter:

    cargo check --features discord-api --jobs 1

The REST layer expects an OAuth2 access token obtained through the proper authorization flow. That flow is not connected in 0.1.0.

## License

MIT. GuildDesk is an independent project and is not affiliated with Discord Inc.
