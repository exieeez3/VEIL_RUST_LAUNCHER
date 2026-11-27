use crate::config::resolve_game_dir;
use md5::{Digest, Md5};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::UdpSocket;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

static IS_VERIFYING: AtomicBool = AtomicBool::new(false);

const MIRROR_RU: &str = "http://185.189.255.151:9080";
const MIRROR_NL: &str = "http://95.81.101.115:9080";

#[derive(Debug, Clone, Copy, Default)]
pub struct ServerStatus {
    pub online: bool,
    pub players: u16,
    pub max_players: u16,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ServersStatus {
    pub main: ServerStatus,
    pub combat: ServerStatus,
}

#[derive(Debug, Clone)]
pub struct VerifyProgress {
    pub step: u8,
    pub percent: u8,
    pub current_files: usize,
    pub total_files: usize,
    pub downloaded_files: usize,
    pub total_to_download: usize,
    pub speed_mbps: f64,
    pub finished: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub download_url: Option<String>,
}

pub enum BackendEvent {
    Servers(ServersStatus),
    Verify(VerifyProgress),
    FolderPicked(Option<String>),
    UpdateChecked(Result<UpdateCheckResult, String>),
    UpdateProgress(u8),
    UpdateError(String),
}

fn query_a2s_info(addr: &str) -> ServerStatus {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => return ServerStatus::default(),
    };

    let _ = socket.set_read_timeout(Some(Duration::from_millis(2200)));
    let _ = socket.set_write_timeout(Some(Duration::from_millis(2200)));

    if socket.connect(addr).is_err() {
        return ServerStatus::default();
    }

    let mut req: Vec<u8> = vec![0xFF, 0xFF, 0xFF, 0xFF, 0x54];
    req.extend_from_slice(b"Source Engine Query\0");

    if socket.send(&req).is_err() {
        return ServerStatus::default();
    }

    let mut buf = [0u8; 2048];
    let mut len = match socket.recv(&mut buf) {
        Ok(n) => n,
        Err(_) => return ServerStatus::default(),
    };

    if len >= 9 && buf[0..4] == [0xFF, 0xFF, 0xFF, 0xFF] && buf[4] == 0x41 {
        let mut req_challenge = req;
        req_challenge.extend_from_slice(&buf[5..9]);
        if socket.send(&req_challenge).is_err() {
            return ServerStatus::default();
        }
        len = match socket.recv(&mut buf) {
            Ok(n) => n,
            Err(_) => return ServerStatus::default(),
        };
    }

    if len > 6 && buf[0..4] == [0xFF, 0xFF, 0xFF, 0xFF] && buf[4] == 0x49 {
        let mut pos = 6;
        for _ in 0..4 {
            while pos < len && buf[pos] != 0 {
                pos += 1;
            }
            pos += 1;
        }
        pos += 2;
        if pos + 1 < len {
            return ServerStatus {
                online: true,
                players: buf[pos] as u16,
                max_players: buf[pos + 1] as u16,
            };
        }
    }

    ServerStatus::default()
}

pub fn spawn_servers_query(tx: Sender<BackendEvent>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let h_main = std::thread::spawn(|| query_a2s_info("194.93.2.117:35000"));
        let h_combat = std::thread::spawn(|| query_a2s_info("194.93.2.117:35010"));
        let main = h_main.join().unwrap_or_default();
        let combat = h_combat.join().unwrap_or_default();
        let _ = tx.send(BackendEvent::Servers(ServersStatus { main, combat }));
        ctx.request_repaint();
    });
}

