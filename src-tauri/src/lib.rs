use tauri::{Emitter, Manager};
use base64::{
    engine::general_purpose::URL_SAFE_NO_PAD,
    Engine as _,
};

use rand::{
    distributions::Alphanumeric,
    Rng,
};

use reqwest::blocking::Client;

use serde::{
    Deserialize,
    Serialize,
};

use serde_json::{json, Value};

use sha2::{
    Digest,
    Sha256,
};

use std::{
    env,
    fs,
    fs::File,
    io::{
        BufRead,
        BufReader,
        Read,
        Write,
    },
    net::{
        TcpListener,
        TcpStream,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{Child, Command, Stdio},
    sync::{
        Mutex,
        OnceLock,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use url::Url;

use zip::ZipArchive;


// ============================================================
// ALPHACLIENT
// ============================================================

const ALPHACLIENT_VERSION: &str = "0.3.81";

// Set this environment variable on the machine/build that distributes the launcher
// to enable the live AlphaClient release manifest. If it is not configured,
// the launcher safely continues with the installed client version.
const ALPHACLIENT_UPDATE_MANIFEST_ENV: &str = "ALPHACLIENT_UPDATE_MANIFEST_URL";

const ALPHACLIENT_VERSION_FILE: &str = "alpha-client-version.json";
const ALPHACLIENT_UPDATE_ZIP_NAME: &str = "alphaclient-update.jar";
const ALPHACLIENT_GITHUB_RELEASE_URL: &str = "https://api.github.com/repos/MsAlexTsuki/AlphaClient/releases/tags/Release";
const ALPHACLIENT_OFFICIAL_MOD_JAR_NAME: &str = "AlphaClient.jar";
const ALPHACLIENT_BOOTSTRAP_JAR_NAME: &str = "AlphaBootstrap.jar";
const ALPHACLIENT_BOOTSTRAP_RESOURCE_PATH: &str =
    "META-INF/alphaclient/AlphaBootstrap.jar";
const ALPHACLIENT_BOOTSTRAP_TWEAKER_CLASS: &str = "org.spongepowered.asm.launch.AlphasBootStrapTweaker";
const ALPHACLIENT_COREMOD_CLASS: &str = "com.alpharip.staffmod.pvp.LegacyPvpCorePlugin";

const RECORDING_STUDIO_RELEASES_URL: &str = "https://api.github.com/repos/MsAlexTsuki/AlphaClient/releases?per_page=100";
const RECORDING_STUDIO_ASSET_PREFIX: &str = "AlphaRecordingStudio-";
const RECORDING_STUDIO_JAR_NAME: &str = "AlphaRecordingStudio.jar";
const RECORDING_STUDIO_MOD_ID: &str = "alpharecordingstudio";
const ALPHACLIENT_0_3_81_SHA256: &str = "fb2451cb5ce671a6f5b2f5229374ff1df02f0164eef83367d692f74cbb97fec2";

const MINECRAFT_VERSION: &str = "1.8.9";

const FORGE_VERSION: &str = "11.15.1.2318";

// OptiFine is fetched directly from the official OptiFine website for each user.
const OPTIFINE_FILE_NAME: &str = "OptiFine_1.8.9_HD_U_M5.jar";
const OPTIFINE_DOWNLOAD_PAGE_URL: &str = "https://optifine.net/adloadx?f=OptiFine_1.8.9_HD_U_M5.jar";

const FORGE_INSTALLER_NAME: &str =
    "forge-1.8.9-11.15.1.2318-1.8.9-installer.jar";

const FORGE_INSTALLER_URL: &str =
    "https://maven.minecraftforge.net/net/minecraftforge/forge/1.8.9-11.15.1.2318-1.8.9/forge-1.8.9-11.15.1.2318-1.8.9-installer.jar";

const FORGE_VERSION_NAME: &str =
    "1.8.9-forge1.8.9-11.15.1.2318-1.8.9";

const FORGE_UNIVERSAL_JAR_NAME: &str =
    "forge-1.8.9-11.15.1.2318-1.8.9.jar";

// The installer archive stores the universal JAR with the "-universal" suffix.
// The extracted library must keep FORGE_UNIVERSAL_JAR_NAME for Minecraft's classpath.
const FORGE_INSTALLER_UNIVERSAL_JAR_NAME: &str =
    "forge-1.8.9-11.15.1.2318-1.8.9-universal.jar";

const VERSION_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";


// ============================================================
// MICROSOFT AUTHENTICATION
// ============================================================

const MICROSOFT_CLIENT_ID: &str =
    "06539d90-3301-4053-bb4d-409096727f7b";

const MICROSOFT_AUTHORIZE_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize";

const MICROSOFT_TOKEN_URL: &str =
    "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";

const MICROSOFT_USERINFO_URL: &str =
    "https://graph.microsoft.com/oidc/userinfo";

const MICROSOFT_SCOPES: &str =
    "XboxLive.signin openid profile email offline_access";


// ============================================================
// XBOX LIVE / XSTS
// ============================================================

const XBOX_LIVE_AUTH_URL: &str =
    "https://user.auth.xboxlive.com/user/authenticate";

const XSTS_AUTH_URL: &str =
    "https://xsts.auth.xboxlive.com/xsts/authorize";

const XBOX_SANDBOX: &str =
    "RETAIL";


// ============================================================
// MINECRAFT SERVICES
// ============================================================

const MINECRAFT_LOGIN_WITH_XBOX_URL: &str =
    "https://api.minecraftservices.com/authentication/login_with_xbox";

const MINECRAFT_ENTITLEMENTS_URL: &str =
    "https://api.minecraftservices.com/entitlements/mcstore";

const MINECRAFT_PROFILE_URL: &str =
    "https://api.minecraftservices.com/minecraft/profile";


// ============================================================
// GLOBAL AUTH STATE
// ============================================================

#[derive(Clone, Debug, Serialize, Deserialize)]
struct MicrosoftAccount {
    name: String,
    email: String,
    #[serde(default)]
    uuid: String,
}

#[derive(Debug, Deserialize)]
struct AccountSwitchRequest {
    secret: String,
    email: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct AlphaAccountSession {
    access_token: String,
    expires_at: u64,
    user_id: String,
    email: Option<String>,
    alpha_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AlphaSessionBridgeRequest {
    secret: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountSwitchResponse {
    name: String,
    email: String,
    uuid: String,
    access_token: String,
}

#[derive(Clone)]
struct MicrosoftAuthSnapshot {
    account: Option<MicrosoftAccount>,
    microsoft_access_token: Option<String>,
    microsoft_refresh_token: Option<String>,
    xbox_live_token: Option<String>,
    xsts_token: Option<String>,
    xbox_user_hash: Option<String>,
    minecraft_access_token: Option<String>,
    minecraft_uuid: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct InstalledAlphaClientVersion {
    version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AlphaClientReleaseManifest {
    version: String,
    download_url: String,
    sha256: String,
    #[serde(default)]
    changelog: String,
}

#[derive(Clone, Debug, Serialize)]
struct AlphaClientUpdateInfo {
    current_version: String,
    latest_version: String,
    update_available: bool,
    update_configured: bool,
    changelog: String,
}

#[derive(Clone, Debug)]
struct RecordingStudioReleaseAsset {
    version: String,
    download_url: String,
    sha256: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RecordingStudioStatus {
    installed: bool,
    enabled: bool,
    installed_version: Option<String>,
    latest_version: Option<String>,
    release_available: bool,
    update_available: bool,
}


static ALPHA_ACCOUNT_SESSION: OnceLock<
    Mutex<Option<AlphaAccountSession>>
> = OnceLock::new();

fn alpha_account_session_state() -> &'static Mutex<Option<AlphaAccountSession>> {
    ALPHA_ACCOUNT_SESSION.get_or_init(|| Mutex::new(None))
}

#[tauri::command]
fn set_alphaclient_auth_session(
    alpha_account_session: Option<AlphaAccountSession>,
) -> Result<(), String> {
    *alpha_account_session_state().lock()
        .map_err(|_| "Could not update AlphaClient authentication state.".to_string())? =
        alpha_account_session;
    Ok(())
}

static MICROSOFT_ACCOUNT: OnceLock<
    Mutex<Option<MicrosoftAccount>>
> = OnceLock::new();

static MICROSOFT_ACCESS_TOKEN: OnceLock<
    Mutex<Option<String>>
> = OnceLock::new();

static MICROSOFT_REFRESH_TOKEN: OnceLock<
    Mutex<Option<String>>
> = OnceLock::new();

static XBOX_LIVE_TOKEN: OnceLock<
    Mutex<Option<String>>
> = OnceLock::new();

static XSTS_TOKEN: OnceLock<
    Mutex<Option<String>>
> = OnceLock::new();

static XBOX_USER_HASH: OnceLock<
    Mutex<Option<String>>
> = OnceLock::new();

static MINECRAFT_ACCESS_TOKEN: OnceLock<
    Mutex<Option<String>>
> = OnceLock::new();

static MINECRAFT_UUID: OnceLock<
    Mutex<Option<String>>
> = OnceLock::new();

// Keep the child handles for Minecraft processes started by this launcher.
// Polling Child::try_wait lets us release the account lock when the game exits.
static MINECRAFT_PROCESSES: OnceLock<
    Mutex<Vec<Child>>
> = OnceLock::new();

#[derive(Clone, Debug, Serialize)]
struct MinecraftLogEvent {
    timestamp: u128,
    stream: String,
    message: String,
}

fn stream_minecraft_output<R: Read + Send + 'static>(
    reader: R,
    app: tauri::AppHandle,
    stream: &'static str,
) {
    std::thread::spawn(move || {
        for line in BufReader::new(reader).lines() {
            match line {
                Ok(message) => {
                    let timestamp = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis();
                    let _ = app.emit(
                        "alpha-nexus-log",
                        MinecraftLogEvent {
                            timestamp,
                            stream: stream.to_string(),
                            message,
                        },
                    );
                }
                Err(error) => {
                    let timestamp = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis();
                    let _ = app.emit(
                        "alpha-nexus-log",
                        MinecraftLogEvent {
                            timestamp,
                            stream: stream.to_string(),
                            message: format!("Could not read Minecraft {}: {}", stream, error),
                        },
                    );
                    break;
                }
            }
        }
    });
}


fn minecraft_processes_state()
    -> &'static Mutex<Vec<Child>>
{
    MINECRAFT_PROCESSES.get_or_init(|| {
        Mutex::new(Vec::new())
    })
}


fn track_minecraft_process(
    child: Child
) -> Result<(), String>
{
    minecraft_processes_state()
        .lock()
        .map_err(|_| {
            "Could not access Minecraft process state.".to_string()
        })?
        .push(child);

    Ok(())
}


fn minecraft_process_is_running()
    -> bool
{
    let mut processes =
        match minecraft_processes_state().lock() {
            Ok(processes) => processes,
            Err(_) => {
                // Fail closed: if state cannot be checked, don't allow logout.
                return true;
            }
        };

    let mut index = 0;
    let mut running = false;

    while index < processes.len() {
        // End the mutable Child borrow before removing an exited process.
        let status = processes[index].try_wait();

        match status {
            Ok(Some(_)) => {
                processes.swap_remove(index);
            }
            Ok(None) => {
                running = true;
                index += 1;
            }
            Err(_) => {
                // Treat an uncheckable process as active to protect the session.
                running = true;
                index += 1;
            }
        }
    }

    running
}


fn minecraft_running_error() -> String
{
    "You cannot sign out or switch accounts while Minecraft is running. Please close Minecraft first.".to_string()
}


fn microsoft_account_state()
    -> &'static Mutex<Option<MicrosoftAccount>>
{
    MICROSOFT_ACCOUNT.get_or_init(|| {
        Mutex::new(None)
    })
}


fn microsoft_access_token_state()
    -> &'static Mutex<Option<String>>
{
    MICROSOFT_ACCESS_TOKEN.get_or_init(|| {
        Mutex::new(None)
    })
}


fn microsoft_refresh_token_state()
    -> &'static Mutex<Option<String>>
{
    MICROSOFT_REFRESH_TOKEN.get_or_init(|| {
        Mutex::new(None)
    })
}


fn xbox_live_token_state()
    -> &'static Mutex<Option<String>>
{
    XBOX_LIVE_TOKEN.get_or_init(|| {
        Mutex::new(None)
    })
}


fn xsts_token_state()
    -> &'static Mutex<Option<String>>
{
    XSTS_TOKEN.get_or_init(|| {
        Mutex::new(None)
    })
}


fn xbox_user_hash_state()
    -> &'static Mutex<Option<String>>
{
    XBOX_USER_HASH.get_or_init(|| {
        Mutex::new(None)
    })
}


fn minecraft_access_token_state()
    -> &'static Mutex<Option<String>>
{
    MINECRAFT_ACCESS_TOKEN.get_or_init(|| {
        Mutex::new(None)
    })
}


fn minecraft_uuid_state()
    -> &'static Mutex<Option<String>>
{
    MINECRAFT_UUID.get_or_init(|| {
        Mutex::new(None)
    })
}


// ============================================================
// MICROSOFT AUTH TYPES
// ============================================================

#[derive(Debug, Deserialize)]
struct MicrosoftTokenResponse {
    access_token: String,

    #[serde(default)]
    refresh_token: Option<String>,

    #[serde(default)]
    id_token: Option<String>,

    #[serde(default)]
    token_type: Option<String>,

    #[serde(default)]
    expires_in: Option<u64>,
}


#[derive(Debug, Deserialize)]
struct MicrosoftUserInfo {
    #[serde(default)]
    name: Option<String>,

    #[serde(default)]
    email: Option<String>,

    #[serde(default)]
    preferred_username: Option<String>,

    #[serde(default)]
    sub: Option<String>,

    // PKCE/OIDC nonce.
    #[serde(default)]
    nonce: Option<String>,
}


// ============================================================
// XBOX LIVE TYPES
// ============================================================

#[derive(Debug, Deserialize)]
struct XboxLiveTokenResponse {
    #[serde(rename = "Token")]
    token: String,

    #[serde(rename = "DisplayClaims")]
    display_claims: XboxDisplayClaims,
}


#[derive(Debug, Deserialize)]
struct XboxDisplayClaims {
    #[serde(rename = "xui")]
    xui: Vec<XboxUserInfoClaim>,
}


#[derive(Debug, Deserialize)]
struct XboxUserInfoClaim {
    #[serde(rename = "uhs")]
    user_hash: String,
}


#[derive(Debug, Deserialize)]
struct XstsTokenResponse {
    #[serde(rename = "Token")]
    token: String,

    #[serde(rename = "DisplayClaims")]
    display_claims: XboxDisplayClaims,
}


// ============================================================
// MINECRAFT SERVICES TYPES
// ============================================================

#[derive(Debug, Deserialize)]
struct MinecraftLoginResponse {
    access_token: String,

    #[serde(default)]
    expires_in: Option<u64>,

    #[serde(default)]
    token_type: Option<String>,
}


#[derive(Debug, Deserialize)]
struct MinecraftProfile {
    id: String,
    name: String,
}


#[derive(Debug, Deserialize)]
struct MinecraftEntitlements {
    #[serde(default)]
    items: Vec<MinecraftEntitlement>,
}


#[derive(Debug, Deserialize)]
struct MinecraftEntitlement {
    #[serde(default)]
    name: Option<String>,
}


// ============================================================
// CLEAR AUTH STATE
// ============================================================

fn clear_microsoft_auth_state() {
    if let Ok(mut value) = microsoft_account_state().lock() { *value = None; }
    if let Ok(mut value) = microsoft_access_token_state().lock() { *value = None; }
    if let Ok(mut value) = microsoft_refresh_token_state().lock() { *value = None; }
    if let Ok(mut value) = xbox_live_token_state().lock() { *value = None; }
    if let Ok(mut value) = xsts_token_state().lock() { *value = None; }
    if let Ok(mut value) = xbox_user_hash_state().lock() { *value = None; }
    if let Ok(mut value) = minecraft_access_token_state().lock() { *value = None; }
    if let Ok(mut value) = minecraft_uuid_state().lock() { *value = None; }
}

fn capture_microsoft_auth_state() -> MicrosoftAuthSnapshot {
    MicrosoftAuthSnapshot {
        account: microsoft_account_state().lock().ok().and_then(|value| value.clone()),
        microsoft_access_token: microsoft_access_token_state().lock().ok().and_then(|value| value.clone()),
        microsoft_refresh_token: microsoft_refresh_token_state().lock().ok().and_then(|value| value.clone()),
        xbox_live_token: xbox_live_token_state().lock().ok().and_then(|value| value.clone()),
        xsts_token: xsts_token_state().lock().ok().and_then(|value| value.clone()),
        xbox_user_hash: xbox_user_hash_state().lock().ok().and_then(|value| value.clone()),
        minecraft_access_token: minecraft_access_token_state().lock().ok().and_then(|value| value.clone()),
        minecraft_uuid: minecraft_uuid_state().lock().ok().and_then(|value| value.clone()),
    }
}

fn restore_microsoft_auth_state(snapshot: MicrosoftAuthSnapshot) {
    if let Ok(mut value) = microsoft_account_state().lock() { *value = snapshot.account; }
    if let Ok(mut value) = microsoft_access_token_state().lock() { *value = snapshot.microsoft_access_token; }
    if let Ok(mut value) = microsoft_refresh_token_state().lock() { *value = snapshot.microsoft_refresh_token; }
    if let Ok(mut value) = xbox_live_token_state().lock() { *value = snapshot.xbox_live_token; }
    if let Ok(mut value) = xsts_token_state().lock() { *value = snapshot.xsts_token; }
    if let Ok(mut value) = xbox_user_hash_state().lock() { *value = snapshot.xbox_user_hash; }
    if let Ok(mut value) = minecraft_access_token_state().lock() { *value = snapshot.minecraft_access_token; }
    if let Ok(mut value) = minecraft_uuid_state().lock() { *value = snapshot.minecraft_uuid; }
}


// ============================================================
// TAURI COMMANDS - MICROSOFT
// ============================================================

#[tauri::command]
async fn start_microsoft_login(login_hint: Option<String>)
    -> Result<MicrosoftAccount, String>
{
    if minecraft_process_is_running() {
        return Err(minecraft_running_error());
    }

    tauri::async_runtime::spawn_blocking(
        move || perform_microsoft_login(login_hint, false)
    )
    .await
    .map_err(|error| {
        format!(
            "Microsoft login task failed: {}",
            error
        )
    })?
}


#[tauri::command]
fn logout_microsoft()
    -> Result<(), String>
{
    if minecraft_process_is_running() {
        return Err(minecraft_running_error());
    }

    clear_microsoft_auth_state();
    delete_microsoft_credentials();
    Ok(())
}


#[tauri::command]
fn get_minecraft_process_status()
    -> bool
{
    minecraft_process_is_running()
}


#[tauri::command]
fn get_microsoft_account()
    -> Option<MicrosoftAccount>
{
    microsoft_account_state()
        .lock()
        .ok()
        .and_then(|account| {
            account.clone()
        })
}


#[derive(Serialize, Deserialize)]
struct PersistedMicrosoftSession {
    refresh_token: String,
    account: MicrosoftAccount,
}

fn microsoft_credential_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new("com.alphaclient.launcher", "microsoft-session")
        .map_err(|error| format!("Could not access the system credential store: {}", error))
}

fn save_microsoft_credentials(refresh_token: &str, account: &MicrosoftAccount) -> Result<(), String> {
    let session = PersistedMicrosoftSession {
        refresh_token: refresh_token.to_string(),
        account: account.clone(),
    };
    let serialized = serde_json::to_string(&session)
        .map_err(|error| format!("Could not serialize the Microsoft session: {}", error))?;
    microsoft_credential_entry()?
        .set_password(&serialized)
        .map_err(|error| format!("Could not securely save the Microsoft session: {}", error))
}

fn load_microsoft_credentials() -> Result<Option<(String, MicrosoftAccount)>, String> {
    let serialized = match microsoft_credential_entry()?.get_password() {
        Ok(value) => value,
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(error) => return Err(format!("Could not read the saved Microsoft session: {}", error)),
    };
    let session = serde_json::from_str::<PersistedMicrosoftSession>(&serialized)
        .map_err(|error| format!("The saved Microsoft session is invalid: {}", error))?;
    Ok(Some((session.refresh_token, session.account)))
}

fn delete_microsoft_credentials() {
    let _ = microsoft_credential_entry()
        .and_then(|entry| entry.delete_credential().map_err(|error| error.to_string()));
}

fn refresh_microsoft_access_token(refresh_token: &str) -> Result<MicrosoftTokenResponse, String> {
    let client = http_client()?;
    let response = client
        .post(MICROSOFT_TOKEN_URL)
        .form(&[
            ("client_id", MICROSOFT_CLIENT_ID),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("scope", MICROSOFT_SCOPES),
        ])
        .send()
        .map_err(|error| format!("Microsoft session refresh request failed: {}", error))?;

    let status = response.status();
    if !status.is_success() {
        let body = response.text().unwrap_or_else(|_| "Unknown Microsoft session refresh error.".to_string());
        return Err(format!("Microsoft session refresh failed ({}): {}", status, body));
    }

    response.json::<MicrosoftTokenResponse>()
        .map_err(|error| format!("Could not parse Microsoft session refresh response: {}", error))
}

fn restore_microsoft_session_internal() -> Result<Option<MicrosoftAccount>, String> {
    let Some((saved_refresh_token, saved_account)) = load_microsoft_credentials()? else {
        return Ok(None);
    };

    let token_response = match refresh_microsoft_access_token(&saved_refresh_token) {
        Ok(response) => response,
        Err(error) => {
            if error.contains("invalid_grant") || error.contains("AADSTS700082") || error.contains("AADSTS700084") {
                delete_microsoft_credentials();
            }
            return Err(error);
        }
    };

    let refresh_token = token_response.refresh_token.as_deref().unwrap_or(&saved_refresh_token);
    let xbox_response = authenticate_xbox_live(&token_response.access_token)?;
    let user_hash = xbox_response.display_claims.xui.first()
        .map(|claim| claim.user_hash.clone())
        .ok_or_else(|| "Xbox Live did not return a user hash while restoring the session.".to_string())?;
    let xsts_response = authenticate_xsts(&xbox_response.token)?;
    let minecraft_login = authenticate_minecraft_services(&user_hash, &xsts_response.token)?;
    verify_minecraft_entitlement(&minecraft_login.access_token)?;
    let profile = get_minecraft_profile(&minecraft_login.access_token)?;

    let account = MicrosoftAccount {
        name: profile.name,
        email: saved_account.email,
        uuid: profile.id,
    };

    save_microsoft_credentials(refresh_token, &account)?;

    if let Ok(mut value) = microsoft_account_state().lock() { *value = Some(account.clone()); }
    if let Ok(mut value) = microsoft_access_token_state().lock() { *value = Some(token_response.access_token); }
    if let Ok(mut value) = microsoft_refresh_token_state().lock() { *value = Some(refresh_token.to_string()); }
    if let Ok(mut value) = xbox_live_token_state().lock() { *value = Some(xbox_response.token); }
    if let Ok(mut value) = xsts_token_state().lock() { *value = Some(xsts_response.token); }
    if let Ok(mut value) = xbox_user_hash_state().lock() { *value = Some(user_hash); }
    if let Ok(mut value) = minecraft_access_token_state().lock() { *value = Some(minecraft_login.access_token); }
    if let Ok(mut value) = minecraft_uuid_state().lock() { *value = Some(account.uuid.clone()); }
    Ok(Some(account))
}

#[tauri::command]
async fn restore_microsoft_session() -> Result<Option<MicrosoftAccount>, String> {
    tauri::async_runtime::spawn_blocking(restore_microsoft_session_internal)
        .await
        .map_err(|error| format!("Microsoft session restore task failed: {}", error))?
}


// ============================================================
// LOCAL ACCOUNT-SWITCH BRIDGE
// ============================================================

fn create_account_switch_listener() -> Result<(TcpListener, u16, String), String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|error| format!("Could not start the local account-switch bridge: {}", error))?;
    listener.set_nonblocking(true)
        .map_err(|error| format!("Could not configure the local account-switch bridge: {}", error))?;
    let port = listener.local_addr()
        .map_err(|error| format!("Could not read the local account-switch port: {}", error))?
        .port();
    Ok((listener, port, random_string(64)))
}

fn serve_account_switch_requests(listener: TcpListener, secret: String) {
    while minecraft_process_is_running() {
        match listener.accept() {
            Ok((stream, _)) => handle_account_switch_connection(stream, &secret),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(_) => break,
        }
    }
}

fn handle_account_switch_connection(mut stream: TcpStream, secret: &str) {
    let result = (|| -> Result<String, String> {
        stream.set_read_timeout(Some(Duration::from_secs(15)))
            .map_err(|error| format!("Could not configure the account bridge request: {}", error))?;
        let cloned = stream.try_clone()
            .map_err(|error| format!("Could not read the account bridge request: {}", error))?;
        let mut reader = BufReader::new(cloned);

        let mut request_line = String::new();
        reader.read_line(&mut request_line)
            .map_err(|error| format!("Could not read the account bridge request: {}", error))?;
        let is_alpha_session_request = request_line.starts_with("POST /alpha-session ");
        let is_account_switch_request = request_line.starts_with("POST /switch-account ");
        if !is_alpha_session_request && !is_account_switch_request {
            return Err("Unsupported account bridge request.".to_string());
        }

        let mut content_length = None;
        let mut header_bytes = request_line.len();
        loop {
            let mut header = String::new();
            let count = reader.read_line(&mut header)
                .map_err(|error| format!("Could not read account bridge headers: {}", error))?;
            header_bytes += count;
            if header_bytes > 8192 {
                return Err("Account bridge request headers are too large.".to_string());
            }
            if count == 0 || header == "\r\n" || header == "\n" {
                break;
            }
            if let Some((name, value)) = header.split_once(':') {
                if name.trim().eq_ignore_ascii_case("content-length") {
                    content_length = value.trim().parse::<usize>().ok();
                }
            }
        }

        let length = content_length.ok_or_else(|| "Account bridge request is missing its content length.".to_string())?;
        if length == 0 || length > 4096 {
            return Err("Account bridge request body has an invalid size.".to_string());
        }
        let mut body = vec![0u8; length];
        reader.read_exact(&mut body)
            .map_err(|error| format!("Could not read account bridge request body: {}", error))?;

        if is_alpha_session_request {
            let request: AlphaSessionBridgeRequest = serde_json::from_slice(&body)
                .map_err(|_| "Alpha Account session request was not valid JSON.".to_string())?;
            if request.secret != secret {
                return Err("The Alpha Account session request was not authorized.".to_string());
            }
            let session = alpha_account_session_state().lock()
                .map_err(|_| "Could not access Alpha Account authentication state.".to_string())?
                .clone();
            return serde_json::to_string(&session)
                .map_err(|error| format!("Could not serialize the Alpha Account session: {}", error));
        }

        let request: AccountSwitchRequest = serde_json::from_slice(&body)
            .map_err(|_| "Account-switch request was not valid JSON.".to_string())?;
        if request.secret != secret {
            return Err("The account-switch request was not authorized.".to_string());
        }
        let email = request.email.trim();
        if email.is_empty() || email.len() > 320 {
            return Err("Select a valid saved Microsoft account.".to_string());
        }
        let account = perform_microsoft_login(Some(email.to_string()), true)?;
        let access_token = minecraft_access_token_state().lock()
            .map_err(|_| "Could not access the new Minecraft session.".to_string())?
            .clone()
            .ok_or_else(|| "Microsoft authentication did not return a Minecraft session token.".to_string())?;
        let response = AccountSwitchResponse {
            name: account.name,
            email: account.email,
            uuid: account.uuid,
            access_token,
        };
        serde_json::to_string(&response)
            .map_err(|error| format!("Could not serialize the account-switch response: {}", error))
    })();

    let (status, response_body) = match result {
        Ok(response_body) => ("200 OK", response_body),
        Err(error) => ("400 Bad Request", serde_json::json!({ "error": error }).to_string()),
    };
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
        status,
        response_body.as_bytes().len(),
        response_body
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

// ============================================================
// MICROSOFT LOGIN
// ============================================================

fn perform_microsoft_login(
    login_hint: Option<String>,
    allow_minecraft_running: bool
) -> Result<MicrosoftAccount, String> {
    if !allow_minecraft_running && minecraft_process_is_running() {
        return Err(minecraft_running_error());
    }

    let previous_state = capture_microsoft_auth_state();
    match perform_microsoft_login_inner(login_hint) {
        Ok(account) => Ok(account),
        Err(error) => {
            restore_microsoft_auth_state(previous_state);
            Err(error)
        }
    }
}

fn perform_microsoft_login_inner(login_hint: Option<String>)
    -> Result<MicrosoftAccount, String>
{
    clear_microsoft_auth_state();

    // --------------------------------------------------------
    // Start localhost callback server
    // --------------------------------------------------------

    let listener =
        TcpListener::bind(
            "127.0.0.1:0"
        )
        .map_err(|error| {
            format!(
                "Could not start Microsoft login callback: {}",
                error
            )
        })?;

    let local_address =
        listener
            .local_addr()
            .map_err(|error| {
                format!(
                    "Could not determine login callback port: {}",
                    error
                )
            })?;

    let port =
        local_address.port();

    let redirect_uri =
        format!(
            "http://localhost:{}",
            port
        );

    // --------------------------------------------------------
    // PKCE + STATE + NONCE
    // --------------------------------------------------------

    let state =
        random_string(32);

    let nonce =
        random_string(32);

    let code_verifier =
        random_string(64);

    let code_challenge =
        create_code_challenge(
            &code_verifier
        );

    // --------------------------------------------------------
    // Build Microsoft authorization URL
    // --------------------------------------------------------

    let mut authorization_url =
        Url::parse(
            MICROSOFT_AUTHORIZE_URL
        )
        .map_err(|error| {
            format!(
                "Invalid Microsoft authorization URL: {}",
                error
            )
        })?;

    authorization_url
        .query_pairs_mut()
        .append_pair(
            "client_id",
            MICROSOFT_CLIENT_ID
        )
        .append_pair(
            "response_type",
            "code"
        )
        .append_pair(
            "redirect_uri",
            redirect_uri.as_str()
        )
        .append_pair(
            "response_mode",
            "query"
        )
        .append_pair(
            "scope",
            MICROSOFT_SCOPES
        )
        .append_pair(
            "state",
            state.as_str()
        )
        .append_pair(
            "nonce",
            nonce.as_str()
        )
        .append_pair(
            "code_challenge",
            code_challenge.as_str()
        )
        .append_pair(
            "code_challenge_method",
            "S256"
        );

    if let Some(email) = login_hint.as_deref().map(str::trim).filter(|email| !email.is_empty()) {
        authorization_url.query_pairs_mut()
            .append_pair("prompt", "login")
            .append_pair("login_hint", email);
    } else {
        authorization_url.query_pairs_mut()
            .append_pair("prompt", "select_account");
    }

    // --------------------------------------------------------
    // Open browser
    // --------------------------------------------------------

    open_browser(
        authorization_url.as_str()
    )?;

    // --------------------------------------------------------
    // Wait for Microsoft callback
    // --------------------------------------------------------

    let (mut stream, _) =
        listener
            .accept()
            .map_err(|error| {
                format!(
                    "Could not receive Microsoft login callback: {}",
                    error
                )
            })?;

    // --------------------------------------------------------
    // Read callback
    // --------------------------------------------------------

    let callback_url =
        match read_callback_request(
            &mut stream
        ) {
            Ok(url) => url,

            Err(error) => {
                let _ =
                    send_callback_response(
                        &mut stream,
                        false,
                        Some(&error)
                    );

                return Err(error);
            }
        };

    // --------------------------------------------------------
    // Read callback parameters
    // --------------------------------------------------------

    let mut callback_state:
        Option<String> = None;

    let mut callback_error:
        Option<String> = None;

    let mut callback_error_description:
        Option<String> = None;

    let mut authorization_code:
        Option<String> = None;

    for (key, value) in
        callback_url.query_pairs()
    {
        let key =
            key.as_ref();

        let value =
            value.into_owned();

        match key {
            "state" => {
                callback_state =
                    Some(value);
            }

            "error" => {
                callback_error =
                    Some(value);
            }

            "error_description" => {
                callback_error_description =
                    Some(value);
            }

            "code" => {
                authorization_code =
                    Some(value);
            }

            _ => {}
        }
    }

    // --------------------------------------------------------
    // Validate state
    // --------------------------------------------------------

    if callback_state.as_deref()
        != Some(state.as_str())
    {
        let error =
            "Microsoft login state validation failed."
                .to_string();

        let _ =
            send_callback_response(
                &mut stream,
                false,
                Some(&error)
            );

        return Err(error);
    }

    // --------------------------------------------------------
    // Check OAuth error
    // --------------------------------------------------------

    if let Some(error_code) =
        callback_error
    {
        let description =
            callback_error_description
                .unwrap_or_else(|| {
                    "Microsoft login was cancelled."
                        .to_string()
                });

        let error =
            format!(
                "{}: {}",
                error_code,
                description
            );

        let _ =
            send_callback_response(
                &mut stream,
                false,
                Some(&error)
            );

        return Err(error);
    }

    // --------------------------------------------------------
    // Authorization code
    // --------------------------------------------------------

    let authorization_code =
        match authorization_code {
            Some(code) => code,

            None => {
                let error =
                    "Microsoft did not return an authorization code."
                        .to_string();

                let _ =
                    send_callback_response(
                        &mut stream,
                        false,
                        Some(&error)
                    );

                return Err(error);
            }
        };

    // --------------------------------------------------------
    // Complete authentication chain
    // --------------------------------------------------------

    let mut refresh_token_to_persist: Option<String> = None;

    let login_result:
        Result<MicrosoftAccount, String> =
        (|| {

            // ------------------------------------------------
            // Exchange authorization code using PKCE
            // ------------------------------------------------

            let token_response =
                exchange_authorization_code(
                    &authorization_code,
                    &redirect_uri,
                    &code_verifier
                )?;

            refresh_token_to_persist = token_response.refresh_token.clone();

            // ------------------------------------------------
            // Store Microsoft access token
            // ------------------------------------------------

            if let Ok(
                mut access_token
            ) =
                microsoft_access_token_state().lock()
            {
                *access_token =
                    Some(
                        token_response
                            .access_token
                            .clone()
                    );
            }

            // ------------------------------------------------
            // Store Microsoft refresh token
            // ------------------------------------------------

            if let Some(refresh_token) =
                token_response.refresh_token.clone()
            {
                if let Ok(
                    mut stored_refresh_token
                ) =
                    microsoft_refresh_token_state().lock()
                {
                    *stored_refresh_token =
                        Some(refresh_token);
                }
            }

            // ------------------------------------------------
            // Microsoft ID token
            // ------------------------------------------------

            let id_token =
                token_response
                    .id_token
                    .as_deref()
                    .ok_or_else(|| {
                        "Microsoft did not return an ID token. Make sure the 'openid' scope is enabled."
                            .to_string()
                    })?;

            // ------------------------------------------------
            // Validate OIDC nonce
            // ------------------------------------------------

            let microsoft_info =
                get_microsoft_user_info_from_id_token(
                    id_token,
                    &nonce
                )?;

            // ------------------------------------------------
            // Xbox Live
            // ------------------------------------------------

            let xbox_response =
                authenticate_xbox_live(
                    &token_response.access_token
                )?;

            if let Ok(
                mut stored_xbox_token
            ) =
                xbox_live_token_state().lock()
            {
                *stored_xbox_token =
                    Some(
                        xbox_response.token.clone()
                    );
            }

            // ------------------------------------------------
            // Xbox User Hash
            // ------------------------------------------------

            let user_hash =
                xbox_response
                    .display_claims
                    .xui
                    .first()
                    .map(|claim| {
                        claim.user_hash.clone()
                    })
                    .ok_or_else(|| {
                        "Xbox Live did not return a user hash."
                            .to_string()
                    })?;

            if let Ok(
                mut stored_user_hash
            ) =
                xbox_user_hash_state().lock()
            {
                *stored_user_hash =
                    Some(
                        user_hash.clone()
                    );
            }

            // ------------------------------------------------
            // XSTS
            // ------------------------------------------------

            let xsts_response =
                authenticate_xsts(
                    &xbox_response.token
                )?;

            if let Ok(
                mut stored_xsts_token
            ) =
                xsts_token_state().lock()
            {
                *stored_xsts_token =
                    Some(
                        xsts_response.token.clone()
                    );
            }

            // ------------------------------------------------
            // Minecraft Services
            // ------------------------------------------------

            let minecraft_login =
                authenticate_minecraft_services(
                    &user_hash,
                    &xsts_response.token
                )?;

            if let Ok(
                mut stored_minecraft_token
            ) =
                minecraft_access_token_state().lock()
            {
                *stored_minecraft_token =
                    Some(
                        minecraft_login.access_token.clone()
                    );
            }

            // ------------------------------------------------
            // Minecraft ownership
            // ------------------------------------------------

            verify_minecraft_entitlement(
                &minecraft_login.access_token
            )?;

            // ------------------------------------------------
            // Minecraft profile
            // ------------------------------------------------

            let minecraft_profile =
                get_minecraft_profile(
                    &minecraft_login.access_token
                )?;

            // ------------------------------------------------
            // Store Minecraft UUID
            // ------------------------------------------------

            if let Ok(
                mut stored_uuid
            ) =
                minecraft_uuid_state().lock()
            {
                *stored_uuid =
                    Some(
                        minecraft_profile.id.clone()
                    );
            }

            // ------------------------------------------------
            // Final account
            // ------------------------------------------------

            let account =
                MicrosoftAccount {
                    name:
                        minecraft_profile.name,

                    email:
                        microsoft_info.email,

                    uuid:
                        minecraft_profile.id,
                };

            // ------------------------------------------------
            // Store final account
            // ------------------------------------------------

            if let Ok(
                mut stored_account
            ) =
                microsoft_account_state().lock()
            {
                *stored_account =
                    Some(
                        account.clone()
                    );
            }

            Ok(account)

        })();

    // --------------------------------------------------------
    // Browser response
    // --------------------------------------------------------

    match login_result {
        Ok(account) => {
            let refresh_token = refresh_token_to_persist.as_deref()
                .ok_or_else(|| "Microsoft did not return a refresh token. The account session cannot be saved.".to_string())?;
            save_microsoft_credentials(refresh_token, &account)?;

            let _ =
                send_callback_response(
                    &mut stream,
                    true,
                    None
                );

            Ok(account)
        }

        Err(error) => {
            clear_microsoft_auth_state();

            let _ =
                send_callback_response(
                    &mut stream,
                    false,
                    Some(&error)
                );

            Err(error)
        }
    }
}


// ============================================================
// XBOX LIVE AUTHENTICATION
// ============================================================

fn authenticate_xbox_live(
    microsoft_access_token: &str
) -> Result<XboxLiveTokenResponse, String>
{
    let client =
        http_client()?;

    let request_body =
        serde_json::json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!(
                    "d={}",
                    microsoft_access_token
                )
            },
            "RelyingParty":
                "http://auth.xboxlive.com",
            "TokenType":
                "JWT"
        });

    let response =
        client
            .post(
                XBOX_LIVE_AUTH_URL
            )
            .json(&request_body)
            .send()
            .map_err(|error| {
                format!(
                    "Xbox Live authentication request failed: {}",
                    error
                )
            })?;

    let status =
        response.status();

    if !status.is_success() {
        let body =
            response
                .text()
                .unwrap_or_else(|_| {
                    "Unknown Xbox Live authentication error."
                        .to_string()
                });

        return Err(
            format!(
                "Xbox Live authentication failed ({}): {}",
                status,
                body
            )
        );
    }

    response
        .json::<XboxLiveTokenResponse>()
        .map_err(|error| {
            format!(
                "Could not parse Xbox Live authentication response: {}",
                error
            )
        })
}


// ============================================================
// XSTS AUTHENTICATION
// ============================================================

fn authenticate_xsts(
    xbox_live_token: &str
) -> Result<XstsTokenResponse, String>
{
    let client =
        http_client()?;

    let request_body =
        serde_json::json!({
            "Properties": {
                "SandboxId": XBOX_SANDBOX,
                "UserTokens": [
                    xbox_live_token
                ]
            },
            "RelyingParty":
                "rp://api.minecraftservices.com/",
            "TokenType":
                "JWT"
        });

    let response =
        client
            .post(
                XSTS_AUTH_URL
            )
            .json(&request_body)
            .send()
            .map_err(|error| {
                format!(
                    "XSTS authentication request failed: {}",
                    error
                )
            })?;

    let status =
        response.status();

    if !status.is_success() {
        let body =
            response
                .text()
                .unwrap_or_else(|_| {
                    "Unknown XSTS authentication error."
                        .to_string()
                });

        return Err(
            format!(
                "XSTS authentication failed ({}): {}",
                status,
                body
            )
        );
    }

    response
        .json::<XstsTokenResponse>()
        .map_err(|error| {
            format!(
                "Could not parse XSTS response: {}",
                error
            )
        })
}


// ============================================================
// MINECRAFT SERVICES AUTHENTICATION
// ============================================================

fn authenticate_minecraft_services(
    user_hash: &str,
    xsts_token: &str
) -> Result<MinecraftLoginResponse, String>
{
    let client =
        http_client()?;

    let identity_token =
        format!(
            "XBL3.0 x={};{}",
            user_hash,
            xsts_token
        );

    let request_body =
        serde_json::json!({
            "identityToken":
                identity_token
        });

    let response =
        client
            .post(
                MINECRAFT_LOGIN_WITH_XBOX_URL
            )
            .json(&request_body)
            .send()
            .map_err(|error| {
                format!(
                    "Minecraft Services authentication request failed: {}",
                    error
                )
            })?;

    let status =
        response.status();

    if !status.is_success() {
        let body =
            response
                .text()
                .unwrap_or_else(|_| {
                    "Unknown Minecraft Services authentication error."
                        .to_string()
                });

        return Err(
            format!(
                "Minecraft Services authentication failed ({}): {}",
                status,
                body
            )
        );
    }

    response
        .json::<MinecraftLoginResponse>()
        .map_err(|error| {
            format!(
                "Could not parse Minecraft Services authentication response: {}",
                error
            )
        })
}


// ============================================================
// MINECRAFT OWNERSHIP
// ============================================================

fn verify_minecraft_entitlement(
    minecraft_access_token: &str
) -> Result<(), String>
{
    let client =
        http_client()?;

    let response =
        client
            .get(
                MINECRAFT_ENTITLEMENTS_URL
            )
            .bearer_auth(
                minecraft_access_token
            )
            .send()
            .map_err(|error| {
                format!(
                    "Could not check Minecraft ownership: {}",
                    error
                )
            })?;

    let status =
        response.status();

    if !status.is_success() {
        let body =
            response
                .text()
                .unwrap_or_else(|_| {
                    "Unknown Minecraft ownership error."
                        .to_string()
                });

        return Err(
            format!(
                "Minecraft ownership check failed ({}): {}",
                status,
                body
            )
        );
    }

    let entitlements =
        response
            .json::<MinecraftEntitlements>()
            .map_err(|error| {
                format!(
                    "Could not parse Minecraft ownership response: {}",
                    error
                )
            })?;

    let owns_minecraft =
        entitlements
            .items
            .iter()
            .any(|item| {
                match item.name.as_deref() {
                    Some("product_minecraft") => true,
                    Some("game_minecraft") => true,
                    Some("product_minecraft_java") => true,
                    Some("game_minecraft_java") => true,
                    _ => false,
                }
            });

    if !owns_minecraft {
        return Err(
            "This Microsoft account does not appear to own Minecraft."
                .to_string()
        );
    }

    Ok(())
}


// ============================================================
// MINECRAFT PROFILE
// ============================================================

fn get_minecraft_profile(
    minecraft_access_token: &str
) -> Result<MinecraftProfile, String>
{
    let client =
        http_client()?;

    let response =
        client
            .get(
                MINECRAFT_PROFILE_URL
            )
            .bearer_auth(
                minecraft_access_token
            )
            .send()
            .map_err(|error| {
                format!(
                    "Could not retrieve Minecraft profile: {}",
                    error
                )
            })?;

    let status =
        response.status();

    if !status.is_success() {
        let body =
            response
                .text()
                .unwrap_or_else(|_| {
                    "Unknown Minecraft profile error."
                        .to_string()
                });

        return Err(
            format!(
                "Minecraft profile request failed ({}): {}",
                status,
                body
            )
        );
    }

    let profile =
        response
            .json::<MinecraftProfile>()
            .map_err(|error| {
                format!(
                    "Could not parse Minecraft profile: {}",
                    error
                )
            })?;

    if profile.name.trim().is_empty() {
        return Err(
            "Minecraft Services returned an empty Minecraft username."
                .to_string()
        );
    }

    if profile.id.trim().is_empty() {
        return Err(
            "Minecraft Services returned an empty Minecraft UUID."
                .to_string()
        );
    }

    Ok(profile)
}


// ============================================================
// PKCE
// ============================================================

fn random_string(
    length: usize
) -> String
{
    rand::thread_rng()
        .sample_iter(
            &Alphanumeric
        )
        .take(length)
        .map(char::from)
        .collect()
}


fn create_code_challenge(
    verifier: &str
) -> String
{
    let mut hasher =
        Sha256::new();

    hasher.update(
        verifier.as_bytes()
    );

    let digest =
        hasher.finalize();

    URL_SAFE_NO_PAD
        .encode(digest)
}


// ============================================================
// OPEN BROWSER
// ============================================================

fn open_browser(
    url: &str
) -> Result<(), String>
{
    #[cfg(target_os = "windows")]
    {
        Command::new("rundll32.exe")
            .args([
                "url.dll",
                "FileProtocolHandler",
                url,
            ])
            .spawn()
            .map_err(|error| {
                format!(
                    "Could not open Microsoft login in the browser: {}",
                    error
                )
            })?;

        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|error| {
                format!(
                    "Could not open Microsoft login in the browser: {}",
                    error
                )
            })?;

        return Ok(());
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|error| {
                format!(
                    "Could not open Microsoft login in the browser: {}",
                    error
                )
            })?;

        return Ok(());
    }

    #[allow(unreachable_code)]
    Err(
        "Opening the default browser is not supported on this platform."
            .to_string()
    )
}


