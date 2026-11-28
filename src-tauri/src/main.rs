#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use futures_util::StreamExt;
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::UdpSocket;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{Emitter, Window};

static IS_VERIFYING: AtomicBool = AtomicBool::new(false);

const MIRROR_RU: &str = "http://185.189.255.151:9080";
const MIRROR_NL: &str = "http://95.81.101.115:9080";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LauncherConfig {
    lang: String,
    theme_mode: String,
    mirror: String,
    game_path: String,
    launch_args: String,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            lang: "ru".to_string(),
            theme_mode: "dark".to_string(),
            mirror: "ru".to_string(),
            game_path: String::new(),
            launch_args: "-window-mode exclusive -nolog -gc.buffer 1024 -force-d3d11 -high -malloc=system".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SystemInfo {
    ram_gb: u64,
    detected_game_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerStatus {
    online: bool,
    players: u16,
    max_players: u16,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ServersStatusResponse {
    main: ServerStatus,
    combat: ServerStatus,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct VerifyProgress {
    step: u8,
    percent: u8,
    current_files: usize,
    total_files: usize,
    downloaded_files: usize,
    total_to_download: usize,
    current_file: String,
    mirror_used: String,
    speed_mbps: f64,
    finished: bool,
    error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateCheckResult {
    current_version: String,
    latest_version: String,
    has_update: bool,
    download_url: Option<String>,
    release_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LauncherUpdateProgress {
    percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RustTweaks {
    fov: u32,
    fps_limit: u32,
    draw_distance: u32,
    gc_buffer: u32,
    no_gibs: bool,
    no_shadows: bool,
    no_post_fx: bool,
    no_headbob: bool,
    low_water: bool,
    no_vsync: bool,
    show_perf: bool,
    bind_autorun: bool,
    bind_combatlog: bool,
    bind_gc: bool,
    bind_hoverloot: bool,
    has_backup: bool,
    config_exists: bool,
}

impl Default for RustTweaks {
    fn default() -> Self {
        Self {
            fov: 90,
            fps_limit: 240,
            draw_distance: 1500,
            gc_buffer: 1024,
            no_gibs: false,
            no_shadows: false,
            no_post_fx: true,
            no_headbob: true,
            low_water: false,
            no_vsync: true,
            show_perf: true,
            bind_autorun: false,
            bind_combatlog: false,
            bind_gc: false,
            bind_hoverloot: true,
            has_backup: false,
            config_exists: false,
        }
    }
}

fn parse_client_cfg(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(2, char::is_whitespace);
        if let (Some(k), Some(v_raw)) = (parts.next(), parts.next()) {
            let key = k.trim().to_ascii_lowercase();
            let val = v_raw.trim().trim_matches('"').to_string();
            if !key.is_empty() {
                map.insert(key, val);
            }
        }
    }
    map
}

fn parse_cfg_f32(map: &HashMap<String, String>, key: &str) -> Option<f32> {
    map.get(&key.to_ascii_lowercase())
        .and_then(|v| v.trim().parse::<f32>().ok())
}

fn is_cfg_false(map: &HashMap<String, String>, key: &str) -> bool {
    match map.get(&key.to_ascii_lowercase()) {
        Some(v) => {
            let low = v.trim().to_ascii_lowercase();
            low == "false" || low == "0"
        }
        None => false,
    }
}

fn has_key_bind(content: &str, key_name: &str, command_substr: &str) -> bool {
    let target_key = key_name.to_ascii_lowercase();
    let target_cmd = command_substr.to_ascii_lowercase();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if !line.to_ascii_lowercase().starts_with("bind ") {
            continue;
        }
        let rest = line[5..].trim_start();
        let mut parts = rest.splitn(2, char::is_whitespace);
        if let (Some(k), Some(cmd)) = (parts.next(), parts.next()) {
            let k_clean = k.trim().trim_matches('"').to_ascii_lowercase();
            let cmd_clean = cmd.trim().trim_matches('"').to_ascii_lowercase();
            if k_clean == target_key && cmd_clean.contains(&target_cmd) {
                return true;
            }
        }
    }
    false
}

fn upsert_cfg_lines(existing: &str, updates: &[(&str, String)]) -> String {
    let mut seen = vec![false; updates.len()];
    let mut out_lines: Vec<String> = Vec::new();

    for raw_line in existing.lines() {
        let line = raw_line.trim();
        if !line.is_empty() && !line.starts_with("//") && !line.starts_with('#') {
            if let Some(first_tok) = line.split_whitespace().next() {
                if let Some((idx, (k, val))) = updates
                    .iter()
                    .enumerate()
                    .find(|(_, (k, _))| k.eq_ignore_ascii_case(first_tok))
                {
                    if !seen[idx] {
                        out_lines.push(format!("{} \"{}\"", k, val));
                        seen[idx] = true;
                    }
                    continue;
                }
            }
        }
        out_lines.push(raw_line.trim_end_matches('\r').to_string());
    }

    for (idx, (k, val)) in updates.iter().enumerate() {
        if !seen[idx] {
            out_lines.push(format!("{} \"{}\"", k, val));
        }
    }

    let mut result = out_lines.join("\r\n");
    if !result.is_empty() {
        result.push_str("\r\n");
    }
    result
}

fn upsert_key_binds(existing: &str, binds: &[(&str, &str, bool)]) -> String {
    let mut seen = vec![false; binds.len()];
    let mut out_lines: Vec<String> = Vec::new();

    for raw_line in existing.lines() {
        let trimmed = raw_line.trim();
        let mut handled = false;

        if trimmed.to_ascii_lowercase().starts_with("bind ") {
            let rest = trimmed[5..].trim_start();
            let mut parts = rest.splitn(2, char::is_whitespace);
            if let (Some(k), Some(cmd)) = (parts.next(), parts.next()) {
                let k_clean = k.trim().trim_matches('"');
                let cmd_clean = cmd.trim().trim_matches('"');
                if let Some((idx, (bk, bcmd, enabled))) = binds
                    .iter()
                    .enumerate()
                    .find(|(_, (bk, _, _))| bk.eq_ignore_ascii_case(k_clean))
                {
                    if *enabled {
                        if !seen[idx] {
                            out_lines.push(format!("bind {} {}", bk, bcmd));
                            seen[idx] = true;
                        }
                        handled = true;
                    } else if cmd_clean.eq_ignore_ascii_case(bcmd) {
                        // Only remove when the existing bind matches our tweaker bind
                        handled = true;
                    }
                }
            }
        }

        if !handled {
            out_lines.push(raw_line.trim_end_matches('\r').to_string());
        }
    }

    for (idx, (bk, bcmd, enabled)) in binds.iter().enumerate() {
        if *enabled && !seen[idx] {
            out_lines.push(format!("bind {} {}", bk, bcmd));
        }
    }

    let mut result = out_lines.join("\r\n");
    if !result.is_empty() {
        result.push_str("\r\n");
    }
    result
}

fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches(['v', 'V']);
    let mut parts = clean.split('.').map(|s| {
        s.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u64>()
            .unwrap_or(0)
    });
    let maj = parts.next().unwrap_or(0);
    let min = parts.next().unwrap_or(0);
    let pat = parts.next().unwrap_or(0);
    (maj, min, pat)
}

#[cfg(target_os = "windows")]
fn get_total_ram_gb() -> u64 {
    #[repr(C)]
    struct MemoryStatusEx {
        dw_length: u32,
        dw_memory_load: u32,
        ull_total_phys: u64,
        ull_avail_phys: u64,
        ull_total_page_file: u64,
        ull_avail_page_file: u64,
        ull_total_virtual: u64,
        ull_avail_virtual: u64,
        ull_avail_extended_virtual: u64,
    }

    extern "system" {
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    }

    let mut status = MemoryStatusEx {
        dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
        dw_memory_load: 0,
        ull_total_phys: 0,
        ull_avail_phys: 0,
        ull_total_page_file: 0,
        ull_avail_page_file: 0,
        ull_total_virtual: 0,
        ull_avail_virtual: 0,
        ull_avail_extended_virtual: 0,
    };

    unsafe {
        if GlobalMemoryStatusEx(&mut status) != 0 {
            let gb = (status.ull_total_phys as f64 / (1024.0 * 1024.0 * 1024.0)).round() as u64;
            return gb.max(1);
        }
    }
    8
}

#[cfg(not(target_os = "windows"))]
fn get_total_ram_gb() -> u64 {
    8
}

fn app_config_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local).join("VeilLauncher")
    } else {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

fn resolve_game_dir(path: &Path) -> PathBuf {
    if path.join("RustClient.exe").is_file() {
        return path.to_path_buf();
    }
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let sub = entry.path();
            if sub.is_dir() && sub.join("RustClient.exe").is_file() {
                return sub;
            }
        }
    }
    path.to_path_buf()
}

fn detect_game_directory() -> Option<String> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.to_path_buf());
        }
    }

    let legacy_cfg_path = app_config_dir().join("config.json");
    if let Ok(raw) = fs::read_to_string(&legacy_cfg_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(gd) = val.get("gameDir").and_then(|v| v.as_str()) {
                candidates.push(PathBuf::from(gd));
            }
        }
    }

    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        let up = PathBuf::from(userprofile);
        candidates.push(up.join("Downloads").join("VEIL RUST 282 DEVBLOG").join("VEIL RUST 282 DEVBLOG"));
        candidates.push(up.join("Downloads").join("VEIL RUST 282 DEVBLOG"));
        candidates.push(up.join("Desktop").join("VEIL RUST 282 DEVBLOG"));
    }

    candidates.push(PathBuf::from(r"C:\Games\VEIL RUST 282 DEVBLOG"));
    candidates.push(PathBuf::from(r"D:\Games\VEIL RUST 282 DEVBLOG"));
    candidates.push(PathBuf::from(r"C:\Games\VeilRust"));
    candidates.push(PathBuf::from(r"D:\Games\VeilRust"));

    for dir in candidates {
        if dir.join("RustClient.exe").is_file() {
            return Some(dir.to_string_lossy().to_string());
        }
    }
    None
}

