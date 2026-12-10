# GuildDesk

Aplicativo desktop nativo para Windows, desenvolvido em **Rust + Slint**. O GuildDesk usa somente as APIs oficiais do Discord e permissões autorizadas.

GuildDesk não é um cliente modificado do Discord. Não usa token copiado de usuário, endpoint privado nem automação de self-bot.

## Baixar e abrir

O pacote Windows final conterá o programa já compilado como `GuildDesk.exe`. Para usar o executável pronto, não será necessário instalar Rust, Build Tools, Visual Studio ou VS Code.

## Preparar o ambiente para compilar o código

Se você baixou o código-fonte ou quer compilar uma versão por conta própria, dê dois cliques em **`INSTALAR-TUDO.bat`** dentro da pasta do projeto.

O instalador verifica o computador e prepara automaticamente o que estiver faltando:

- Rust e a toolchain MSVC para Windows x64.
- Microsoft C++ Build Tools (somente os componentes de compilação, sem o editor Visual Studio).
- Windows SDK necessário para o linker e as bibliotecas do Windows.
- Compila o projeto em modo release e cria o executável e o ZIP em `dist/`.

O Windows pode pedir autorização de administrador para instalar os componentes. É necessário ter internet e espaço livre para baixar as ferramentas. Não feche a janela durante a instalação.

O erro `link.exe not found` é tratado automaticamente: o instalador prepara o linker MSVC antes de compilar.

### Compilar manualmente

Depois que as ferramentas estiverem instaladas, execute `build-windows.bat`. A compilação usa um job por vez para reduzir o uso de memória.

## Configuração do Discord

1. Crie uma aplicação no [Discord Developer Portal](https://discord.com/developers/applications).
2. Copie o **Application ID / Client ID** público.
3. Na mesma pasta de `GuildDesk.exe`, crie um arquivo chamado `.env` com:

```env
DISCORD_CLIENT_ID=SEU_APPLICATION_ID
```

O aplicativo também aceita a variável de ambiente `DISCORD_CLIENT_ID`. A configuração lê apenas esse campo e valida que ele contenha números.

**Importante:** a conexão OAuth2 ainda não está implementada nesta versão. O botão de conexão apenas verifica se o Client ID foi configurado. Não coloque Client Secret, token de bot ou token de usuário no arquivo.

## Escopo da integração

O primeiro fluxo OAuth2 planejado usa somente:

- `identify` — perfil básico da conta autorizada.
- `guilds` — lista de servidores dos quais a conta participa.

Esses escopos não liberam histórico de canais nem envio de mensagens como usuário. Mensagens e eventos em tempo real dependem de um bot instalado separadamente no servidor, com as permissões e intents necessárias.

Consulte [docs/API_SCOPE.md](docs/API_SCOPE.md) para os limites da integração.

## Licença

MIT. GuildDesk é um projeto independente e não é afiliado à Discord Inc.