// ============================================================
// LOCALHOST CALLBACK
// ============================================================

fn read_callback_request(
    stream: &mut TcpStream
) -> Result<Url, String>
{
    stream
        .set_read_timeout(
            Some(
                Duration::from_secs(180)
            )
        )
        .map_err(|error| {
            format!(
                "Could not configure Microsoft callback: {}",
                error
            )
        })?;

    let mut buffer =
        [0u8; 8192];

    let bytes_read =
        stream
            .read(&mut buffer)
            .map_err(|error| {
                format!(
                    "Could not read Microsoft callback: {}",
                    error
                )
            })?;

    if bytes_read == 0 {
        return Err(
            "Microsoft callback request was empty."
                .to_string()
        );
    }

    let request =
        String::from_utf8_lossy(
            &buffer[..bytes_read]
        );

    let first_line =
        request
            .lines()
            .next()
            .ok_or_else(|| {
                "Microsoft callback request was empty."
                    .to_string()
            })?;

    let mut parts =
        first_line.split_whitespace();

    let method =
        parts.next()
            .unwrap_or("");

    let target =
        parts.next()
            .unwrap_or("");

    if method != "GET" {
        return Err(
            "Invalid Microsoft callback request."
                .to_string()
        );
    }

    if target.is_empty() {
        return Err(
            "Microsoft callback did not contain a URL."
                .to_string()
        );
    }

    let callback_url =
        Url::parse(
            &format!(
                "http://localhost{}",
                target
            )
        )
        .map_err(|error| {
            format!(
                "Could not parse Microsoft callback: {}",
                error
            )
        })?;

    Ok(callback_url)
}


