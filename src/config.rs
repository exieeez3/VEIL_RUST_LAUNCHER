use serde::{Deserialize, Serialize};
use std::fs;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherConfig {
    pub lang: String,
    pub theme_mode: String,
    pub mirror: String,
    pub game_path: String,
    pub launch_args: String,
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

#[cfg(target_os = "windows")]
pub fn get_total_ram_gb() -> u64 {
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
pub fn get_total_ram_gb() -> u64 {
    8
}

#[cfg(target_os = "windows")]
pub fn is_system_dark_mode() -> bool {
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    if let Ok(out) = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        let s = String::from_utf8_lossy(&out.stdout);
        if s.contains("0x0") {
            return true;
        }
        if s.contains("0x1") {
            return false;
        }
    }
    true
}

#[cfg(not(target_os = "windows"))]
pub fn is_system_dark_mode() -> bool {
    true
}

pub fn app_config_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local).join("VeilLauncher")
    } else {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

pub fn resolve_game_dir(path: &Path) -> PathBuf {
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

pub fn detect_game_directory() -> Option<String> {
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
        candidates.push(
            up.join("Downloads")
                .join("VEIL RUST 282 DEVBLOG")
                .join("VEIL RUST 282 DEVBLOG"),
        );
        candidates.push(up.join("Downloads").join("VEIL RUST 282 DEVBLOG"));
        candidates.push(up.join("Desktop").join("VEIL RUST 282 DEVBLOG"));
    }

    candidates.push(PathBuf::from(r"C:\Games\VEIL RUST 282 DEVBLOG"));
    candidates.push(PathBuf::from(r"D:\Games\VEIL RUST 282 DEVBLOG"));
    candidates.push(PathBuf::from(r"C:\Games\VeilRust"));
    candidates.push(PathBuf::from(r"D:\Games\VeilRust"));

    for dir in candidates {
        let resolved = resolve_game_dir(&dir);
        if resolved.join("RustClient.exe").is_file() {
            return Some(resolved.to_string_lossy().to_string());
        }
    }
    None
}

pub fn load_config() -> LauncherConfig {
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
                cfg.game_path = resolve_game_dir(Path::new(gd)).to_string_lossy().to_string();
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

pub fn save_config(config: &LauncherConfig) -> Result<(), String> {
    let dir = app_config_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let cfg_path = dir.join("launcher_config.json");
    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(cfg_path, json).map_err(|e| e.to_string())
}

pub fn open_url(url: &str) {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let _ = Command::new("cmd")
            .args(["/C", "start", "", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
}

pub fn split_launch_args(args: &str) -> Vec<String> {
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

pub fn launch_game(game_path: &str, launch_args: &str) -> Result<(), String> {
    let base = resolve_game_dir(Path::new(game_path.trim()));
    let exe_path = base.join("RustClient.exe");
    if !exe_path.is_file() {
        return Err(format!(
            "RustClient.exe не найден в папке: {}",
            base.display()
        ));
    }

    let args = split_launch_args(launch_args);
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

    Ok(())
}
