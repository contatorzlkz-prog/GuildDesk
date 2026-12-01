//! Integration with the official Discord API.
//!
//! This module is optional so the first UI build stays lighter on
//! memory-constrained computers.

mod api;
mod models;

pub use api::DiscordApi;
pub use models::{DiscordGuild, DiscordUser};