// ============================================================
// CALLBACK RESPONSE
// ============================================================

fn send_callback_response(
    stream: &mut TcpStream,
    success: bool,
    error_message: Option<&str>
) -> Result<(), String>
{
    let title =
        if success {
            "Microsoft login successful"
        } else {
            "Microsoft login failed"
        };

    let message =
        if success {

            "Your Microsoft and Minecraft account were successfully authenticated. You can close this window and return to Alpha Launcher."

        } else {

            error_message
                .unwrap_or(
                    "The Microsoft login could not be completed. You can close this window."
                )
        };

    let title_color =
        if success {
            "#FFC83D"
        } else {
            "#FF6B6B"
        };

    let html =
        format!(
            "<!doctype html>\
             <html>\
             <head>\
             <meta charset=\"utf-8\">\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
             <title>{}</title>\
             <style>\
             body{{\
             background:#07070A;\
             color:#F5F5F2;\
             font-family:Arial,sans-serif;\
             display:flex;\
             align-items:center;\
             justify-content:center;\
             min-height:100vh;\
             margin:0;\
             padding:20px;\
             box-sizing:border-box;\
             }}\
             .box{{\
             background:#17181C;\
             border:1px solid #2A2B31;\
             border-radius:14px;\
             padding:40px;\
             max-width:520px;\
             width:100%;\
             text-align:center;\
             box-sizing:border-box;\
             }}\
             h1{{\
             color:{};\
             margin-top:0;\
             }}\
             p{{\
             color:#9A9CA6;\
             line-height:1.6;\
             word-break:break-word;\
             }}\
             </style>\
             </head>\
             <body>\
             <div class=\"box\">\
             <h1>{}</h1>\
             <p>{}</p>\
             </div>\
             </body>\
             </html>",
            title,
            title_color,
            title,
            message
        );

    let response =
        format!(
            "HTTP/1.1 200 OK\r\n\
             Content-Type: text/html; charset=utf-8\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            html.as_bytes().len(),
            html
        );

    stream
        .write_all(
            response.as_bytes()
        )
        .map_err(|error| {
            format!(
                "Could not send browser response: {}",
                error
            )
        })?;

    let _ =
        stream.flush();

    Ok(())
}


// ============================================================
// TOKEN EXCHANGE
// ============================================================

fn exchange_authorization_code(
    authorization_code: &str,
    redirect_uri: &str,
    code_verifier: &str
) -> Result<
    MicrosoftTokenResponse,
    String
>
{
    let client =
        http_client()?;

    let response =
        client
            .post(
                MICROSOFT_TOKEN_URL
            )
            .form(&[
                (
                    "client_id",
                    MICROSOFT_CLIENT_ID
                ),
                (
                    "grant_type",
                    "authorization_code"
                ),
                (
                    "code",
                    authorization_code
                ),
                (
                    "redirect_uri",
                    redirect_uri
                ),
                (
                    "code_verifier",
                    code_verifier
                ),
                (
                    "scope",
                    MICROSOFT_SCOPES
                ),
            ])
            .send()
            .map_err(|error| {
                format!(
                    "Microsoft token request failed: {}",
                    error
                )
            })?;

    let status =
        response.status();

    if !status.is_success() {
        let body =
            response
                .text()
                .unwrap_or_else(|_| {
                    "Unknown Microsoft token error."
                        .to_string()
                });

        return Err(
            format!(
                "Microsoft token request failed ({}): {}",
                status,
                body
            )
        );
    }

    response
        .json::<MicrosoftTokenResponse>()
        .map_err(|error| {
            format!(
                "Could not parse Microsoft token response: {}",
                error
            )
        })
}


// ============================================================
// MICROSOFT USER INFO / OIDC ID TOKEN
// ============================================================

fn get_microsoft_user_info_from_id_token(
    id_token: &str,
    expected_nonce: &str
) -> Result<MicrosoftAccount, String>
{
    // JWT bestaat uit:
    // header.payload.signature

    let mut parts =
        id_token.split('.');

    let _header =
        parts.next()
            .ok_or_else(|| {
                "Microsoft returned an invalid ID token (missing header)."
                    .to_string()
            })?;

    let payload =
        parts.next()
            .ok_or_else(|| {
                "Microsoft returned an invalid ID token (missing claims)."
                    .to_string()
            })?;

    let signature =
        parts.next()
            .ok_or_else(|| {
                "Microsoft returned an invalid ID token (missing signature)."
                    .to_string()
            })?;

    if parts.next().is_some() {
        return Err(
            "Microsoft returned an invalid ID token format."
                .to_string()
        );
    }

    if signature.is_empty() {
        return Err(
            "Microsoft returned an ID token without a signature."
                .to_string()
        );
    }

    let decoded_payload =
        URL_SAFE_NO_PAD
            .decode(payload)
            .map_err(|error| {
                format!(
                    "Could not decode Microsoft ID token claims: {}",
                    error
                )
            })?;

    let info =
        serde_json::from_slice::<MicrosoftUserInfo>(
            &decoded_payload
        )
        .map_err(|error| {
            format!(
                "Could not parse Microsoft ID token claims: {}",
                error
            )
        })?;

    // --------------------------------------------------------
    // NONCE VALIDATION
    // --------------------------------------------------------

    let returned_nonce =
        info.nonce
            .as_deref()
            .ok_or_else(|| {
                "Microsoft ID token does not contain a nonce."
                    .to_string()
            })?;

    if returned_nonce != expected_nonce {
        return Err(
            "Microsoft ID token nonce validation failed."
                .to_string()
        );
    }

    // --------------------------------------------------------
    // DISPLAY EMAIL
    // --------------------------------------------------------

    let email =
        info.email
            .or(info.preferred_username)
            .unwrap_or_else(|| {
                "Microsoft Account".to_string()
            });

    Ok(MicrosoftAccount {
        name:
            "Minecraft Account".to_string(),

        email,

        uuid:
            String::new(),
    })
}


// ============================================================
// HTTP CLIENT
// ============================================================

fn http_client()
    -> Result<Client, String>
{
    Client::builder()
        .timeout(
            Duration::from_secs(120)
        )
        .user_agent(
            format!(
                "AlphaClient/{}",
                ALPHACLIENT_VERSION
            )
        )
        .build()
        .map_err(|error| {
            format!(
                "Could not create HTTP client: {}",
                error
            )
        })
}


// ============================================================
// ALPHACLIENT DIRECTORY
// ============================================================

fn alpha_client_directory()
    -> Result<PathBuf, String>
{
    let app_data =
        env::var("APPDATA")
            .map_err(|_| {
                "APPDATA environment variable is not available."
                    .to_string()
            })?;

    Ok(
        PathBuf::from(app_data)
            .join("AlphaClient")
    )
}


fn alpha_client_internal_directory(root: &Path) -> PathBuf {
    root.join("libraries")
        .join("com")
        .join("alphaclient")
        .join("internal")
}

fn alpha_client_internal_artifact_paths(root: &Path) -> (PathBuf, PathBuf) {
    let internal = alpha_client_internal_directory(root);
    (
        internal.join(ALPHACLIENT_OFFICIAL_MOD_JAR_NAME),
        internal.join(ALPHACLIENT_BOOTSTRAP_JAR_NAME),
    )
}

fn create_alpha_directories()
    -> Result<PathBuf, String>
{
    let root =
        alpha_client_directory()?;

    let directories = [
        root.clone(),

        root.join("versions"),
        root.join("libraries"),
        alpha_client_internal_directory(&root),

        root.join("assets"),
        root.join("assets").join("indexes"),
        root.join("assets").join("objects"),

        root.join("mods"),
        root.join("config"),
        root.join("logs"),
        root.join("downloads"),
        root.join("runtime"),
    ];

    for directory in directories {
        fs::create_dir_all(
            &directory
        )
        .map_err(|error| {
            format!(
                "Could not create directory {}: {}",
                directory.display(),
                error
            )
        })?;
    }

    Ok(root)
}


// ============================================================
// DEVELOPMENT SANDBOX
// ============================================================

// The offline developer test uses a separate game directory. It never writes
// to %APPDATA%\AlphaClient, which remains the production installation.
const ALPHACLIENT_DEV_DIRECTORY_NAME: &str = "AlphaClient-DevSandbox";

fn alpha_client_dev_directory()
    -> Result<PathBuf, String>
{
    let app_data =
        env::var("APPDATA")
            .map_err(|_| {
                "APPDATA environment variable is not available.".to_string()
            })?;

    Ok(PathBuf::from(app_data).join(ALPHACLIENT_DEV_DIRECTORY_NAME))
}

// Copy only files that do not already exist in the sandbox. This lets the
// sandbox borrow Minecraft/Forge libraries and assets from the normal install,
// while preserving test-specific files and mods on later launches.
fn copy_directory_missing_files(
    source: &Path,
    destination: &Path
) -> Result<(), String>
{
    if !source.is_dir() {
        return Ok(());
    }

    fs::create_dir_all(destination)
        .map_err(|error| format!(
            "Could not create sandbox directory {}: {}",
            destination.display(), error
        ))?;

    let entries = fs::read_dir(source)
        .map_err(|error| format!(
            "Could not read source directory {}: {}",
            source.display(), error
        ))?;

    for entry in entries {
        let entry = entry.map_err(|error| format!("Could not read directory entry: {}", error))?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());

        if source_path.is_dir() {
            copy_directory_missing_files(&source_path, &destination_path)?;
        } else if !destination_path.exists() {
            if let Some(parent) = destination_path.parent() {
                fs::create_dir_all(parent).map_err(|error| format!(
                    "Could not create sandbox directory {}: {}",
                    parent.display(), error
                ))?;
            }
            fs::copy(&source_path, &destination_path).map_err(|error| format!(
                "Could not copy {} to sandbox: {}",
                source_path.display(), error
            ))?;
        }
    }

    Ok(())
}

fn prepare_alpha_client_dev_sandbox()
    -> Result<PathBuf, String>
{
    let production_root = alpha_client_directory()?;
    if !production_root.is_dir() {
        return Err(
            "The normal AlphaClient installation was not found. Install/repair AlphaClient once before using the Development Sandbox.".to_string()
        );
    }

    let sandbox_root = alpha_client_dev_directory()?;
    fs::create_dir_all(&sandbox_root).map_err(|error| format!(
        "Could not create AlphaClient Development Sandbox {}: {}",
        sandbox_root.display(), error
    ))?;

    // Copy runtime files and assets, but never overwrite anything already in
    // the sandbox. The mods folder is seeded only on first use and is then
    // fully independent from the production mods folder.
    for directory in ["versions", "libraries", "assets", "runtime"] {
        copy_directory_missing_files(
            &production_root.join(directory),
            &sandbox_root.join(directory)
        )?;
    }

    let sandbox_mods = sandbox_root.join("mods");
    if !sandbox_mods.exists() {
        copy_directory_missing_files(
            &production_root.join("mods"),
            &sandbox_mods
        )?;
    }

    // The sandbox receives the current internal AlphaClient artifacts, while
    // user-managed mods remain isolated in its own mods directory.
    let production_internal = alpha_client_internal_directory(&production_root);
    let sandbox_internal = alpha_client_internal_directory(&sandbox_root);
    fs::create_dir_all(&sandbox_internal).map_err(|error| format!(
        "Could not create sandbox internal directory {}: {}",
        sandbox_internal.display(), error
    ))?;
    for file_name in [ALPHACLIENT_OFFICIAL_MOD_JAR_NAME, ALPHACLIENT_BOOTSTRAP_JAR_NAME] {
        let source = production_internal.join(file_name);
        let destination = sandbox_internal.join(file_name);
        if !source.is_file() {
            return Err(format!(
                "Internal AlphaClient component {} is missing. Repair or update AlphaClient before using the Development Sandbox.",
                file_name
            ));
        }
        fs::copy(&source, &destination).map_err(|error| format!(
            "Could not update sandbox internal component {}: {}",
            file_name, error
        ))?;
    }

    // Migrate old sandbox installations away from the legacy mods-folder copy.
    if let Ok(entries) = fs::read_dir(&sandbox_mods) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && jar_is_alphastaffmod(&path) {
                fs::remove_file(&path).map_err(|error| format!(
                    "Could not remove legacy AlphaClient copy from the sandbox mods folder: {}",
                    error
                ))?;
            }
        }
    }

    for directory in ["mods", "config", "logs", "downloads"] {
        fs::create_dir_all(sandbox_root.join(directory)).map_err(|error| format!(
            "Could not create sandbox directory {}: {}",
            sandbox_root.join(directory).display(), error
        ))?;
    }

    Ok(sandbox_root)
}


// ============================================================
// ALPHACLIENT MOD JAR
// ============================================================

const ALPHACLIENT_MOD_JAR_ENV: &str = "ALPHACLIENT_MOD_JAR";
const ALPHASTAFFMOD_MODID: &str = "alphastaffmod";

fn jar_is_alphastaffmod(
    path: &Path
) -> bool
{
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };

    let mut archive = match ZipArchive::new(file) {
        Ok(archive) => archive,
        Err(_) => return false,
    };

    let mut entry = match archive.by_name("mcmod.info") {
        Ok(entry) => entry,
        Err(_) => return false,
    };

    let mut contents = String::new();

    if entry.read_to_string(&mut contents).is_err() {
        return false;
    }

    contents.contains("\"modid\"")
        && contents.contains(ALPHASTAFFMOD_MODID)
}

fn find_built_alphastaffmod_jar()
    -> Result<PathBuf, String>
{
    // An explicit path always wins. This is useful for release/build machines.
    if let Ok(value) = env::var(ALPHACLIENT_MOD_JAR_ENV) {
        let path = PathBuf::from(value.trim());

        if path.is_file() && jar_is_alphastaffmod(&path) {
            return Ok(path);
        }

        return Err(format!(
            "ALPHACLIENT_MOD_JAR points to an invalid Alpha Staff Mod JAR: {}",
            path.display()
        ));
    }

    let mut build_directories = Vec::<PathBuf>::new();

    if let Ok(user_profile) = env::var("USERPROFILE") {
        let profile = PathBuf::from(user_profile);

        build_directories.push(
            profile
                .join("Desktop")
                .join("Staffmods")
                .join("build")
                .join("libs")
        );

        // Some project layouts keep the Gradle module one level below the repository.
        build_directories.push(
            profile
                .join("Desktop")
                .join("Staffmods")
                .join("Staffmods_main")
                .join("build")
                .join("libs")
        );

        // Also support the renamed AlphaClient mod repository folder.
        build_directories.push(
            profile
                .join("Desktop")
                .join("AlphaClient---Mod")
                .join("build")
                .join("libs")
        );

        build_directories.push(
            profile
                .join("Desktop")
                .join("AlphaStaffmods")
                .join("build")
                .join("libs")
        );
    }

    // Also support running the launcher from inside a copied project.
    if let Ok(current_dir) = env::current_dir() {
        build_directories.push(
            current_dir
                .join("build")
                .join("libs")
        );
    }

    let mut candidates = Vec::<PathBuf>::new();

    for directory in build_directories {
        if !directory.is_dir() {
            continue;
        }

        let entries = fs::read_dir(&directory)
            .map_err(|error| {
                format!(
                    "Could not read Alpha Staff Mod build directory {}: {}",
                    directory.display(),
                    error
                )
            })?;

        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(_) => continue,
            };

            let path = entry.path();

            if path.extension()
                .and_then(|extension| extension.to_str())
                .map(|extension| extension.eq_ignore_ascii_case("jar"))
                != Some(true)
            {
                continue;
            }

            if jar_is_alphastaffmod(&path) {
                candidates.push(path);
            }
        }
    }

    // Prefer the highest semantic mod version. File timestamps are unreliable
    // when builds are copied between folders or restored from archives.
    // If versions match, prefer the most recently modified JAR.
    candidates.sort_by(|a, b| {
        let a_version = alphastaffmod_version_from_jar(a).unwrap_or_default();
        let b_version = alphastaffmod_version_from_jar(b).unwrap_or_default();

        let version_order = {
            let a_parts = parse_version_parts(&a_version);
            let b_parts = parse_version_parts(&b_version);
            let length = a_parts.len().max(b_parts.len());
            let mut ordering = std::cmp::Ordering::Equal;

            for index in 0..length {
                let a_part = *a_parts.get(index).unwrap_or(&0);
                let b_part = *b_parts.get(index).unwrap_or(&0);
                if a_part != b_part {
                    ordering = b_part.cmp(&a_part);
                    break;
                }
            }

            ordering
        };

        if version_order != std::cmp::Ordering::Equal {
            return version_order;
        }

        let a_time = fs::metadata(a).and_then(|metadata| metadata.modified()).ok();
        let b_time = fs::metadata(b).and_then(|metadata| metadata.modified()).ok();
        b_time.cmp(&a_time)
    });

    candidates.into_iter().next().ok_or_else(|| {
        "Could not find a built Alpha Staff Mod JAR. Build the mod first (Staffmods\\build\\libs) or set ALPHACLIENT_MOD_JAR to the JAR path."
            .to_string()
    })
}

const ALPHACLIENT_BOOTSTRAP_JAR_ENV: &str = "ALPHACLIENT_BOOTSTRAP_JAR";
const ALPHACLIENT_BOOTSTRAP_CLASS_ENTRY: &str =
    "org/spongepowered/asm/launch/AlphasBootStrapTweaker.class";

fn jar_is_alphabootstrap(path: &Path) -> bool {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let mut archive = match ZipArchive::new(file) {
        Ok(archive) => archive,
        Err(_) => return false,
    };
    let is_bootstrap = archive.by_name(ALPHACLIENT_BOOTSTRAP_CLASS_ENTRY).is_ok();
    is_bootstrap
}