fn query_a2s_info(addr: &str) -> ServerStatus {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => {
            return ServerStatus {
                online: false,
                players: 0,
                max_players: 0,
            }
        }
    };

    let _ = socket.set_read_timeout(Some(Duration::from_millis(2200)));
    let _ = socket.set_write_timeout(Some(Duration::from_millis(2200)));

    if socket.connect(addr).is_err() {
        return ServerStatus {
            online: false,
            players: 0,
            max_players: 0,
        };
    }

    let mut req: Vec<u8> = vec![0xFF, 0xFF, 0xFF, 0xFF, 0x54];
    req.extend_from_slice(b"Source Engine Query\0");

    if socket.send(&req).is_err() {
        return ServerStatus {
            online: false,
            players: 0,
            max_players: 0,
        };
    }

    let mut buf = [0u8; 2048];
    let mut len = match socket.recv(&mut buf) {
        Ok(n) => n,
        Err(_) => {
            return ServerStatus {
                online: false,
                players: 0,
                max_players: 0,
            }
        }
    };

    // Valve A2S_INFO challenge response (0x41 + 4-byte challenge)
    if len >= 9 && buf[0..4] == [0xFF, 0xFF, 0xFF, 0xFF] && buf[4] == 0x41 {
        let mut req_challenge = req.clone();
        req_challenge.extend_from_slice(&buf[5..9]);
        if socket.send(&req_challenge).is_err() {
            return ServerStatus {
                online: false,
                players: 0,
                max_players: 0,
            };
        }
        len = match socket.recv(&mut buf) {
            Ok(n) => n,
            Err(_) => {
                return ServerStatus {
                    online: false,
                    players: 0,
                    max_players: 0,
                }
            }
        };
    }

    // Parse 0x49 A2S_INFO response
    if len > 6 && buf[0..4] == [0xFF, 0xFF, 0xFF, 0xFF] && buf[4] == 0x49 {
        let mut pos = 6; // skip header(4) + 0x49(1) + protocol(1)
        for _ in 0..4 {
            while pos < len && buf[pos] != 0 {
                pos += 1;
            }
            pos += 1; // skip null terminator
        }
        pos += 2; // skip Steam AppID (2 bytes)
        if pos + 1 < len {
            let players = buf[pos] as u16;
            let max_players = buf[pos + 1] as u16;
            return ServerStatus {
                online: true,
                players,
                max_players,
            };
        }
    }

    ServerStatus {
        online: false,
        players: 0,
        max_players: 0,
    }
}

