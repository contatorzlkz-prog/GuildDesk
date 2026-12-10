# GuildDesk

Aplicativo desktop nativo para Windows, desenvolvido em **Rust + Slint**.

## Baixar e usar

O GuildDesk é distribuído como executável Windows. Você não precisa instalar Rust, Visual Studio, VS Code ou ferramentas de compilação para usar o aplicativo.

1. Baixe o pacote Windows na página [Releases](https://github.com/contatorzlkz-prog/GuildDesk/releases).
2. Extraia a pasta para um local do seu usuário, como Documentos ou Downloads.
3. Abra `GuildDesk.exe`.

## Atualizações automáticas

O GuildDesk consulta a publicação mais recente do GitHub ao iniciar e novamente a cada 15 minutos. Quando encontra uma compilação nova, mostra um aviso dentro da janela e habilita **Baixar e instalar**.

O atualizador baixa o novo executável, confere o SHA-256, fecha o GuildDesk, substitui somente o `GuildDesk.exe), tenta iniciar a nova versão e mantém uma cópia de recuperação caso ela não abra.

As compilações são geradas pelo GitHub Actions a cada alteração na branch `main`. Você não precisa compilar novamente no seu computador para receber atualizações.

## Configuração do Discord

1. Crie uma aplicação no [Discord Developer Portal](https://discord.com/developers/applications).
2. Copie o **Application ID / Client ID** público.
3. Na mesma pasta de `GuildDesk.exe`, crie um arquivo `.env`:

```env
DISCORD_CLIENT_ID=SEU_APPLICATION_ID
```

Não coloque Client Secret, token de bot ou token de usuário nesse arquivo.

**Status da integração:** o login OAuth2 ainda está em desenvolvimento. O botão de conexão atual verifica se o Client ID foi configurado; ainda não realiza a autorização completa.

## Compilação

A compilação é feita automaticamente pelo GitHub Actions a cada alteração aprovada na branch `main`. O script `INSTALAR-TUDO.bat` existe apenas para quem deseja compilar o código-fonte localmente.

## Segurança

GuildDesk usa somente APIs oficiais do Discord e permissões autorizadas. Não é um cliente modificado, não usa token de usuário e não automatiza uma conta pessoal.

## Licença

MIT. GuildDesk é um projeto independente e não é afiliado à Discord Inc.