fn extract_alphaclient_bootstrap(
    client_jar_path: &Path,
    bootstrap_destination: &Path
) -> Result<(), String> {
    let file = File::open(client_jar_path)
        .map_err(|error| format!("Could not open the downloaded AlphaClient JAR: {}", error))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|error| format!("The downloaded AlphaClient JAR is not a valid archive: {}", error))?;
    let mut nested_bootstrap = archive.by_name(ALPHACLIENT_BOOTSTRAP_RESOURCE_PATH)
        .map_err(|_| format!(
            "This AlphaClient release does not contain its required internal {}. Publish a build that includes the AlphaClient bootstrap resource.",
            ALPHACLIENT_BOOTSTRAP_JAR_NAME
        ))?;
    let mut output = File::create(bootstrap_destination)
        .map_err(|error| format!("Could not create the internal AlphaClient bootstrap file: {}", error))?;
    std::io::copy(&mut nested_bootstrap, &mut output)
        .map_err(|error| format!("Could not extract the internal AlphaClient bootstrap: {}", error))?;
    output.flush()
        .map_err(|error| format!("Could not finish extracting the internal AlphaClient bootstrap: {}", error))?;

    if !jar_is_alphabootstrap(bootstrap_destination) {
        let _ = fs::remove_file(bootstrap_destination);
        return Err("The embedded AlphaClient bootstrap is invalid.".to_string());
    }

    Ok(())
}

fn find_built_alphabootstrap_jar() -> Result<PathBuf, String> {
    if let Ok(value) = env::var(ALPHACLIENT_BOOTSTRAP_JAR_ENV) {
        let path = PathBuf::from(value.trim());
        if path.is_file() && jar_is_alphabootstrap(&path) {
            return Ok(path);
        }
        return Err(format!(
            "{} points to an invalid AlphaClient bootstrap JAR: {}",
            ALPHACLIENT_BOOTSTRAP_JAR_ENV,
            path.display()
        ));
    }

    let client_jar = find_built_alphastaffmod_jar()?;
    let candidate = client_jar
        .parent()
        .ok_or_else(|| "Could not determine the AlphaClient build directory.".to_string())?
        .join(ALPHACLIENT_BOOTSTRAP_JAR_NAME);

    if candidate.is_file() && jar_is_alphabootstrap(&candidate) {
        Ok(candidate)
    } else {
        Err(format!(
            "Could not find {} beside the local AlphaClient build. Run the AlphaClient Gradle build so both internal JARs are generated.",
            candidate.display()
        ))
    }
}

fn replace_internal_artifacts(
    client_source: &Path,
    bootstrap_source: &Path,
    root: &Path
) -> Result<(PathBuf, PathBuf), String> {
    let internal_dir = alpha_client_internal_directory(root);
    fs::create_dir_all(&internal_dir).map_err(|error| format!(
        "Could not create AlphaClient internal directory {}: {}",
        internal_dir.display(), error
    ))?;

    let (client_destination, bootstrap_destination) =
        alpha_client_internal_artifact_paths(root);
    let client_temporary = internal_dir.join("AlphaClient.jar.new");
    let bootstrap_temporary = internal_dir.join("AlphaBootstrap.jar.new");
    let client_backup = internal_dir.join("AlphaClient.jar.backup");
    let bootstrap_backup = internal_dir.join("AlphaBootstrap.jar.backup");

    for path in [&client_temporary, &bootstrap_temporary, &client_backup, &bootstrap_backup] {
        if path.exists() {
            fs::remove_file(path).map_err(|error| format!(
                "Could not clear previous internal artifact staging file {}: {}",
                path.display(), error
            ))?;
        }
    }

    fs::copy(client_source, &client_temporary).map_err(|error| format!(
        "Could not stage internal AlphaClient JAR: {}", error
    ))?;
    fs::copy(bootstrap_source, &bootstrap_temporary).map_err(|error| format!(
        "Could not stage internal AlphaClient bootstrap JAR: {}", error
    ))?;

    let had_client = client_destination.is_file();
    let had_bootstrap = bootstrap_destination.is_file();

    if had_client {
        if let Err(error) = fs::rename(&client_destination, &client_backup) {
            let _ = fs::remove_file(&client_temporary);
            let _ = fs::remove_file(&bootstrap_temporary);
            return Err(format!("Could not back up the installed AlphaClient JAR: {}", error));
        }
    }
    if had_bootstrap {
        if let Err(error) = fs::rename(&bootstrap_destination, &bootstrap_backup) {
            if had_client { let _ = fs::rename(&client_backup, &client_destination); }
            let _ = fs::remove_file(&client_temporary);
            let _ = fs::remove_file(&bootstrap_temporary);
            return Err(format!("Could not back up the installed AlphaClient bootstrap: {}", error));
        }
    }

    let install_result = fs::rename(&client_temporary, &client_destination)
        .and_then(|_| fs::rename(&bootstrap_temporary, &bootstrap_destination));

    if let Err(error) = install_result {
        let _ = fs::remove_file(&client_destination);
        let _ = fs::remove_file(&bootstrap_destination);
        if had_client { let _ = fs::rename(&client_backup, &client_destination); }
        if had_bootstrap { let _ = fs::rename(&bootstrap_backup, &bootstrap_destination); }
        let _ = fs::remove_file(&client_temporary);
        let _ = fs::remove_file(&bootstrap_temporary);
        return Err(format!("Could not install the internal AlphaClient components: {}", error));
    }

    if had_client { let _ = fs::remove_file(&client_backup); }
    if had_bootstrap { let _ = fs::remove_file(&bootstrap_backup); }

    Ok((client_destination, bootstrap_destination))
}

fn remove_legacy_alphaclient_mods(root: &Path) {
    for directory in [root.join("mods"), root.join("mods-disabled")] {
        if let Ok(entries) = fs::read_dir(&directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() && jar_is_alphastaffmod(&path) {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
}

fn copy_alphaclient_internal_artifacts(root: &Path) -> Result<PathBuf, String> {
    let client_source = find_built_alphastaffmod_jar()?;
    let bootstrap_source = find_built_alphabootstrap_jar()?;
    let (client_destination, _) =
        replace_internal_artifacts(&client_source, &bootstrap_source, root)?;
    remove_legacy_alphaclient_mods(root);
    Ok(client_destination)
}


// ============================================================
// JAVA 8
// ============================================================

fn java_version_is_8(
    java_path: &Path
) -> bool
{
    let output =
        Command::new(
            java_path
        )
        .arg("-version")
        .output();

    let output =
        match output {
            Ok(output) => output,
            Err(_) => return false,
        };

    let version_text =
        format!(
            "{}{}",
            String::from_utf8_lossy(
                &output.stdout
            ),
            String::from_utf8_lossy(
                &output.stderr
            )
        );

    version_text.contains(
        "1.8."
    )
    || version_text.contains(
        "version \"8"
    )
}


fn find_java_8()
    -> Result<PathBuf, String>
{
    if let Ok(java_home) =
        env::var("JAVA_HOME")
    {
        let java =
            PathBuf::from(
                java_home
            )
            .join("bin")
            .join("java.exe");

        if java.exists()
            && java_version_is_8(
                &java
            )
        {
            return Ok(java);
        }
    }

    let java =
        PathBuf::from("java");

    if java_version_is_8(
        &java
    ) {
        return Ok(java);
    }

    Err(
        "Java 8 was not found. AlphaClient Minecraft 1.8.9 requires Java 8."
            .to_string()
    )
}


// ============================================================
// FILE HELPERS
// ============================================================

fn download_file(
    client: &Client,
    url: &str,
    destination: &Path
) -> Result<(), String>
{
    if let Some(parent) =
        destination.parent()
    {
        fs::create_dir_all(
            parent
        )
        .map_err(|error| {
            format!(
                "Could not create download directory: {}",
                error
            )
        })?;
    }

    let mut response =
        client
            .get(url)
            .send()
            .map_err(|error| {
                format!(
                    "Download failed for {}: {}",
                    url,
                    error
                )
            })?;

    if !response.status().is_success() {
        return Err(
            format!(
                "Download failed for {} with HTTP {}.",
                url,
                response.status()
            )
        );
    }

    let mut file =
        File::create(
            destination
        )
        .map_err(|error| {
            format!(
                "Could not create {}: {}",
                destination.display(),
                error
            )
        })?;

    std::io::copy(
        &mut response,
        &mut file
    )
    .map_err(|error| {
        format!(
            "Could not write {}: {}",
            destination.display(),
            error
        )
    })?;

    Ok(())
}


fn read_json_file(
    path: &Path
) -> Result<Value, String>
{
    let contents =
        fs::read_to_string(
            path
        )
        .map_err(|error| {
            format!(
                "Could not read {}: {}",
                path.display(),
                error
            )
        })?;

    serde_json::from_str(
        &contents
    )
    .map_err(|error| {
        format!(
            "Could not parse {}: {}",
            path.display(),
            error
        )
    })
}


fn write_json_file(
    path: &Path,
    value: &Value
) -> Result<(), String>
{
    if let Some(parent) =
        path.parent()
    {
        fs::create_dir_all(
            parent
        )
        .map_err(|error| {
            format!(
                "Could not create directory {}: {}",
                parent.display(),
                error
            )
        })?;
    }

    let contents =
        serde_json::to_string_pretty(
            value
        )
        .map_err(|error| {
            format!(
                "Could not serialize JSON: {}",
                error
            )
        })?;

    fs::write(
        path,
        contents
    )
    .map_err(|error| {
        format!(
            "Could not write {}: {}",
            path.display(),
            error
        )
    })
}


// ============================================================
// MINECRAFT 1.8.9
// ============================================================

fn download_minecraft_1_8_9(
    root: &Path,
    client: &Client
) -> Result<(), String>
{
    let manifest =
        client
            .get(
                VERSION_MANIFEST_URL
            )
            .send()
            .map_err(|error| {
                format!(
                    "Could not download Minecraft version manifest: {}",
                    error
                )
            })?
            .json::<Value>()
            .map_err(|error| {
                format!(
                    "Could not parse Minecraft version manifest: {}",
                    error
                )
            })?;

    let versions =
        manifest
            .get("versions")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                "Minecraft version manifest has no versions list."
                    .to_string()
            })?;

    let version_entry =
        versions
            .iter()
            .find(|version| {
                version
                    .get("id")
                    .and_then(Value::as_str)
                    == Some(MINECRAFT_VERSION)
            })
            .ok_or_else(|| {
                "Minecraft 1.8.9 was not found in the Mojang manifest."
                    .to_string()
            })?;

    let version_url =
        version_entry
            .get("url")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                "Minecraft 1.8.9 has no version JSON URL."
                    .to_string()
            })?;

    let version_json =
        client
            .get(version_url)
            .send()
            .map_err(|error| {
                format!(
                    "Could not download Minecraft 1.8.9 metadata: {}",
                    error
                )
            })?
            .json::<Value>()
            .map_err(|error| {
                format!(
                    "Could not parse Minecraft 1.8.9 metadata: {}",
                    error
                )
            })?;

    let version_directory =
        root
            .join("versions")
            .join(MINECRAFT_VERSION);

    fs::create_dir_all(
        &version_directory
    )
    .map_err(|error| {
        format!(
            "Could not create Minecraft version directory: {}",
            error
        )
    })?;

    let version_json_path =
        version_directory
            .join(
                format!(
                    "{}.json",
                    MINECRAFT_VERSION
                )
            );

    write_json_file(
        &version_json_path,
        &version_json
    )?;

    let client_jar =
        version_directory
            .join(
                format!(
                    "{}.jar",
                    MINECRAFT_VERSION
                )
            );

    if !client_jar.exists() {
        let client_url =
            version_json
                .get("downloads")
                .and_then(|downloads| {
                    downloads.get("client")
                })
                .and_then(|client| {
                    client.get("url")
                })
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    "Minecraft 1.8.9 client download URL is missing."
                        .to_string()
                })?;

        download_file(
            client,
            client_url,
            &client_jar
        )?;
    }

    Ok(())
}


// ============================================================
// MAVEN
// ============================================================

fn maven_path_from_name(
    name: &str
) -> Option<String>
{
    let (coordinate, extension) =
        match name.rsplit_once('@') {
            Some((coordinate, extension)) =>
                (coordinate, extension),

            None =>
                (name, "jar"),
        };

    let parts =
        coordinate
            .split(':')
            .collect::<Vec<_>>();

    if parts.len() < 3 {
        return None;
    }

    let group =
        parts[0].replace('.', "/");

    let artifact =
        parts[1];

    let version =
        parts[2];

    let classifier =
        parts.get(3).copied();

    let file_name =
        match classifier {
            Some(classifier) =>
                format!(
                    "{}-{}-{}.{}",
                    artifact,
                    version,
                    classifier,
                    extension
                ),

            None =>
                format!(
                    "{}-{}.{}",
                    artifact,
                    version,
                    extension
                ),
        };

    Some(
        format!(
            "{}/{}/{}/{}",
            group,
            artifact,
            version,
            file_name
        )
    )
}


fn download_forge_library(
    root: &Path,
    client: &Client,
    library: &Value
) -> Result<(), String>
{
    let name =
        library
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                "Forge library is missing its name."
                    .to_string()
            })?;

    let relative =
        maven_path_from_name(
            name
        )
        .ok_or_else(|| {
            format!(
                "Could not parse Forge library name: {}",
                name
            )
        })?;

    let destination =
        root
            .join("libraries")
            .join(&relative);

    if destination.exists() {
        return Ok(());
    }

    let url =
        if let Some(downloads) =
            library.get("downloads")
        {
            if let Some(artifact) =
                downloads.get("artifact")
            {
                artifact
                    .get("url")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            } else {
                None
            }
        } else {
            None
        };

    let url =
        url.unwrap_or_else(|| {
            let repository =
                library
                    .get("url")
                    .and_then(Value::as_str)
                    .unwrap_or("https://libraries.minecraft.net/");

            format!(
                "{}/{}",
                repository.trim_end_matches('/'),
                relative
            )
        });

    download_file(
        client,
        &url,
        &destination
    )
}


// ============================================================
// FORGE INSTALLATION
// ============================================================

fn install_forge_from_installer(
    root: &Path,
    client: &Client
) -> Result<(), String>
{
    let installer =
        root
            .join("downloads")
            .join(
                FORGE_INSTALLER_NAME
            );

    if !installer.exists() {
        download_file(
            client,
            FORGE_INSTALLER_URL,
            &installer
        )?;
    }

    let file =
        File::open(
            &installer
        )
        .map_err(|error| {
            format!(
                "Could not open Forge installer: {}",
                error
            )
        })?;

    let mut archive =
        ZipArchive::new(
            file
        )
        .map_err(|error| {
            format!(
                "Could not open Forge installer archive: {}",
                error
            )
        })?;

    let mut install_profile =
        String::new();

    {
        let mut profile =
            archive
                .by_name(
                    "install_profile.json"
                )
                .map_err(|error| {
                    format!(
                        "Forge installer has no install_profile.json: {}",
                        error
                    )
                })?;

        profile
            .read_to_string(
                &mut install_profile
            )
            .map_err(|error| {
                format!(
                    "Could not read Forge install profile: {}",
                    error
                )
            })?;
    }

    let profile_json =
        serde_json::from_str::<Value>(
            &install_profile
        )
        .map_err(|error| {
            format!(
                "Could not parse Forge install profile: {}",
                error
            )
        })?;

    let version_info =
        profile_json
            .get("versionInfo")
            .cloned()
            .unwrap_or_else(|| {
                profile_json.clone()
            });

    let target =
        version_info
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or(
                FORGE_VERSION_NAME
            );

    let target_directory =
        root
            .join("versions")
            .join(target);

    fs::create_dir_all(
        &target_directory
    )
    .map_err(|error| {
        format!(
            "Could not create Forge version directory: {}",
            error
        )
    })?;

    let forge_library_path =
        root
            .join("libraries")
            .join("net")
            .join("minecraftforge")
            .join("forge")
            .join(
                "1.8.9-11.15.1.2318-1.8.9"
            );

    fs::create_dir_all(
        &forge_library_path
    )
    .map_err(|error| {
        format!(
            "Could not create Forge library directory: {}",
            error
        )
    })?;

    let forge_universal_jar =
        forge_library_path
            .join(
                FORGE_UNIVERSAL_JAR_NAME
            );

    if !forge_universal_jar.exists() {
        let mut forge_file =
            archive
                .by_name(
                    FORGE_INSTALLER_UNIVERSAL_JAR_NAME
                )
                .map_err(|error| {
                    format!(
                        "Forge universal JAR was not found in installer: {}",
                        error
                    )
                })?;

        let mut output =
            File::create(
                &forge_universal_jar
            )
            .map_err(|error| {
                format!(
                    "Could not create Forge universal JAR: {}",
                    error
                )
            })?;

        std::io::copy(
            &mut forge_file,
            &mut output
        )
        .map_err(|error| {
            format!(
                "Could not extract Forge universal JAR: {}",
                error
            )
        })?;
    }

    if let Some(libraries) =
        version_info
            .get("libraries")
            .and_then(Value::as_array)
    {
        for library in libraries {
            download_forge_library(
                root,
                client,
                library
            )?;
        }
    }

    let forge_json_path =
        target_directory
            .join(
                format!(
                    "{}.json",
                    target
                )
            );

    write_json_file(
        &forge_json_path,
        &version_info
    )?;

    Ok(())
}


// ============================================================
// MINECRAFT LIBRARIES, ASSETS AND LEGACY FORGE LAUNCH
// ============================================================

fn library_is_allowed(
    library: &Value
) -> bool
{
    let rules =
        match library
            .get("rules")
            .and_then(Value::as_array)
        {
            Some(rules) => rules,
            None => return true,
        };

    let mut allowed =
        false;

    for rule in rules {
        let os_name =
            rule
                .get("os")
                .and_then(|os| {
                    os.get("name")
                })
                .and_then(Value::as_str);

        if os_name
            .map(|name| name != "windows")
            .unwrap_or(false)
        {
            continue;
        }

        match rule
            .get("action")
            .and_then(Value::as_str)
            .unwrap_or("allow")
        {
            "allow" =>
                allowed = true,

            "disallow" =>
                allowed = false,

            _ => {}
        }
    }

    allowed
}


fn library_relative_path(
    library: &Value
) -> Option<String>
{
    library
        .get("downloads")
        .and_then(|d| {
            d.get("artifact")
        })
        .and_then(|a| {
            a.get("path")
        })
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            library
                .get("name")
                .and_then(Value::as_str)
                .and_then(maven_path_from_name)
        })
}


fn download_metadata_libraries(
    root: &Path,
    client: &Client,
    metadata: &Value
) -> Result<(), String>
{
    let libraries =
        match metadata
            .get("libraries")
            .and_then(Value::as_array)
        {
            Some(libraries) => libraries,
            None => return Ok(()),
        };

    for library in libraries {
        if !library_is_allowed(
            library
        ) {
            continue;
        }

        let has_artifact =
            library
                .get("downloads")
                .and_then(|d| {
                    d.get("artifact")
                })
                .is_some();

        if !has_artifact
            && library
                .get("natives")
                .is_some()
        {
            continue;
        }

        let relative =
            match library_relative_path(
                library
            ) {
                Some(path) => path,
                None => continue,
            };

        let destination =
            root
                .join("libraries")
                .join(&relative);

        if destination.exists() {
            continue;
        }

        let explicit_url =
            library
                .get("downloads")
                .and_then(|d| {
                    d.get("artifact")
                })
                .and_then(|a| {
                    a.get("url")
                })
                .and_then(Value::as_str);

        let base_url =
            library
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or(
                    "https://libraries.minecraft.net/"
                );

        let url =
            explicit_url
                .map(str::to_string)
                .unwrap_or_else(|| {
                    format!(
                        "{}{}",
                        base_url,
                        relative
                    )
                });

        download_file(
            client,
            &url,
            &destination
        )?;
    }

    Ok(())
}


fn download_assets(
    root: &Path,
    client: &Client,
    version_json: &Value
) -> Result<String, String>
{
    let index =
        version_json
            .get("assetIndex")
            .ok_or_else(|| {
                "Minecraft metadata is missing assetIndex."
                    .to_string()
            })?;

    let index_id =
        index
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("1.8");

    let index_url =
        index
            .get("url")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                "Minecraft asset index URL is missing."
                    .to_string()
            })?;

    let index_path =
        root
            .join("assets")
            .join("indexes")
            .join(
                format!(
                    "{}.json",
                    index_id
                )
            );

    if !index_path.exists() {
        download_file(
            client,
            index_url,
            &index_path
        )?;
    }

    let index_json =
        read_json_file(
            &index_path
        )?;

    let objects =
        index_json
            .get("objects")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                "Minecraft asset index has no objects map."
                    .to_string()
            })?;

    for (logical_name, object) in objects {
        let hash =
            match object
                .get("hash")
                .and_then(Value::as_str)
            {
                Some(hash)
                    if hash.len() >= 2 =>
                    hash,

                _ => continue,
            };

        let relative =
            format!(
                "{}/{}",
                &hash[..2],
                hash
            );

        let destination =
            root
                .join("assets")
                .join("objects")
                .join(&relative);

        if !destination.exists() {
            download_file(
                client,
                &format!(
                    "https://resources.download.minecraft.net/{}",
                    relative
                ),
                &destination
            )?;
        }

        if index_json
            .get("virtual")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            let virtual_path =
                root
                    .join("assets")
                    .join("virtual")
                    .join("legacy")
                    .join(logical_name);

            if !virtual_path.exists() {
                if let Some(parent) =
                    virtual_path.parent()
                {
                    fs::create_dir_all(
                        parent
                    )
                    .map_err(|e| {
                        format!(
                            "Could not create legacy asset directory: {}",
                            e
                        )
                    })?;
                }

                fs::copy(
                    &destination,
                    &virtual_path
                )
                .map_err(|e| {
                    format!(
                        "Could not prepare legacy asset {}: {}",
                        logical_name,
                        e
                    )
                })?;
            }
        }
    }

    Ok(
        index_id.to_string()
    )
}


