use crate::applications::{find_application, ApplicationDefinition, APPLICATIONS};
use semver::Version;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;
#[cfg(windows)]
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::{Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use url::Url;

const WINDOWS_TARGET: &str = "windows-x86_64";
#[cfg(windows)]
const SHARED_LOCK_STALE: Duration = Duration::from_secs(120);
#[cfg(windows)]
const SHARED_LOCK_WAIT: Duration = Duration::from_secs(120);
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationStatus {
    id: String,
    name: String,
    description: String,
    icon_url: String,
    preview_url: String,
    release_status: String,
    installed: bool,
    installed_version: Option<String>,
    latest_version: Option<String>,
    can_install: bool,
    can_launch: bool,
    update_available: bool,
    downloaded_version: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationRunningState {
    id: String,
    running: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplicationInstallEvent {
    application_id: String,
    message: String,
    done: Option<u64>,
    total: Option<u64>,
}

#[cfg(windows)]
#[derive(Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SharedSyncLock {
    app: String,
    pid: u32,
    #[serde(default, alias = "started_at")]
    started_at: u64,
    #[serde(alias = "heartbeat_at")]
    heartbeat_at: u64,
    phase: String,
}

#[cfg(windows)]
struct SharedSyncLockGuard {
    path: PathBuf,
    identity: SharedSyncLock,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    heartbeat: Option<std::thread::JoinHandle<()>>,
}

#[cfg(windows)]
struct StagedInstaller {
    path: PathBuf,
}

#[cfg(windows)]
impl Drop for StagedInstaller {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[cfg(windows)]
impl Drop for SharedSyncLockGuard {
    fn drop(&mut self) {
        use std::sync::atomic::Ordering;

        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.heartbeat.take() {
            let _ = thread.join();
        }
        if let Ok(Some(lock)) = read_shared_lock(&self.path) {
            if same_lock_owner(&lock, &self.identity) {
                let _ = std::fs::remove_file(&self.path);
            }
        }
    }
}

fn emit_install_event(
    app: &tauri::AppHandle,
    application_id: &str,
    message: impl Into<String>,
    done: Option<u64>,
    total: Option<u64>,
) {
    let _ = app.emit(
        "application-install-event",
        ApplicationInstallEvent {
            application_id: application_id.to_string(),
            message: message.into(),
            done,
            total,
        },
    );
}

fn parse_version(value: &str) -> Option<Version> {
    Version::parse(value.trim().trim_start_matches('v')).ok()
}

fn status_for(
    definition: &ApplicationDefinition,
    installed: bool,
    installed_version: Option<String>,
    latest_version: Option<String>,
    release_issue: Option<&str>,
) -> ApplicationStatus {
    let update_available = match (
        latest_version.as_deref().and_then(parse_version),
        installed_version.as_deref().and_then(parse_version),
    ) {
        (Some(latest), Some(installed)) => latest > installed,
        (Some(_), None) => !installed,
        _ => false,
    };
    let can_install = latest_version.is_some() && (!installed || update_available);
    let release_status = match (
        latest_version.as_deref(),
        installed,
        installed_version.as_deref(),
    ) {
        (Some(latest), true, Some(installed)) if update_available => {
            format!("Mise à jour {latest} disponible · installée {installed}")
        }
        (Some(_), true, Some(installed)) => format!("Version installée {installed}"),
        (Some(latest), false, _) => format!("Version {latest} disponible à l’installation"),
        (Some(latest), true, None) => {
            format!("Version {latest} disponible · version installée à vérifier")
        }
        (None, true, Some(installed)) => {
            format!("Release indisponible · version installée {installed} reste ouvrable")
        }
        (None, true, None) => {
            "Release indisponible · application installée, version inconnue".to_string()
        }
        (None, false, _) => release_issue
            .unwrap_or("Release indisponible (dépôt privé ou release absente).")
            .to_string(),
    };

    ApplicationStatus {
        id: definition.id.to_string(),
        name: definition.name.to_string(),
        description: definition.description.to_string(),
        icon_url: definition.icon_url.to_string(),
        preview_url: definition.preview_url.to_string(),
        release_status,
        installed,
        installed_version,
        latest_version,
        can_install,
        can_launch: installed,
        update_available,
        downloaded_version: None,
    }
}

async fn latest_release(
    app: &tauri::AppHandle,
    definition: &ApplicationDefinition,
) -> Result<Option<Update>, String> {
    let endpoint = Url::parse(definition.endpoint).map_err(|error| error.to_string())?;
    let builder = app
        .updater_builder()
        .pubkey(definition.public_key)
        .target(WINDOWS_TARGET)
        .version_comparator(|_, _| true)
        .timeout(Duration::from_secs(8))
        .endpoints(vec![endpoint])
        .map_err(|error| error.to_string())?;
    builder
        .build()
        .map_err(|error| error.to_string())?
        .check()
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) async fn get_application_statuses(app: tauri::AppHandle) -> Vec<ApplicationStatus> {
    let checks = APPLICATIONS
        .iter()
        .copied()
        .map(|definition| {
            let app = app.clone();
            tauri::async_runtime::spawn(async move { application_status(&app, definition).await })
        })
        .collect::<Vec<_>>();
    let mut statuses = Vec::with_capacity(APPLICATIONS.len());
    for check in checks {
        if let Ok(status) = check.await {
            statuses.push(status);
        }
    }
    statuses
}

async fn application_status(
    app: &tauri::AppHandle,
    definition: ApplicationDefinition,
) -> ApplicationStatus {
    let installed = find_installed_application(&definition).ok().flatten();
    let is_installed = installed.is_some();
    let installed_version = installed.as_ref().and_then(|item| item.version.clone());

    #[cfg(windows)]
    {
        let mut status = match latest_release(app, &definition).await {
            Ok(release) => status_for(
                &definition,
                is_installed,
                installed_version,
                release.map(|release| release.version),
                None,
            ),
            Err(_) => status_for(
                &definition,
                is_installed,
                installed_version,
                None,
                Some("Release indisponible (dépôt privé ou release absente)."),
            ),
        };
        status.downloaded_version = cached_installer_version(app, &definition);
        status
    }

    #[cfg(not(windows))]
    {
        let _ = (app, installed_version);
        status_for(
            &definition,
            is_installed,
            None,
            None,
            Some("Installation des applications disponible uniquement sous Windows."),
        )
    }
}

#[tauri::command]
pub(crate) fn get_application_running_states() -> Result<Vec<ApplicationRunningState>, String> {
    APPLICATIONS
        .iter()
        .map(|definition| {
            Ok(ApplicationRunningState {
                id: definition.id.to_string(),
                running: application_is_running(definition)?,
            })
        })
        .collect()
}

#[tauri::command]
pub(crate) async fn download_application_update(
    app: tauri::AppHandle,
    application_id: String,
) -> Result<String, String> {
    let definition =
        find_application(&application_id).ok_or_else(|| "Application inconnue.".to_string())?;

    #[cfg(windows)]
    {
        download_application_update_windows(&app, definition).await
    }

    #[cfg(not(windows))]
    {
        let _ = (app, definition);
        Err("Le téléchargement des applications est disponible uniquement sous Windows.".into())
    }
}

#[tauri::command]
pub(crate) async fn install_downloaded_application(
    app: tauri::AppHandle,
    application_id: String,
    restart_application: bool,
    force_close_if_running: bool,
) -> Result<(), String> {
    let definition =
        find_application(&application_id).ok_or_else(|| "Application inconnue.".to_string())?;

    #[cfg(windows)]
    {
        install_downloaded_application_windows(
            &app,
            definition,
            restart_application,
            force_close_if_running,
        )
        .await
    }

    #[cfg(not(windows))]
    {
        let _ = (app, definition, restart_application, force_close_if_running);
        Err("L’installation des applications est disponible uniquement sous Windows.".into())
    }
}

#[cfg(windows)]
async fn download_application_update_windows(
    app: &tauri::AppHandle,
    definition: &'static ApplicationDefinition,
) -> Result<String, String> {
    let release = latest_release(app, definition).await?.ok_or_else(|| {
        "Aucune release compatible n’est publiée pour cette application.".to_string()
    })?;
    validate_release_url(definition, &release)?;

    let installed = find_installed_application(definition)?
        .ok_or_else(|| "L’installation initiale reste à lancer manuellement.".to_string())?;
    let installed_version = installed
        .version
        .as_deref()
        .and_then(parse_version)
        .ok_or_else(|| "La version installée ne peut pas être vérifiée.".to_string())?;
    let latest_version = parse_version(&release.version)
        .ok_or_else(|| "La version distante n’est pas valide.".to_string())?;
    if latest_version <= installed_version {
        return Err("L’application est déjà à jour.".into());
    }

    let id = definition.id.to_string();
    emit_install_event(app, &id, "Téléchargement de la mise à jour…", None, None);
    let progress_app = app.clone();
    let progress_id = id.clone();
    let mut downloaded = 0_u64;
    let bytes = release
        .download(
            move |chunk, total| {
                downloaded = downloaded.saturating_add(chunk as u64);
                emit_install_event(
                    &progress_app,
                    &progress_id,
                    "Téléchargement de la mise à jour…",
                    Some(downloaded),
                    total,
                );
            },
            || {},
        )
        .await
        .map_err(|error| format!("Échec du téléchargement ou de la vérification : {error}"))?;
    release
        .verify(&bytes)
        .map_err(|error| format!("Signature de l’installateur invalide : {error}"))?;

    let path = write_cached_installer(app, definition, &release.version, &bytes)?;
    emit_install_event(app, &id, "Mise à jour téléchargée et vérifiée.", None, None);
    Ok(path.to_string_lossy().to_string())
}

#[cfg(windows)]
async fn install_downloaded_application_windows(
    app: &tauri::AppHandle,
    definition: &'static ApplicationDefinition,
    restart_application: bool,
    force_close_if_running: bool,
) -> Result<(), String> {
    let release = latest_release(app, definition).await?.ok_or_else(|| {
        "Aucune release compatible n’est publiée pour cette application.".to_string()
    })?;
    validate_release_url(definition, &release)?;

    let installed = find_installed_application(definition)?
        .ok_or_else(|| "L’installation initiale reste à lancer manuellement.".to_string())?;
    let installed_version = installed
        .version
        .as_deref()
        .and_then(parse_version)
        .ok_or_else(|| "La version installée ne peut pas être vérifiée.".to_string())?;
    let latest_version = parse_version(&release.version)
        .ok_or_else(|| "La version distante n’est pas valide.".to_string())?;
    if latest_version <= installed_version {
        return Err(
            "L’application est déjà à jour ; aucune rétrogradation ne sera installée.".into(),
        );
    }
    if application_is_running(definition)? && !force_close_if_running {
        return Err(
            "L’application est encore ouverte ; l’installation attend sa fermeture.".into(),
        );
    }

    let installer_path = cached_installer_path(app, definition, &release.version)?;
    if !installer_path.is_file() {
        return Err("La mise à jour n’est pas encore téléchargée.".into());
    }
    let bytes = std::fs::read(&installer_path).map_err(|error| error.to_string())?;
    release.verify(&bytes).map_err(|error| {
        format!("La signature de la mise à jour en cache est invalide : {error}")
    })?;

    let id = definition.id.to_string();
    emit_install_event(
        app,
        &id,
        "Signature vérifiée ; attente des données communes…",
        None,
        None,
    );
    let lock = acquire_shared_update_lock(app, &id)?;
    let was_running = prepare_application_for_update(app, definition, force_close_if_running)?;
    emit_install_event(app, &id, "Installation de la mise à jour…", None, None);

    use std::os::windows::process::CommandExt;
    let child = std::process::Command::new(&installer_path)
        .arg("/S")
        .arg("/UPDATE")
        .arg("/currentuser")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|error| format!("L’installateur n’a pas pu démarrer : {error}"))?;
    let wait = tauri::async_runtime::spawn_blocking(move || {
        let mut child = child;
        child.wait().map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?;
    drop(lock);
    let status = wait?;
    if !status.success() {
        return Err(format!(
            "L’installateur s’est arrêté avec le code {status}."
        ));
    }
    if find_installed_application(definition)?.is_none() {
        return Err(
            "L’installateur a terminé, mais l’application n’apparaît pas dans Windows.".into(),
        );
    }
    let _ = std::fs::remove_file(&installer_path);
    if restart_application || was_running {
        launch_application(definition.id.to_string())?;
    }
    emit_install_event(app, &id, "Mise à jour installée.", None, None);
    Ok(())
}

#[cfg(windows)]
fn cached_installer_version(
    app: &tauri::AppHandle,
    definition: &ApplicationDefinition,
) -> Option<String> {
    let cache_dir = app
        .path()
        .app_cache_dir()
        .ok()?
        .join("application-installers");
    let prefix = format!("{}-", definition.id);
    std::fs::read_dir(cache_dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let version = name.strip_prefix(&prefix)?.strip_suffix(".exe")?;
            let parsed = parse_version(version)?;
            Some((parsed, version.to_string()))
        })
        .max_by(|left, right| left.0.cmp(&right.0))
        .map(|(_, version)| version)
}

#[cfg(windows)]
fn cached_installer_path(
    app: &tauri::AppHandle,
    definition: &ApplicationDefinition,
    version: &str,
) -> Result<PathBuf, String> {
    let parsed =
        parse_version(version).ok_or_else(|| "La version de release est invalide.".to_string())?;
    let cache_dir = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .join("application-installers");
    std::fs::create_dir_all(&cache_dir).map_err(|error| error.to_string())?;
    Ok(cache_dir.join(format!("{}-{}.exe", definition.id, parsed)))
}

#[cfg(windows)]
fn write_cached_installer(
    app: &tauri::AppHandle,
    definition: &ApplicationDefinition,
    version: &str,
    bytes: &[u8],
) -> Result<PathBuf, String> {
    use std::io::Write;

    let path = cached_installer_path(app, definition, version)?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| error.to_string())?;
    file.write_all(bytes).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    drop(file);
    if path.exists() {
        std::fs::remove_file(&path).map_err(|error| error.to_string())?;
    }
    std::fs::rename(&temporary, &path).map_err(|error| error.to_string())?;
    let prefix = format!("{}-", definition.id);
    let cache_dir = path.parent().unwrap_or_else(|| Path::new("."));
    for entry in std::fs::read_dir(cache_dir).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let candidate = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(&prefix)
            && candidate != path
            && candidate.extension().is_some_and(|ext| ext == "exe")
        {
            let _ = std::fs::remove_file(candidate);
        }
    }
    Ok(path)
}

#[cfg(windows)]
fn application_is_running(definition: &ApplicationDefinition) -> Result<bool, String> {
    use std::os::windows::process::CommandExt;

    let installed = find_installed_application(definition)?;
    let Some(installed) = installed else {
        return Ok(false);
    };
    let executable = installed
        .executable
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "Le nom de l’exécutable installé est invalide.".to_string())?;
    let output = std::process::Command::new("tasklist.exe")
        .args([
            "/FI",
            &format!("IMAGENAME eq {executable}"),
            "/FO",
            "CSV",
            "/NH",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| {
            format!(
                "L’état de {0} n’a pas pu être lu : {error}",
                definition.name
            )
        })?;
    if !output.status.success() {
        return Err(format!(
            "L’état de {0} n’a pas pu être lu.",
            definition.name
        ));
    }
    let output = String::from_utf8_lossy(&output.stdout);
    Ok(output.lines().any(|line| {
        line.split(',')
            .next()
            .map(|field| {
                field
                    .trim()
                    .trim_matches('"')
                    .eq_ignore_ascii_case(executable)
            })
            .unwrap_or(false)
    }))
}

#[cfg(not(windows))]
fn application_is_running(_definition: &ApplicationDefinition) -> Result<bool, String> {
    Ok(false)
}

#[cfg(windows)]
fn prepare_application_for_update(
    app: &tauri::AppHandle,
    definition: &ApplicationDefinition,
    force_close_if_running: bool,
) -> Result<bool, String> {
    if !application_is_running(definition)? {
        return Ok(false);
    }
    if !force_close_if_running {
        return Err(format!(
            "{} est encore ouverte ; l’installation attend sa fermeture.",
            definition.name
        ));
    }

    emit_install_event(
        app,
        definition.id,
        format!(
            "Fermeture de {} ; arrêt forcé après 5 secondes si nécessaire…",
            definition.name
        ),
        None,
        None,
    );
    force_close_application(definition)?;
    Ok(true)
}

#[cfg(windows)]
fn force_close_application(definition: &ApplicationDefinition) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    let installed = find_installed_application(definition)?
        .ok_or_else(|| format!("{} n’est plus installée.", definition.name))?;
    let script = r#"
$ErrorActionPreference = 'Stop'
$targetPath = $env:DOFUSCOMPANION_UPDATE_TARGET_EXE
function Get-TargetProcesses {
    @(Get-CimInstance -ClassName Win32_Process | Where-Object {
        $_.ExecutablePath -and [string]::Equals(
            $_.ExecutablePath,
            $targetPath,
            [System.StringComparison]::OrdinalIgnoreCase
        )
    })
}
$targets = @(Get-TargetProcesses)
foreach ($target in $targets) {
    try {
        $process = Get-Process -Id $target.ProcessId -ErrorAction Stop
        if ($process.MainWindowHandle -ne 0) { [void]$process.CloseMainWindow() }
    } catch { }
}
$deadline = [DateTime]::UtcNow.AddSeconds(5)
do {
    Start-Sleep -Milliseconds 250
    $targets = @(Get-TargetProcesses)
} while ($targets.Count -gt 0 -and [DateTime]::UtcNow -lt $deadline)
foreach ($target in $targets) {
    & taskkill.exe /PID $target.ProcessId /T /F | Out-Null
}
Start-Sleep -Milliseconds 500
if (@(Get-TargetProcesses).Count -gt 0) { exit 1 }
exit 0
"#;
    let output = std::process::Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            script,
        ])
        .env("DOFUSCOMPANION_UPDATE_TARGET_EXE", &installed.executable)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| format!("La fermeture de {} a échoué : {error}", definition.name))?;
    if !output.status.success() || application_is_running(definition)? {
        return Err(format!(
            "{} est encore ouverte après la fermeture forcée. Ferme-la manuellement puis réessaie.",
            definition.name
        ));
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn install_application(
    app: tauri::AppHandle,
    application_id: String,
    force_close_if_running: bool,
) -> Result<(), String> {
    let definition =
        find_application(&application_id).ok_or_else(|| "Application inconnue.".to_string())?;

    #[cfg(windows)]
    {
        install_application_windows(&app, definition, force_close_if_running).await
    }

    #[cfg(not(windows))]
    {
        let _ = (app, definition, force_close_if_running);
        Err("L’installation des applications est disponible uniquement sous Windows.".into())
    }
}

#[cfg(windows)]
async fn install_application_windows(
    app: &tauri::AppHandle,
    definition: &'static ApplicationDefinition,
    force_close_if_running: bool,
) -> Result<(), String> {
    let release = latest_release(app, definition).await?.ok_or_else(|| {
        "Aucune release compatible n’est publiée pour cette application.".to_string()
    })?;
    validate_release_url(definition, &release)?;

    let updating = if let Some(installed) = find_installed_application(definition)? {
        let installed_version = installed
            .version
            .as_deref()
            .and_then(parse_version)
            .ok_or_else(|| "La version installée ne peut pas être vérifiée.".to_string())?;
        let latest_version = parse_version(&release.version)
            .ok_or_else(|| "La version distante n’est pas valide.".to_string())?;
        if latest_version <= installed_version {
            return Err(
                "L’application est déjà à jour ; aucune rétrogradation ne sera installée.".into(),
            );
        }
        true
    } else {
        false
    };
    if updating && application_is_running(definition)? && !force_close_if_running {
        return Err("Ferme l’application avant de lancer sa mise à jour.".into());
    }

    let id = definition.id.to_string();
    emit_install_event(app, &id, "Téléchargement de l’installateur…", None, None);
    let progress_app = app.clone();
    let progress_id = id.clone();
    let mut downloaded = 0_u64;
    let bytes = release
        .download(
            move |chunk, total| {
                downloaded = downloaded.saturating_add(chunk as u64);
                emit_install_event(
                    &progress_app,
                    &progress_id,
                    "Téléchargement de l’installateur…",
                    Some(downloaded),
                    total,
                );
            },
            || {},
        )
        .await
        .map_err(|error| format!("Échec du téléchargement ou de la vérification : {error}"))?;
    release
        .verify(&bytes)
        .map_err(|error| format!("Signature de l’installateur invalide : {error}"))?;

    let installer_path = stage_installer(app, definition, &release.version, &bytes)?;
    let staged_bytes = std::fs::read(&installer_path.path).map_err(|error| error.to_string())?;
    release
        .verify(&staged_bytes)
        .map_err(|error| format!("La signature du fichier temporaire est invalide : {error}"))?;
    emit_install_event(
        app,
        &id,
        "Signature vérifiée ; attente des données communes…",
        None,
        None,
    );
    let lock = acquire_shared_update_lock(app, &id)?;
    let was_running = if updating {
        prepare_application_for_update(app, definition, force_close_if_running)?
    } else {
        false
    };
    emit_install_event(app, &id, "Installation de l’application…", None, None);

    use std::os::windows::process::CommandExt;
    let mut command = std::process::Command::new(&installer_path.path);
    command.arg("/S");
    if updating {
        command.arg("/UPDATE");
    }
    command.arg("/currentuser").creation_flags(CREATE_NO_WINDOW);
    let child = command
        .spawn()
        .map_err(|error| format!("L’installateur n’a pas pu démarrer : {error}"))?;
    let wait = tauri::async_runtime::spawn_blocking(move || {
        let mut child = child;
        child.wait().map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?;
    drop(lock);
    let status = wait?;
    if !status.success() {
        return Err(format!(
            "L’installateur s’est arrêté avec le code {status}."
        ));
    }
    if find_installed_application(definition)?.is_none() {
        return Err(
            "L’installateur a terminé, mais l’application n’apparaît pas dans Windows.".into(),
        );
    }

    if was_running {
        launch_application(definition.id.to_string())?;
    }

    emit_install_event(app, &id, "Installation terminée.", None, None);
    Ok(())
}

#[tauri::command]
pub(crate) fn launch_application(application_id: String) -> Result<(), String> {
    let definition =
        find_application(&application_id).ok_or_else(|| "Application inconnue.".to_string())?;

    #[cfg(windows)]
    {
        let installed = find_installed_application(definition)?
            .ok_or_else(|| "L’application n’est pas installée.".to_string())?;
        let mut command = std::process::Command::new(&installed.executable);
        command
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("L’application n’a pas pu démarrer : {error}"))
    }

    #[cfg(not(windows))]
    {
        let _ = definition;
        Err("L’ouverture des applications est disponible uniquement sous Windows.".into())
    }
}

#[cfg(windows)]
fn validate_release_url(
    definition: &ApplicationDefinition,
    release: &Update,
) -> Result<(), String> {
    let url = &release.download_url;
    let segments = url
        .path_segments()
        .ok_or_else(|| "URL d’installateur invalide.".to_string())?
        .collect::<Vec<_>>();
    let expected_tag = format!("v{}", release.version);
    let expected_asset = format!("{}_{}_x64-setup.exe", definition.name, release.version);
    if url.scheme() != "https"
        || url.host_str() != Some("github.com")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || segments.len() != 6
        || segments[0] != "jdtaccounts-create"
        || segments[1] != definition.repository
        || segments[2] != "releases"
        || segments[3] != "download"
        || segments[4] != expected_tag.as_str()
        || segments[5] != expected_asset.as_str()
    {
        return Err(
            "L’URL de l’installateur ne correspond pas au dépôt ou à la release attendue.".into(),
        );
    }
    Ok(())
}

#[cfg(windows)]
fn stage_installer(
    app: &tauri::AppHandle,
    definition: &ApplicationDefinition,
    version: &str,
    bytes: &[u8],
) -> Result<StagedInstaller, String> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    static STAGING_SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let cache_dir = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .join("application-installers");
    std::fs::create_dir_all(&cache_dir).map_err(|error| error.to_string())?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let sequence = STAGING_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = cache_dir.join(format!(
        "{}-{}-{}-{}.exe",
        definition.id,
        version,
        std::process::id(),
        sequence ^ nonce as u64
    ));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|error| error.to_string())?;
    file.write_all(bytes).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    Ok(StagedInstaller { path })
}

