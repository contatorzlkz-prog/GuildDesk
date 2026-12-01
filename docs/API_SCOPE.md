# Discord API scope and boundaries

GuildDesk uses documented Discord endpoints only. It is an independent companion app, not a replacement Discord client.

| Feature | Authorized mechanism | Access |
| --- | --- | --- |
| Basic user profile | OAuth2 identify scope | The authorizing user's basic profile |
| User's guild list | OAuth2 guilds scope | Guilds the authorizing user belongs to |
| Server messages and events | Installed bot + Gateway/REST | Only servers where the bot is installed and has the required permissions/intents |
| Application commands | Discord application installation and commands scope | Commands allowed by installation and permission settings |

OAuth2 user authorization does not provide unrestricted channel history or permission to send messages as a user. Do not use copied user tokens, private endpoints, or self-bot automation.

Official documentation:

- https://docs.discord.com/developers/topics/oauth2
- https://docs.discord.com/developers/platform/oauth2-and-permissions
- https://docs.discord.com/developers/resources/user
- https://docs.discord.com/developers/events/gateway