fn extract_native_jar(
    jar_path: &Path,
    destination: &Path
) -> Result<(), String>
{
    let file =
        File::open(
            jar_path
        )
        .map_err(|e| {
            format!(
                "Could not open native library {}: {}",
                jar_path.display(),
                e
            )
        })?;

    let mut archive =
        ZipArchive::new(
            file
        )
        .map_err(|e| {
            format!(
                "Could not read native library {}: {}",
                jar_path.display(),
                e
            )
        })?;

    fs::create_dir_all(
        destination
    )
    .map_err(|e| {
        format!(
            "Could not create native directory: {}",
            e
        )
    })?;

    for i in 0..archive.len() {
        let mut entry =
            archive
                .by_index(i)
                .map_err(|e| {
                    format!(
                        "Could not read native archive entry: {}",
                        e
                    )
                })?;

        let name =
            entry
                .name()
                .replace('\\', "/");

        if name.starts_with("META-INF/")
            || name.ends_with('/')
            || name.starts_with('/')
            || name
                .split('/')
                .any(|part| {
                    part == ".."
                        || part.contains(':')
                })
        {
            continue;
        }

        let output =
            destination.join(
                &name
            );

        if let Some(parent) =
            output.parent()
        {
            fs::create_dir_all(
                parent
            )
            .map_err(|e| {
                format!(
                    "Could not create native subdirectory: {}",
                    e
                )
            })?;
        }

        let mut file =
            File::create(
                &output
            )
            .map_err(|e| {
                format!(
                    "Could not create native file: {}",
                    e
                )
            })?;

        std::io::copy(
            &mut entry,
            &mut file
        )
        .map_err(|e| {
            format!(
                "Could not extract native file: {}",
                e
            )
        })?;
    }

    Ok(())
}


fn download_native_libraries(
    root: &Path,
    client: &Client,
    metadata: &Value,
    natives_dir: &Path
) -> Result<(), String>
{
    let libraries =
        match metadata
            .get("libraries")
            .and_then(Value::as_array)
        {
            Some(libraries) => libraries,
            None => return Ok(()),
        };

    for library in libraries {
        if !library_is_allowed(
            library
        ) {
            continue;
        }

        let natives =
            match library
                .get("natives")
                .and_then(|n| {
                    n.get("windows")
                })
                .and_then(Value::as_str)
            {
                Some(value) =>
                    value.replace(
                        "${arch}",
                        "64"
                    ),

                None => continue,
            };

        let classifier =
            library
                .get("downloads")
                .and_then(|d| {
                    d.get("classifiers")
                })
                .and_then(|c| {
                    c.get(
                        natives.as_str()
                    )
                });

        let (relative, url) =
            if let Some(classifier) =
                classifier
            {
                let path =
                    classifier
                        .get("path")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .or_else(|| {
                            library
                                .get("name")
                                .and_then(Value::as_str)
                                .and_then(|name| {
                                    let (
                                        coord,
                                        ext
                                    ) =
                                        name
                                            .rsplit_once('@')
                                            .unwrap_or(
                                                (name, "jar")
                                            );

                                    let mut parts =
                                        coord
                                            .split(':')
                                            .collect::<Vec<_>>();

                                    if parts.len() < 3 {
                                        return None;
                                    }

                                    if parts.len() == 3 {
                                        parts.push(
                                            &natives
                                        );
                                    }

                                    Some(
                                        maven_path_from_name(
                                            &format!(
                                                "{}@{}",
                                                parts.join(":"),
                                                ext
                                            )
                                        )?
                                    )
                                })
                        })
                        .ok_or_else(|| {
                            "Could not determine native library path."
                                .to_string()
                        })?;

                let url =
                    classifier
                        .get("url")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .unwrap_or_else(|| {
                            format!(
                                "https://libraries.minecraft.net/{}",
                                path
                            )
                        });

                (
                    path,
                    url
                )
            } else {
                let name =
                    match library
                        .get("name")
                        .and_then(Value::as_str)
                    {
                        Some(name) => name,
                        None => continue,
                    };

                let (coord, ext) =
                    name
                        .rsplit_once('@')
                        .unwrap_or(
                            (name, "jar")
                        );

                let parts =
                    coord
                        .split(':')
                        .collect::<Vec<_>>();

                if parts.len() < 3 {
                    continue;
                }

                let relative =
                    maven_path_from_name(
                        &format!(
                            "{}:{}:{}:{}@{}",
                            parts[0],
                            parts[1],
                            parts[2],
                            natives,
                            ext
                        )
                    )
                    .ok_or_else(|| {
                        format!(
                            "Could not parse native library name: {}",
                            name
                        )
                    })?;

                let base =
                    library
                        .get("url")
                        .and_then(Value::as_str)
                        .unwrap_or(
                            "https://libraries.minecraft.net/"
                        );

                (
                    relative.clone(),
                    format!(
                        "{}{}",
                        base,
                        relative
                    )
                )
            };

        let jar =
            root
                .join("libraries")
                .join(&relative);

        if !jar.exists() {
            download_file(
                client,
                &url,
                &jar
            )?;
        }

        extract_native_jar(
            &jar,
            natives_dir
        )?;
    }

    Ok(())
}


fn build_classpath(
    root: &Path,
    vanilla: &Value,
    forge: &Value
) -> Result<String, String>
{
    let mut paths =
        Vec::<String>::new();

    let mut seen =
        std::collections::HashSet::<String>::new();

    for metadata in [
        vanilla,
        forge
    ] {
        if let Some(libraries) =
            metadata
                .get("libraries")
                .and_then(Value::as_array)
        {
            for library in libraries {
                if !library_is_allowed(
                    library
                ) {
                    continue;
                }

                if library
                    .get("natives")
                    .is_some()
                    && library
                        .get("downloads")
                        .and_then(|d| {
                            d.get("artifact")
                        })
                        .is_none()
                {
                    continue;
                }

                let relative =
                    match library_relative_path(
                        library
                    ) {
                        Some(path) => path,
                        None => continue,
                    };

                let path =
                    root
                        .join("libraries")
                        .join(relative);

                if path.exists() {
                    let value =
                        path
                            .to_string_lossy()
                            .to_string();

                    if seen.insert(
                        value.clone()
                    ) {
                        paths.push(
                            value
                        );
                    }
                }
            }
        }
    }

    let client_jar =
        root
            .join("versions")
            .join(MINECRAFT_VERSION)
            .join(
                format!(
                    "{}.jar",
                    MINECRAFT_VERSION
                )
            );

    if !client_jar.exists() {
        return Err(
            "Minecraft client JAR is missing after installation."
                .to_string()
        );
    }

    paths.insert(
        0,
        client_jar
            .to_string_lossy()
            .to_string()
    );

    let (internal_client, internal_bootstrap) =
        alpha_client_internal_artifact_paths(root);
    for internal_artifact in [&internal_client, &internal_bootstrap] {
        if !internal_artifact.is_file() {
            return Err(format!(
                "Required internal AlphaClient component is missing: {}. Repair or update AlphaClient through the Launcher.",
                internal_artifact.display()
            ));
        }
        let value = internal_artifact.to_string_lossy().to_string();
        if seen.insert(value.clone()) {
            paths.push(value);
        }
    }

    Ok(
        paths.join(
            if cfg!(windows) {
                ";"
            } else {
                ":"
            }
        )
    )
}


fn replace_launch_placeholders(
    argument: &str,
    values: &std::collections::HashMap<&str, String>
) -> String
{
    let mut result =
        argument.to_string();

    for (key, value) in values {
        result =
            result.replace(
                &format!(
                    "${{{}}}",
                    key
                ),
                value.as_str()
            );
    }

    result
}


// ============================================================
// ALPHACLIENT RELEASE / UPDATE SYSTEM
// ============================================================

fn alpha_client_version_file(
    root: &Path
) -> PathBuf
{
    root.join(ALPHACLIENT_VERSION_FILE)
}


// Read the version from the actual installed mod JAR.
fn alphastaffmod_version_from_jar(path: &Path) -> Option<String>
{
    let file = File::open(path).ok()?;
    let mut archive = ZipArchive::new(file).ok()?;
    let mut entry = archive.by_name("mcmod.info").ok()?;
    let mut contents = String::new();
    entry.read_to_string(&mut contents).ok()?;

    let metadata: Value = serde_json::from_str(&contents).ok()?;
    let entries: Vec<&Value> = match &metadata {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![&metadata],
        _ => return None,
    };

    for item in entries {
        let modid = item.get("modid").and_then(Value::as_str).unwrap_or("");
        if !modid.eq_ignore_ascii_case(ALPHASTAFFMOD_MODID) {
            continue;
        }

        let version = item.get("version").and_then(Value::as_str)?.trim();
        // Ignore unresolved Gradle placeholders and empty metadata values.
        if version.is_empty()
            || version.contains("${")
            || !version.trim_start_matches('v').chars().next()
                .map(|character| character.is_ascii_digit())
                .unwrap_or(false)
        {
            return None;
        }

        return Some(version.to_string());
    }

    None
}


// If JAR metadata is missing or invalid, use the version marker written by
// the launcher during install/update. This prevents a valid installation from
// briefly displaying UNKNOWN until the next update repairs its metadata.
fn alphaclient_version_from_marker(root: &Path) -> Option<String>
{
    let contents = fs::read_to_string(alpha_client_version_file(root)).ok()?;
    let metadata: Value = serde_json::from_str(&contents).ok()?;
    let version = metadata.get("version")?.as_str()?.trim();

    if version.is_empty()
        || version.contains("${")
        || !version.trim_start_matches('v').chars().next()
            .map(|character| character.is_ascii_digit())
            .unwrap_or(false)
    {
        return None;
    }

    Some(version.to_string())
}


fn installed_alphaclient_version(
    root: &Path
) -> Result<String, String>
{
    let (internal_client, _) = alpha_client_internal_artifact_paths(root);
    let mut jars = Vec::<PathBuf>::new();

    if internal_client.is_file() {
        jars.push(internal_client);
    }

    // Read legacy installations so the updater can migrate them out of mods.
    let mods_dir = root.join("mods");
    if let Ok(entries) = fs::read_dir(&mods_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|extension| extension.to_str())
                .map(|extension| extension.eq_ignore_ascii_case("jar")) != Some(true)
            {
                continue;
            }
            if !jars.iter().any(|jar| jar == &path) {
                jars.push(path);
            }
        }
    }

    let mut found_alphastaffmod = false;
    for jar in jars {
        if !jar_is_alphastaffmod(&jar) {
            continue;
        }
        found_alphastaffmod = true;
        if let Some(version) = alphastaffmod_version_from_jar(&jar) {
            return Ok(version);
        }
    }

    if found_alphastaffmod {
        Ok(alphaclient_version_from_marker(root).unwrap_or_else(|| "UNKNOWN".to_string()))
    } else {
        Ok("Not installed".to_string())
    }
}


fn write_installed_alphaclient_version(
    root: &Path,
    version: &str
) -> Result<(), String>
{
    let value =
        serde_json::json!({
            "version": version,
        });

    write_json_file(
        &alpha_client_version_file(root),
        &value
    )
}


fn update_manifest_url()
    -> Option<String>
{
    env::var(ALPHACLIENT_UPDATE_MANIFEST_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}


fn parse_version_parts(
    version: &str
) -> Vec<u64>
{
    version
        .trim()
        .trim_start_matches('v')
        .split('.')
        .map(|part| {
            part
                .chars()
                .take_while(|character| character.is_ascii_digit())
                .collect::<String>()
                .parse::<u64>()
                .unwrap_or(0)
        })
        .collect()
}


fn version_is_newer(
    latest: &str,
    current: &str
) -> bool
{
    let latest_parts = parse_version_parts(latest);
    let current_parts = parse_version_parts(current);
    let length = latest_parts.len().max(current_parts.len());

    for index in 0..length {
        let latest_part =
            *latest_parts.get(index).unwrap_or(&0);
        let current_part =
            *current_parts.get(index).unwrap_or(&0);

        if latest_part != current_part {
            return latest_part > current_part;
        }
    }

    false
}


fn fetch_alpha_client_manifest()
    -> Result<AlphaClientReleaseManifest, String>
{
    let client = http_client()?;

    // Keep support for a custom manifest. Otherwise, check the official
    // stable Release tag directly instead of downloading the full release list.
    if let Some(url) = update_manifest_url() {
        return client
            .get(&url)
            .send()
            .map_err(|error| format!("Could not download AlphaClient update manifest: {}", error))?
            .error_for_status()
            .map_err(|error| format!("AlphaClient update manifest returned an error: {}", error))?
            .json::<AlphaClientReleaseManifest>()
            .map_err(|error| format!("Could not parse AlphaClient update manifest: {}", error));
    }

    // GitHub can temporarily return 5xx/429 responses or time out.
    // Retry transient failures up to three times with a short backoff.
    let mut release: Option<Value> = None;
    let mut last_error = String::new();

    for attempt in 0..3 {
        let response = client
            .get(ALPHACLIENT_GITHUB_RELEASE_URL)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send();

        match response {
            Ok(response) if response.status().is_success() => {
                release = Some(
                    response
                        .json::<Value>()
                        .map_err(|error| format!("Could not parse the official AlphaClient Release response: {}", error))?
                );
                break;
            }
            Ok(response) => {
                let status = response.status();
                last_error = format!("GitHub Release lookup returned HTTP {}.", status);
                if !(status.is_server_error() || status.as_u16() == 429) || attempt == 2 {
                    return Err(last_error);
                }
            }
            Err(error) => {
                last_error = format!("Could not contact the official AlphaClient GitHub Release: {}", error);
                if attempt == 2 {
                    return Err(last_error);
                }
            }
        }

        std::thread::sleep(Duration::from_secs((attempt + 1) as u64));
    }

    let release = release.ok_or_else(|| {
        if last_error.is_empty() {
            "Could not retrieve the official AlphaClient Release.".to_string()
        } else {
            last_error
        }
    })?;

    let assets = release
        .get("assets")
        .and_then(Value::as_array)
        .ok_or_else(|| "The official AlphaClient Release does not contain an asset list.".to_string())?;
    let changelog = release
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    // The stable Release tag contains the current distributable AlphaClient JAR.
    // Select the highest semantic version if the release contains more than one JAR.
    let mut latest: Option<(Vec<u64>, String, String, String)> = None;

    for asset in assets {
        let asset_name = asset.get("name").and_then(Value::as_str).unwrap_or("");
        let version = asset_name
            .strip_prefix("AlphaClient-")
            .and_then(|name| name.strip_suffix(".jar"))
            .or_else(|| {
                asset_name
                    .strip_prefix("alphaclient-")
                    .and_then(|name| name.strip_suffix(".jar"))
            });

        let version = match version {
            Some(version) if version.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) => version,
            _ => continue,
        };
        let parts = parse_version_parts(version);
        if parts.is_empty() {
            continue;
        }

        let download_url = match asset.get("browser_download_url").and_then(Value::as_str) {
            Some(url) => url.to_string(),
            None => continue,
        };

        let mut sha256 = asset
            .get("digest")
            .and_then(Value::as_str)
            .and_then(|digest| digest.strip_prefix("sha256:"))
            .unwrap_or("")
            .to_string();

        // GitHub does not populate asset digests for every older release.
        if sha256.is_empty() && version == "0.3.81" {
            sha256 = ALPHACLIENT_0_3_81_SHA256.to_string();
        }

        let should_replace = latest.as_ref()
            .map(|(latest_parts, _, _, _)| {
                let length = parts.len().max(latest_parts.len());
                (0..length).find_map(|index| {
                    let candidate = *parts.get(index).unwrap_or(&0);
                    let current = *latest_parts.get(index).unwrap_or(&0);
                    if candidate != current { Some(candidate > current) } else { None }
                }).unwrap_or(false)
            })
            .unwrap_or(true);

        if should_replace {
            latest = Some((parts, version.to_string(), download_url, sha256));
        }
    }

    let (_, version, download_url, sha256) = latest
        .ok_or_else(|| "The official AlphaClient Release does not contain an AlphaClient-<version>.jar asset.".to_string())?;

    if sha256.trim().len() != 64 || !sha256.trim().chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(format!(
            "GitHub release asset AlphaClient-{}.jar has no valid SHA-256 digest. Add a SHA-256 digest/checksum to the Release before publishing updates.",
            version
        ));
    }

    Ok(AlphaClientReleaseManifest {
        version,
        download_url,
        sha256,
        changelog,
    })
}

fn check_alphaclient_update_internal()
    -> Result<AlphaClientUpdateInfo, String>
{
    let root =
        create_alpha_directories()?;

    let current_version =
        installed_alphaclient_version(&root)?;

    let manifest = fetch_alpha_client_manifest()?;

    Ok(
        AlphaClientUpdateInfo {
            current_version: current_version.clone(),
            latest_version: manifest.version.clone(),
            update_available: current_version == "Not installed"
                || current_version == "UNKNOWN"
                || version_is_newer(
                    &manifest.version,
                    &current_version
                ),
            update_configured: true,
            changelog: manifest.changelog,
        }
    )
}


fn sha256_file(
    path: &Path
) -> Result<String, String>
{
    let mut file =
        File::open(path)
            .map_err(|error| {
                format!(
                    "Could not open {} for checksum verification: {}",
                    path.display(),
                    error
                )
            })?;

    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let read =
            file.read(&mut buffer)
                .map_err(|error| {
                    format!(
                        "Could not read {} for checksum verification: {}",
                        path.display(),
                        error
                    )
                })?;

        if read == 0 {
            break;
        }

        hasher.update(&buffer[..read]);
    }

    Ok(
        format!("{:x}", hasher.finalize())
    )
}


fn extract_alpha_client_update(
    archive_path: &Path,
    root: &Path
) -> Result<(), String>
{
    let archive_file =
        File::open(archive_path)
            .map_err(|error| {
                format!(
                    "Could not open AlphaClient update archive: {}",
                    error
                )
            })?;

    let mut archive =
        ZipArchive::new(archive_file)
            .map_err(|error| {
                format!(
                    "Could not read AlphaClient update archive: {}",
                    error
                )
            })?;

    for index in 0..archive.len() {
        let mut entry =
            archive.by_index(index)
                .map_err(|error| {
                    format!(
                        "Could not read AlphaClient update entry: {}",
                        error
                    )
                })?;

        let enclosed_name =
            entry
                .enclosed_name()
                .ok_or_else(|| {
                    "AlphaClient update archive contains an unsafe file path.".to_string()
                })?
                .to_path_buf();

        let destination =
            root.join(enclosed_name);

        if entry.is_dir() {
            fs::create_dir_all(&destination)
                .map_err(|error| {
                    format!(
                        "Could not create AlphaClient update directory {}: {}",
                        destination.display(),
                        error
                    )
                })?;
            continue;
        }

        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| {
                    format!(
                        "Could not create AlphaClient update directory {}: {}",
                        parent.display(),
                        error
                    )
                })?;
        }

        let mut output =
            File::create(&destination)
                .map_err(|error| {
                    format!(
                        "Could not create AlphaClient update file {}: {}",
                        destination.display(),
                        error
                    )
                })?;

        std::io::copy(&mut entry, &mut output)
            .map_err(|error| {
                format!(
                    "Could not extract AlphaClient update file {}: {}",
                    destination.display(),
                    error
                )
            })?;
    }

    Ok(())
}


fn update_alphaclient_internal()
    -> Result<String, String>
{
    let root = create_alpha_directories()?;
    let current_version = installed_alphaclient_version(&root)?;
    let internal_dir = alpha_client_internal_directory(&root);
    fs::create_dir_all(&internal_dir)
        .map_err(|error| format!("Could not create AlphaClient internal directory: {}", error))?;
    let (client_destination, bootstrap_destination) =
        alpha_client_internal_artifact_paths(&root);

    // Prefer a complete local development build. Both artifacts are mandatory:
    // the client CoreMod and the separate early Mixin bootstrap must match.
    if let Ok(local_jar) = find_built_alphastaffmod_jar() {
        let local_bootstrap = find_built_alphabootstrap_jar()?;
        if let Some(local_version) = alphastaffmod_version_from_jar(&local_jar) {
            let client_matches = client_destination.is_file()
                && fs::read(&client_destination).ok() == fs::read(&local_jar).ok();
            let bootstrap_matches = bootstrap_destination.is_file()
                && fs::read(&bootstrap_destination).ok() == fs::read(&local_bootstrap).ok();

            if !client_matches || !bootstrap_matches {
                replace_internal_artifacts(
                    &local_jar,
                    &local_bootstrap,
                    &root
                )?;
            }

            remove_legacy_alphaclient_mods(&root);
            write_installed_alphaclient_version(&root, &local_version)?;
            return Ok(format!(
                "Using local AlphaClient build {} with its internal bootstrap.",
                local_version
            ));
        }
    }

    let manifest = fetch_alpha_client_manifest()?;
    let installed_jar_version = if client_destination.is_file() {
        alphastaffmod_version_from_jar(&client_destination)
    } else {
        None
    };

    let jar_missing = !client_destination.is_file();
    let bootstrap_missing = !bootstrap_destination.is_file();
    let jar_version_mismatch = installed_jar_version
        .as_deref()
        .map(|version| parse_version_parts(version) != parse_version_parts(&manifest.version))
        .unwrap_or(true);
    let manifest_is_newer = version_is_newer(&manifest.version, &current_version);

    if !jar_missing && !bootstrap_missing && !jar_version_mismatch && !manifest_is_newer {
        remove_legacy_alphaclient_mods(&root);
        return Ok(format!(
            "AlphaClient {} and its internal bootstrap are already up to date.",
            installed_jar_version.as_deref().unwrap_or(&current_version)
        ));
    }

    let downloads_dir = root.join("downloads");
    fs::create_dir_all(&downloads_dir)
        .map_err(|error| format!("Could not create AlphaClient downloads directory: {}", error))?;
    let client_download = downloads_dir.join(ALPHACLIENT_UPDATE_ZIP_NAME);
    let bootstrap_download = downloads_dir.join("AlphaBootstrap.jar.download");
    let client = http_client()?;

    download_file(&client, &manifest.download_url, &client_download)?;

    let expected_client_hash = manifest.sha256.trim().to_ascii_lowercase();
    if expected_client_hash.len() != 64
        || !expected_client_hash.chars().all(|character| character.is_ascii_hexdigit())
    {
        let _ = fs::remove_file(&client_download);
        return Err("AlphaClient release has an invalid SHA-256 checksum.".to_string());
    }
    let actual_client_hash = sha256_file(&client_download)?.to_ascii_lowercase();

    if actual_client_hash != expected_client_hash {
        let _ = fs::remove_file(&client_download);
        return Err(format!(
            "AlphaClient update checksum mismatch. Expected {}, got {}.",
            expected_client_hash, actual_client_hash
        ));
    }
    if !jar_is_alphastaffmod(&client_download) {
        let _ = fs::remove_file(&client_download);
        return Err("The downloaded AlphaClient artifact is not a valid AlphaClient JAR.".to_string());
    }

    if let Err(error) = extract_alphaclient_bootstrap(
        &client_download,
        &bootstrap_download
    ) {
        let _ = fs::remove_file(&client_download);
        let _ = fs::remove_file(&bootstrap_download);
        return Err(error);
    }

    replace_internal_artifacts(
        &client_download,
        &bootstrap_download,
        &root
    )?;
    remove_legacy_alphaclient_mods(&root);
    write_installed_alphaclient_version(&root, &manifest.version)?;
    let _ = fs::remove_file(&client_download);
    let _ = fs::remove_file(&bootstrap_download);

    Ok(format!(
        "AlphaClient updated from {} to {} with its internal bootstrap.",
        current_version, manifest.version
    ))
}