#[cfg(windows)]
fn find_installed_application(
    definition: &ApplicationDefinition,
) -> Result<Option<InstalledApplication>, String> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let root = RegKey::predef(hive);
        let uninstall =
            match root.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall") {
                Ok(key) => key,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.to_string()),
            };
        for subkey in uninstall.enum_keys() {
            let subkey = subkey.map_err(|error| error.to_string())?;
            let key = match uninstall.open_subkey(subkey) {
                Ok(key) => key,
                Err(_) => continue,
            };
            let display_name: String = key.get_value("DisplayName").unwrap_or_default();
            if display_name != definition.name {
                continue;
            }
            let version: Option<String> = key.get_value("DisplayVersion").ok();
            let icon: String = key.get_value("DisplayIcon").unwrap_or_default();
            let executable = display_icon_path(&icon)
                .filter(|path| path.is_file())
                .ok_or_else(|| {
                    format!(
                        "Le chemin de {} est absent de son entrée Windows.",
                        definition.name
                    )
                })?;
            return Ok(Some(InstalledApplication {
                version,
                executable,
            }));
        }
    }
    Ok(None)
}

#[cfg(windows)]
struct InstalledApplication {
    version: Option<String>,
    executable: PathBuf,
}

#[cfg(windows)]
fn display_icon_path(raw: &str) -> Option<PathBuf> {
    let raw = raw.trim();
    if let Some(quoted) = raw.strip_prefix('"') {
        let (path, _) = quoted.split_once('"')?;
        return Some(PathBuf::from(path));
    }
    if let Some((path, index)) = raw.rsplit_once(',') {
        if index.trim().parse::<i32>().is_ok() {
            return Some(PathBuf::from(path.trim()));
        }
    }
    Some(PathBuf::from(raw))
}