fn sanitize_rel_path(rel: &str) -> Option<PathBuf> {
    let normalized = rel.replace('\\', "/");
    let p = Path::new(&normalized);
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::Normal(part) => out.push(part),
            _ => return None,
        }
    }
    if out.as_os_str().is_empty() {
        None
    } else {
        Some(out)
    }
}

fn encode_url_path(rel: &str) -> String {
    rel.replace('\\', "/")
        .split('/')
        .map(|seg| {
            let mut encoded = String::new();
            for b in seg.as_bytes() {
                match *b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                        encoded.push(*b as char)
                    }
                    _ => encoded.push_str(&format!("%{:02X}", b)),
                }
            }
            encoded
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn compute_file_md5(path: &Path) -> std::io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Md5::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(32);
    for b in digest {
        hex.push_str(&format!("{:02x}", b));
    }
    Ok(hex)
}

fn split_launch_args(args: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for ch in args.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    result.push(current.clone());
                    current.clear();
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        result.push(current);
    }
    result
}

#[tauri::command]
fn start_dragging(window: Window) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
fn minimize_window(window: Window) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_maximize(window: Window) -> Result<(), String> {
    if window.is_maximized().map_err(|e| e.to_string())? {
        window.unmaximize().map_err(|e| e.to_string())
    } else {
        window.maximize().map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn close_window(window: Window) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Unsupported URL scheme".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn pick_game_folder(window: Window, initial_dir: Option<String>) -> Option<String> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title("Выберите папку с игрой VEIL RUST")
        .set_parent(&window);

    if let Some(dir) = initial_dir {
        let p = PathBuf::from(dir.trim());
        if p.is_dir() {
            dialog = dialog.set_directory(p);
        }
    }

    dialog
        .pick_folder()
        .await
        .map(|h| resolve_game_dir(h.path()).to_string_lossy().to_string())
}

#[tauri::command]
fn get_system_info() -> SystemInfo {
    SystemInfo {
        ram_gb: get_total_ram_gb(),
        detected_game_dir: detect_game_directory(),
    }
}

#[tauri::command]
fn load_config() -> LauncherConfig {
    let dir = app_config_dir();
    let cfg_path = dir.join("launcher_config.json");
    if let Ok(raw) = fs::read_to_string(&cfg_path) {
        if let Ok(mut cfg) = serde_json::from_str::<LauncherConfig>(&raw) {
            if cfg.game_path.trim().is_empty() {
                if let Some(detected) = detect_game_directory() {
                    cfg.game_path = detected;
                }
            } else {
                cfg.game_path = resolve_game_dir(Path::new(cfg.game_path.trim()))
                    .to_string_lossy()
                    .to_string();
            }
            return cfg;
        }
    }

    let mut cfg = LauncherConfig::default();
    let legacy_path = dir.join("config.json");
    if let Ok(raw) = fs::read_to_string(&legacy_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(gd) = val.get("gameDir").and_then(|v| v.as_str()) {
                cfg.game_path = gd.to_string();
            }
            if let Some(la) = val.get("launchArgs").and_then(|v| v.as_str()) {
                if !la.trim().is_empty() {
                    cfg.launch_args = la.to_string();
                }
            }
            if let Some(lang) = val.get("language").and_then(|v| v.as_str()) {
                if lang == "ru" || lang == "en" {
                    cfg.lang = lang.to_string();
                }
            }
        }
    }
    if cfg.game_path.trim().is_empty() {
        if let Some(detected) = detect_game_directory() {
            cfg.game_path = detected;
        }
    }
    cfg
}