// ============================================================
// OPTIFINE INSTALLATION
// ============================================================

// Download OptiFine from its official host and install it as a Forge mod.
// OptiFine is not bundled with AlphaClient or redistributed by AlphaLauncher.
fn ensure_optifine_installed(
    root: &Path,
    client: &Client
) -> Result<(), String>
{
    let mods_dir = root.join("mods");
    fs::create_dir_all(&mods_dir).map_err(|error| {
        format!("Could not create mods directory: {}", error)
    })?;

    let installed = mods_dir.join(OPTIFINE_FILE_NAME);
    if installed.is_file() && is_valid_optifine_jar(&installed) {
        return Ok(());
    }

    let download_dir = root.join("downloads");
    fs::create_dir_all(&download_dir).map_err(|error| {
        format!("Could not create download directory: {}", error)
    })?;
    let temporary = download_dir.join(format!("{}.part", OPTIFINE_FILE_NAME));
    let _ = fs::remove_file(&temporary);

    if let Err(error) = download_optifine_from_official_page(client, &temporary) {
        let _ = fs::remove_file(&temporary);
        let _ = open_browser("https://optifine.net/downloads");
        return Err(format!(
            "OptiFine could not be downloaded automatically from its official website.              The official download page has been opened. Download OptiFine 1.8.9 HD U M5,              then place {} in {} and press Play again. Details: {}",
            OPTIFINE_FILE_NAME,
            mods_dir.display(),
            error
        ));
    }

    if !is_valid_optifine_jar(&temporary) {
        let _ = fs::remove_file(&temporary);
        let _ = open_browser("https://optifine.net/downloads");
        return Err(
            "The official OptiFine download did not return a valid JAR. The official download page has been opened; download OptiFine 1.8.9 HD U M5 and place the JAR in the AlphaClient mods folder, then press Play again.".to_string()
        );
    }

    if installed.exists() {
        fs::remove_file(&installed).map_err(|error| {
            format!("Could not replace the invalid OptiFine file: {}", error)
        })?;
    }
    fs::rename(&temporary, &installed).or_else(|_| {
        fs::copy(&temporary, &installed).map(|_| ())
    }).map_err(|error| {
        format!("Could not install OptiFine into the mods folder: {}", error)
    })?;
    let _ = fs::remove_file(&temporary);

    Ok(())
}

fn download_optifine_from_official_page(
    client: &Client,
    destination: &Path
) -> Result<(), String>
{
    // OptiFine's download endpoint requires a short-lived token generated by
    // its download page. Fetch the page first and follow its current Download link.
    let page = client.get(OPTIFINE_DOWNLOAD_PAGE_URL)
        .header("Referer", "https://optifine.net/downloads")
        .send()
        .map_err(|error| format!("Could not open official OptiFine download page: {}", error))?;

    if !page.status().is_success() {
        return Err(format!("Official OptiFine page returned HTTP {}.", page.status()));
    }

    let html = page.text()
        .map_err(|error| format!("Could not read official OptiFine download page: {}", error))?;

    // The official page's link markup can use either quote style and HTML-escaped
    // query separators. Search the page itself rather than assuming href="...".
    let needle = "downloadx?f=OptiFine_1.8.9_HD_U_M5.jar";
    let mut download_url: Option<String> = None;
    if let Some(position) = html.find(needle) {
        let link_start = html[..position].rfind(['"', '\''])
            .map(|index| index + 1)
            .unwrap_or(position);
        let candidate = &html[link_start..];
        let link_end = candidate.find(['"', '\'', '<', ' ', '\r', '\n'])
            .unwrap_or(candidate.len());
        let href = candidate[..link_end].replace("&amp;", "&");
        let href = if href.starts_with("http://") || href.starts_with("https://") {
            href
        } else {
            Url::parse(OPTIFINE_DOWNLOAD_PAGE_URL)
                .and_then(|base| base.join(&href))
                .map_err(|error| format!("Invalid official OptiFine download link: {}", error))?
                .to_string()
        };
        download_url = Some(href);
    }

    let url = download_url.ok_or_else(|| {
        "The official OptiFine page did not provide its current download link. The download may be temporarily unavailable.".to_string()
    })?;

    let mut response = client.get(&url)
        .header("Referer", OPTIFINE_DOWNLOAD_PAGE_URL)
        .send()
        .map_err(|error| format!("OptiFine JAR download request failed: {}", error))?;

    if !response.status().is_success() {
        return Err(format!("Official OptiFine download returned HTTP {}.", response.status()));
    }

    let mut file = File::create(destination)
        .map_err(|error| format!("Could not create temporary OptiFine file: {}", error))?;
    std::io::copy(&mut response, &mut file)
        .map_err(|error| format!("Could not save OptiFine download: {}", error))?;
    file.flush()
        .map_err(|error| format!("Could not finish saving OptiFine download: {}", error))?;

    Ok(())
}

fn is_valid_optifine_jar(path: &Path) -> bool {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let mut archive = match ZipArchive::new(file) {
        Ok(archive) => archive,
        Err(_) => return false,
    };
    (0..archive.len()).any(|index| {
        archive.by_index(index)
            .map(|entry| entry.name().starts_with("optifine/"))
            .unwrap_or(false)
    })
}

// ============================================================
// INSTALLATION
// ============================================================

fn install_alphaclient_internal()
    -> Result<String, String>
{
    let root =
        create_alpha_directories()?;

    let java =
        find_java_8()?;

    let client =
        http_client()?;

    ensure_optifine_installed(&root, &client)?;

    download_minecraft_1_8_9(
        &root,
        &client
    )?;

    install_forge_from_installer(
        &root,
        &client
    )?;

    let vanilla_json_path =
        root
            .join("versions")
            .join(MINECRAFT_VERSION)
            .join(
                format!(
                    "{}.json",
                    MINECRAFT_VERSION
                )
            );

    let forge_json_path =
        root
            .join("versions")
            .join(FORGE_VERSION_NAME)
            .join(
                format!(
                    "{}.json",
                    FORGE_VERSION_NAME
                )
            );

    let vanilla_json =
        read_json_file(
            &vanilla_json_path
        )?;

    let forge_json =
        read_json_file(
            &forge_json_path
        )?;

    download_metadata_libraries(
        &root,
        &client,
        &vanilla_json
    )?;

    download_metadata_libraries(
        &root,
        &client,
        &forge_json
    )?;

    let asset_index =
        download_assets(
            &root,
            &client,
            &vanilla_json
        )?;

    let natives_dir =
        root
            .join("runtime")
            .join("natives");

    download_native_libraries(
        &root,
        &client,
        &vanilla_json,
        &natives_dir
    )?;

    download_native_libraries(
        &root,
        &client,
        &forge_json,
        &natives_dir
    )?;

    let forge_jar =
        root
            .join("libraries")
            .join("net")
            .join("minecraftforge")
            .join("forge")
            .join(
                "1.8.9-11.15.1.2318-1.8.9"
            )
            .join(
                FORGE_UNIVERSAL_JAR_NAME
            );

    let minecraft_jar =
        root
            .join("versions")
            .join(MINECRAFT_VERSION)
            .join(
                format!(
                    "{}.jar",
                    MINECRAFT_VERSION
                )
            );

    if !minecraft_jar.exists()
        || !forge_jar.exists()
        || !forge_json_path.exists()
    {
        return Err(
            "Installation incomplete: Minecraft or Forge files are missing."
                .to_string()
        );
    }

    if !alpha_client_version_file(&root).exists() {
        write_installed_alphaclient_version(
            &root,
            ALPHACLIENT_VERSION
        )?;
    }

    let (internal_client_path, _) = alpha_client_internal_artifact_paths(&root);
    if !internal_client_path.is_file() && find_built_alphastaffmod_jar().is_ok() {
        copy_alphaclient_internal_artifacts(&root)?;
    }

    Ok(
        format!(
            "AlphaClient {} base installation is ready. Java: {}. Minecraft {} + Forge {}. Asset index: {}. Internal client artifact: {}.",
            ALPHACLIENT_VERSION,
            java.display(),
            MINECRAFT_VERSION,
            FORGE_VERSION,
            asset_index,
            internal_client_path.display()
        )
    )
}


// ============================================================
// ALPHA STORE AUTHENTICATION AND SUPABASE RPC
// ============================================================
const ALPHA_STORE_SUPABASE_URL: &str = "https://lescvpixttmmbnaluidd.supabase.co";
const ALPHA_STORE_SUPABASE_PUBLISHABLE_KEY: &str = "sb_publishable_DEeIl6IL4mPXiEx6SaJ3EQ_OvNhEPP8";
static ALPHA_STORE_AUTH_TOKEN: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn alpha_store_auth_token_state() -> &'static Mutex<Option<String>> {
    ALPHA_STORE_AUTH_TOKEN.get_or_init(|| Mutex::new(None))
}
fn alpha_store_discord_webhook_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new("com.alphaclient.launcher", "alpha-store-discord-webhook")
        .map_err(|e| format!("Could not access the Discord webhook credential store: {}", e))
}
fn validate_alpha_store_discord_webhook(value: &str) -> Result<(), String> {
    let parsed = Url::parse(value).map_err(|_| "Enter a valid Discord webhook URL.".to_string())?;
    let host = parsed.host_str().unwrap_or_default();
    let segments: Vec<&str> = parsed.path_segments().map(|parts| parts.collect()).unwrap_or_default();
    if parsed.scheme() != "https" || !matches!(host, "discord.com" | "discordapp.com")
        || segments.len() != 4 || segments[0] != "api" || segments[1] != "webhooks"
        || segments[2].is_empty() || segments[3].is_empty() {
        return Err("Only valid HTTPS Discord webhook URLs are supported.".to_string());
    }
    Ok(())
}
fn alpha_store_rpc(command: &str, args: Value) -> Result<Value, String> {
    let token = alpha_store_auth_token_state().lock()
        .map_err(|_| "Could not access the Alpha Account Store session.".to_string())?
        .clone().ok_or_else(|| "Sign in with your Alpha Account to use the Store.".to_string())?;
    let response = Client::builder().timeout(Duration::from_secs(30))
        .user_agent(format!("AlphaLauncher/{}", ALPHACLIENT_VERSION)).build()
        .map_err(|e| format!("Could not create the Store connection: {}", e))?
        .post(format!("{}/rest/v1/rpc/{}", ALPHA_STORE_SUPABASE_URL, if matches!(command, "get_vote" | "cast_vote" | "claim_mission" | "open_xbox" | "claim_set" | "claim_event_gift" | "redeem_bonus_code" | "claim_achievement" | "admin_bank_mint" | "wallet_command") { "alpha_store_extension_command" } else { "alpha_store_command" }))
        .header("apikey", ALPHA_STORE_SUPABASE_PUBLISHABLE_KEY).bearer_auth(token)
        .json(&json!({"p_command":command,"p_args":args})).send()
        .map_err(|e| format!("Could not reach the Alpha Store service: {}", e))?;
    let status = response.status();
    let body = response.text().map_err(|e| format!("Could not read the Alpha Store response: {}", e))?;
    if !status.is_success() {
        let parsed = serde_json::from_str::<Value>(&body).ok();
        let message = parsed.as_ref().and_then(|v|v.get("message").and_then(Value::as_str))
            .or_else(||parsed.as_ref().and_then(|v|v.get("hint").and_then(Value::as_str))).unwrap_or(body.as_str());
        return Err(format!("Alpha Store request failed ({}): {}",status,message));
    }
    serde_json::from_str::<Value>(&body).map_err(|e|format!("Alpha Store returned an invalid response: {}",e))
}
fn emit_alpha_store_wallet_update(app: &tauri::AppHandle) { let _ = app.emit("alpha-coins-wallet-updated", ()); }
#[tauri::command]
fn set_store_auth_token(access_token: Option<String>) -> Result<(), String> {
    let token=access_token.map(|v|v.trim().to_string()).filter(|v|!v.is_empty());
    if token.as_ref().is_some_and(|v|v.len()>16384){return Err("The Alpha Account session token is invalid.".to_string());}
    *alpha_store_auth_token_state().lock().map_err(|_|"Could not update the Alpha Account Store session.".to_string())?=token;
    Ok(())
}

// ============================================================
// ALPHA STORE PLAYER COMMANDS
// ============================================================
fn alpha_level_rest_get(client:&Client,path:&str,token:&str)->Result<Value,String>{
    let response=client.get(format!("{}/rest/v1/{}",ALPHA_STORE_SUPABASE_URL,path))
        .header("apikey",ALPHA_STORE_SUPABASE_PUBLISHABLE_KEY)
        .header("Accept","application/json")
        .bearer_auth(token)
        .send().map_err(|e|format!("Could not reach Alpha Level: {}",e))?;
    let status=response.status();
    let body=response.text().map_err(|e|format!("Could not read Alpha Level response: {}",e))?;
    if !status.is_success(){
        let detail=serde_json::from_str::<Value>(&body).ok()
            .and_then(|v|v.get("message").or_else(||v.get("msg")).or_else(||v.get("error_description"))
                .and_then(Value::as_str).map(str::to_string))
            .unwrap_or_else(||"The Alpha Level service rejected the request.".to_string());
        return Err(format!("Alpha Level request failed ({}): {}",status,detail));
    }
    serde_json::from_str::<Value>(&body).map_err(|e|format!("Alpha Level returned invalid data: {}",e))
}

#[tauri::command]
fn get_alpha_level_overview()->Result<Value,String>{
    let token=alpha_store_auth_token_state().lock()
        .map_err(|_|"Could not access the Alpha Account Store session.".to_string())?
        .clone().ok_or_else(||"Sign in with your Alpha Account to view Alpha Level.".to_string())?;
    let client=Client::builder().timeout(Duration::from_secs(8)).build()
        .map_err(|e|format!("Could not create the Alpha Level connection: {}",e))?;
    let user_response=client.get(format!("{}/auth/v1/user",ALPHA_STORE_SUPABASE_URL))
        .header("apikey",ALPHA_STORE_SUPABASE_PUBLISHABLE_KEY)
        .header("Accept","application/json")
        .bearer_auth(&token)
        .send().map_err(|e|format!("Could not verify the Alpha Account: {}",e))?;
    if !user_response.status().is_success(){
        return Err("The Alpha Account session is invalid or expired. Sign in again.".to_string());
    }
    let user:Value=user_response.json().map_err(|e|format!("Could not read the Alpha Account identity: {}",e))?;
    let user_id=user.get("id").and_then(Value::as_str)
        .ok_or_else(||"The Alpha Account identity is missing.".to_string())?;
    if user_id.is_empty()||!user_id.chars().all(|c|c.is_ascii_hexdigit()||c=='-'){
        return Err("The Alpha Account identity is invalid.".to_string());
    }
    let profile_path=format!("alpha_level_profiles?select=total_xp&user_id=eq.{}&limit=1",user_id);
    let profiles=alpha_level_rest_get(&client,&profile_path,&token)?;
    let curve=alpha_level_rest_get(&client,"alpha_level_curve?select=level,xp_required&order=level.asc",&token)?;
    let levels=alpha_level_rest_get(&client,"alpha_level_levels?select=level,level_id&order=level.asc",&token)?;
    if !profiles.is_array()||!curve.is_array()||!levels.is_array(){
        return Err("The Alpha Level service returned an unexpected data format.".to_string());
    }
    let total_xp=profiles.as_array().and_then(|rows|rows.first())
        .and_then(|row|row.get("total_xp")).and_then(Value::as_u64).unwrap_or(0);
    Ok(json!({"total_xp":total_xp,"curve":curve,"levels":levels}))
}