#[cfg(not(windows))]
struct InstalledApplication {
    version: Option<String>,
}

#[cfg(not(windows))]
fn find_installed_application(
    _definition: &ApplicationDefinition,
) -> Result<Option<InstalledApplication>, String> {
    Ok(None)
}

#[cfg(windows)]
fn acquire_shared_update_lock(
    app: &tauri::AppHandle,
    application_id: &str,
) -> Result<SharedSyncLockGuard, String> {
    use std::sync::atomic::{AtomicBool, Ordering};

    let data_dir = crate::dofus_companion_sync::shared_data_dir()?;
    std::fs::create_dir_all(&data_dir).map_err(|error| error.to_string())?;
    let path = data_dir.join("sync.lock");
    let started = Instant::now();
    loop {
        let now = now_millis()?;
        if let Some(lock) = read_shared_lock(&path)? {
            if shared_lock_is_fresh(&lock, now) {
                if started.elapsed() >= SHARED_LOCK_WAIT {
                    return Err("Une autre application utilise les données communes. Réessaie après la fin de son opération.".into());
                }
                emit_install_event(
                    app,
                    application_id,
                    "Attente de la fin de l’opération commune…",
                    None,
                    None,
                );
                std::thread::sleep(Duration::from_millis(500));
                continue;
            }
        }

        let identity = SharedSyncLock {
            app: "DofusCompanion".into(),
            pid: std::process::id(),
            started_at: now,
            heartbeat_at: now,
            phase: "app-update".into(),
        };
        write_shared_lock(&path, &identity)?;
        if read_shared_lock(&path)?.is_some_and(|lock| same_lock_owner(&lock, &identity)) {
            let stop = std::sync::Arc::new(AtomicBool::new(false));
            let heartbeat_path = path.clone();
            let heartbeat_identity = identity.clone();
            let heartbeat_stop = stop.clone();
            let heartbeat = std::thread::spawn(move || {
                while !heartbeat_stop.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_secs(1));
                    if heartbeat_stop.load(Ordering::Acquire) {
                        break;
                    }
                    if let Ok(Some(mut lock)) = read_shared_lock(&heartbeat_path) {
                        if same_lock_owner(&lock, &heartbeat_identity) {
                            if let Ok(now) = now_millis() {
                                lock.heartbeat_at = now;
                                let _ = write_shared_lock(&heartbeat_path, &lock);
                            }
                        }
                    }
                }
            });
            return Ok(SharedSyncLockGuard {
                path,
                identity,
                stop,
                heartbeat: Some(heartbeat),
            });
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(windows)]
fn now_millis() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .map_err(|error| error.to_string())
}