#[tauri::command]
fn save_config(config: LauncherConfig) -> Result<(), String> {
    let dir = app_config_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cfg_path = dir.join("launcher_config.json");
    let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(cfg_path, json).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_servers_status() -> ServersStatusResponse {
    let (main, combat) = tokio::join!(
        tokio::task::spawn_blocking(|| query_a2s_info("194.93.2.117:35000")),
        tokio::task::spawn_blocking(|| query_a2s_info("194.93.2.117:35010"))
    );

    ServersStatusResponse {
        main: main.unwrap_or(ServerStatus {
            online: false,
            players: 0,
            max_players: 0,
        }),
        combat: combat.unwrap_or(ServerStatus {
            online: false,
            players: 0,
            max_players: 0,
        }),
    }
}

#[cfg(target_os = "windows")]
fn parse_reg_dword(output: &str, value_name: &str) -> Option<u32> {
    for raw_line in output.lines() {
        let parts: Vec<&str> = raw_line.split_whitespace().collect();
        if parts.len() >= 3
            && parts[0].eq_ignore_ascii_case(value_name)
            && parts[1].eq_ignore_ascii_case("REG_DWORD")
        {
            let raw_val = parts[2].trim();
            if let Some(hex) = raw_val
                .strip_prefix("0x")
                .or_else(|| raw_val.strip_prefix("0X"))
            {
                if let Ok(n) = u32::from_str_radix(hex, 16) {
                    return Some(n);
                }
            } else if let Ok(n) = raw_val.parse::<u32>() {
                return Some(n);
            }
        }
    }
    None
}

#[tauri::command]
async fn check_steam_running() -> bool {
    tokio::task::spawn_blocking(|| {
        #[cfg(target_os = "windows")]
        {
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let reg_out = match Command::new("reg")
                .args(["query", r"HKCU\Software\Valve\Steam\ActiveProcess"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
            {
                Ok(o) => o,
                Err(_) => return false,
            };

            let reg_txt = String::from_utf8_lossy(&reg_out.stdout);
            let pid = parse_reg_dword(&reg_txt, "pid").unwrap_or(0);
            let active_user = parse_reg_dword(&reg_txt, "ActiveUser").unwrap_or(0);

            if pid == 0 || active_user == 0 {
                return false;
            }

            let pid_filter = format!("PID eq {}", pid);
            if let Ok(out) = Command::new("tasklist")
                .args([
                    "/FI",
                    "IMAGENAME eq steam.exe",
                    "/FI",
                    &pid_filter,
                    "/FO",
                    "CSV",
                    "/NH",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
            {
                let stdout = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
                return stdout.contains("steam.exe");
            }
        }
        false
    })
    .await
    .unwrap_or(false)
}

#[tauri::command]
async fn launch_steam() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(out) = Command::new("reg")
            .args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamExe"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let txt = String::from_utf8_lossy(&out.stdout);
            for line in txt.lines() {
                if let Some(idx) = line.find("REG_SZ") {
                    let raw = line[idx + 6..].trim().replace('/', "\\");
                    if !raw.is_empty() {
                        candidates.push(PathBuf::from(raw));
                    }
                }
            }
        }
        candidates.push(PathBuf::from(r"C:\Program Files (x86)\Steam\steam.exe"));
        candidates.push(PathBuf::from(r"C:\Program Files\Steam\steam.exe"));
        candidates.push(PathBuf::from(r"D:\Steam\steam.exe"));

        for p in candidates {
            if p.is_file() {
                if Command::new(&p).spawn().is_ok() {
                    return Ok(());
                }
            }
        }

        Command::new("cmd")
            .args(["/C", "start", "", "steam://open/main"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|_| "Не удалось запустить Steam".to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn launch_game(
    app: tauri::AppHandle,
    game_path: String,
    launch_args: String,
) -> Result<(), String> {
    let base = resolve_game_dir(Path::new(game_path.trim()));
    let exe_path = base.join("RustClient.exe");
    if !exe_path.is_file() {
        return Err(format!("RustClient.exe не найден в папке: {}", base.display()));
    }

    let args = split_launch_args(&launch_args);
    let wants_high = args.iter().any(|a| a.eq_ignore_ascii_case("-high"));
    let filtered_args: Vec<String> = args
        .into_iter()
        .filter(|a| !a.eq_ignore_ascii_case("-high"))
        .collect();

    let mut cmd = Command::new(&exe_path);
    cmd.args(&filtered_args).current_dir(&base);

    #[cfg(target_os = "windows")]
    if wants_high {
        const HIGH_PRIORITY_CLASS: u32 = 0x00000080;
        cmd.creation_flags(HIGH_PRIORITY_CLASS);
    }

    cmd.spawn()
        .map_err(|e| format!("Не удалось запустить RustClient.exe: {}", e))?;

    // Close the launcher cleanly right after RustClient.exe spawns
    let app_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(650));
        app_handle.exit(0);
    });

    Ok(())
}

#[tauri::command]
async fn verify_and_update(
    app: tauri::AppHandle,
    game_path: String,
    mirror: String,
) -> Result<VerifyProgress, String> {
    if IS_VERIFYING.swap(true, Ordering::SeqCst) {
        return Err("Verification already in progress".to_string());
    }

    let result = run_verify_impl(&app, &game_path, &mirror).await;
    IS_VERIFYING.store(false, Ordering::SeqCst);
    result
}

async fn run_verify_impl(
    app: &tauri::AppHandle,
    game_path: &str,
    mirror: &str,
) -> Result<VerifyProgress, String> {
    if game_path.trim().is_empty() {
        return Err("Укажите папку с игрой в настройках".to_string());
    }
    let base_dir = resolve_game_dir(Path::new(game_path.trim()));
    fs::create_dir_all(&base_dir).map_err(|e| format!("Ошибка доступа к папке: {}", e))?;

    let emit = |p: &VerifyProgress| {
        let _ = app.emit("verify-progress", p);
    };

    // Step 0: Pick live mirror via /api/health
    emit(&VerifyProgress {
        step: 0,
        percent: 4,
        current_files: 0,
        total_files: 0,
        downloaded_files: 0,
        total_to_download: 0,
        current_file: String::new(),
        mirror_used: mirror.to_string(),
        speed_mbps: 0.0,
        finished: false,
        error: None,
    });

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;

    let mirrors = if mirror == "nl" {
        [("nl", MIRROR_NL), ("ru", MIRROR_RU)]
    } else {
        [("ru", MIRROR_RU), ("nl", MIRROR_NL)]
    };

    let mut active_mirror_name = String::new();
    let mut active_mirror_url = String::new();

    for (name, url) in mirrors {
        let health_url = format!("{}/api/health", url);
        if let Ok(resp) = client.get(&health_url).timeout(Duration::from_secs(4)).send().await {
            if resp.status().is_success() {
                active_mirror_name = name.to_string();
                active_mirror_url = url.to_string();
                break;
            }
        }
    }

    if active_mirror_url.is_empty() {
        return Err("Серверы обновлений (RU и NL) не отвечают".to_string());
    }

    // Fetch manifest
    let manifest_url = format!("{}/api/manifest", active_mirror_url);
    let manifest: HashMap<String, String> = client
        .get(&manifest_url)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| format!("Ошибка загрузки манифеста: {}", e))?
        .json()
        .await
        .map_err(|e| format!("Ошибка разбора манифеста: {}", e))?;

    let mut entries: Vec<(String, String)> = manifest.into_iter().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let total_files = entries.len();

    // Step 3 (checking local files first) - shown as step 0/3 smoothly
    emit(&VerifyProgress {
        step: 0,
        percent: 12,
        current_files: 0,
        total_files,
        downloaded_files: 0,
        total_to_download: 0,
        current_file: String::new(),
        mirror_used: active_mirror_name.clone(),
        speed_mbps: 0.0,
        finished: false,
        error: None,
    });

    let base_dir_clone = base_dir.clone();
    let app_clone = app.clone();
    let mirror_name_clone = active_mirror_name.clone();

    let to_download: Vec<(String, PathBuf, String)> = tokio::task::spawn_blocking(move || {
        let mut missing = Vec::new();
        let mut last_emit = Instant::now();
        let mut window_bytes: u64 = 0;
        let mut smoothed_speed: f64 = 0.0;
        let mut buf = vec![0u8; 256 * 1024];

        for (idx, (rel_raw, expected_md5)) in entries.iter().enumerate() {
            if let Some(rel_path) = sanitize_rel_path(rel_raw) {
                let full_path = base_dir_clone.join(&rel_path);
                let matches = if full_path.is_file() {
                    let ok = match fs::File::open(&full_path) {
                        Ok(mut f) => {
                            let mut hasher = Md5::new();
                            let mut read_ok = true;
                            loop {
                                match f.read(&mut buf) {
                                    Ok(0) => break,
                                    Ok(n) => {
                                        hasher.update(&buf[..n]);
                                        window_bytes += n as u64;
                                        let elapsed = last_emit.elapsed();
                                        if elapsed >= Duration::from_millis(140) {
                                            let secs = elapsed.as_secs_f64().max(0.001);
                                            let inst = (window_bytes as f64 / (1024.0 * 1024.0)) / secs;
                                            smoothed_speed = if smoothed_speed <= 0.01 {
                                                inst
                                            } else {
                                                smoothed_speed * 0.6 + inst * 0.4
                                            };
                                            window_bytes = 0;
                                            let pct = 12 + (((idx + 1) * 38) / total_files.max(1)) as u8;
                                            let _ = app_clone.emit(
                                                "verify-progress",
                                                VerifyProgress {
                                                    step: 3,
                                                    percent: pct.min(50),
                                                    current_files: idx + 1,
                                                    total_files,
                                                    downloaded_files: 0,
                                                    total_to_download: missing.len(),
                                                    current_file: rel_raw.clone(),
                                                    mirror_used: mirror_name_clone.clone(),
                                                    speed_mbps: smoothed_speed,
                                                    finished: false,
                                                    error: None,
                                                },
                                            );
                                            last_emit = Instant::now();
                                        }
                                    }
                                    Err(_) => {
                                        read_ok = false;
                                        break;
                                    }
                                }
                            }
                            if read_ok {
                                let actual = format!("{:x}", hasher.finalize());
                                actual.eq_ignore_ascii_case(expected_md5)
                            } else {
                                false
                            }
                        }
                        Err(_) => false,
                    };
                    ok
                } else {
                    false
                };

                if !matches {
                    missing.push((rel_raw.clone(), full_path, expected_md5.to_lowercase()));
                }
            }

            let elapsed = last_emit.elapsed();
            if elapsed >= Duration::from_millis(140) || idx + 1 == total_files {
                let secs = elapsed.as_secs_f64().max(0.001);
                let inst = (window_bytes as f64 / (1024.0 * 1024.0)) / secs;
                if window_bytes > 0 {
                    smoothed_speed = if smoothed_speed <= 0.01 {
                        inst
                    } else {
                        smoothed_speed * 0.6 + inst * 0.4
                    };
                }
                window_bytes = 0;
                let pct = 12 + (((idx + 1) * 38) / total_files.max(1)) as u8;
                let _ = app_clone.emit(
                    "verify-progress",
                    VerifyProgress {
                        step: 3,
                        percent: pct.min(50),
                        current_files: idx + 1,
                        total_files,
                        downloaded_files: 0,
                        total_to_download: missing.len(),
                        current_file: rel_raw.clone(),
                        mirror_used: mirror_name_clone.clone(),
                        speed_mbps: smoothed_speed,
                        finished: false,
                        error: None,
                    },
                );
                last_emit = Instant::now();
            }
        }
        missing
    })
    .await
    .map_err(|e| e.to_string())?;

    let total_to_download = to_download.len();

    if total_to_download > 0 {
        emit(&VerifyProgress {
            step: 1,
            percent: 52,
            current_files: total_files - total_to_download,
            total_files,
            downloaded_files: 0,
            total_to_download,
            current_file: String::new(),
            mirror_used: active_mirror_name.clone(),
            speed_mbps: 0.0,
            finished: false,
            error: None,
        });

        let mut dl_last_emit = Instant::now();
        let mut dl_window_bytes: u64 = 0;
        let mut dl_smoothed_speed: f64 = 0.0;

        for (dl_idx, (rel_raw, full_path, expected_md5)) in to_download.iter().enumerate() {
            if let Some(parent) = full_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }

            let file_url = format!("{}/files/{}", active_mirror_url, encode_url_path(rel_raw));
            let resp = client
                .get(&file_url)
                .timeout(Duration::from_secs(1800))
                .send()
                .await
                .map_err(|e| format!("Ошибка скачивания {}: {}", rel_raw, e))?;

            if !resp.status().is_success() {
                return Err(format!("HTTP {} при скачивании {}", resp.status(), rel_raw));
            }

            let file_total = resp.content_length().unwrap_or(0);
            let mut file_downloaded: u64 = 0;
            let tmp_path = full_path.with_extension("veil_tmp");
            {
                let mut out_file = fs::File::create(&tmp_path).map_err(|e| e.to_string())?;
                let mut stream = resp.bytes_stream();
                while let Some(chunk_res) = stream.next().await {
                    let chunk = chunk_res.map_err(|e| format!("Ошибка потока {}: {}", rel_raw, e))?;
                    out_file.write_all(&chunk).map_err(|e| e.to_string())?;
                    let chunk_len = chunk.len() as u64;
                    file_downloaded += chunk_len;
                    dl_window_bytes += chunk_len;

                    let elapsed = dl_last_emit.elapsed();
                    if elapsed >= Duration::from_millis(160) {
                        let secs = elapsed.as_secs_f64().max(0.001);
                        let inst = (dl_window_bytes as f64 / (1024.0 * 1024.0)) / secs;
                        if dl_window_bytes > 0 {
                            dl_smoothed_speed = if dl_smoothed_speed <= 0.01 {
                                inst
                            } else {
                                dl_smoothed_speed * 0.55 + inst * 0.45
                            };
                        }
                        dl_window_bytes = 0;
                        dl_last_emit = Instant::now();

                        let file_frac = if file_total > 0 {
                            (file_downloaded as f64 / file_total as f64).min(1.0)
                        } else {
                            0.0
                        };
                        let overall_frac = (dl_idx as f64 + file_frac) / (total_to_download.max(1) as f64);
                        let pct = 52 + (overall_frac * 44.0) as u8;
                        emit(&VerifyProgress {
                            step: 1,
                            percent: pct.min(96),
                            current_files: (total_files - total_to_download) + dl_idx,
                            total_files,
                            downloaded_files: dl_idx,
                            total_to_download,
                            current_file: rel_raw.clone(),
                            mirror_used: active_mirror_name.clone(),
                            speed_mbps: dl_smoothed_speed,
                            finished: false,
                            error: None,
                        });
                    }
                }
                out_file.flush().map_err(|e| e.to_string())?;
            }

            let actual_md5 = compute_file_md5(&tmp_path).map_err(|e| e.to_string())?;
            if !actual_md5.eq_ignore_ascii_case(expected_md5) {
                let _ = fs::remove_file(&tmp_path);
                return Err(format!("Контрольная сумма не совпала: {}", rel_raw));
            }

            if full_path.exists() {
                let _ = fs::remove_file(full_path);
            }
            fs::rename(&tmp_path, full_path).map_err(|e| e.to_string())?;

            let elapsed = dl_last_emit.elapsed();
            let secs = elapsed.as_secs_f64().max(0.001);
            let speed_mbps = (dl_window_bytes as f64 / (1024.0 * 1024.0)) / secs;
            dl_window_bytes = 0;
            dl_last_emit = Instant::now();

            let pct = 52 + (((dl_idx + 1) * 44) / total_to_download.max(1)) as u8;
            emit(&VerifyProgress {
                step: if dl_idx + 1 == total_to_download { 2 } else { 1 },
                percent: pct.min(96),
                current_files: (total_files - total_to_download) + dl_idx + 1,
                total_files,
                downloaded_files: dl_idx + 1,
                total_to_download,
                current_file: rel_raw.clone(),
                mirror_used: active_mirror_name.clone(),
                speed_mbps,
                finished: false,
                error: None,
            });
        }
    }

    let final_state = VerifyProgress {
        step: 4,
        percent: 100,
        current_files: total_files,
        total_files,
        downloaded_files: total_to_download,
        total_to_download,
        current_file: String::new(),
        mirror_used: active_mirror_name,
        speed_mbps: 0.0,
        finished: true,
        error: None,
    };
    emit(&final_state);
    Ok(final_state)
}

#[tauri::command]
async fn check_launcher_update() -> Result<UpdateCheckResult, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get("https://api.github.com/repos/exieeez3/VEIL_RUST_LAUNCHER/releases/latest")
        .header("User-Agent", "VEIL-RUST-Launcher")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Ошибка сети: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub API HTTP {}", resp.status()));
    }

    let json: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or(&current);
    let latest = tag.trim().trim_start_matches(['v', 'V']).to_string();
    let release_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let mut download_url: Option<String> = None;
    if let Some(assets) = json.get("assets").and_then(|v| v.as_array()) {
        for asset in assets {
            let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let url = asset
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if name.eq_ignore_ascii_case("VEIL_RUST_Launcher.exe") {
                download_url = url;
                break;
            }
            if download_url.is_none() && name.to_ascii_lowercase().ends_with(".exe") {
                download_url = url;
            }
        }
    }

    let has_update = parse_semver(&latest) > parse_semver(&current) && download_url.is_some();

    Ok(UpdateCheckResult {
        current_version: current,
        latest_version: latest,
        has_update,
        download_url,
        release_url,
    })
}