pub fn spawn_folder_picker(tx: Sender<BackendEvent>, ctx: egui::Context, initial_dir: String) {
    std::thread::spawn(move || {
        let mut dlg = rfd::FileDialog::new().set_title("Выберите папку с игрой VEIL RUST");
        let p = PathBuf::from(initial_dir.trim());
        if p.is_dir() {
            dlg = dlg.set_directory(p);
        }
        let picked = dlg
            .pick_folder()
            .map(|dir| resolve_game_dir(&dir).to_string_lossy().to_string());
        let _ = tx.send(BackendEvent::FolderPicked(picked));
        ctx.request_repaint();
    });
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

pub fn spawn_verify_and_update(
    tx: Sender<BackendEvent>,
    ctx: egui::Context,
    game_path: String,
    mirror: String,
) {
    if IS_VERIFYING.swap(true, Ordering::SeqCst) {
        return;
    }

    std::thread::spawn(move || {
        let res = run_verify_sync(&tx, &ctx, &game_path, &mirror);
        if let Err(err) = res {
            let _ = tx.send(BackendEvent::Verify(VerifyProgress {
                step: 0,
                percent: 0,
                current_files: 0,
                total_files: 0,
                downloaded_files: 0,
                total_to_download: 0,
                speed_mbps: 0.0,
                finished: false,
                error: Some(err),
            }));
            ctx.request_repaint();
        }
        IS_VERIFYING.store(false, Ordering::SeqCst);
    });
}

fn run_verify_sync(
    tx: &Sender<BackendEvent>,
    ctx: &egui::Context,
    game_path: &str,
    mirror: &str,
) -> Result<(), String> {
    if game_path.trim().is_empty() {
        return Err("Укажите папку с игрой в настройках".to_string());
    }
    let base_dir = resolve_game_dir(Path::new(game_path.trim()));
    fs::create_dir_all(&base_dir).map_err(|e| format!("Ошибка доступа к папке: {}", e))?;

    let send = |p: VerifyProgress| {
        let _ = tx.send(BackendEvent::Verify(p));
        ctx.request_repaint();
    };

    send(VerifyProgress {
        step: 0,
        percent: 4,
        current_files: 0,
        total_files: 0,
        downloaded_files: 0,
        total_to_download: 0,
        speed_mbps: 0.0,
        finished: false,
        error: None,
    });

    let health_client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(6))
        .build()
        .map_err(|e| e.to_string())?;

    let mirrors = if mirror == "nl" {
        [MIRROR_NL, MIRROR_RU]
    } else {
        [MIRROR_RU, MIRROR_NL]
    };

    let mut active_mirror_url = String::new();
    for url in mirrors {
        let health_url = format!("{}/api/health", url);
        if let Ok(resp) = health_client.get(&health_url).send() {
            if resp.status().is_success() {
                active_mirror_url = url.to_string();
                break;
            }
        }
    }

    if active_mirror_url.is_empty() {
        return Err("Серверы обновлений (RU и NL) не отвечают".to_string());
    }

    let dl_client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(1800))
        .build()
        .map_err(|e| e.to_string())?;

    let manifest_url = format!("{}/api/manifest", active_mirror_url);
    let manifest: HashMap<String, String> = dl_client
        .get(&manifest_url)
        .send()
        .map_err(|e| format!("Ошибка загрузки манифеста: {}", e))?
        .json()
        .map_err(|e| format!("Ошибка разбора манифеста: {}", e))?;

    let mut entries: Vec<(String, String)> = manifest.into_iter().collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let total_files = entries.len();

    send(VerifyProgress {
        step: 0,
        percent: 12,
        current_files: 0,
        total_files,
        downloaded_files: 0,
        total_to_download: 0,
        speed_mbps: 0.0,
        finished: false,
        error: None,
    });

    let mut to_download: Vec<(String, PathBuf, String)> = Vec::new();
    let mut last_emit = Instant::now();
    let mut window_bytes: u64 = 0;

    for (idx, (rel_raw, expected_md5)) in entries.iter().enumerate() {
        if let Some(rel_path) = sanitize_rel_path(rel_raw) {
            let full_path = base_dir.join(&rel_path);
            let matches = if full_path.is_file() {
                let file_len = fs::metadata(&full_path).map(|m| m.len()).unwrap_or(0);
                let ok = match compute_file_md5(&full_path) {
                    Ok(actual) => actual.eq_ignore_ascii_case(expected_md5),
                    Err(_) => false,
                };
                window_bytes += file_len;
                ok
            } else {
                false
            };

            if !matches {
                to_download.push((rel_raw.clone(), full_path, expected_md5.to_lowercase()));
            }
        }

        let elapsed = last_emit.elapsed();
        if elapsed >= Duration::from_millis(120) || idx + 1 == total_files {
            let secs = elapsed.as_secs_f64().max(0.001);
            let speed_mbps = (window_bytes as f64 / (1024.0 * 1024.0)) / secs;
            window_bytes = 0;
            last_emit = Instant::now();

            let pct = 12 + (((idx + 1) * 38) / total_files.max(1)) as u8;
            send(VerifyProgress {
                step: 3,
                percent: pct.min(50),
                current_files: idx + 1,
                total_files,
                downloaded_files: 0,
                total_to_download: to_download.len(),
                speed_mbps,
                finished: false,
                error: None,
            });
        }
    }

    let total_to_download = to_download.len();
    if total_to_download > 0 {
        send(VerifyProgress {
            step: 1,
            percent: 52,
            current_files: total_files - total_to_download,
            total_files,
            downloaded_files: 0,
            total_to_download,
            speed_mbps: 0.0,
            finished: false,
            error: None,
        });

        let mut dl_last_emit = Instant::now();
        let mut dl_window_bytes: u64 = 0;

        for (dl_idx, (rel_raw, full_path, expected_md5)) in to_download.iter().enumerate() {
            if let Some(parent) = full_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }

            let file_url = format!("{}/files/{}", active_mirror_url, encode_url_path(rel_raw));
            let mut resp = dl_client
                .get(&file_url)
                .send()
                .map_err(|e| format!("Ошибка скачивания {}: {}", rel_raw, e))?;

            if !resp.status().is_success() {
                return Err(format!("HTTP {} при скачивании {}", resp.status(), rel_raw));
            }

            let file_total = resp.content_length().unwrap_or(0);
            let mut file_downloaded: u64 = 0;
            let tmp_path = full_path.with_extension("veil_tmp");
            {
                let mut out_file = fs::File::create(&tmp_path).map_err(|e| e.to_string())?;
                let mut buf = [0u8; 65536];
                loop {
                    let n = resp
                        .read(&mut buf)
                        .map_err(|e| format!("Ошибка потока {}: {}", rel_raw, e))?;
                    if n == 0 {
                        break;
                    }
                    out_file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                    file_downloaded += n as u64;
                    dl_window_bytes += n as u64;

                    let elapsed = dl_last_emit.elapsed();
                    if elapsed >= Duration::from_millis(140) {
                        let secs = elapsed.as_secs_f64().max(0.001);
                        let speed_mbps = (dl_window_bytes as f64 / (1024.0 * 1024.0)) / secs;
                        dl_window_bytes = 0;
                        dl_last_emit = Instant::now();

                        let file_frac = if file_total > 0 {
                            (file_downloaded as f64 / file_total as f64).min(1.0)
                        } else {
                            0.0
                        };
                        let overall_frac =
                            (dl_idx as f64 + file_frac) / (total_to_download.max(1) as f64);
                        let pct = 52 + (overall_frac * 44.0) as u8;
                        send(VerifyProgress {
                            step: 1,
                            percent: pct.min(96),
                            current_files: (total_files - total_to_download) + dl_idx,
                            total_files,
                            downloaded_files: dl_idx,
                            total_to_download,
                            speed_mbps,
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
            send(VerifyProgress {
                step: if dl_idx + 1 == total_to_download { 2 } else { 1 },
                percent: pct.min(96),
                current_files: (total_files - total_to_download) + dl_idx + 1,
                total_files,
                downloaded_files: dl_idx + 1,
                total_to_download,
                speed_mbps,
                finished: false,
                error: None,
            });
        }
    }

    send(VerifyProgress {
        step: 4,
        percent: 100,
        current_files: total_files,
        total_files,
        downloaded_files: total_to_download,
        total_to_download,
        speed_mbps: 0.0,
        finished: true,
        error: None,
    });

    Ok(())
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

pub fn spawn_check_launcher_update(tx: Sender<BackendEvent>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let res = (|| -> Result<UpdateCheckResult, String> {
            let current = env!("CARGO_PKG_VERSION").to_string();
            let client = reqwest::blocking::Client::builder()
                .connect_timeout(Duration::from_secs(5))
                .timeout(Duration::from_secs(10))
                .build()
                .map_err(|e| e.to_string())?;

            let resp = client
                .get("https://api.github.com/repos/exieeez3/VEIL_RUST_LAUNCHER/releases/latest")
                .header("User-Agent", "VEIL-RUST-Launcher")
                .header("Accept", "application/vnd.github+json")
                .send()
                .map_err(|e| format!("Ошибка сети: {}", e))?;

            if !resp.status().is_success() {
                return Err(format!("GitHub API HTTP {}", resp.status()));
            }

            let json: serde_json::Value = resp.json().map_err(|e| e.to_string())?;
            let tag = json
                .get("tag_name")
                .and_then(|v| v.as_str())
                .unwrap_or(&current);
            let latest = tag.trim().trim_start_matches(['v', 'V']).to_string();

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
            })
        })();

        let _ = tx.send(BackendEvent::UpdateChecked(res));
        ctx.request_repaint();
    });
}