#[tauri::command] fn get_store_state()->Result<Value,String>{alpha_store_rpc("get_store_state",json!({}))}
#[tauri::command]
fn purchase(app:tauri::AppHandle,id:String)->Result<bool,String>{
    let result=alpha_store_rpc("purchase",json!({"id":id}))?;
    let ok=result.as_bool().ok_or_else(||"The Store returned an invalid purchase result.".to_string())?;
    if ok{emit_alpha_store_wallet_update(&app);} Ok(ok)
}
#[tauri::command]
fn gift_item(app:tauri::AppHandle,item_id:String,to:String,message:Option<String>)->Result<Value,String>{
    let r=alpha_store_rpc("gift_item",json!({"itemId":item_id,"to":to,"message":message}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);} Ok(r)
}
#[tauri::command]
fn redeem_code(app:tauri::AppHandle,code:String)->Result<Value,String>{
    let r=alpha_store_rpc("redeem_code",json!({"code":code}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);} Ok(r)
}
#[tauri::command]
fn claim_daily_reward(app:tauri::AppHandle)->Result<Value,String>{
    let r=alpha_store_rpc("claim_daily_reward",json!({}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);} Ok(r)
}
#[tauri::command]
fn claim_start_coins(app:tauri::AppHandle)->Result<Value,String>{
    let r=alpha_store_rpc("claim_start_coins",json!({}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);} Ok(r)
}
#[tauri::command]
fn open_mystery_box(app:tauri::AppHandle)->Result<Value,String>{
    let r=alpha_store_rpc("open_mystery_box",json!({}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);} Ok(r)
}
#[tauri::command]
fn open_box(app:tauri::AppHandle,id:String)->Result<Value,String>{
    let r=alpha_store_rpc("open_box",json!({"id":id}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);} Ok(r)
}
#[tauri::command]
fn submit_support_ticket(player:String,category:String,item:String,item_id:Option<String>,text:String,at:Option<String>)->Result<Value,String>{
    alpha_store_rpc("submit_support_ticket",json!({"player":player,"category":category,"item":item,"itemId":item_id,"text":text,"at":at}))
}
#[tauri::command] fn get_notifications()->Result<Value,String>{alpha_store_rpc("get_notifications",json!({}))}
#[tauri::command]
fn mark_notifications_read(ids:Vec<String>)->Result<Value,String>{alpha_store_rpc("mark_notifications_read",json!({"ids":ids}))}
#[tauri::command]
fn send_notification(to:String,r#type:String,title:String,text:String)->Result<Value,String>{
    alpha_store_rpc("send_notification",json!({"to":to,"type":r#type,"title":title,"text":text}))
}
#[tauri::command]
fn upload_store_cape_frame(data_url:String)->Result<String,String>{
    let encoded=data_url.strip_prefix("data:image/png;base64,")
        .ok_or_else(||"Cape upload requires a PNG image.".to_string())?;
    let bytes=base64::Engine::decode(&base64::engine::general_purpose::STANDARD,encoded)
        .map_err(|_|"Cape image data is invalid.".to_string())?;
    if bytes.is_empty()||bytes.len()>8*1024*1024{return Err("Cape PNG must be between 1 byte and 8 MB.".to_string());}
    let token=alpha_store_auth_token_state().lock()
        .map_err(|_|"Could not access the Alpha Account Store session.".to_string())?
        .clone().ok_or_else(||"Sign in with your Alpha Account to upload cape images.".to_string())?;
    let object_path=format!("store/capes/{:032x}.png",rand::random::<u128>());
    let endpoint=format!("{}/storage/v1/object/cosmetics/{}",ALPHA_STORE_SUPABASE_URL,object_path);
    let response=Client::builder().timeout(Duration::from_secs(60))
        .user_agent(format!("AlphaLauncher/{}",ALPHACLIENT_VERSION)).build()
        .map_err(|e|format!("Could not create the Cosmetics Storage connection: {}",e))?
        .post(endpoint).header("apikey",ALPHA_STORE_SUPABASE_PUBLISHABLE_KEY)
        .bearer_auth(token).header("Content-Type","image/png")
        .header("x-upsert","false").body(bytes).send()
        .map_err(|e|format!("Could not upload cape image to Cosmetics Storage: {}",e))?;
    let status=response.status();
    if !status.is_success(){let body=response.text().unwrap_or_default();return Err(format!("Cosmetics Storage upload failed ({}): {}",status,body.chars().take(240).collect::<String>()));}
    Ok(format!("{}/storage/v1/object/public/cosmetics/{}",ALPHA_STORE_SUPABASE_URL,object_path))
}
#[tauri::command]
fn save_store_config(config:Value)->Result<Value,String>{alpha_store_rpc("save_store_config",json!({"config":config}))}

#[tauri::command]
fn get_vote(round:String)->Result<Value,String>{alpha_store_rpc("get_vote",json!({"round":round}))}
#[tauri::command]
fn cast_vote(round:String,option_id:String)->Result<Value,String>{alpha_store_rpc("cast_vote",json!({"round":round,"optionId":option_id}))}
#[tauri::command]
fn claim_mission(app:tauri::AppHandle,id:String,period:String)->Result<Value,String>{
    let r=alpha_store_rpc("claim_mission",json!({"id":id,"period":period}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}
    Ok(r)
}
#[tauri::command]
fn open_xbox(app:tauri::AppHandle,id:String)->Result<Value,String>{
    let r=alpha_store_rpc("open_xbox",json!({"id":id}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}
    Ok(r)
}
#[tauri::command]
fn claim_set(app:tauri::AppHandle,key:String)->Result<Value,String>{
    let r=alpha_store_rpc("claim_set",json!({"key":key}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}
    Ok(r)
}
#[tauri::command]
fn claim_event_gift(app:tauri::AppHandle,key:String)->Result<Value,String>{
    let r=alpha_store_rpc("claim_event_gift",json!({"key":key}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}
    Ok(r)
}
#[tauri::command]
fn redeem_bonus_code(app:tauri::AppHandle,code:String)->Result<Value,String>{
    let r=alpha_store_rpc("redeem_bonus_code",json!({"code":code}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}
    Ok(r)
}
#[tauri::command]
fn claim_achievement(app:tauri::AppHandle,id:String)->Result<Value,String>{
    let r=alpha_store_rpc("claim_achievement",json!({"id":id}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}
    Ok(r)
}
#[tauri::command]
fn admin_bank_mint(app:tauri::AppHandle,amount:i64,reason:Option<String>)->Result<Value,String>{
    let r=alpha_store_rpc("admin_bank_mint",json!({"amount":amount,"reason":reason.unwrap_or_else(||"Generated by Founder".to_string())}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}
    Ok(r)
}
#[tauri::command]
fn store_wallet_command(app:tauri::AppHandle,command:String,args:Option<Value>)->Result<Value,String>{
    let r=alpha_store_rpc("wallet_command",json!({"action":command,"args":args.unwrap_or_else(||json!({}))}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}
    Ok(r)
}

// ============================================================
// ALPHA STORE ADMIN COMMANDS
// ============================================================
#[tauri::command] fn admin_list_versions()->Result<Value,String>{alpha_store_rpc("admin_list_versions",json!({}))}
#[tauri::command] fn admin_list_players()->Result<Value,String>{alpha_store_rpc("admin_list_players",json!({}))}
#[tauri::command] fn admin_list_purchases()->Result<Value,String>{alpha_store_rpc("admin_list_purchases",json!({}))}
#[tauri::command]
fn admin_give_coins(app:tauri::AppHandle,player_id:String,amount:i64)->Result<Value,String>{
    let r=alpha_store_rpc("admin_give_coins",json!({"playerId":player_id,"amount":amount}))?;emit_alpha_store_wallet_update(&app);Ok(r)
}
#[tauri::command]
fn admin_give_item(player_id:String,item_id:String)->Result<Value,String>{alpha_store_rpc("admin_give_item",json!({"playerId":player_id,"itemId":item_id}))}
#[tauri::command]
fn admin_remove_item(player_id:String,item_id:String)->Result<Value,String>{alpha_store_rpc("admin_remove_item",json!({"playerId":player_id,"itemId":item_id}))}
#[tauri::command]
fn admin_refund(app:tauri::AppHandle,purchase:Value)->Result<Value,String>{
    let r=alpha_store_rpc("admin_refund",json!({"purchase":purchase}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}Ok(r)
}
#[tauri::command] fn admin_list_codes()->Result<Value,String>{alpha_store_rpc("admin_list_codes",json!({}))}
#[tauri::command]
fn admin_save_code(code:Value)->Result<Value,String>{alpha_store_rpc("admin_save_code",json!({"code":code}))}
#[tauri::command]
fn admin_save_codes(codes:Value)->Result<Value,String>{alpha_store_rpc("admin_save_codes",json!({"codes":codes}))}
#[tauri::command]
fn admin_delete_code(code:String)->Result<Value,String>{alpha_store_rpc("admin_delete_code",json!({"code":code}))}
#[tauri::command] fn admin_bank_state()->Result<Value,String>{alpha_store_rpc("admin_bank_state",json!({}))}
#[tauri::command]
fn admin_bank_payout(app:tauri::AppHandle,player_ids:Vec<String>,amount:i64,reason:String)->Result<Value,String>{
    let r=alpha_store_rpc("admin_bank_payout",json!({"playerIds":player_ids,"amount":amount,"reason":reason}))?;
    if r.get("ok").and_then(Value::as_bool)==Some(true){emit_alpha_store_wallet_update(&app);}Ok(r)
}
#[tauri::command] fn admin_list_staff()->Result<Value,String>{alpha_store_rpc("admin_list_staff",json!({}))}
#[tauri::command]
fn admin_save_staff(member:Value)->Result<Value,String>{alpha_store_rpc("admin_save_staff",json!({"member":member}))}
#[tauri::command]
fn admin_remove_staff(id:String)->Result<Value,String>{alpha_store_rpc("admin_remove_staff",json!({"id":id}))}
#[tauri::command]
fn admin_log(entry:Value)->Result<Value,String>{alpha_store_rpc("admin_log",json!({"entry":entry}))}
#[tauri::command] fn admin_list_logs()->Result<Value,String>{alpha_store_rpc("admin_list_logs",json!({}))}
#[tauri::command] fn admin_get_mod_state()->Result<Value,String>{alpha_store_rpc("admin_get_mod_state",json!({}))}
#[tauri::command]
fn admin_save_mod_state(state:Value)->Result<Value,String>{alpha_store_rpc("admin_save_mod_state",json!({"state":state}))}
#[tauri::command]
fn admin_freeze_player(player:String,reason:String,until:Option<String>)->Result<Value,String>{
    alpha_store_rpc("admin_freeze_player",json!({"player":player,"reason":reason,"until":until}))
}
#[tauri::command]
fn admin_unfreeze_player(player:String)->Result<Value,String>{alpha_store_rpc("admin_unfreeze_player",json!({"player":player}))}
#[tauri::command] fn admin_get_team_data()->Result<Value,String>{alpha_store_rpc("admin_get_team_data",json!({}))}
#[tauri::command]
fn admin_save_team_data(data:Value)->Result<Value,String>{alpha_store_rpc("admin_save_team_data",json!({"data":data}))}
#[tauri::command] fn admin_list_support_tickets()->Result<Value,String>{alpha_store_rpc("admin_list_support_tickets",json!({}))}
#[tauri::command]
fn admin_update_support_ticket(id:String,status:String,r#case:Option<String>,done_at:Option<String>,by:Option<String>)->Result<Value,String>{
    alpha_store_rpc("admin_update_support_ticket",json!({"id":id,"status":status,"case":r#case,"doneAt":done_at,"by":by}))
}
#[tauri::command]
fn admin_send_reply(player:String,ticket:Option<String>,template:Option<String>,text:String)->Result<Value,String>{
    alpha_store_rpc("admin_send_reply",json!({"player":player,"ticket":ticket,"template":template,"text":text}))
}
#[tauri::command]
fn admin_get_integrations()->Result<Value,String>{
    let mut r=alpha_store_rpc("admin_get_integrations",json!({}))?;
    let entry=alpha_store_discord_webhook_entry()?;
    let tail=match entry.get_password(){
        Ok(v)=>v.chars().rev().take(6).collect::<String>().chars().rev().collect::<String>(),
        Err(keyring::Error::NoEntry)=>String::new(),
        Err(e)=>return Err(format!("Could not read the saved Discord webhook: {}",e))
    };
    if let Some(o)=r.as_object_mut(){o.insert("tail".to_string(),json!(tail));}Ok(r)
}
#[tauri::command]
fn admin_save_integrations(url:Option<String>,big:i64,on:Value,clear:bool)->Result<Value,String>{
    if let Some(v)=url.as_ref().filter(|v|!v.trim().is_empty()){validate_alpha_store_discord_webhook(v.trim())?;}
    let r=alpha_store_rpc("admin_save_integrations",json!({"big":big,"on":on}))?;
    let entry=alpha_store_discord_webhook_entry()?;
    if clear {
        match entry.delete_credential(){Ok(())|Err(keyring::Error::NoEntry)=>{},Err(e)=>return Err(format!("Could not remove the saved Discord webhook: {}",e))}
    } else if let Some(v)=url.filter(|v|!v.trim().is_empty()){entry.set_password(v.trim()).map_err(|e|format!("Could not securely save the Discord webhook: {}",e))?;}
    Ok(r)
}
#[tauri::command]
fn admin_test_webhook()->Result<Value,String>{
    let permission=alpha_store_rpc("admin_test_webhook",json!({}))?;
    if permission.get("ok").and_then(Value::as_bool)!=Some(true){return Ok(json!({"ok":false}));}
    let entry=alpha_store_discord_webhook_entry()?;
    let webhook=match entry.get_password(){Ok(v)=>v,Err(keyring::Error::NoEntry)=>return Ok(json!({"ok":false})),Err(e)=>return Err(format!("Could not read the saved Discord webhook: {}",e))};
    validate_alpha_store_discord_webhook(&webhook)?;
    let response=Client::builder().timeout(Duration::from_secs(15)).build()
        .map_err(|e|format!("Could not create the Discord connection: {}",e))?
        .post(&webhook).json(&json!({"content":"AlphaClient Store integration test. Your Discord webhook is connected."}))
        .send().map_err(|e|format!("Could not send the Discord test message: {}",e))?;
    if !response.status().is_success(){return Err(format!("Discord rejected the test message (HTTP {}).",response.status()));}
    Ok(json!({"ok":true}))
}

// ============================================================
// TAURI COMMANDS
// ============================================================

#[tauri::command]
fn greet(
    name: &str
) -> String
{
    format!(
        "Hello, {}! You've been greeted from Rust!",
        name
    )
}


#[tauri::command]
async fn launch_alphaclient(
    app: tauri::AppHandle,
    saved_accounts: Vec<MicrosoftAccount>,
    alpha_account_session: Option<AlphaAccountSession>,
) -> Result<String, String> {
    launch_alphaclient_for_server(app, None, saved_accounts, alpha_account_session).await
}

#[tauri::command]
async fn launch_partner_server(
    app: tauri::AppHandle,
    saved_accounts: Vec<MicrosoftAccount>,
    alpha_account_session: Option<AlphaAccountSession>,
) -> Result<String, String> {
    // Start at the Minecraft main menu; let the player choose when to join Alpha.rip.
    launch_alphaclient_for_server(app, None, saved_accounts, alpha_account_session).await
}

async fn launch_alphaclient_for_server(
    app: tauri::AppHandle,
    server: Option<String>,
    saved_accounts: Vec<MicrosoftAccount>,
    alpha_account_session: Option<AlphaAccountSession>
)
    -> Result<String, String>
{
    tauri::async_runtime::spawn_blocking(
        move || {
            let account =
                microsoft_account_state()
                    .lock()
                    .map_err(|_| {
                        "Could not access Microsoft account state."
                            .to_string()
                    })?
                    .clone()
                    .ok_or_else(|| {
                        "Please log in with your Microsoft account before starting AlphaClient."
                            .to_string()
                    })?;

            let access_token =
                minecraft_access_token_state()
                    .lock()
                    .map_err(|_| {
                        "Could not access Minecraft token state."
                            .to_string()
                    })?
                    .clone()
                    .ok_or_else(|| {
                        "Minecraft session token is missing. Please sign in again."
                            .to_string()
                    })?;

            let uuid =
                minecraft_uuid_state()
                    .lock()
                    .map_err(|_| {
                        "Could not access Minecraft UUID state."
                            .to_string()
                    })?
                    .clone()
                    .ok_or_else(|| {
                        "Minecraft UUID is missing. Please sign in again."
                            .to_string()
                    })?;

            let mut client_accounts = saved_accounts;
            if !client_accounts.iter().any(|saved| {
                saved.email.eq_ignore_ascii_case(&account.email)
                    || (!saved.uuid.is_empty() && saved.uuid.eq_ignore_ascii_case(&account.uuid))
            }) {
                client_accounts.insert(0, account.clone());
            }
            client_accounts.truncate(5);
            let saved_accounts_json = serde_json::to_vec(&client_accounts)
                .map_err(|error| format!("Could not prepare saved account metadata: {}", error))?;
            let saved_accounts_encoded = URL_SAFE_NO_PAD.encode(saved_accounts_json);

            install_alphaclient_internal()?;
            update_alphaclient_internal()?;

            let root =
                alpha_client_directory()?;

            let java =
                find_java_8()?;

            let vanilla_json =
                read_json_file(
                    &root
                        .join("versions")
                        .join(MINECRAFT_VERSION)
                        .join(
                            format!(
                                "{}.json",
                                MINECRAFT_VERSION
                            )
                        )
                )?;

            let forge_json =
                read_json_file(
                    &root
                        .join("versions")
                        .join(FORGE_VERSION_NAME)
                        .join(
                            format!(
                                "{}.json",
                                FORGE_VERSION_NAME
                            )
                        )
                )?;

            let asset_index =
                vanilla_json
                    .get("assetIndex")
                    .and_then(|v| {
                        v.get("id")
                    })
                    .and_then(Value::as_str)
                    .unwrap_or("1.8")
                    .to_string();

            let classpath =
                build_classpath(
                    &root,
                    &vanilla_json,
                    &forge_json
                )?;

            let natives_dir =
                root
                    .join("runtime")
                    .join("natives");

            let main_class =
                forge_json
                    .get("mainClass")
                    .and_then(Value::as_str)
                    .unwrap_or(
                        "net.minecraft.launchwrapper.Launch"
                    );

            let game_dir =
                root
                    .to_string_lossy()
                    .to_string();

            let assets_dir =
                root
                    .join("assets")
                    .to_string_lossy()
                    .to_string();

            let natives_path =
                natives_dir
                    .to_string_lossy()
                    .to_string();

            let properties =
                "{}".to_string();

            let mut placeholders =
                std::collections::HashMap::<
                    &str,
                    String
                >::new();

            placeholders.insert(
                "auth_player_name",
                account.name.clone()
            );

            placeholders.insert(
                "version_name",
                FORGE_VERSION_NAME.to_string()
            );

            placeholders.insert(
                "game_directory",
                game_dir.clone()
            );

            placeholders.insert(
                "assets_root",
                assets_dir
            );

            placeholders.insert(
                "assets_index_name",
                asset_index
            );

            placeholders.insert(
                "auth_uuid",
                uuid.clone()
            );

            placeholders.insert(
                "auth_access_token",
                access_token.clone()
            );

            placeholders.insert(
                "auth_session",
                access_token
            );

            placeholders.insert(
                "user_type",
                "mojang".to_string()
            );

            placeholders.insert(
                "version_type",
                format!(
                    "AlphaClient {}",
                    ALPHACLIENT_VERSION
                )
            );

            placeholders.insert(
                "user_properties",
                properties
            );

            let raw_arguments =
                forge_json
                    .get("minecraftArguments")
                    .and_then(Value::as_str)
                    .or_else(|| {
                        vanilla_json
                            .get("minecraftArguments")
                            .and_then(Value::as_str)
                    })
                    .unwrap_or(
                        "${auth_player_name} ${version_name} --gameDir ${game_directory} --assetsDir ${assets_root} --assetIndex ${assets_index_name} --uuid ${auth_uuid} --accessToken ${auth_access_token} --userType ${user_type} --versionType ${version_type}"
                    );

            let game_arguments =
                raw_arguments
                    .split_whitespace()
                    .map(|argument| {
                        replace_launch_placeholders(
                            argument,
                            &placeholders
                        )
                    })
                    .collect::<Vec<_>>();

            // Partner launches pass a JVM property instead of Minecraft's early --server arguments.
            // AlphaClient waits until its main menu is loaded before starting the connection.
            let (account_switch_listener, account_switch_port, account_switch_secret) =
                create_account_switch_listener()?;

            let mut command =
                Command::new(
                    &java
                );

            command
                .current_dir(&root)
                .arg("-Xms512M")
                .arg("-Xmx2G")
                .arg(
                    format!(
                        "-Djava.library.path={}",
                        natives_path
                    )
                )
                .arg(format!("-Dfml.coreMods.load={}", ALPHACLIENT_COREMOD_CLASS));

            if let Some(server_address) = server.as_deref() {
                command.arg(format!("-Dalphaclient.partnerServer={}", server_address));
            }

            command
                .arg(format!("-Dalphaclient.accountSwitchPort={}", account_switch_port))
                .arg(format!("-Dalphaclient.accountSwitchSecret={}", account_switch_secret))
                .arg(format!("-Dalphaclient.savedAccounts={}", saved_accounts_encoded))
                .arg("-cp")
                .arg(classpath)
                .arg(main_class)
                .args(game_arguments)
                // Keep Forge's FMLTweaker first; Alpha's custom tweaker runs
                // in the same LaunchWrapper pass before FML injects CoreMods.
                .arg("--tweakClass")
                .arg(ALPHACLIENT_BOOTSTRAP_TWEAKER_CLASS);

            #[cfg(target_os = "windows")]
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW: keep Minecraft output in Alpha Nexus without opening a console window.

            let mut child = command
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| {
                    format!(
                        "Minecraft could not be started with Java {}: {}",
                        java.display(),
                        e
                    )
                })?;

            let stdout = child.stdout.take()
                .ok_or_else(|| "Could not capture Minecraft standard output.".to_string())?;
            let stderr = child.stderr.take()
                .ok_or_else(|| "Could not capture Minecraft error output.".to_string())?;

            track_minecraft_process(child)?;
            stream_minecraft_output(stdout, app.clone(), "stdout");
            stream_minecraft_output(stderr, app.clone(), "stderr");
            *alpha_account_session_state().lock()
                .map_err(|_| "Could not initialize AlphaClient authentication state.".to_string())? =
                alpha_account_session;
            std::thread::spawn(move || {
                serve_account_switch_requests(account_switch_listener, account_switch_secret);
            });

            Ok(
                format!(
                    "AlphaClient is starting for {}.",
                    account.name
                )
            )
        }
    )
    .await
    .map_err(|error| {
        format!(
            "AlphaClient launch task failed: {}",
            error
        )
    })?
}


fn start_offline_test_internal(
    app: tauri::AppHandle,
    username: String
) -> Result<String, String>
{
    let username =
        username.trim().to_string();

    if username.is_empty() {
        return Err(
            "Enter a test username before starting the offline test.".to_string()
        );
    }

    if username.len() > 16 {
        return Err(
            "The test username may contain at most 16 characters.".to_string()
        );
    }

    if !username
        .chars()
        .all(|character| {
            character.is_ascii_alphanumeric()
                || character == '_'
        })
    {
        return Err(
            "The test username may only contain letters, numbers and underscores.".to_string()
        );
    }

    let root =
        prepare_alpha_client_dev_sandbox()?;

    let java =
        find_java_8()?;

    let vanilla_json_path =
        root
            .join("versions")
            .join(MINECRAFT_VERSION)
            .join(
                format!(
                    "{}.json",
                    MINECRAFT_VERSION
                )
            );

    let forge_json_path =
        root
            .join("versions")
            .join(FORGE_VERSION_NAME)
            .join(
                format!(
                    "{}.json",
                    FORGE_VERSION_NAME
                )
            );

    if !vanilla_json_path.exists() {
        return Err(
            "Minecraft 1.8.9 is not installed yet. Use Install / Repair Selected Client first.".to_string()
        );
    }

    if !forge_json_path.exists() {
        return Err(
            "Forge 1.8.9-11.15.1.2318 is not installed yet. Use Install / Repair Selected Client first.".to_string()
        );
    }

    let vanilla_json =
        read_json_file(
            &vanilla_json_path
        )?;

    let forge_json =
        read_json_file(
            &forge_json_path
        )?;

    let asset_index =
        vanilla_json
            .get("assetIndex")
            .and_then(|value| value.get("id"))
            .and_then(Value::as_str)
            .unwrap_or("1.8")
            .to_string();

    let classpath =
        build_classpath(
            &root,
            &vanilla_json,
            &forge_json
        )?;

    let natives_dir =
        root
            .join("runtime")
            .join("natives");

    let main_class =
        forge_json
            .get("mainClass")
            .and_then(Value::as_str)
            .unwrap_or(
                "net.minecraft.launchwrapper.Launch"
            );

    let game_dir =
        root
            .to_string_lossy()
            .to_string();

    let assets_dir =
        root
            .join("assets")
            .to_string_lossy()
            .to_string();

    let natives_path =
        natives_dir
            .to_string_lossy()
            .to_string();

    // A fixed valid UUID is sufficient for a local/offline test profile.
    // It is deliberately not taken from Microsoft/Minecraft authentication state.
    let offline_uuid =
        "00000000-0000-0000-0000-000000000001".to_string();

    let mut placeholders =
        std::collections::HashMap::<
            &str,
            String
        >::new();

    placeholders.insert(
        "auth_player_name",
        username.clone()
    );

    placeholders.insert(
        "version_name",
        FORGE_VERSION_NAME.to_string()
    );

    placeholders.insert(
        "game_directory",
        game_dir
    );

    placeholders.insert(
        "assets_root",
        assets_dir
    );

    placeholders.insert(
        "assets_index_name",
        asset_index
    );

    placeholders.insert(
        "auth_uuid",
        offline_uuid
    );

    placeholders.insert(
        "auth_access_token",
        "0".to_string()
    );

    placeholders.insert(
        "auth_session",
        "0".to_string()
    );

    placeholders.insert(
        "user_type",
        "legacy".to_string()
    );

    placeholders.insert(
        "version_type",
        format!(
            "AlphaClient {}",
            ALPHACLIENT_VERSION
        )
    );

    placeholders.insert(
        "user_properties",
        "{}".to_string()
    );

    let raw_arguments =
        forge_json
            .get("minecraftArguments")
            .and_then(Value::as_str)
            .or_else(|| {
                vanilla_json
                    .get("minecraftArguments")
                    .and_then(Value::as_str)
            })
            .unwrap_or(
                "${auth_player_name} ${version_name} --gameDir ${game_directory} --assetsDir ${assets_root} --assetIndex ${assets_index_name} --uuid ${auth_uuid} --accessToken ${auth_access_token} --userType ${user_type} --versionType ${version_type}"
            );

    let game_arguments =
        raw_arguments
            .split_whitespace()
            .map(|argument| {
                replace_launch_placeholders(
                    argument,
                    &placeholders
                )
            })
            .collect::<Vec<_>>();

    let mut command =
        Command::new(&java);

    command
        .current_dir(&root)
        .arg("-Xms512M")
        .arg("-Xmx2G")
        .arg(
            format!(
                "-Djava.library.path={}",
                natives_path
            )
        )
        .arg(format!("-Dfml.coreMods.load={}", ALPHACLIENT_COREMOD_CLASS))
        .arg("-cp")
        .arg(classpath)
        .arg(main_class)
        .args(game_arguments)
        .arg("--tweakClass")
        .arg(ALPHACLIENT_BOOTSTRAP_TWEAKER_CLASS);

    #[cfg(target_os = "windows")]
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW: keep Minecraft output in Alpha Nexus without opening a console window.

    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            format!(
                "Minecraft could not be started with Java {}: {}",
                java.display(),
                error
            )
        })?;

    let stdout = child.stdout.take()
        .ok_or_else(|| "Could not capture Minecraft standard output.".to_string())?;
    let stderr = child.stderr.take()
        .ok_or_else(|| "Could not capture Minecraft error output.".to_string())?;

    track_minecraft_process(child)?;
    stream_minecraft_output(stdout, app.clone(), "stdout");
    stream_minecraft_output(stderr, app.clone(), "stderr");

    Ok(
        format!(
            "AlphaClient offline test is starting for {}.",
            username
        )
    )
}


#[tauri::command]
async fn start_offline_test(
    app: tauri::AppHandle,
    username: String
) -> Result<String, String>
{
    tauri::async_runtime::spawn_blocking(
        move || {
            start_offline_test_internal(
                app,
                username
            )
        }
    )
    .await
    .map_err(|error| {
        format!(
            "Offline test launch task failed: {}",
            error
        )
    })?
}


#[tauri::command]
fn get_alphaclient_version()
    -> Result<String, String>
{
    let root =
        create_alpha_directories()?;

    installed_alphaclient_version(&root)
}


#[tauri::command]
async fn check_alphaclient_update()
    -> Result<AlphaClientUpdateInfo, String>
{
    tauri::async_runtime::spawn_blocking(
        check_alphaclient_update_internal
    )
    .await
    .map_err(|error| {
        format!(
            "AlphaClient update check task failed: {}",
            error
        )
    })?
}


#[tauri::command]
async fn update_alphaclient()
    -> Result<String, String>
{
    tauri::async_runtime::spawn_blocking(
        update_alphaclient_internal
    )
    .await
    .map_err(|error| {
        format!(
            "AlphaClient update task failed: {}",
            error
        )
    })?
}


#[tauri::command]
async fn install_alphaclient()
    -> Result<String, String>
{
    tauri::async_runtime::spawn_blocking(
        install_alphaclient_internal
    )
    .await
    .map_err(|error| {
        format!(
            "AlphaClient installation task failed: {}",
            error
        )
    })?
}



fn recording_studio_paths() -> Result<(PathBuf, PathBuf), String> {
    let mods_dir = launcher_mods_directory()?;
    let parent = mods_dir.parent()
        .ok_or_else(|| "Could not determine the AlphaClient directory.".to_string())?;
    Ok((
        mods_dir.join(RECORDING_STUDIO_JAR_NAME),
        parent.join("mods-disabled").join(RECORDING_STUDIO_JAR_NAME),
    ))
}

fn recording_studio_version_from_jar(path: &Path) -> Option<String> {
    let file = File::open(path).ok()?;
    let mut archive = ZipArchive::new(file).ok()?;
    let mut info = archive.by_name("mcmod.info").ok()?;
    let mut contents = String::new();
    info.read_to_string(&mut contents).ok()?;
    let metadata = serde_json::from_str::<Value>(&contents).ok()?;
    metadata.as_array()?.iter()
        .find(|entry| entry.get("modid").and_then(Value::as_str) == Some(RECORDING_STUDIO_MOD_ID))
        .and_then(|entry| entry.get("version").and_then(Value::as_str))
        .map(str::to_string)
}

fn recording_studio_release_asset() -> Result<Option<RecordingStudioReleaseAsset>, String> {
    let client = http_client()?;
    let releases = client
        .get(RECORDING_STUDIO_RELEASES_URL)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .map_err(|error| format!("Could not contact the Alpha Recording Studio release source: {}", error))?
        .error_for_status()
        .map_err(|error| format!("Alpha Recording Studio release lookup failed: {}", error))?
        .json::<Vec<Value>>()
        .map_err(|error| format!("Could not parse Alpha Recording Studio releases: {}", error))?;

    let mut latest: Option<(Vec<u64>, RecordingStudioReleaseAsset)> = None;
    for release in releases {
        if release.get("draft").and_then(Value::as_bool).unwrap_or(false)
            || release.get("prerelease").and_then(Value::as_bool).unwrap_or(false)
        {
            continue;
        }

        let assets = match release.get("assets").and_then(Value::as_array) {
            Some(assets) => assets,
            None => continue,
        };

        for asset in assets {
            let asset_name = asset.get("name").and_then(Value::as_str).unwrap_or("");
            let version = match asset_name
                .strip_prefix(RECORDING_STUDIO_ASSET_PREFIX)
                .and_then(|name| name.strip_suffix(".jar"))
            {
                Some(version) if version.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) => version,
                _ => continue,
            };
            let parts = parse_version_parts(version);
            if parts.is_empty() {
                continue;
            }
            let download_url = match asset.get("browser_download_url").and_then(Value::as_str) {
                Some(url) => url.to_string(),
                None => continue,
            };
            let sha256 = asset.get("digest")
                .and_then(Value::as_str)
                .and_then(|digest| digest.strip_prefix("sha256:"))
                .unwrap_or("")
                .to_string();

            let should_replace = latest.as_ref()
                .map(|(current_parts, _)| {
                    let length = parts.len().max(current_parts.len());
                    (0..length).find_map(|index| {
                        let candidate = *parts.get(index).unwrap_or(&0);
                        let current = *current_parts.get(index).unwrap_or(&0);
                        if candidate != current { Some(candidate > current) } else { None }
                    }).unwrap_or(false)
                })
                .unwrap_or(true);

            if should_replace {
                latest = Some((parts, RecordingStudioReleaseAsset {
                    version: version.to_string(),
                    download_url,
                    sha256,
                }));
            }
        }
    }

    let (_, release) = match latest {
        Some(latest) => latest,
        None => return Ok(None),
    };

    if release.sha256.len() != 64
        || !release.sha256.chars().all(|character| character.is_ascii_hexdigit())
    {
        return Err(format!(
            "The Alpha Recording Studio {} release asset has no valid SHA-256 digest. Add a GitHub SHA-256 asset digest before publishing it to Launcher users.",
            release.version
        ));
    }

    Ok(Some(release))
}

fn recording_studio_file_sha256(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path)
        .map_err(|error| format!("Could not read downloaded Recording Studio JAR: {}", error))?;
    let digest = Sha256::digest(&bytes);
    Ok(digest.iter().map(|byte| format!("{:02x}", byte)).collect::<Vec<_>>().join(""))
}

fn get_recording_studio_status_internal() -> Result<RecordingStudioStatus, String> {
    let (enabled_path, disabled_path) = recording_studio_paths()?;
    let enabled = enabled_path.is_file();
    let disabled = disabled_path.is_file();
    let installed_path = if enabled { Some(&enabled_path) } else if disabled { Some(&disabled_path) } else { None };
    let installed_version = installed_path.and_then(|path| recording_studio_version_from_jar(path));
    let release = recording_studio_release_asset()?;
    let latest_version = release.as_ref().map(|asset| asset.version.clone());
    let update_available = match (&installed_version, &latest_version) {
        (Some(installed), Some(latest)) => parse_version_parts(latest) != parse_version_parts(installed)
            && parse_version_parts(latest) > parse_version_parts(installed),
        _ => false,
    };

    Ok(RecordingStudioStatus {
        installed: enabled || disabled,
        enabled,
        installed_version,
        latest_version,
        release_available: release.is_some(),
        update_available,
    })
}

fn install_recording_studio_internal() -> Result<String, String> {
    if minecraft_process_is_running() {
        return Err("Close Minecraft before installing or updating Alpha Recording Studio.".to_string());
    }

    let release = recording_studio_release_asset()?
        .ok_or_else(|| "No official Alpha Recording Studio release is available yet.".to_string())?;
    let root = alpha_client_directory()?;
    let mods_dir = root.join("mods");
    let disabled_dir = root.join("mods-disabled");
    let downloads_dir = root.join("downloads");
    fs::create_dir_all(&mods_dir).map_err(|error| format!("Could not create mods folder: {}", error))?;
    fs::create_dir_all(&disabled_dir).map_err(|error| format!("Could not create disabled mods folder: {}", error))?;
    fs::create_dir_all(&downloads_dir).map_err(|error| format!("Could not create downloads folder: {}", error))?;

    let enabled_path = mods_dir.join(RECORDING_STUDIO_JAR_NAME);
    let disabled_path = disabled_dir.join(RECORDING_STUDIO_JAR_NAME);
    if enabled_path.is_file() && disabled_path.is_file() {
        return Err("Two Alpha Recording Studio copies were found. Remove the duplicate before updating.".to_string());
    }
    let destination = if disabled_path.is_file() { disabled_path } else { enabled_path };
    let temporary_path = downloads_dir.join("AlphaRecordingStudio.jar.download");
    let backup_path = destination.with_file_name("AlphaRecordingStudio.jar.backup");

    if temporary_path.exists() {
        fs::remove_file(&temporary_path).map_err(|error| format!("Could not clear the previous temporary download: {}", error))?;
    }

    let client = http_client()?;
    if let Err(error) = download_file(&client, &release.download_url, &temporary_path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(error);
    }

    let downloaded_version = recording_studio_version_from_jar(&temporary_path);
    if downloaded_version.as_deref() != Some(release.version.as_str()) {
        let _ = fs::remove_file(&temporary_path);
        return Err("The downloaded file is not the expected Alpha Recording Studio JAR or its version does not match the release.".to_string());
    }

    let downloaded_sha256 = recording_studio_file_sha256(&temporary_path)?;
    if !downloaded_sha256.eq_ignore_ascii_case(&release.sha256) {
        let _ = fs::remove_file(&temporary_path);
        return Err("The Alpha Recording Studio download failed its SHA-256 integrity check.".to_string());
    }

    if backup_path.exists() {
        fs::remove_file(&backup_path).map_err(|error| format!("Could not clear the previous Recording Studio backup: {}", error))?;
    }
    if destination.exists() {
        fs::rename(&destination, &backup_path)
            .map_err(|error| format!("Could not stage the installed Recording Studio version: {}", error))?;
    }
    if let Err(error) = fs::rename(&temporary_path, &destination) {
        if backup_path.exists() {
            let _ = fs::rename(&backup_path, &destination);
        }
        let _ = fs::remove_file(&temporary_path);
        return Err(format!("Could not install Alpha Recording Studio: {}", error));
    }
    if backup_path.exists() {
        fs::remove_file(&backup_path)
            .map_err(|error| format!("Recording Studio was installed, but its backup could not be removed: {}", error))?;
    }

    Ok(format!("Alpha Recording Studio {} is installed. Restart Minecraft before using it.", release.version))
}

fn uninstall_recording_studio_internal() -> Result<String, String> {
    if minecraft_process_is_running() {
        return Err("Close Minecraft before uninstalling Alpha Recording Studio.".to_string());
    }

    let (enabled_path, disabled_path) = recording_studio_paths()?;
    let mut removed = false;
    for path in [&enabled_path, &disabled_path] {
        if path.is_file() {
            fs::remove_file(path)
                .map_err(|error| format!("Could not uninstall Alpha Recording Studio: {}", error))?;
            removed = true;
        }
    }

    if removed {
        Ok("Alpha Recording Studio was uninstalled. Its official Launcher entry remains available.".to_string())
    } else {
        Ok("Alpha Recording Studio is already uninstalled. Its official Launcher entry remains available.".to_string())
    }
}

#[tauri::command]
async fn get_recording_studio_status() -> Result<RecordingStudioStatus, String> {
    tauri::async_runtime::spawn_blocking(get_recording_studio_status_internal)
        .await
        .map_err(|error| format!("Alpha Recording Studio status task failed: {}", error))?
}

#[tauri::command]
async fn install_recording_studio() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(install_recording_studio_internal)
        .await
        .map_err(|error| format!("Alpha Recording Studio installation task failed: {}", error))?
}

#[tauri::command]
async fn uninstall_recording_studio() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(uninstall_recording_studio_internal)
        .await
        .map_err(|error| format!("Alpha Recording Studio uninstall task failed: {}", error))?
}

#[derive(Clone, Debug, Serialize)]
struct LauncherMod {
    file_name: String,
    enabled: bool,
    is_alphaclient: bool,
    size_bytes: u64,
}

fn launcher_mods_directory() -> Result<PathBuf, String> {
    Ok(alpha_client_directory()?.join("mods"))
}

#[tauri::command]
fn list_launcher_mods() -> Result<Vec<LauncherMod>, String> {
    let mods_dir = launcher_mods_directory()?;
    let disabled_dir = mods_dir.parent()
        .ok_or_else(|| "Could not determine the AlphaClient directory.".to_string())?
        .join("mods-disabled");

    fs::create_dir_all(&mods_dir)
        .map_err(|error| format!("Could not open mods folder: {}", error))?;
    fs::create_dir_all(&disabled_dir)
        .map_err(|error| format!("Could not create disabled mods folder: {}", error))?;

    let mut mods = Vec::<LauncherMod>::new();
    for (directory, enabled) in [(&mods_dir, true), (&disabled_dir, false)] {
        let entries = fs::read_dir(directory)
            .map_err(|error| format!("Could not read {}: {}", directory.display(), error))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("Could not read a mod entry: {}", error))?;
            let path = entry.path();
            if !path.is_file()
                || path.extension().and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("jar")) != Some(true)
            {
                continue;
            }
            if jar_is_alphastaffmod(&path) {
                continue;
            }
            let file_name = match path.file_name().and_then(|name| name.to_str()) {
                Some(name) => name.to_string(),
                None => continue,
            };
            let metadata = fs::metadata(&path)
                .map_err(|error| format!("Could not read {}: {}", file_name, error))?;
            let is_alphaclient = file_name.eq_ignore_ascii_case(ALPHACLIENT_OFFICIAL_MOD_JAR_NAME);
            mods.push(LauncherMod {
                file_name,
                enabled: is_alphaclient || enabled,
                is_alphaclient,
                size_bytes: metadata.len(),
            });
        }
    }

    mods.sort_by(|a, b| {
        b.is_alphaclient.cmp(&a.is_alphaclient)
            .then_with(|| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()))
    });
    Ok(mods)
}

#[tauri::command]
fn set_launcher_mod_enabled(file_name: String, enabled: bool) -> Result<(), String> {
    let file_path = Path::new(&file_name);
    if file_path.file_name().and_then(|name| name.to_str()) != Some(file_name.as_str())
        || file_path.extension().and_then(|ext| ext.to_str())
            .map(|ext| !ext.eq_ignore_ascii_case("jar")) != Some(false)
    {
        return Err("Select a valid .jar mod file.".to_string());
    }
    if file_name.eq_ignore_ascii_case(ALPHACLIENT_OFFICIAL_MOD_JAR_NAME) {
        return Err("AlphaClient is managed by the launcher and cannot be disabled here.".to_string());
    }

    let mods_dir = launcher_mods_directory()?;
    let parent = mods_dir.parent()
        .ok_or_else(|| "Could not determine the AlphaClient directory.".to_string())?;
    let disabled_dir = parent.join("mods-disabled");
    fs::create_dir_all(&mods_dir)
        .map_err(|error| format!("Could not create mods folder: {}", error))?;
    fs::create_dir_all(&disabled_dir)
        .map_err(|error| format!("Could not create disabled mods folder: {}", error))?;

    let (source_dir, destination_dir) = if enabled {
        (&disabled_dir, &mods_dir)
    } else {
        (&mods_dir, &disabled_dir)
    };
    let source = source_dir.join(&file_name);
    let destination = destination_dir.join(&file_name);
    if !source.is_file() {
        return Err(format!("Could not find {} in the expected folder.", file_name));
    }
    if jar_is_alphastaffmod(&source) {
        return Err("Built-in AlphaClient components are managed internally and cannot be disabled or moved as user mods.".to_string());
    }
    if destination.exists() {
        return Err(format!("A file named {} already exists in the destination folder.", file_name));
    }
    fs::rename(&source, &destination)
        .map_err(|error| format!("Could not {} {}: {}", if enabled { "enable" } else { "disable" }, file_name, error))
}

#[tauri::command]
fn open_launcher_mods_folder() -> Result<(), String> {
    let mods_dir = launcher_mods_directory()?;
    fs::create_dir_all(&mods_dir)
        .map_err(|error| format!("Could not create mods folder: {}", error))?;

    #[cfg(target_os = "windows")]
    let result = Command::new("explorer").arg(&mods_dir).spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(&mods_dir).spawn();
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let result = Command::new("xdg-open").arg(&mods_dir).spawn();

    result.map(|_| ()).map_err(|error| format!("Could not open mods folder: {}", error))
}

#[tauri::command]
fn get_alphaclient_directory_path()
    -> Result<String, String>
{
    Ok(
        alpha_client_directory()?
            .display()
            .to_string()
    )
}


#[tauri::command]
fn finish_startup(app: tauri::AppHandle) -> Result<(), String> {
    let main = app
        .get_webview_window("main")
        .ok_or_else(|| "Main launcher window was not found.".to_string())?;

    main.show().map_err(|error| error.to_string())?;
    main.set_focus().map_err(|error| error.to_string())?;

    if let Some(splash) = app.get_webview_window("splash") {
        let _ = splash.close();
    }

    Ok(())
}


// ============================================================
// TAURI APPLICATION
// ============================================================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run()
{
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(
            tauri_plugin_single_instance::init(|app, _argv, _cwd| {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                }
            })
        );
    }

    builder = builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            #[cfg(any(target_os = "linux", all(debug_assertions, windows)))]
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                app.deep_link().register_all()?;
            }

            // Open the launcher at a comfortable, centered size by default.
            // This avoids requiring the user to maximize the window every time.
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(Some(monitor)) = window.current_monitor() {
                    let scale_factor = monitor.scale_factor();
                    let monitor_size = monitor.size();

                    let screen_width = monitor_size.width as f64 / scale_factor;
                    let screen_height = monitor_size.height as f64 / scale_factor;

                    // Use most of the available screen while keeping the window
                    // at a sensible size on both large and smaller displays.
                    let width = (screen_width * 0.82).min(1440.0).max(1100.0_f64.min(screen_width));
                    let height = (screen_height * 0.82).min(920.0).max(700.0_f64.min(screen_height));

                    window.set_min_size(Some(tauri::Size::Logical(
                        tauri::LogicalSize::new(1000.0_f64.min(screen_width), 650.0_f64.min(screen_height))
                    )))?;
                    window.set_size(tauri::Size::Logical(
                        tauri::LogicalSize::new(width, height)
                    ))?;
                    window.center()?;
                }
            }

            Ok(())
        })
        .plugin(
            tauri_plugin_opener::init()
        );

    builder
        .invoke_handler(
            tauri::generate_handler![
                greet,
                finish_startup,
                launch_alphaclient,
                launch_partner_server,
                start_offline_test,
                get_alphaclient_version,
                check_alphaclient_update,
                update_alphaclient,
                install_alphaclient,
                get_alphaclient_directory_path,
                list_launcher_mods,
                set_launcher_mod_enabled,
                open_launcher_mods_folder,
                get_recording_studio_status,
                install_recording_studio,
                uninstall_recording_studio,
                start_microsoft_login,
                logout_microsoft,
                get_microsoft_account,
                restore_microsoft_session,
                get_minecraft_process_status,
                set_store_auth_token,
                set_alphaclient_auth_session,
                get_store_state,
                get_alpha_level_overview,
                purchase,
                gift_item,
                redeem_code,
                claim_daily_reward,
                claim_start_coins,
                open_mystery_box,
                open_box,
                submit_support_ticket,
                get_notifications,
                mark_notifications_read,
                send_notification,
                upload_store_cape_frame,
                save_store_config,
                get_vote,
                cast_vote,
                claim_mission,
                open_xbox,
                claim_set,
                claim_event_gift,
                redeem_bonus_code,
                claim_achievement,
                admin_bank_mint,
                store_wallet_command,
                admin_list_versions,
                admin_list_players,
                admin_list_purchases,
                admin_give_coins,
                admin_give_item,
                admin_remove_item,
                admin_refund,
                admin_list_codes,
                admin_save_code,
                admin_save_codes,
                admin_delete_code,
                admin_bank_state,
                admin_bank_payout,
                admin_list_staff,
                admin_save_staff,
                admin_remove_staff,
                admin_log,
                admin_list_logs,
                admin_get_mod_state,
                admin_save_mod_state,
                admin_freeze_player,
                admin_unfreeze_player,
                admin_get_team_data,
                admin_save_team_data,
                admin_list_support_tickets,
                admin_update_support_ticket,
                admin_send_reply,
                admin_get_integrations,
                admin_save_integrations,
                admin_test_webhook
            ]
        )
        .run(
            tauri::generate_context!()
        )
        .expect(
            "error while running Alpha Launcher"
        );
}