use reqwest::blocking::Client;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

const RELEASE_API: &str =
    "https://api.github.com/repos/contatorzlkz-prog/GuildDesk/releases/tags/continuous";
const ASSET_PREFIX: &str =
    "https://github.com/contatorzlkz-prog/GuildDesk/releases/download/continuous/";

#[derive(Clone, Debug)]
pub struct AvailableUpdate {
    pub commit: String,
    download_url: String,
    checksum_url: String,
}

fn client() -> Result<Client, String> {
    Client::builder()
        .user_agent(concat!("GuildDesk/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|error| format!("Não foi possível preparar a conexão: {error}"))
}

pub fn check_for_update(current_build: &str) -> Result<Option<AvailableUpdate>, String> {
    let response = client()?
        .get(RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|error| format!("Não foi possível consultar o GitHub: {error}"))?;

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }

    let response = response
        .error_for_status()
        .map_err(|error| format!("O GitHub respondeu com erro: {error}"))?;
    let release: serde_json::Value = response
        .json()
        .map_err(|error| format!("Resposta de atualização inválida: {error}"))?;

    let body = release["body"].as_str().unwrap_or_default();
    let body_commit = body
        .lines()
        .find_map(|line| line.trim().strip_prefix("Commit:"))
        .map(str::trim)
        .filter(|value| value.len() >= 40);
    let target = release["target_commitish"].as_str().unwrap_or_default();
    let latest_commit = body_commit.unwrap_or(target).trim();

    if latest_commit.is_empty() || latest_commit == current_build {
        return Ok(None);
    }

    let assets = release["assets"]
        .as_array()
        .ok_or_else(|| "A publicação não contém arquivos de atualização.".to_owned())?;

    let asset_url = |name: &str| -> Result<String, String> {
        let asset = assets
            .iter()
            .find(|asset| asset["name"].as_str() == Some(name))
            .ok_or_else(|| format!("O arquivo {name} não foi encontrado na publicação."))?;
        let url = asset["browser_download_url"]
            .as_str()
            .ok_or_else(|| format!("O link de {name} está ausente."))?;
        if !url.starts_with(ASSET_PREFIX) {
            return Err(format!(
                "O link de {name} não pertence ao GitHub Releases oficial."
            ));
        }
        Ok(url.to_owned())
    };

    Ok(Some(AvailableUpdate {
        commit: latest_commit.to_owned(),
        download_url: asset_url("GuildDesk.exe")?,
        checksum_url: asset_url("GuildDesk.exe.sha256")?,
    }))
}

pub fn download_and_prepare(
    update: &AvailableUpdate,
    current_executable: &Path,
) -> Result<(), String> {
    let parent = current_executable
        .parent()
        .ok_or_else(|| "Não foi possível localizar a pasta do GuildDesk.".to_owned())?;

    let probe = parent.join(".guilddesk-write-test");
    File::create(&probe)
        .and_then(|_| fs::remove_file(&probe))
        .map_err(|_| {
            "O GuildDesk está em uma pasta sem permissão de gravação. Mova-o para uma pasta do seu usuário e tente novamente."
                .to_owned()
        })?;

    let http = client()?;
    let checksum_text = http
        .get(&update.checksum_url)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::text)
        .map_err(|error| format!("Não foi possível baixar a verificação do arquivo: {error}"))?;
    let expected = checksum_text
        .split_whitespace()
        .next()
        .filter(|value| value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or_else(|| "O arquivo de verificação SHA-256 está inválido.".to_owned())?
        .to_ascii_lowercase();

    let update_dir = std::env::temp_dir().join("GuildDesk-update");
    fs::create_dir_all(&update_dir)
        .map_err(|error| format!("Não foi possível preparar a atualização: {error}"))?;
    let downloaded = update_dir.join("GuildDesk.new.exe");

    let mut response = http
        .get(&update.download_url)
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|error| format!("Não foi possível baixar o GuildDesk: {error}"))?;
    let mut file = File::create(&downloaded)
        .map_err(|error| format!("Não foi possível salvar a atualização: {error}"))?;
    response
        .copy_to(&mut file)
        .map_err(|error| format!("O download foi interrompido: {error}"))?;
    file.flush()
        .and_then(|_| file.sync_all())
        .map_err(|error| format!("Não foi possível finalizar o download: {error}"))?;

    let actual = sha256_file(&downloaded)?;
    if actual != expected {
        let _ = fs::remove_file(&downloaded);
        return Err(
            "A verificação de integridade falhou. O arquivo baixado foi descartado.".to_owned(),
        );
    }

    let script_path: PathBuf = update_dir.join("GuildDesk-Updater.ps1");
    fs::write(&script_path, INSTALL_SCRIPT)
        .map_err(|error| format!("Não foi possível preparar a instalação: {error}"))?;

    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&script_path)
        .arg(std::process::id().to_string())
        .arg(current_executable)
        .arg(&downloaded)
        .spawn()
        .map_err(|error| {
            format!("Não foi possível iniciar o instalador da atualização: {error}")
        })?;

    Ok(())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;

    let mut file = File::open(path)
        .map_err(|error| format!("Não foi possível verificar o download: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|error| format!("Falha ao ler o arquivo baixado: {error}"))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

const INSTALL_SCRIPT: &str = r#"
param(
    [int]$OldProcessId,
    [string]$Target,
    [string]$Replacement
)
$ErrorActionPreference = 'Stop'
$backup = "$Target.previous"
try {
    Wait-Process -Id $OldProcessId -Timeout 60 -ErrorAction SilentlyContinue
    if (Get-Process -Id $OldProcessId -ErrorAction SilentlyContinue) {
        throw 'O GuildDesk ainda está em execução.'
    }

    if (Test-Path $backup) { Remove-Item $backup -Force }
    Move-Item -LiteralPath $Target -Destination $backup -Force
    Move-Item -LiteralPath $Replacement -Destination $Target -Force

    $started = Start-Process -FilePath $Target -PassThru
    Start-Sleep -Seconds 5
    if ($started.HasExited) {
        throw 'A nova versão encerrou durante a inicialização.'
    }

    Remove-Item $backup -Force -ErrorAction SilentlyContinue
}
catch {
    if (Test-Path $backup) {
        if (Test-Path $Target) { Remove-Item $Target -Force }
        Move-Item -LiteralPath $backup -Destination $Target -Force
    }
    if (Test-Path $Target) {
        Start-Process -FilePath $Target
    }
    Add-Content -LiteralPath (Join-Path $env:TEMP 'GuildDesk-update-error.log') -Value $_.Exception.Message
}
"#;
