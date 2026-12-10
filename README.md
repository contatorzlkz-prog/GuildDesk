# GuildDesk

Aplicativo desktop nativo para Windows, desenvolvido em **Rust + Slint**. O objetivo é oferecer uma interface complementar ao Discord usando somente APIs oficiais e permissões autorizadas.

GuildDesk não é um cliente modificado do Discord. Não usa token copiado de usuário, endpoint privado nem automação de self-bot.

## Aplicativo Windows

O projeto gera um executável nativo:

- **Arquivo:** `GuildDesk.exe`
- **Plataforma de build:** Windows 10/11 x64
- **Interface:** Slint
- **Backend:** Rust

Cada execução bem-sucedida do workflow [GuildDesk Windows](https://github.com/contatorzlkz-prog/GuildDesk/actions/workflows/ci.yml) gera o pacote `GuildDesk-Windows-x64.zip`. Abra a execução mais recente, vá até **Artifacts** e baixe `GuildDesk-Windows-x64`. Extraia o ZIP e abra `GuildDesk.exe`.

O executável não precisa de VS Code. Para usar o pacote pronto, não é necessário instalar Rust ou Cargo.

## Compilar no Windows

Para compilar a partir do código-fonte, instale Rust stable pelo [site oficial](https://www.rust-lang.org/tools/install) e execute:

```bat
build-windows.bat
```

O script compila em modo release com um job por vez e gera:

```
dist/
  GuildDesk/
    GuildDesk.exe
    README.md
    LICENSE
    .env.example
    run-windows.bat
  GuildDesk-Windows-x64.zip
```

Também é possível iniciar o app pelo `run-windows.bat`. Se o executável já estiver ao lado do script, ele abre diretamente; se ainda não existir, o script chama a compilação release.

## Configuração do Discord

1. Crie uma aplicação no [Discord Developer Portal](https://discord.com/developers/applications).
2. Copie o **Application ID / Client ID** público.
3. Na mesma pasta de `GuildDesk.exe`, crie um arquivo chamado `.env` com:

```env
DISCORD_CLIENT_ID=SEU_APPLICATION_ID
```

O aplicativo também aceita a variável de ambiente `DISCORD_CLIENT_ID`. A configuração lê apenas esse campo e valida que ele contenha números.

**Importante:** a conexão OAuth2 ainda não está implementada nesta versão. O botão de conexão apenas verifica se o Client ID foi configurado. Não coloque Client Secret, token de bot ou token de usuário no arquivo.

## Próxima etapa de integração

O primeiro fluxo OAuth2 planejado usa somente:

- `identify` — perfil básico da conta autorizada.
- `guilds` — lista de servidores dos quais a conta participa.

Esses escopos não liberam histórico de canais nem envio de mensagens como usuário. Mensagens e eventos em tempo real dependem de um bot instalado separadamente no servidor, com as permissões e intents necessárias.

Consulte [docs/API_SCOPE.md](docs/API_SCOPE.md) para os limites da integração.

## Estrutura do projeto

```
Cargo.toml
build.rs
build-windows.bat
run-windows.bat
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
```

## Licença

MIT. GuildDesk é um projeto independente e não é afiliado à Discord Inc.