#[cfg(windows)]
fn read_shared_lock(path: &std::path::Path) -> Result<Option<SharedSyncLock>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| error.to_string())
}

#[cfg(windows)]
fn write_shared_lock(path: &std::path::Path, lock: &SharedSyncLock) -> Result<(), String> {
    use std::io::Write;

    let bytes = serde_json::to_vec(lock).map_err(|error| error.to_string())?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = std::fs::File::create(&temporary).map_err(|error| error.to_string())?;
    file.write_all(&bytes).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    drop(file);
    if path.exists() {
        std::fs::remove_file(path).map_err(|error| error.to_string())?;
    }
    std::fs::rename(temporary, path).map_err(|error| error.to_string())
}

#[cfg(windows)]
fn same_lock_owner(left: &SharedSyncLock, right: &SharedSyncLock) -> bool {
    left.app == right.app && left.pid == right.pid && left.started_at == right.started_at
}

#[cfg(windows)]
fn shared_lock_is_fresh(lock: &SharedSyncLock, now: u64) -> bool {
    is_process_running(lock.pid)
        && now.saturating_sub(lock.heartbeat_at) < SHARED_LOCK_STALE.as_millis() as u64
}

#[cfg(windows)]
fn is_process_running(pid: u32) -> bool {
    if pid == std::process::id() {
        return true;
    }
    unsafe {
        use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
        use windows_sys::Win32::System::Threading::{
            GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };

        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut exit_code = 0;
        let success = GetExitCodeProcess(handle, &mut exit_code);
        let _ = CloseHandle(handle);
        success != 0 && exit_code == STILL_ACTIVE as u32
    }
}