pub fn spawn_install_launcher_update(
    tx: Sender<BackendEvent>,
    ctx: egui::Context,
    download_url: String,
) {
    std::thread::spawn(move || {
        let res = (|| -> Result<(), String> {
            if !(download_url.starts_with("https://github.com/")
                || download_url.starts_with("https://objects.githubusercontent.com/")
                || download_url.starts_with("https://release-assets.githubusercontent.com/"))
            {
                return Err("Недопустимый источник обновления".to_string());
            }

            let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let new_exe = current_exe.with_extension("new.exe");

            let client = reqwest::blocking::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(300))
                .build()
                .map_err(|e| e.to_string())?;

            let mut resp = client
                .get(&download_url)
                .header("User-Agent", "VEIL-RUST-Launcher")
                .send()
                .map_err(|e| format!("Ошибка загрузки обновления: {}", e))?;

            if !resp.status().is_success() {
                return Err(format!("HTTP {} при загрузке обновления", resp.status()));
            }

            let total = resp.content_length().unwrap_or(0);
            let mut downloaded: u64 = 0;
            let mut last_emit = Instant::now();
            {
                let mut out = fs::File::create(&new_exe).map_err(|e| e.to_string())?;
                let mut buf = [0u8; 65536];
                loop {
                    let n = resp.read(&mut buf).map_err(|e| e.to_string())?;
                    if n == 0 {
                        break;
                    }
                    out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                    downloaded += n as u64;
                    if last_emit.elapsed() >= Duration::from_millis(100) {
                        let pct = if total > 0 {
                            ((downloaded * 100) / total).min(99) as u8
                        } else {
                            50
                        };
                        let _ = tx.send(BackendEvent::UpdateProgress(pct));
                        ctx.request_repaint();
                        last_emit = Instant::now();
                    }
                }
                out.flush().map_err(|e| e.to_string())?;
            }

            let _ = tx.send(BackendEvent::UpdateProgress(100));
            ctx.request_repaint();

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

            std::process::exit(0);
        })();

        if let Err(err) = res {
            let _ = tx.send(BackendEvent::UpdateError(err));
            ctx.request_repaint();
        }
    });
}