#[tauri::command]
async fn install_launcher_update(
    app: tauri::AppHandle,
    download_url: String,
) -> Result<(), String> {
    if !(download_url.starts_with("https://github.com/")
        || download_url.starts_with("https://objects.githubusercontent.com/")
        || download_url.starts_with("https://release-assets.githubusercontent.com/"))
    {
        return Err("Недопустимый источник обновления".to_string());
    }

    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let new_exe = current_exe.with_extension("new.exe");

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client
        .get(&download_url)
        .header("User-Agent", "VEIL-RUST-Launcher")
        .send()
        .await
        .map_err(|e| format!("Ошибка загрузки обновления: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {} при загрузке обновления", resp.status()));
    }

    let total = resp.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut last_emit = Instant::now();
    {
        let mut out = fs::File::create(&new_exe).map_err(|e| e.to_string())?;
        let mut stream = resp.bytes_stream();
        while let Some(chunk_res) = stream.next().await {
            let chunk = chunk_res.map_err(|e| format!("Ошибка потока: {}", e))?;
            out.write_all(&chunk).map_err(|e| e.to_string())?;
            downloaded += chunk.len() as u64;
            if last_emit.elapsed() >= Duration::from_millis(120) {
                let pct = if total > 0 {
                    ((downloaded * 100) / total).min(99) as u8
                } else {
                    50
                };
                let _ = app.emit("launcher-update-progress", LauncherUpdateProgress { percent: pct });
                last_emit = Instant::now();
            }
        }
        out.flush().map_err(|e| e.to_string())?;
    }

    let _ = app.emit("launcher-update-progress", LauncherUpdateProgress { percent: 100 });

    #[cfg(target_os = "windows")]
    {
        let cur_str = current_exe.to_string_lossy().to_string();
        let new_str = new_exe.to_string_lossy().to_string();
        let bat_path = std::env::temp_dir().join("veil_launcher_self_update.bat");
        let bat_content = format!(
            "@echo off\r\n\
             chcp 65001 >nul\r\n\
             set \"CUR={cur}\"\r\n\
             set \"NEW={new}\"\r\n\
             for /L %%i in (1,1,20) do (\r\n\
               timeout /t 1 /nobreak >nul\r\n\
               move /Y \"%NEW%\" \"%CUR%\" >nul 2>&1 && goto launched\r\n\
             )\r\n\
             :launched\r\n\
             start \"\" \"%CUR%\"\r\n\
             del \"%~f0\" >nul 2>&1\r\n",
            cur = cur_str,
            new = new_str
        );
        fs::write(&bat_path, bat_content).map_err(|e| e.to_string())?;

        const CREATE_NO_WINDOW: u32 = 0x08000000;
        Command::new("cmd")
            .args(["/C", &bat_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    app.exit(0);
    Ok(())
}

#[tauri::command]
fn read_rust_tweaks(game_path: String) -> Result<RustTweaks, String> {
    let trimmed = game_path.trim();
    if trimmed.is_empty() {
        return Ok(RustTweaks::default());
    }

    let base = resolve_game_dir(Path::new(trimmed));
    let cfg_dir = base.join("cfg");
    let client_cfg = cfg_dir.join("client.cfg");
    let keys_cfg = cfg_dir.join("keys.cfg");
    let backup_cfg = cfg_dir.join("client.cfg.veil_bak");

    let mut tweaks = RustTweaks::default();
    tweaks.config_exists = client_cfg.is_file();
    tweaks.has_backup = backup_cfg.is_file();

    if let Ok(content) = fs::read_to_string(&client_cfg) {
        let map = parse_client_cfg(&content);
        if let Some(v) = parse_cfg_f32(&map, "graphics.fov") {
            tweaks.fov = (v.round() as u32).clamp(70, 90);
        }
        if let Some(v) = parse_cfg_f32(&map, "fps.limit") {
            tweaks.fps_limit = v.max(0.0).round() as u32;
        }
        if let Some(v) = parse_cfg_f32(&map, "graphics.drawdistance") {
            tweaks.draw_distance = (v.round() as u32).clamp(500, 2500);
        }
        if let Some(v) = parse_cfg_f32(&map, "gc.buffer") {
            tweaks.gc_buffer = (v.round() as u32).clamp(256, 4096);
        }
        if let Some(v) = parse_cfg_f32(&map, "effects.maxgibs") {
            tweaks.no_gibs = v <= 0.0;
        }
        if let (Some(sq), Some(sc)) = (
            parse_cfg_f32(&map, "graphics.shadowquality"),
            parse_cfg_f32(&map, "graphics.shadowcascades"),
        ) {
            tweaks.no_shadows = sq <= 0.0 && sc <= 1.0;
        }
        tweaks.no_post_fx = is_cfg_false(&map, "effects.bloom")
            && is_cfg_false(&map, "effects.motionblur")
            && is_cfg_false(&map, "effects.ao");
        tweaks.no_headbob =
            is_cfg_false(&map, "client.headbob") && is_cfg_false(&map, "client.hurtpunch");
        if let (Some(wq), Some(wr)) = (
            parse_cfg_f32(&map, "water.quality"),
            parse_cfg_f32(&map, "water.reflections"),
        ) {
            tweaks.low_water = wq <= 0.0 && wr <= 0.0;
        }
        if let Some(v) = parse_cfg_f32(&map, "graphics.vsync") {
            tweaks.no_vsync = v <= 0.0;
        }
        if let Some(v) = parse_cfg_f32(&map, "global.perf") {
            tweaks.show_perf = v >= 2.0;
        }
    }

    if let Ok(keys_content) = fs::read_to_string(&keys_cfg) {
        tweaks.bind_autorun = has_key_bind(&keys_content, "k", "forward;sprint");
        tweaks.bind_combatlog = has_key_bind(&keys_content, "f2", "combatlog");
        tweaks.bind_gc = has_key_bind(&keys_content, "f4", "gc.collect");
        tweaks.bind_hoverloot = has_key_bind(&keys_content, "h", "+hoverloot");
    }

    Ok(tweaks)
}

#[tauri::command]
fn apply_rust_tweaks(game_path: String, tweaks: RustTweaks) -> Result<String, String> {
    let trimmed = game_path.trim();
    if trimmed.is_empty() {
        return Err("Укажите папку с игрой в настройках".to_string());
    }

    let base = resolve_game_dir(Path::new(trimmed));
    let cfg_dir = base.join("cfg");
    fs::create_dir_all(&cfg_dir).map_err(|e| format!("Ошибка доступа к cfg: {}", e))?;

    let client_cfg = cfg_dir.join("client.cfg");
    let keys_cfg = cfg_dir.join("keys.cfg");
    let client_bak = cfg_dir.join("client.cfg.veil_bak");
    let keys_bak = cfg_dir.join("keys.cfg.veil_bak");

    if client_cfg.is_file() && !client_bak.is_file() {
        let _ = fs::copy(&client_cfg, &client_bak);
    }
    if keys_cfg.is_file() && !keys_bak.is_file() {
        let _ = fs::copy(&keys_cfg, &keys_bak);
    }

    let existing_client = fs::read_to_string(&client_cfg).unwrap_or_default();
    let updates: Vec<(&str, String)> = vec![
        ("graphics.fov", tweaks.fov.clamp(70, 90).to_string()),
        ("fps.limit", tweaks.fps_limit.to_string()),
        (
            "graphics.drawdistance",
            tweaks.draw_distance.clamp(500, 2500).to_string(),
        ),
        ("gc.buffer", tweaks.gc_buffer.clamp(256, 4096).to_string()),
        (
            "effects.maxgibs",
            if tweaks.no_gibs { "0" } else { "1000" }.to_string(),
        ),
        (
            "graphics.shadowquality",
            if tweaks.no_shadows { "0" } else { "1" }.to_string(),
        ),
        (
            "graphics.shadowcascades",
            if tweaks.no_shadows { "0" } else { "2" }.to_string(),
        ),
        (
            "graphics.shadowdistance",
            if tweaks.no_shadows { "50" } else { "200" }.to_string(),
        ),
        (
            "graphics.grassshadows",
            if tweaks.no_shadows { "False" } else { "True" }.to_string(),
        ),
        (
            "graphics.contactshadows",
            if tweaks.no_shadows { "False" } else { "True" }.to_string(),
        ),
        (
            "effects.bloom",
            if tweaks.no_post_fx { "False" } else { "True" }.to_string(),
        ),
        ("effects.motionblur", "False".to_string()),
        (
            "effects.vignet",
            if tweaks.no_post_fx { "False" } else { "True" }.to_string(),
        ),
        (
            "effects.ao",
            if tweaks.no_post_fx { "False" } else { "True" }.to_string(),
        ),
        (
            "effects.lensdirt",
            if tweaks.no_post_fx { "False" } else { "True" }.to_string(),
        ),
        (
            "effects.shafts",
            if tweaks.no_post_fx { "False" } else { "True" }.to_string(),
        ),
        (
            "effects.sharpen",
            if tweaks.no_post_fx { "False" } else { "True" }.to_string(),
        ),
        (
            "client.headbob",
            if tweaks.no_headbob { "False" } else { "True" }.to_string(),
        ),
        (
            "client.hurtpunch",
            if tweaks.no_headbob { "False" } else { "True" }.to_string(),
        ),
        (
            "water.quality",
            if tweaks.low_water { "0" } else { "1" }.to_string(),
        ),
        (
            "water.reflections",
            if tweaks.low_water { "0" } else { "1" }.to_string(),
        ),
        (
            "graphics.vsync",
            if tweaks.no_vsync { "0" } else { "1" }.to_string(),
        ),
        (
            "global.perf",
            if tweaks.show_perf { "2" } else { "0" }.to_string(),
        ),
    ];

    let updated_client = upsert_cfg_lines(&existing_client, &updates);
    fs::write(&client_cfg, updated_client)
        .map_err(|e| format!("Ошибка записи client.cfg: {}", e))?;

    let existing_keys = fs::read_to_string(&keys_cfg).unwrap_or_default();
    let binds = [
        ("k", "forward;sprint", tweaks.bind_autorun),
        ("f2", "consoletoggle;combatlog", tweaks.bind_combatlog),
        ("f4", "gc.collect", tweaks.bind_gc),
        ("h", "+hoverloot", tweaks.bind_hoverloot),
    ];
    let updated_keys = upsert_key_binds(&existing_keys, &binds);
    fs::write(&keys_cfg, updated_keys).map_err(|e| format!("Ошибка записи keys.cfg: {}", e))?;

    Ok("Конфиг Rust успешно обновлён".to_string())
}

#[tauri::command]
fn restore_rust_tweaks_backup(game_path: String) -> Result<String, String> {
    let trimmed = game_path.trim();
    if trimmed.is_empty() {
        return Err("Укажите папку с игрой в настройках".to_string());
    }

    let cfg_dir = resolve_game_dir(Path::new(trimmed)).join("cfg");
    let client_bak = cfg_dir.join("client.cfg.veil_bak");
    if !client_bak.is_file() {
        return Err("Резервная копия не найдена".to_string());
    }

    fs::copy(&client_bak, cfg_dir.join("client.cfg"))
        .map_err(|e| format!("Ошибка восстановления client.cfg: {}", e))?;

    let keys_bak = cfg_dir.join("keys.cfg.veil_bak");
    if keys_bak.is_file() {
        let _ = fs::copy(&keys_bak, cfg_dir.join("keys.cfg"));
    }

    Ok("Конфиг восстановлен из бэкапа".to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            start_dragging,
            minimize_window,
            toggle_maximize,
            close_window,
            open_url,
            pick_game_folder,
            get_system_info,
            load_config,
            save_config,
            get_servers_status,
            check_steam_running,
            launch_steam,
            launch_game,
            verify_and_update,
            check_launcher_update,
            install_launcher_update,
            read_rust_tweaks,
            apply_rust_tweaks,
            restore_rust_tweaks_backup,
        ])
        .run(tauri::generate_context!())
        .expect("error while running VEIL RUST launcher");
}
