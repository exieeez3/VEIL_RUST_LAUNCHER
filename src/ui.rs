use crate::audio::play_intro_sfx;
use crate::backend::{
    spawn_check_launcher_update, spawn_folder_picker, spawn_install_launcher_update,
    spawn_servers_query, spawn_verify_and_update, BackendEvent, ServersStatus, VerifyProgress,
};
use crate::config::{
    detect_game_directory, get_total_ram_gb, is_system_dark_mode, launch_game, load_config,
    open_url, save_config, LauncherConfig,
};
use crate::i18n::{format_ram_hint, texts, Lang};
use crate::icons;
use egui::{
    pos2, vec2, Align, Align2, Color32, ColorImage, Context, CornerRadius, CursorIcon, FontFamily,
    FontId, Id, Key, Layout, Margin, Mesh, Order, Painter, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, TextureHandle, TextureOptions, Ui, Vec2, ViewportCommand,
};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

static WALLPAPER_BYTES: [&[u8]; 18] = [
    include_bytes!("../assets/wallpapers/01-storm-sea.jpg"),
    include_bytes!("../assets/wallpapers/02-arctic-snowmobile.jpg"),
    include_bytes!("../assets/wallpapers/03-oilrig.jpg"),
    include_bytes!("../assets/wallpapers/04-underwater-lab.jpg"),
    include_bytes!("../assets/wallpapers/05-diver-shark.jpg"),
    include_bytes!("../assets/wallpapers/06-excavator.jpg"),
    include_bytes!("../assets/wallpapers/07-frontier-rider.jpg"),
    include_bytes!("../assets/wallpapers/08-workbench.jpg"),
    include_bytes!("../assets/wallpapers/09-ak-runes.jpg"),
    include_bytes!("../assets/wallpapers/10-c4-detonator.jpg"),
    include_bytes!("../assets/wallpapers/11-auto-turret.jpg"),
    include_bytes!("../assets/wallpapers/12-industrial-pipes.jpg"),
    include_bytes!("../assets/wallpapers/13-night-raid-nvg.jpg"),
    include_bytes!("../assets/wallpapers/14-nvg-goggles.jpg"),
    include_bytes!("../assets/wallpapers/15-boat-flute.jpg"),
    include_bytes!("../assets/wallpapers/16-workcart-desert.jpg"),
    include_bytes!("../assets/wallpapers/17-barbeque-cabin.jpg"),
    include_bytes!("../assets/wallpapers/18-submarine-sonar.jpg"),
];

static LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    Appearance,
    Game,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusMode {
    Checking,
    Ready,
    Setup,
    Error,
    Launching,
}

struct Palette {
    dark: bool,
    window_bg: Color32,
    sidebar_bg: Color32,
    sidebar_border: Color32,
    glass_bg: Color32,
    glass_border: Color32,
    ctrl_bg: Color32,
    ctrl_hover: Color32,
    ctrl_border: Color32,
    text_primary: Color32,
    text_secondary: Color32,
    text_muted: Color32,
    text_subtle: Color32,
    play_bg: Color32,
    play_hover: Color32,
    play_text: Color32,
    progress_track: Color32,
    progress_fill: Color32,
    emerald: Color32,
    modal_bg: Color32,
    modal_border: Color32,
    card_bg: Color32,
    card_border: Color32,
    input_bg: Color32,
    input_border: Color32,
    btn_sec_bg: Color32,
    btn_sec_hover: Color32,
    btn_sec_border: Color32,
    seg_bg: Color32,
    seg_active: Color32,
    toast_bg: Color32,
}

impl Palette {
    fn for_dark(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                window_bg: Color32::from_rgb(12, 13, 16),
                sidebar_bg: Color32::from_rgba_unmultiplied(10, 12, 16, 168),
                sidebar_border: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                glass_bg: Color32::from_rgba_unmultiplied(10, 12, 16, 178),
                glass_border: Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                ctrl_bg: Color32::from_rgba_unmultiplied(18, 20, 26, 175),
                ctrl_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 36),
                ctrl_border: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                text_primary: Color32::from_rgb(244, 244, 245),
                text_secondary: Color32::from_rgb(216, 216, 222),
                text_muted: Color32::from_rgb(161, 161, 170),
                text_subtle: Color32::from_rgb(113, 113, 122),
                play_bg: Color32::from_rgb(244, 244, 245),
                play_hover: Color32::from_rgb(255, 255, 255),
                play_text: Color32::from_rgb(12, 13, 16),
                progress_track: Color32::from_rgba_unmultiplied(255, 255, 255, 32),
                progress_fill: Color32::from_rgb(255, 255, 255),
                emerald: Color32::from_rgb(52, 211, 153),
                modal_bg: Color32::from_rgb(20, 20, 22),
                modal_border: Color32::from_rgb(38, 38, 42),
                card_bg: Color32::from_rgb(29, 29, 32),
                card_border: Color32::from_rgb(42, 42, 46),
                input_bg: Color32::from_rgb(20, 20, 22),
                input_border: Color32::from_rgb(46, 46, 52),
                btn_sec_bg: Color32::from_rgb(39, 39, 43),
                btn_sec_hover: Color32::from_rgb(52, 52, 58),
                btn_sec_border: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                seg_bg: Color32::from_rgb(20, 20, 22),
                seg_active: Color32::from_rgb(46, 46, 52),
                toast_bg: Color32::from_rgba_unmultiplied(20, 22, 28, 245),
            }
        } else {
            Self {
                dark: false,
                window_bg: Color32::from_rgb(241, 245, 249),
                sidebar_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 215),
                sidebar_border: Color32::from_rgba_unmultiplied(15, 23, 42, 24),
                glass_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 222),
                glass_border: Color32::from_rgba_unmultiplied(15, 23, 42, 26),
                ctrl_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 235),
                ctrl_hover: Color32::from_rgba_unmultiplied(15, 23, 42, 18),
                ctrl_border: Color32::from_rgba_unmultiplied(15, 23, 42, 34),
                text_primary: Color32::from_rgb(15, 23, 42),
                text_secondary: Color32::from_rgb(30, 41, 59),
                text_muted: Color32::from_rgb(71, 85, 105),
                text_subtle: Color32::from_rgb(100, 116, 139),
                play_bg: Color32::from_rgb(15, 23, 42),
                play_hover: Color32::from_rgb(30, 41, 59),
                play_text: Color32::from_rgb(255, 255, 255),
                progress_track: Color32::from_rgba_unmultiplied(15, 23, 42, 34),
                progress_fill: Color32::from_rgb(15, 23, 42),
                emerald: Color32::from_rgb(16, 185, 129),
                modal_bg: Color32::from_rgb(255, 255, 255),
                modal_border: Color32::from_rgb(226, 232, 240),
                card_bg: Color32::from_rgb(248, 250, 252),
                card_border: Color32::from_rgb(226, 232, 240),
                input_bg: Color32::from_rgb(255, 255, 255),
                input_border: Color32::from_rgb(203, 213, 225),
                btn_sec_bg: Color32::from_rgb(255, 255, 255),
                btn_sec_hover: Color32::from_rgb(241, 245, 249),
                btn_sec_border: Color32::from_rgb(203, 213, 225),
                seg_bg: Color32::from_rgb(226, 232, 240),
                seg_active: Color32::from_rgb(255, 255, 255),
                toast_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 246),
            }
        }
    }
}

fn decode_image_bytes(bytes: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

pub struct VeilLauncherApp {
    cfg: LauncherConfig,
    settings_open: bool,
    settings_tab: SettingsTab,
    settings_backup: Option<LauncherConfig>,
    lang_dropdown_open: bool,

    ram_gb: u64,
    detected_dir: Option<String>,
    system_dark: bool,

    // Wallpapers
    wallpapers: Vec<Option<TextureHandle>>,
    wp_rx: Receiver<(usize, ColorImage)>,
    logo_tex: Option<TextureHandle>,
    logo_dark_tex: Option<TextureHandle>,
    curr_slide: usize,
    prev_slide: usize,
    slide_changed_at: Instant,
    last_auto_slide: Instant,

    // Facts
    fact_idx: usize,
    last_fact_tick: Instant,

    // Intro splash
    intro_start: Instant,
    intro_dismissed: bool,

    // Backend events
    tx: Sender<BackendEvent>,
    rx: Receiver<BackendEvent>,
    servers: ServersStatus,
    last_server_poll: Instant,

    // Verification state
    is_verifying: bool,
    status_mode: StatusMode,
    verify_prog: Option<VerifyProgress>,
    last_verified_count: Option<usize>,
    status_error_msg: String,
    launching_until: Option<Instant>,

    // Auto-updater state
    upd_checking: bool,
    upd_installing: bool,
    upd_has_update: bool,
    upd_latest_ver: String,
    upd_download_url: Option<String>,
    upd_pct: Option<u8>,
    upd_banner_visible: bool,
    upd_banner_text: String,
    upd_banner_hide_at: Option<Instant>,
    upd_manual_trigger: bool,

    // Toast
    toast: Option<(String, Instant)>,
}

impl VeilLauncherApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let cfg = load_config();
        let ram_gb = get_total_ram_gb();
        let detected_dir = detect_game_directory();
        let system_dark = is_system_dark_mode();

        // Decode logo (white + darkened copy for light theme)
        let mut logo_tex = None;
        let mut logo_dark_tex = None;
        if let Some(ci) = decode_image_bytes(LOGO_PNG) {
            let mut dark_ci = ci.clone();
            for px in &mut dark_ci.pixels {
                let a = px.a();
                *px = Color32::from_rgba_unmultiplied(15, 23, 42, a);
            }
            logo_tex = Some(cc.egui_ctx.load_texture("veil_logo", ci, TextureOptions::LINEAR));
            logo_dark_tex =
                Some(cc.egui_ctx.load_texture("veil_logo_dark", dark_ci, TextureOptions::LINEAR));
        }

        // Decode wallpaper 0 immediately, rest on background thread
        let mut wallpapers: Vec<Option<TextureHandle>> = (0..18).map(|_| None).collect();
        if let Some(ci0) = decode_image_bytes(WALLPAPER_BYTES[0]) {
            wallpapers[0] = Some(cc.egui_ctx.load_texture("wp_0", ci0, TextureOptions::LINEAR));
        }

        let (wp_tx, wp_rx) = mpsc::channel();
        let ctx_wp = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            for (i, bytes) in WALLPAPER_BYTES.iter().enumerate().skip(1) {
                if let Some(ci) = decode_image_bytes(bytes) {
                    let _ = wp_tx.send((i, ci));
                    ctx_wp.request_repaint();
                }
            }
        });

        let (tx, rx) = mpsc::channel();
        let now = Instant::now();

        // Play synthesized intro SFX on Win32
        play_intro_sfx();

        // Initial queries
        spawn_servers_query(tx.clone(), cc.egui_ctx.clone());
        spawn_check_launcher_update(tx.clone(), cc.egui_ctx.clone());

        let has_path = !cfg.game_path.trim().is_empty();
        let status_mode = if has_path {
            StatusMode::Checking
        } else {
            StatusMode::Setup
        };

        let mut app = Self {
            cfg,
            settings_open: false,
            settings_tab: SettingsTab::Appearance,
            settings_backup: None,
            lang_dropdown_open: false,
            ram_gb,
            detected_dir,
            system_dark,
            wallpapers,
            wp_rx,
            logo_tex,
            logo_dark_tex,
            curr_slide: 0,
            prev_slide: 0,
            slide_changed_at: now - Duration::from_secs(5),
            last_auto_slide: now,
            fact_idx: 0,
            last_fact_tick: now,
            intro_start: now,
            intro_dismissed: false,
            tx,
            rx,
            servers: ServersStatus::default(),
            last_server_poll: now,
            is_verifying: false,
            status_mode,
            verify_prog: None,
            last_verified_count: None,
            status_error_msg: String::new(),
            launching_until: None,
            upd_checking: true,
            upd_installing: false,
            upd_has_update: false,
            upd_latest_ver: String::new(),
            upd_download_url: None,
            upd_pct: None,
            upd_banner_visible: true,
            upd_banner_text: String::new(),
            upd_banner_hide_at: None,
            upd_manual_trigger: false,
            toast: None,
        };

        let t = texts(app.lang());
        app.upd_banner_text = t.checking_updates.to_string();

        if has_path {
            app.start_verification(&cc.egui_ctx);
        }

        app
    }

    fn lang(&self) -> Lang {
        Lang::from_code(&self.cfg.lang)
    }

    fn is_dark(&self) -> bool {
        match self.cfg.theme_mode.as_str() {
            "light" => false,
            "system" => self.system_dark,
            _ => true,
        }
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now() + Duration::from_millis(2400)));
    }

    fn switch_slide(&mut self, next: usize) {
        let count = self.wallpapers.len();
        let target = next % count;
        if target != self.curr_slide {
            self.prev_slide = self.curr_slide;
            self.curr_slide = target;
            self.slide_changed_at = Instant::now();
        }
        self.last_auto_slide = Instant::now();
    }

    fn start_verification(&mut self, ctx: &Context) {
        if self.is_verifying {
            return;
        }
        let path = self.cfg.game_path.trim().to_string();
        if path.is_empty() {
            let msg = texts(self.lang()).toast_path_empty;
            self.show_toast(msg);
            self.open_settings();
            self.settings_tab = SettingsTab::Game;
            return;
        }
        self.is_verifying = true;
        self.status_mode = StatusMode::Checking;
        self.verify_prog = None;
        spawn_verify_and_update(
            self.tx.clone(),
            ctx.clone(),
            path,
            self.cfg.mirror.clone(),
        );
    }

    fn open_settings(&mut self) {
        self.settings_backup = Some(self.cfg.clone());
        self.lang_dropdown_open = false;
        self.settings_open = true;
    }

    fn cancel_settings(&mut self) {
        if let Some(b) = self.settings_backup.take() {
            self.cfg = b;
        }
        self.lang_dropdown_open = false;
        self.settings_open = false;
    }

    fn save_settings(&mut self) {
        self.settings_backup = None;
        let _ = save_config(&self.cfg);
        self.lang_dropdown_open = false;
        self.settings_open = false;
        let msg = texts(self.lang()).toast_saved;
        self.show_toast(msg);
    }

    fn poll_events(&mut self, ctx: &Context) {
        while let Ok((idx, ci)) = self.wp_rx.try_recv() {
            if idx < self.wallpapers.len() {
                self.wallpapers[idx] = Some(ctx.load_texture(
                    format!("wp_{}", idx),
                    ci,
                    TextureOptions::LINEAR,
                ));
            }
        }

        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                BackendEvent::Servers(s) => {
                    self.servers = s;
                }
                BackendEvent::FolderPicked(Some(p)) => {
                    self.cfg.game_path = p;
                    let msg = texts(self.lang()).toast_path_updated;
                    self.show_toast(msg);
                }
                BackendEvent::FolderPicked(None) => {}
                BackendEvent::Verify(p) => {
                    if let Some(err) = p.error.clone() {
                        self.is_verifying = false;
                        self.status_mode = StatusMode::Error;
                        self.status_error_msg = err.clone();
                        self.verify_prog = None;
                        self.show_toast(err);
                    } else if p.finished {
                        self.is_verifying = false;
                        self.status_mode = StatusMode::Ready;
                        self.last_verified_count = Some(p.total_files);
                        self.verify_prog = Some(p);
                        let msg = texts(self.lang()).toast_verified;
                        self.show_toast(msg);
                    } else {
                        self.status_mode = StatusMode::Checking;
                        self.verify_prog = Some(p);
                    }
                }
                BackendEvent::UpdateChecked(res) => {
                    self.upd_checking = false;
                    let t = texts(self.lang());
                    match res {
                        Ok(info) => {
                            if info.has_update && info.download_url.is_some() {
                                self.upd_has_update = true;
                                self.upd_latest_ver = info.latest_version.clone();
                                self.upd_download_url = info.download_url;
                                let msg = format!("{} v{}", t.update_available, info.latest_version);
                                self.upd_banner_text = msg.clone();
                                self.upd_banner_visible = true;
                                self.upd_banner_hide_at = None;
                                if self.upd_manual_trigger {
                                    self.show_toast(msg);
                                }
                            } else {
                                self.upd_has_update = false;
                                self.upd_download_url = None;
                                let msg = format!("{} (v{})", t.up_to_date, info.current_version);
                                self.upd_banner_text = msg.clone();
                                self.upd_banner_visible = true;
                                self.upd_banner_hide_at =
                                    Some(Instant::now() + Duration::from_millis(2600));
                                if self.upd_manual_trigger {
                                    self.show_toast(msg);
                                }
                            }
                        }
                        Err(_) => {
                            if self.upd_manual_trigger {
                                self.upd_banner_text = t.update_error.to_string();
                                self.upd_banner_visible = true;
                                self.upd_banner_hide_at =
                                    Some(Instant::now() + Duration::from_millis(3000));
                                self.show_toast(t.update_error);
                            } else {
                                self.upd_banner_visible = false;
                            }
                        }
                    }
                    self.upd_manual_trigger = false;
                }
                BackendEvent::UpdateProgress(pct) => {
                    self.upd_pct = Some(pct);
                }
                BackendEvent::UpdateError(err) => {
                    self.upd_installing = false;
                    self.upd_pct = None;
                    self.show_toast(err);
                }
            }
        }
    }

    fn draw_wallpaper_layer(&self, painter: &Painter, rect: Rect, pal: &Palette) {
        painter.rect_filled(rect, 0.0, pal.window_bg);

        let draw_tex_cover = |tex: &TextureHandle, alpha: f32, zoom: f32| {
            let tsize = tex.size_vec2();
            if tsize.x <= 0.0 || tsize.y <= 0.0 {
                return;
            }
            let win_aspect = rect.width() / rect.height().max(1.0);
            let tex_aspect = tsize.x / tsize.y;
            let (mut uw, mut uh) = if win_aspect > tex_aspect {
                (1.0, tex_aspect / win_aspect)
            } else {
                (win_aspect / tex_aspect, 1.0)
            };
            uw /= zoom;
            uh /= zoom;
            let u0 = (1.0 - uw) * 0.5;
            let v0 = (1.0 - uh) * 0.5;
            let uv = Rect::from_min_max(pos2(u0, v0), pos2(u0 + uw, v0 + uh));
            let tint = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha * 255.0) as u8);
            painter.image(tex.id(), rect, uv, tint);
        };

        let fade_t = (self.slide_changed_at.elapsed().as_secs_f32() / 1.1).clamp(0.0, 1.0);
        let zoom_curr = 1.04 - 0.04 * (self.slide_changed_at.elapsed().as_secs_f32() / 7.0).clamp(0.0, 1.0);

        if fade_t < 1.0 && self.prev_slide != self.curr_slide {
            if let Some(Some(prev_tex)) = self.wallpapers.get(self.prev_slide) {
                draw_tex_cover(prev_tex, 1.0, 1.0);
            }
        }
        if let Some(Some(curr_tex)) = self.wallpapers.get(self.curr_slide) {
            draw_tex_cover(curr_tex, fade_t, zoom_curr);
        } else if let Some(Some(first_tex)) = self.wallpapers.first() {
            draw_tex_cover(first_tex, 1.0, 1.0);
        }

        // Smooth directional vignette mesh (keeps photo vibrant in both dark and light modes!)
        let (tl, tr, bl, br) = if pal.dark {
            (
                Color32::from_rgba_unmultiplied(8, 10, 14, 150),
                Color32::from_rgba_unmultiplied(8, 10, 14, 48),
                Color32::from_rgba_unmultiplied(8, 10, 14, 195),
                Color32::from_rgba_unmultiplied(8, 10, 14, 140),
            )
        } else {
            (
                Color32::from_rgba_unmultiplied(15, 23, 42, 102),
                Color32::from_rgba_unmultiplied(15, 23, 42, 18),
                Color32::from_rgba_unmultiplied(15, 23, 42, 115),
                Color32::from_rgba_unmultiplied(15, 23, 42, 68),
            )
        };

        let mut mesh = Mesh::default();
        mesh.colored_vertex(rect.left_top(), tl);
        mesh.colored_vertex(rect.right_top(), tr);
        mesh.colored_vertex(rect.right_bottom(), br);
        mesh.colored_vertex(rect.left_bottom(), bl);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(mesh);
    }

    fn draw_intro_splash(&mut self, ctx: &Context, full_rect: Rect) {
        if self.intro_dismissed {
            return;
        }
        let t = self.intro_start.elapsed().as_secs_f32();
        if t >= 4.35 {
            self.intro_dismissed = true;
            return;
        }
        ctx.request_repaint();

        let master_alpha = if t < 3.8 {
            1.0
        } else {
            1.0 - ((t - 3.8) / 0.55).clamp(0.0, 1.0)
        };

        egui::Area::new(Id::new("veil_intro_splash"))
            .order(Order::Foreground)
            .fixed_pos(full_rect.min)
            .show(ctx, |ui| {
                let (_, painter) = ui.allocate_painter(full_rect.size(), Sense::click());
                let a8 = (master_alpha * 255.0) as u8;

                // Base #0d0d0e
                painter.rect_filled(
                    full_rect,
                    0.0,
                    Color32::from_rgba_unmultiplied(13, 13, 14, a8),
                );

                // Radial center glow (#262628)
                let bg_in = ((t - 0.1) / 1.1).clamp(0.0, 1.0);
                let center = full_rect.center();
                for (r_mul, alpha_f) in [(0.55, 0.22), (0.38, 0.34), (0.22, 0.45)] {
                    let ga = (master_alpha * bg_in * alpha_f * 255.0) as u8;
                    painter.circle_filled(
                        center,
                        full_rect.width() * r_mul,
                        Color32::from_rgba_unmultiplied(46, 46, 52, ga),
                    );
                }

                // Logo animation: appear at 0.1s..1.0s, glow at 1.0s, slide left at 1.5s..2.5s
                let logo_in = ((t - 0.1) / 0.85).clamp(0.0, 1.0);
                let ease_out = 1.0 - (1.0 - logo_in).powi(3);
                let scale = 0.62 + 0.38 * ease_out;

                let slide_u = ((t - 1.5) / 0.95).clamp(0.0, 1.0);
                let slide_ease = if slide_u < 0.5 {
                    2.0 * slide_u * slide_u
                } else {
                    1.0 - (-2.0 * slide_u + 2.0).powi(2) / 2.0
                };

                let logo_w = 112.0 * scale;
                let logo_h = 134.0 * scale;
                let total_shift = 235.0 * slide_ease;
                let logo_center = pos2(center.x - total_shift, center.y);
                let logo_rect = Rect::from_center_size(logo_center, vec2(logo_w, logo_h));

                let glow_strength = if t < 1.0 {
                    0.0
                } else if t < 1.6 {
                    let p = (t - 1.0) / 0.6;
                    0.65 + 0.35 * (p * std::f32::consts::PI).sin()
                } else {
                    0.65
                };

                let logo_alpha = (master_alpha * ease_out * 255.0) as u8;
                let logo_fill = Color32::from_rgba_unmultiplied(255, 255, 255, logo_alpha);
                let eye_cut = Color32::from_rgba_unmultiplied(18, 18, 20, a8);
                icons::draw_ghost_logo(
                    &painter,
                    logo_rect,
                    logo_fill,
                    eye_cut,
                    glow_strength * master_alpha,
                );

                // Letter-by-letter "VEIL RUST" starting at t = 1.5s + 0.30s
                if t > 1.65 {
                    let chars: Vec<char> = "VEIL RUST".chars().collect();
                    let font_id = FontId::new(66.0, FontFamily::Name("RubikScribble".into()));
                    let mut x_cursor = logo_rect.right() + 26.0;
                    let text_y = center.y - 12.0;

                    for (i, ch) in chars.iter().enumerate() {
                        let start_t = 1.75 + (i as f32) * 0.068;
                        let lt = ((t - start_t) / 0.52).clamp(0.0, 1.0);
                        let s = ch.to_string();
                        let galley = painter.layout_no_wrap(s.clone(), font_id.clone(), Color32::WHITE);
                        let adv = if *ch == ' ' { 24.0 } else { galley.size().x + 2.0 };

                        if lt > 0.0 && *ch != ' ' {
                            let ease = 1.0 - (1.0 - lt).powi(3);
                            let x_off = -28.0 * (1.0 - ease);
                            let la = (master_alpha * ease * 255.0) as u8;
                            let glow_a = (master_alpha * ease * 95.0) as u8;

                            // Soft white text glow
                            painter.text(
                                pos2(x_cursor + x_off, text_y),
                                Align2::LEFT_CENTER,
                                &s,
                                FontId::new(67.5, FontFamily::Name("RubikScribble".into())),
                                Color32::from_rgba_unmultiplied(255, 255, 255, glow_a),
                            );
                            painter.text(
                                pos2(x_cursor + x_off, text_y),
                                Align2::LEFT_CENTER,
                                &s,
                                font_id.clone(),
                                Color32::from_rgba_unmultiplied(255, 255, 255, la),
                            );
                        }
                        x_cursor += adv;
                    }

                    // Subtitle at t >= 2.75s
                    if t > 2.75 {
                        let sub_u = ((t - 2.75) / 0.65).clamp(0.0, 1.0);
                        let sub_ease = 1.0 - (1.0 - sub_u).powi(3);
                        let sub_a = (master_alpha * sub_ease * 218.0) as u8;
                        let y_off = 8.0 * (1.0 - sub_ease);
                        let sub_txt = texts(self.lang()).intro_sub;
                        painter.text(
                            pos2(logo_rect.right() + 56.0, center.y + 38.0 + y_off),
                            Align2::LEFT_CENTER,
                            sub_txt,
                            FontId::new(14.5, FontFamily::Name("RubikDistressed".into())),
                            Color32::from_rgba_unmultiplied(217, 217, 217, sub_a),
                        );
                    }
                }
            });
    }

    fn icon_button(
        ui: &mut Ui,
        size: Vec2,
        rounding: f32,
        hover_bg: Color32,
        tooltip: &str,
        draw_fn: impl FnOnce(&Painter, Rect, bool),
    ) -> Response {
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let hovered = resp.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(rect, rounding, hover_bg);
        }
        draw_fn(ui.painter(), rect, hovered);
        if !tooltip.is_empty() {
            resp.on_hover_text(tooltip)
        } else {
            resp
        }
    }

    fn draw_sidebar(&mut self, ui: &mut Ui, rect: Rect, pal: &Palette) {
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, pal.sidebar_bg);
        painter.line_segment(
            [rect.right_top(), rect.right_bottom()],
            Stroke::new(1.0, pal.sidebar_border),
        );

        let t = texts(self.lang());
        let hover_bg = if pal.dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 24)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 20)
        };

        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(0.0, 22.0))));
        child.with_layout(Layout::top_down(Align::Center), |ui| {
            // Top: Home logo button
            let tex_opt = if pal.dark {
                self.logo_tex.as_ref()
            } else {
                self.logo_dark_tex.as_ref()
            };
            let home_resp = Self::icon_button(
                ui,
                vec2(40.0, 40.0),
                11.0,
                hover_bg,
                t.home_title,
                |p, r, _| {
                    let img_r = Rect::from_center_size(r.center(), vec2(26.0, 26.0));
                    if let Some(tex) = tex_opt {
                        p.image(
                            tex.id(),
                            img_r,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        icons::draw_ghost_logo(p, img_r, pal.text_primary, pal.sidebar_bg, 0.0);
                    }
                },
            );
            if home_resp.clicked() && self.settings_open {
                self.cancel_settings();
            }

            // Center social & shop block vertically
            let avail_h = ui.available_height();
            let center_block_h = 40.0 * 4.0 + 6.0 * 3.0 + 18.0;
            let top_pad = ((avail_h - center_block_h - 40.0) * 0.5).max(12.0);
            ui.add_space(top_pad);

            // Shop
            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, t.shop_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_cart(p, r.center(), 18.0, c);
            })
            .clicked()
            {
                open_url("https://veilrust.gamestores.app/");
            }

            ui.add_space(7.0);
            let div_y = ui.cursor().top();
            ui.painter().line_segment(
                [pos2(rect.center().x - 10.0, div_y), pos2(rect.center().x + 10.0, div_y)],
                Stroke::new(1.0, pal.sidebar_border),
            );
            ui.add_space(7.0);

            // Telegram
            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, "Telegram", |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_telegram(p, r.center(), 18.0, c);
            })
            .clicked()
            {
                open_url("https://t.me/VEILRUST");
            }
            ui.add_space(4.0);

            // VK
            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, t.vk_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_vk(p, r.center(), 18.0, c);
            })
            .clicked()
            {
                open_url("https://vk.com/veilrust");
            }
            ui.add_space(4.0);

            // Discord
            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, "Discord", |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_discord(p, r.center(), 18.0, c);
            })
            .clicked()
            {
                open_url("https://discord.com/invite/7yXJw6WtF3");
            }

            // Push Settings button to bottom
            let rem = (ui.available_height() - 40.0).max(8.0);
            ui.add_space(rem);

            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, t.settings_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_gear(p, r.center(), 19.0, c);
            })
            .clicked()
            {
                self.open_settings();
            }
        });
    }

    fn draw_top_bar(&mut self, ui: &mut Ui, ctx: &Context, pal: &Palette) {
        let t = texts(self.lang());
        let bar_h = 34.0;
        let (bar_rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), bar_h), Sense::hover());

        // Right capsules: < > (width 66) and — ▢ × (width 98)
        let win_cap_w = 96.0;
        let bg_cap_w = 66.0;
        let win_cap_rect = Rect::from_min_size(
            pos2(bar_rect.right() - win_cap_w, bar_rect.top()),
            vec2(win_cap_w, bar_h),
        );
        let bg_cap_rect = Rect::from_min_size(
            pos2(win_cap_rect.left() - 8.0 - bg_cap_w, bar_rect.top()),
            vec2(bg_cap_w, bar_h),
        );

        // Left update banner if active
        let mut drag_left = bar_rect.left();
        if self.upd_banner_visible {
            let btn_txt = if self.upd_installing {
                if let Some(pct) = self.upd_pct {
                    format!("{}%", pct)
                } else {
                    t.updating_btn.to_string()
                }
            } else {
                t.update_now_btn.to_string()
            };

            let text_galley = ui.painter().layout_no_wrap(
                self.upd_banner_text.clone(),
                FontId::new(11.5, FontFamily::Proportional),
                pal.text_primary,
            );
            let extra_btn_w = if self.upd_has_update { 76.0 } else { 0.0 };
            let banner_w = (text_galley.size().x + 54.0 + extra_btn_w).min(bg_cap_rect.left() - bar_rect.left() - 12.0);
            let banner_rect = Rect::from_min_size(bar_rect.left_top(), vec2(banner_w, bar_h));
            drag_left = banner_rect.right() + 8.0;

            ui.painter().rect(
                banner_rect,
                10.0,
                pal.ctrl_bg,
                Stroke::new(1.0, pal.ctrl_border),
                StrokeKind::Inside,
            );

            let mut b_ui = ui.new_child(egui::UiBuilder::new().max_rect(banner_rect.shrink2(vec2(10.0, 3.0))));
            b_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let (dot_r, _) = ui.allocate_exact_size(vec2(7.0, 7.0), Sense::hover());
                let dot_c = if self.upd_checking {
                    pal.text_muted
                } else {
                    pal.emerald
                };
                ui.painter().circle_filled(dot_r.center(), 3.2, dot_c);
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&self.upd_banner_text)
                            .size(11.5)
                            .color(pal.text_primary),
                    )
                    .truncate(),
                );

                if self.upd_has_update {
                    ui.add_space(4.0);
                    let (ub_r, ub_resp) = ui.allocate_exact_size(vec2(68.0, 22.0), Sense::click());
                    if ub_resp.hovered() && !self.upd_installing {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let bg = if ub_resp.hovered() && !self.upd_installing {
                        Color32::from_rgb(52, 211, 153)
                    } else {
                        Color32::from_rgb(16, 185, 129)
                    };
                    ui.painter().rect_filled(ub_r, 6.0, bg);
                    ui.painter().text(
                        ub_r.center(),
                        Align2::CENTER_CENTER,
                        &btn_txt,
                        FontId::new(11.0, FontFamily::Name("InterBold".into())),
                        Color32::WHITE,
                    );
                    if ub_resp.clicked() && !self.upd_installing {
                        if let Some(url) = self.upd_download_url.clone() {
                            self.upd_installing = true;
                            self.upd_pct = Some(0);
                            spawn_install_launcher_update(self.tx.clone(), ctx.clone(), url);
                        }
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if Self::icon_button(ui, vec2(22.0, 22.0), 6.0, pal.ctrl_hover, "", |p, r, _| {
                        icons::draw_close(p, r.center(), 10.0, pal.text_secondary);
                    })
                    .clicked()
                    {
                        self.upd_banner_visible = false;
                    }
                });
            });
        }

        // Drag zone between banner and capsules
        let drag_rect = Rect::from_min_max(
            pos2(drag_left, bar_rect.top()),
            pos2(bg_cap_rect.left() - 4.0, bar_rect.bottom()),
        );
        if drag_rect.width() > 8.0 {
            let drag_resp = ui.interact(drag_rect, Id::new("top_drag_zone"), Sense::click_and_drag());
            if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if drag_resp.double_clicked() {
                let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
            }
        }

        // Capsule 1: < > wallpaper switcher
        ui.painter().rect(
            bg_cap_rect,
            10.0,
            pal.ctrl_bg,
            Stroke::new(1.0, pal.ctrl_border),
            StrokeKind::Inside,
        );
        let mut bg_ui = ui.new_child(egui::UiBuilder::new().max_rect(bg_cap_rect.shrink(3.0)));
        bg_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if Self::icon_button(ui, vec2(30.0, 28.0), 7.0, pal.ctrl_hover, t.prev_bg_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_chevron_left(p, r.center(), 11.0, c);
            })
            .clicked()
            {
                let prev = (self.curr_slide + self.wallpapers.len() - 1) % self.wallpapers.len();
                self.switch_slide(prev);
            }
            if Self::icon_button(ui, vec2(30.0, 28.0), 7.0, pal.ctrl_hover, t.next_bg_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_chevron_right(p, r.center(), 11.0, c);
            })
            .clicked()
            {
                self.switch_slide(self.curr_slide + 1);
            }
        });

        // Capsule 2: — ▢ × window controls
        ui.painter().rect(
            win_cap_rect,
            10.0,
            pal.ctrl_bg,
            Stroke::new(1.0, pal.ctrl_border),
            StrokeKind::Inside,
        );
        let mut wc_ui = ui.new_child(egui::UiBuilder::new().max_rect(win_cap_rect.shrink(3.0)));
        wc_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if Self::icon_button(ui, vec2(30.0, 28.0), 7.0, pal.ctrl_hover, t.minimize_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_minimize(p, r.center(), 12.0, c);
            })
            .clicked()
            {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }

            if Self::icon_button(ui, vec2(30.0, 28.0), 7.0, pal.ctrl_hover, t.maximize_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                icons::draw_maximize(p, r.center(), 12.0, c);
            })
            .clicked()
            {
                let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
            }

            let close_hover = Color32::from_rgba_unmultiplied(239, 68, 68, 56);
            if Self::icon_button(ui, vec2(30.0, 28.0), 7.0, close_hover, t.close_title, |p, r, h| {
                let c = if h {
                    if pal.dark {
                        Color32::from_rgb(252, 165, 165)
                    } else {
                        Color32::from_rgb(220, 38, 38)
                    }
                } else {
                    pal.text_secondary
                };
                icons::draw_close(p, r.center(), 12.0, c);
            })
            .clicked()
            {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        });
    }

    fn draw_hero(&mut self, ui: &mut Ui, ctx: &Context, pal: &Palette) {
        let t = texts(self.lang());

        // DEVBLOG 282 badge
        let badge_w = 112.0;
        let badge_h = 24.0;
        let (badge_rect, _) = ui.allocate_exact_size(vec2(badge_w, badge_h), Sense::hover());
        ui.painter().rect(
            badge_rect,
            12.0,
            pal.ctrl_bg,
            Stroke::new(1.0, pal.ctrl_border),
            StrokeKind::Inside,
        );
        ui.painter().circle_filled(
            pos2(badge_rect.left() + 13.0, badge_rect.center().y),
            3.2,
            pal.emerald,
        );
        ui.painter().text(
            pos2(badge_rect.left() + 23.0, badge_rect.center().y),
            Align2::LEFT_CENTER,
            "DEVBLOG 282",
            FontId::new(10.5, FontFamily::Name("InterBold".into())),
            pal.text_secondary,
        );

        ui.add_space(8.0);

        // Hero Title: VEIL RUST (always crisp white with soft drop shadow)
        let title_font = FontId::new(62.0, FontFamily::Name("InterExtraBold".into()));
        let (title_rect, title_resp) = ui.allocate_exact_size(vec2(420.0, 68.0), Sense::click_and_drag());
        if title_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        ui.painter().text(
            title_rect.left_center() + vec2(0.0, 3.0),
            Align2::LEFT_CENTER,
            "VEIL RUST",
            title_font.clone(),
            Color32::from_rgba_unmultiplied(0, 0, 0, 120),
        );
        ui.painter().text(
            title_rect.left_center(),
            Align2::LEFT_CENTER,
            "VEIL RUST",
            title_font,
            Color32::WHITE,
        );

        ui.add_space(20.0);

        // Action row: Play, Verify, MAIN, COMBAT
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;

            let play_txt = if self.is_verifying {
                t.play_checking
            } else if self.status_mode == StatusMode::Launching {
                t.play_launching
            } else {
                t.play_btn
            };

            let play_galley = ui.painter().layout_no_wrap(
                play_txt.to_string(),
                FontId::new(14.0, FontFamily::Name("InterBold".into())),
                pal.play_text,
            );
            let play_w = (play_galley.size().x + 68.0).max(136.0);
            let (play_rect, play_resp) =
                ui.allocate_exact_size(vec2(play_w, 44.0), Sense::click());
            let can_play = !self.is_verifying;
            if play_resp.hovered() && can_play {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let play_bg = if !can_play {
                pal.play_bg.gamma_multiply(0.55)
            } else if play_resp.hovered() {
                pal.play_hover
            } else {
                pal.play_bg
            };
            ui.painter().rect_filled(play_rect, 10.0, play_bg);
            let tri_c = pos2(play_rect.center().x - play_galley.size().x * 0.5 - 10.0, play_rect.center().y);
            icons::draw_play_triangle(ui.painter(), tri_c, 10.5, pal.play_text);
            ui.painter().text(
                pos2(tri_c.x + 12.0, play_rect.center().y),
                Align2::LEFT_CENTER,
                play_txt,
                FontId::new(14.0, FontFamily::Name("InterBold".into())),
                pal.play_text,
            );

            if play_resp.clicked() && can_play {
                if self.cfg.game_path.trim().is_empty() {
                    self.show_toast(t.toast_path_empty);
                    self.open_settings();
                    self.settings_tab = SettingsTab::Game;
                } else {
                    match launch_game(&self.cfg.game_path, &self.cfg.launch_args) {
                        Ok(()) => {
                            self.status_mode = StatusMode::Launching;
                            self.launching_until =
                                Some(Instant::now() + Duration::from_millis(2200));
                            self.show_toast(t.toast_launching);
                        }
                        Err(err) => {
                            self.show_toast(err);
                        }
                    }
                }
            }

            // Secondary button: Verify files
            let ver_galley = ui.painter().layout_no_wrap(
                t.verify_btn.to_string(),
                FontId::new(13.5, FontFamily::Proportional),
                pal.text_secondary,
            );
            let ver_w = ver_galley.size().x + 40.0;
            let (ver_rect, ver_resp) = ui.allocate_exact_size(vec2(ver_w, 44.0), Sense::click());
            if ver_resp.hovered() && !self.is_verifying {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let ver_bg = if ver_resp.hovered() && !self.is_verifying {
                pal.ctrl_hover
            } else {
                pal.ctrl_bg
            };
            ui.painter().rect(
                ver_rect,
                10.0,
                ver_bg,
                Stroke::new(1.0, pal.ctrl_border),
                StrokeKind::Inside,
            );
            ui.painter().text(
                ver_rect.center(),
                Align2::CENTER_CENTER,
                t.verify_btn,
                FontId::new(13.5, FontFamily::Proportional),
                if ver_resp.hovered() {
                    pal.text_primary
                } else {
                    pal.text_secondary
                },
            );
            if ver_resp.clicked() && !self.is_verifying {
                self.start_verification(ctx);
            }

            // Informational pills: MAIN & COMBAT
            for (name, srv) in [("MAIN", self.servers.main), ("COMBAT", self.servers.combat)] {
                let count_str = if srv.online {
                    format!("{}/{}", srv.players, srv.max_players)
                } else {
                    "0/0".to_string()
                };
                let name_g = ui.painter().layout_no_wrap(
                    name.to_string(),
                    FontId::new(11.5, FontFamily::Name("InterBold".into())),
                    pal.text_primary,
                );
                let cnt_g = ui.painter().layout_no_wrap(
                    count_str.clone(),
                    FontId::new(12.0, FontFamily::Proportional),
                    pal.text_primary,
                );
                let pill_w = name_g.size().x + cnt_g.size().x + 54.0;
                let (pill_r, _) = ui.allocate_exact_size(vec2(pill_w, 44.0), Sense::hover());
                ui.painter().rect(
                    pill_r,
                    10.0,
                    pal.ctrl_bg,
                    Stroke::new(1.0, pal.ctrl_border),
                    StrokeKind::Inside,
                );

                let mut x = pill_r.left() + 15.0;
                let cy = pill_r.center().y;
                ui.painter().text(
                    pos2(x, cy),
                    Align2::LEFT_CENTER,
                    name,
                    FontId::new(11.5, FontFamily::Name("InterBold".into())),
                    pal.text_primary,
                );
                x += name_g.size().x + 9.0;
                let dot_c = if srv.online {
                    pal.emerald
                } else {
                    Color32::from_rgb(113, 113, 122)
                };
                ui.painter().circle_filled(pos2(x, cy), 3.2, dot_c);
                x += 10.0;
                ui.painter().line_segment(
                    [pos2(x, cy - 6.0), pos2(x, cy + 6.0)],
                    Stroke::new(1.0, pal.ctrl_border),
                );
                x += 10.0;
                ui.painter().text(
                    pos2(x, cy),
                    Align2::LEFT_CENTER,
                    &count_str,
                    FontId::new(12.0, FontFamily::Proportional),
                    pal.text_primary,
                );
            }
        });
    }

    fn draw_bottom_cards(&mut self, ui: &mut Ui, pal: &Palette) {
        let t = texts(self.lang());
        let w = ui.available_width();

        // Card 1: Status & Progress (height ~92px)
        let status_h = 92.0;
        let (card1_rect, _) = ui.allocate_exact_size(vec2(w, status_h), Sense::hover());
        ui.painter().rect(
            card1_rect,
            14.0,
            pal.glass_bg,
            Stroke::new(1.0, pal.glass_border),
            StrokeKind::Inside,
        );

        let inner1 = card1_rect.shrink2(vec2(20.0, 14.0));
        let (title_str, sub_str, pct_val, speed_opt, active_step, all_done) = match self.status_mode
        {
            StatusMode::Setup => (
                t.status_setup.to_string(),
                t.toast_path_empty.to_string(),
                0u8,
                None,
                0u8,
                false,
            ),
            StatusMode::Error => (
                t.status_error.to_string(),
                self.status_error_msg.clone(),
                0u8,
                None,
                0u8,
                false,
            ),
            StatusMode::Launching => (
                t.status_launching.to_string(),
                format!("{} {}", t.updated_files, self.last_verified_count.unwrap_or(2427)),
                100u8,
                None,
                4u8,
                true,
            ),
            StatusMode::Checking => {
                if let Some(p) = &self.verify_prog {
                    let st_idx = (p.step as usize).min(4);
                    let title = t.steps[st_idx].to_uppercase();
                    let sub = if p.total_to_download > 0 && p.step == 1 {
                        format!(
                            "{} {} / {}",
                            t.status_downloading, p.downloaded_files, p.total_to_download
                        )
                    } else if p.total_files > 0 {
                        format!("{} {} / {}", t.updated_files, p.current_files, p.total_files)
                    } else {
                        t.status_connecting.to_string()
                    };
                    let spd = if p.speed_mbps >= 0.05 && !p.finished {
                        Some(format!("{:.1} {}", p.speed_mbps, t.speed_unit))
                    } else {
                        None
                    };
                    (title, sub, p.percent, spd, p.step, p.finished)
                } else {
                    (
                        t.steps[0].to_uppercase(),
                        t.status_connecting.to_string(),
                        0u8,
                        None,
                        0u8,
                        false,
                    )
                }
            }
            StatusMode::Ready => (
                t.status_ready.to_string(),
                format!("{} {}", t.updated_files, self.last_verified_count.unwrap_or(2427)),
                100u8,
                None,
                4u8,
                true,
            ),
        };

        // Top row of status card
        let row1_y = inner1.top() + 9.0;
        let title_g = ui.painter().layout_no_wrap(
            title_str.clone(),
            FontId::new(11.0, FontFamily::Name("InterBold".into())),
            pal.text_primary,
        );
        ui.painter().text(
            pos2(inner1.left(), row1_y),
            Align2::LEFT_CENTER,
            &title_str,
            FontId::new(11.0, FontFamily::Name("InterBold".into())),
            pal.text_primary,
        );
        let dot_x = inner1.left() + title_g.size().x + 8.0;
        ui.painter().text(
            pos2(dot_x, row1_y),
            Align2::LEFT_CENTER,
            "·",
            FontId::new(12.0, FontFamily::Proportional),
            pal.text_subtle,
        );
        ui.painter().text(
            pos2(dot_x + 10.0, row1_y),
            Align2::LEFT_CENTER,
            &sub_str,
            FontId::new(12.0, FontFamily::Proportional),
            pal.text_muted,
        );

        // Right percent + MB/s speed
        let pct_str = format!("{}%", pct_val);
        let pct_g = ui.painter().layout_no_wrap(
            pct_str.clone(),
            FontId::new(13.5, FontFamily::Name("InterBold".into())),
            pal.text_primary,
        );
        ui.painter().text(
            pos2(inner1.right(), row1_y),
            Align2::RIGHT_CENTER,
            &pct_str,
            FontId::new(13.5, FontFamily::Name("InterBold".into())),
            pal.text_primary,
        );
        if let Some(spd_txt) = speed_opt {
            ui.painter().text(
                pos2(inner1.right() - pct_g.size().x - 12.0, row1_y),
                Align2::RIGHT_CENTER,
                &spd_txt,
                FontId::new(12.0, FontFamily::Proportional),
                pal.text_muted,
            );
        }

        // Progress bar (3px tall)
        let bar_y = inner1.top() + 31.0;
        let bar_rect = Rect::from_min_size(pos2(inner1.left(), bar_y), vec2(inner1.width(), 3.2));
        ui.painter().rect_filled(bar_rect, 2.0, pal.progress_track);
        let fill_w = inner1.width() * (pct_val as f32 / 100.0).clamp(0.0, 1.0);
        if fill_w > 0.5 {
            let fill_rect = Rect::from_min_size(bar_rect.min, vec2(fill_w, 3.2));
            ui.painter().rect_filled(fill_rect, 2.0, pal.progress_fill);
        }

        // 5-column stepper
        let step_y = inner1.bottom() - 8.0;
        let col_w = inner1.width() / 5.0;
        for idx in 0..5 {
            let sx = inner1.left() + (idx as f32) * col_w;
            let is_done = if all_done {
                idx <= active_step as usize
            } else {
                idx < active_step as usize
            };
            let is_active = !all_done && idx == active_step as usize;

            let icon_c = pos2(sx + 5.0, step_y);
            if is_done {
                icons::draw_checkmark(ui.painter(), icon_c, 9.5, pal.text_primary);
            } else if is_active {
                ui.painter().circle_filled(icon_c, 3.5, pal.text_primary);
            } else {
                ui.painter().circle_stroke(icon_c, 2.8, Stroke::new(1.1, pal.text_subtle));
            }

            let txt_color = if is_active {
                pal.text_primary
            } else if is_done {
                pal.text_muted
            } else {
                pal.text_subtle
            };
            let font = if is_active {
                FontId::new(11.5, FontFamily::Name("InterBold".into()))
            } else {
                FontId::new(11.5, FontFamily::Proportional)
            };
            ui.painter().text(
                pos2(sx + 15.0, step_y),
                Align2::LEFT_CENTER,
                t.steps[idx],
                font,
                txt_color,
            );
        }

        ui.add_space(10.0);

        // Card 2: Facts Carousel (height 58px)
        let facts_h = 58.0;
        let (card2_rect, _) = ui.allocate_exact_size(vec2(w, facts_h), Sense::hover());
        ui.painter().rect(
            card2_rect,
            14.0,
            pal.glass_bg,
            Stroke::new(1.0, pal.glass_border),
            StrokeKind::Inside,
        );

        let inner2 = card2_rect.shrink2(vec2(16.0, 10.0));
        let left_btn_rect = Rect::from_center_size(
            pos2(inner2.left() + 16.0, card2_rect.center().y),
            vec2(32.0, 32.0),
        );
        let right_btn_rect = Rect::from_center_size(
            pos2(inner2.right() - 16.0, card2_rect.center().y),
            vec2(32.0, 32.0),
        );

        let arrow_hover = if pal.dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 24)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 20)
        };

        let l_resp = ui
            .interact(left_btn_rect, Id::new("fact_prev"), Sense::click())
            .on_hover_text(t.prev_fact_title);
        if l_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(left_btn_rect, 8.0, arrow_hover);
        }
        icons::draw_chevron_left(
            ui.painter(),
            left_btn_rect.center(),
            11.0,
            if l_resp.hovered() {
                pal.text_primary
            } else {
                pal.text_secondary
            },
        );
        if l_resp.clicked() {
            self.fact_idx = (self.fact_idx + t.facts.len() - 1) % t.facts.len();
            self.last_fact_tick = Instant::now();
        }

        let r_resp = ui
            .interact(right_btn_rect, Id::new("fact_next"), Sense::click())
            .on_hover_text(t.next_fact_title);
        if r_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(right_btn_rect, 8.0, arrow_hover);
        }
        icons::draw_chevron_right(
            ui.painter(),
            right_btn_rect.center(),
            11.0,
            if r_resp.hovered() {
                pal.text_primary
            } else {
                pal.text_secondary
            },
        );
        if r_resp.clicked() {
            self.fact_idx = (self.fact_idx + 1) % t.facts.len();
            self.last_fact_tick = Instant::now();
        }

        let (f_num, f_txt) = t.facts[self.fact_idx % t.facts.len()];
        ui.painter().text(
            pos2(card2_rect.center().x, card2_rect.center().y - 10.0),
            Align2::CENTER_CENTER,
            f_num,
            FontId::new(11.0, FontFamily::Proportional),
            pal.text_muted,
        );
        ui.painter().text(
            pos2(card2_rect.center().x, card2_rect.center().y + 8.5),
            Align2::CENTER_CENTER,
            f_txt,
            FontId::new(13.0, FontFamily::Name("InterBold".into())),
            pal.text_primary,
        );
    }

    fn draw_theme_preview_card(
        ui: &mut Ui,
        mode: &str,
        label: &str,
        selected: bool,
        pal: &Palette,
    ) -> bool {
        let desired = vec2((ui.available_width() - 20.0).max(120.0) / 3.0, 122.0);
        // Reserve exact width per card inside horizontal
        let card_w = desired.x;
        let (full_r, resp) = ui.allocate_exact_size(vec2(card_w, 120.0), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let preview_r = Rect::from_min_size(full_r.min, vec2(card_w, 92.0));
        let painter = ui.painter();

        let draw_mini_half = |r: Rect, light: bool| {
            let bg = if light {
                Color32::from_rgb(244, 244, 246)
            } else {
                Color32::from_rgb(18, 18, 20)
            };
            let bar = if light {
                Color32::from_rgb(212, 212, 216)
            } else {
                Color32::from_rgb(63, 63, 70)
            };
            let tile = if light {
                Color32::from_rgb(228, 228, 231)
            } else {
                Color32::from_rgb(39, 39, 42)
            };
            painter.rect_filled(r, 10.0, bg);
            let dots = [
                Color32::from_rgb(255, 95, 86),
                Color32::from_rgb(255, 189, 46),
                Color32::from_rgb(39, 201, 63),
            ];
            for (i, dc) in dots.iter().enumerate() {
                painter.circle_filled(
                    pos2(r.left() + 10.0 + (i as f32) * 7.0, r.top() + 11.0),
                    2.4,
                    *dc,
                );
            }
            for k in 0..3 {
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(r.left() + 8.0, r.top() + 24.0 + (k as f32) * 9.0),
                        vec2(18.0, 4.0),
                    ),
                    2.0,
                    bar,
                );
            }
            let gx = r.left() + 34.0;
            let gw = (r.width() - 42.0).max(16.0);
            painter.rect_filled(
                Rect::from_min_size(pos2(gx, r.top() + 20.0), vec2(gw * 0.6, 5.0)),
                2.0,
                bar,
            );
            painter.rect_filled(
                Rect::from_min_size(pos2(gx, r.top() + 32.0), vec2(gw, 18.0)),
                4.0,
                tile,
            );
            painter.rect_filled(
                Rect::from_min_size(pos2(gx, r.top() + 55.0), vec2(gw, 18.0)),
                4.0,
                tile,
            );
        };

        match mode {
            "light" => draw_mini_half(preview_r, true),
            "dark" => draw_mini_half(preview_r, false),
            _ => {
                draw_mini_half(preview_r, false);
                let left_half = Rect::from_min_size(
                    preview_r.min,
                    vec2(preview_r.width() * 0.5, preview_r.height()),
                );
                draw_mini_half(left_half, true);
            }
        }

        let border_c = if selected {
            pal.text_primary
        } else {
            pal.card_border
        };
        painter.rect_stroke(
            preview_r,
            10.0,
            Stroke::new(if selected { 2.0 } else { 1.0 }, border_c),
            StrokeKind::Inside,
        );

        if selected {
            let badge_c = pos2(preview_r.right() - 14.0, preview_r.top() + 14.0);
            painter.circle_filled(badge_c, 9.0, pal.play_bg);
            icons::draw_checkmark(painter, badge_c, 9.0, pal.play_text);
        }

        painter.text(
            pos2(full_r.left() + 2.0, preview_r.bottom() + 15.0),
            Align2::LEFT_CENTER,
            label,
            if selected {
                FontId::new(12.5, FontFamily::Name("InterBold".into()))
            } else {
                FontId::new(12.5, FontFamily::Proportional)
            },
            if selected {
                pal.text_primary
            } else {
                pal.text_muted
            },
        );

        resp.clicked()
    }

    fn draw_settings_modal(&mut self, ctx: &Context, full_rect: Rect, pal: &Palette) {
        if !self.settings_open {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.cancel_settings();
            return;
        }

        egui::Area::new(Id::new("veil_settings_modal"))
            .order(Order::Middle)
            .fixed_pos(full_rect.min)
            .show(ctx, |ui| {
                // Dark backdrop
                let (bg_rect, bg_resp) =
                    ui.allocate_exact_size(full_rect.size(), Sense::click());
                ui.painter().rect_filled(
                    bg_rect,
                    0.0,
                    Color32::from_rgba_unmultiplied(0, 0, 0, 185),
                );

                let modal_w = 780.0f32.min(full_rect.width() - 36.0);
                let modal_h = 540.0f32.min(full_rect.height() - 36.0);
                let modal_rect = Rect::from_center_size(full_rect.center(), vec2(modal_w, modal_h));

                // Click outside closes
                if bg_resp.clicked() {
                    if let Some(pos) = bg_resp.interact_pointer_pos() {
                        if !modal_rect.contains(pos) {
                            self.cancel_settings();
                            return;
                        }
                    }
                }

                // Consume clicks inside modal so backdrop doesn't catch them
                ui.interact(modal_rect, Id::new("modal_box_sink"), Sense::click());

                ui.painter().rect(
                    modal_rect,
                    16.0,
                    pal.modal_bg,
                    Stroke::new(1.0, pal.modal_border),
                    StrokeKind::Inside,
                );

                let nav_w = 210.0;
                let nav_rect = Rect::from_min_size(modal_rect.min, vec2(nav_w, modal_h));
                let content_rect = Rect::from_min_max(
                    pos2(modal_rect.left() + nav_w, modal_rect.top()),
                    modal_rect.max,
                );

                ui.painter().line_segment(
                    [nav_rect.right_top(), nav_rect.right_bottom()],
                    Stroke::new(1.0, pal.modal_border),
                );

                let t = texts(self.lang());

                // Left Nav Column
                let mut nav_ui =
                    ui.new_child(egui::UiBuilder::new().max_rect(nav_rect.shrink(16.0)));
                nav_ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.label(
                        egui::RichText::new(t.settings_header)
                            .size(10.5)
                            .color(pal.text_subtle)
                            .strong(),
                    );
                    ui.add_space(10.0);

                    for (tab, title) in [
                        (SettingsTab::Appearance, t.tab_appearance),
                        (SettingsTab::Game, t.tab_game),
                    ] {
                        let active = self.settings_tab == tab;
                        let (r, resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), 36.0),
                            Sense::click(),
                        );
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if active {
                            ui.painter().rect_filled(r, 9.0, pal.seg_active);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(
                                r,
                                9.0,
                                Color32::from_rgba_unmultiplied(128, 128, 138, 22),
                            );
                        }
                        ui.painter().text(
                            pos2(r.left() + 12.0, r.center().y),
                            Align2::LEFT_CENTER,
                            title,
                            if active {
                                FontId::new(13.0, FontFamily::Name("InterBold".into()))
                            } else {
                                FontId::new(13.0, FontFamily::Proportional)
                            },
                            if active {
                                pal.text_primary
                            } else {
                                pal.text_muted
                            },
                        );
                        if resp.clicked() {
                            self.settings_tab = tab;
                            self.lang_dropdown_open = false;
                        }
                        ui.add_space(4.0);
                    }

                    // Bottom: Check for updates button + version
                    let rem = (ui.available_height() - 56.0).max(8.0);
                    ui.add_space(rem);

                    let upd_btn_txt = if self.upd_installing {
                        if let Some(pct) = self.upd_pct {
                            format!("{} {}%", t.updating_btn, pct)
                        } else {
                            t.updating_btn.to_string()
                        }
                    } else if self.upd_checking {
                        t.checking_updates.to_string()
                    } else if self.upd_has_update {
                        format!("{} v{}", t.update_now_btn, self.upd_latest_ver)
                    } else {
                        t.check_updates_btn.to_string()
                    };

                    let (ub_r, ub_resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
                    if ub_resp.hovered() && !self.upd_installing {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().rect(
                        ub_r,
                        9.0,
                        if ub_resp.hovered() {
                            pal.btn_sec_hover
                        } else {
                            pal.btn_sec_bg
                        },
                        Stroke::new(1.0, pal.btn_sec_border),
                        StrokeKind::Inside,
                    );
                    ui.painter().text(
                        ub_r.center(),
                        Align2::CENTER_CENTER,
                        &upd_btn_txt,
                        FontId::new(11.5, FontFamily::Name("InterBold".into())),
                        pal.text_primary,
                    );
                    if ub_resp.clicked() && !self.upd_installing && !self.upd_checking {
                        if self.upd_has_update {
                            if let Some(url) = self.upd_download_url.clone() {
                                self.upd_installing = true;
                                self.upd_pct = Some(0);
                                spawn_install_launcher_update(self.tx.clone(), ctx.clone(), url);
                            }
                        } else {
                            self.upd_checking = true;
                            self.upd_manual_trigger = true;
                            spawn_check_launcher_update(self.tx.clone(), ctx.clone());
                        }
                    }

                    ui.add_space(6.0);
                    let ver_line = if self.upd_has_update {
                        format!("v{} -> v{}", env!("CARGO_PKG_VERSION"), self.upd_latest_ver)
                    } else {
                        format!("VEIL RUST Client v{}", env!("CARGO_PKG_VERSION"))
                    };
                    ui.label(
                        egui::RichText::new(ver_line)
                            .size(11.0)
                            .color(pal.text_subtle),
                    );
                });

                // Right Content Column (header + body + footer)
                let footer_h = 62.0;
                let header_h = 74.0;
                let header_r = Rect::from_min_size(
                    content_rect.min,
                    vec2(content_rect.width(), header_h),
                );
                let footer_r = Rect::from_min_size(
                    pos2(content_rect.left(), content_rect.bottom() - footer_h),
                    vec2(content_rect.width(), footer_h),
                );
                let body_r = Rect::from_min_max(
                    pos2(content_rect.left(), header_r.bottom()),
                    pos2(content_rect.right(), footer_r.top()),
                );

                // Header
                let (sec_title, sec_sub) = match self.settings_tab {
                    SettingsTab::Appearance => (t.sec_appearance_title, t.sec_appearance_sub),
                    SettingsTab::Game => (t.sec_game_title, t.sec_game_sub),
                };
                ui.painter().text(
                    pos2(header_r.left() + 24.0, header_r.top() + 28.0),
                    Align2::LEFT_CENTER,
                    sec_title,
                    FontId::new(19.0, FontFamily::Name("InterBold".into())),
                    pal.text_primary,
                );
                ui.painter().text(
                    pos2(header_r.left() + 24.0, header_r.top() + 50.0),
                    Align2::LEFT_CENTER,
                    sec_sub,
                    FontId::new(12.5, FontFamily::Proportional),
                    pal.text_muted,
                );
                let close_r = Rect::from_center_size(
                    pos2(header_r.right() - 28.0, header_r.top() + 28.0),
                    vec2(30.0, 30.0),
                );
                let close_resp = ui.interact(close_r, Id::new("settings_close_x"), Sense::click());
                if close_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(close_r, 8.0, pal.btn_sec_hover);
                }
                icons::draw_close(ui.painter(), close_r.center(), 12.0, pal.text_muted);
                if close_resp.clicked() {
                    self.cancel_settings();
                    return;
                }

                // Body
                let mut body_ui = ui.new_child(
                    egui::UiBuilder::new().max_rect(body_r.shrink2(vec2(24.0, 4.0))),
                );
                egui::ScrollArea::vertical()
                    .max_height(body_r.height() - 8.0)
                    .show(&mut body_ui, |ui| match self.settings_tab {
                        SettingsTab::Appearance => {
                            egui::Frame::NONE
                                .fill(pal.card_bg)
                                .stroke(Stroke::new(1.0, pal.card_border))
                                .corner_radius(CornerRadius::same(14))
                                .inner_margin(Margin::same(18))
                                .show(ui, |ui| {
                                    // Language row
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(t.lang_title)
                                                    .size(13.5)
                                                    .color(pal.text_primary)
                                                    .strong(),
                                            );
                                            ui.label(
                                                egui::RichText::new(t.lang_sub)
                                                    .size(11.5)
                                                    .color(pal.text_muted),
                                            );
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                // Segmented RU / EN selector
                                                egui::Frame::NONE
                                                    .fill(pal.seg_bg)
                                                    .stroke(Stroke::new(1.0, pal.card_border))
                                                    .corner_radius(CornerRadius::same(10))
                                                    .inner_margin(Margin::same(3))
                                                    .show(ui, |ui| {
                                                        for (code, label) in
                                                            [("en", "English"), ("ru", "Русский")]
                                                        {
                                                            let active = self.cfg.lang == code;
                                                            let (r, resp) = ui.allocate_exact_size(
                                                                vec2(76.0, 28.0),
                                                                Sense::click(),
                                                            );
                                                            if resp.hovered() {
                                                                ui.ctx().set_cursor_icon(
                                                                    CursorIcon::PointingHand,
                                                                );
                                                            }
                                                            if active {
                                                                ui.painter().rect_filled(
                                                                    r,
                                                                    7.0,
                                                                    pal.seg_active,
                                                                );
                                                            }
                                                            ui.painter().text(
                                                                r.center(),
                                                                Align2::CENTER_CENTER,
                                                                label,
                                                                if active {
                                                                    FontId::new(
                                                                        12.0,
                                                                        FontFamily::Name(
                                                                            "InterBold".into(),
                                                                        ),
                                                                    )
                                                                } else {
                                                                    FontId::new(
                                                                        12.0,
                                                                        FontFamily::Proportional,
                                                                    )
                                                                },
                                                                if active {
                                                                    pal.text_primary
                                                                } else {
                                                                    pal.text_muted
                                                                },
                                                            );
                                                            if resp.clicked() {
                                                                self.cfg.lang = code.to_string();
                                                            }
                                                        }
                                                    });
                                            },
                                        );
                                    });

                                    ui.add_space(18.0);
                                    ui.label(
                                        egui::RichText::new(t.theme_title)
                                            .size(13.5)
                                            .color(pal.text_primary)
                                            .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(t.theme_sub)
                                            .size(11.5)
                                            .color(pal.text_muted),
                                    );
                                    ui.add_space(10.0);

                                    let cur_theme = self.cfg.theme_mode.clone();
                                    let avail_w = ui.available_width();
                                    let card_w = (avail_w - 20.0) / 3.0;
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 10.0;
                                        for (m, lbl) in [
                                            ("system", t.theme_system),
                                            ("light", t.theme_light),
                                            ("dark", t.theme_dark),
                                        ] {
                                            ui.allocate_ui(vec2(card_w, 120.0), |ui| {
                                                if Self::draw_theme_preview_card(
                                                    ui,
                                                    m,
                                                    lbl,
                                                    cur_theme == m,
                                                    pal,
                                                ) {
                                                    self.cfg.theme_mode = m.to_string();
                                                }
                                            });
                                        }
                                    });
                                });
                        }
                        SettingsTab::Game => {
                            // Card 1: Mirror
                            egui::Frame::NONE
                                .fill(pal.card_bg)
                                .stroke(Stroke::new(1.0, pal.card_border))
                                .corner_radius(CornerRadius::same(14))
                                .inner_margin(Margin::same(14))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(t.mirror_title)
                                                    .size(13.5)
                                                    .color(pal.text_primary)
                                                    .strong(),
                                            );
                                            ui.label(
                                                egui::RichText::new(t.mirror_hint)
                                                    .size(11.0)
                                                    .color(pal.text_muted),
                                            );
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                egui::Frame::NONE
                                                    .fill(pal.seg_bg)
                                                    .stroke(Stroke::new(1.0, pal.card_border))
                                                    .corner_radius(CornerRadius::same(10))
                                                    .inner_margin(Margin::same(3))
                                                    .show(ui, |ui| {
                                                        for (m, lbl) in [
                                                            ("nl", t.mirror_nl),
                                                            ("ru", t.mirror_ru),
                                                        ] {
                                                            let active = self.cfg.mirror == m;
                                                            let (r, resp) = ui.allocate_exact_size(
                                                                vec2(84.0, 27.0),
                                                                Sense::click(),
                                                            );
                                                            if resp.hovered() {
                                                                ui.ctx().set_cursor_icon(
                                                                    CursorIcon::PointingHand,
                                                                );
                                                            }
                                                            if active {
                                                                ui.painter().rect_filled(
                                                                    r,
                                                                    7.0,
                                                                    pal.seg_active,
                                                                );
                                                            }
                                                            ui.painter().text(
                                                                r.center(),
                                                                Align2::CENTER_CENTER,
                                                                lbl,
                                                                if active {
                                                                    FontId::new(
                                                                        11.5,
                                                                        FontFamily::Name(
                                                                            "InterBold".into(),
                                                                        ),
                                                                    )
                                                                } else {
                                                                    FontId::new(
                                                                        11.5,
                                                                        FontFamily::Proportional,
                                                                    )
                                                                },
                                                                if active {
                                                                    pal.text_primary
                                                                } else {
                                                                    pal.text_muted
                                                                },
                                                            );
                                                            if resp.clicked() {
                                                                self.cfg.mirror = m.to_string();
                                                            }
                                                        }
                                                    });
                                            },
                                        );
                                    });
                                });

                            ui.add_space(10.0);

                            // Card 2: Game folder
                            egui::Frame::NONE
                                .fill(pal.card_bg)
                                .stroke(Stroke::new(1.0, pal.card_border))
                                .corner_radius(CornerRadius::same(14))
                                .inner_margin(Margin::same(14))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(t.folder_title)
                                            .size(13.5)
                                            .color(pal.text_primary)
                                            .strong(),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let browse_w = 78.0;
                                        let input_w = (ui.available_width() - browse_w - 8.0).max(100.0);
                                        egui::Frame::NONE
                                            .fill(pal.input_bg)
                                            .stroke(Stroke::new(1.0, pal.input_border))
                                            .corner_radius(CornerRadius::same(10))
                                            .inner_margin(Margin::symmetric(10, 7))
                                            .show(ui, |ui| {
                                                ui.add_sized(
                                                    vec2(input_w - 20.0, 20.0),
                                                    egui::TextEdit::singleline(&mut self.cfg.game_path)
                                                        .frame(false)
                                                        .text_color(pal.text_primary)
                                                        .font(FontId::new(11.5, FontFamily::Monospace)),
                                                );
                                            });

                                        let (br_r, br_resp) =
                                            ui.allocate_exact_size(vec2(browse_w, 34.0), Sense::click());
                                        if br_resp.hovered() {
                                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                        }
                                        ui.painter().rect(
                                            br_r,
                                            10.0,
                                            if br_resp.hovered() {
                                                pal.btn_sec_hover
                                            } else {
                                                pal.btn_sec_bg
                                            },
                                            Stroke::new(1.0, pal.btn_sec_border),
                                            StrokeKind::Inside,
                                        );
                                        ui.painter().text(
                                            br_r.center(),
                                            Align2::CENTER_CENTER,
                                            t.browse_btn,
                                            FontId::new(12.0, FontFamily::Name("InterBold".into())),
                                            pal.text_primary,
                                        );
                                        if br_resp.clicked() {
                                            spawn_folder_picker(
                                                self.tx.clone(),
                                                ctx.clone(),
                                                self.cfg.game_path.clone(),
                                            );
                                        }
                                    });

                                    if let Some(det) = &self.detected_dir {
                                        ui.add_space(4.0);
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(format!(
                                                    "{} {}",
                                                    t.folder_auto_prefix, det
                                                ))
                                                .size(11.0)
                                                .color(pal.text_muted),
                                            )
                                            .truncate(),
                                        );
                                    }
                                });

                            ui.add_space(10.0);

                            // Card 3: Launch arguments
                            egui::Frame::NONE
                                .fill(pal.card_bg)
                                .stroke(Stroke::new(1.0, pal.card_border))
                                .corner_radius(CornerRadius::same(14))
                                .inner_margin(Margin::same(14))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(t.launch_title)
                                            .size(13.5)
                                            .color(pal.text_primary)
                                            .strong(),
                                    );
                                    ui.add_space(6.0);
                                    let full_in_w = ui.available_width();
                                    egui::Frame::NONE
                                        .fill(pal.input_bg)
                                        .stroke(Stroke::new(1.0, pal.input_border))
                                        .corner_radius(CornerRadius::same(10))
                                        .inner_margin(Margin::symmetric(10, 7))
                                        .show(ui, |ui| {
                                            ui.add_sized(
                                                vec2((full_in_w - 22.0).max(100.0), 20.0),
                                                egui::TextEdit::singleline(&mut self.cfg.launch_args)
                                                    .frame(false)
                                                    .text_color(pal.text_primary)
                                                    .font(FontId::new(11.5, FontFamily::Monospace)),
                                            );
                                        });

                                    ui.add_space(5.0);
                                    ui.label(
                                        egui::RichText::new(format_ram_hint(
                                            self.lang(),
                                            self.ram_gb,
                                        ))
                                        .size(11.0)
                                        .color(pal.text_muted),
                                    );
                                    ui.add_space(6.0);

                                    // Preset buttons
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let presets = [
                                            (
                                                t.preset_4,
                                                "-window-mode exclusive -nolog -gc.buffer 256 -force-d3d11",
                                            ),
                                            (
                                                t.preset_8,
                                                "-window-mode exclusive -nolog -gc.buffer 1024 -force-d3d11 -high -malloc=system",
                                            ),
                                            (
                                                t.preset_fps,
                                                "-window-mode exclusive -nolog -gc.buffer 2048 -high -malloc=system -graphics.waves 0 -effects.maxgibs 0",
                                            ),
                                            (t.preset_clear, ""),
                                        ];
                                        for (lbl, val) in presets {
                                            let g = ui.painter().layout_no_wrap(
                                                lbl.to_string(),
                                                FontId::new(11.5, FontFamily::Proportional),
                                                pal.text_primary,
                                            );
                                            let (pr, presp) = ui.allocate_exact_size(
                                                vec2(g.size().x + 22.0, 28.0),
                                                Sense::click(),
                                            );
                                            if presp.hovered() {
                                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                            }
                                            ui.painter().rect(
                                                pr,
                                                8.0,
                                                if presp.hovered() {
                                                    pal.btn_sec_hover
                                                } else {
                                                    pal.btn_sec_bg
                                                },
                                                Stroke::new(1.0, pal.btn_sec_border),
                                                StrokeKind::Inside,
                                            );
                                            ui.painter().text(
                                                pr.center(),
                                                Align2::CENTER_CENTER,
                                                lbl,
                                                FontId::new(11.5, FontFamily::Proportional),
                                                if val.is_empty() {
                                                    pal.text_muted
                                                } else {
                                                    pal.text_primary
                                                },
                                            );
                                            if presp.clicked() {
                                                self.cfg.launch_args = val.to_string();
                                            }
                                        }
                                    });

                                    ui.add_space(6.0);
                                    ui.collapsing(
                                        egui::RichText::new(t.acc_meaning)
                                            .size(11.5)
                                            .color(pal.text_secondary),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "-gc.buffer 2048 — {}",
                                                    t.arg_gc
                                                ))
                                                .size(11.0)
                                                .color(pal.text_muted),
                                            );
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "-high — {}",
                                                    t.arg_high
                                                ))
                                                .size(11.0)
                                                .color(pal.text_muted),
                                            );
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "-graphics.waves 0 — {}",
                                                    t.arg_waves
                                                ))
                                                .size(11.0)
                                                .color(pal.text_muted),
                                            );
                                        },
                                    );
                                    ui.collapsing(
                                        egui::RichText::new(t.acc_full_list)
                                            .size(11.5)
                                            .color(pal.text_secondary),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(
                                                    "-window-mode exclusive -nolog -gc.buffer 2048 -high -malloc=system -graphics.waves 0 -effects.maxgibs 0 -force-d3d11",
                                                )
                                                .size(11.0)
                                                .monospace()
                                                .color(pal.text_muted),
                                            );
                                        },
                                    );
                                });
                        }
                    });

                // Footer
                ui.painter().line_segment(
                    [footer_r.left_top(), footer_r.right_top()],
                    Stroke::new(1.0, pal.modal_border),
                );
                let mut f_ui = ui.new_child(
                    egui::UiBuilder::new().max_rect(footer_r.shrink2(vec2(24.0, 12.0))),
                );
                f_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;

                    // Save
                    let (sv_r, sv_resp) =
                        ui.allocate_exact_size(vec2(108.0, 36.0), Sense::click());
                    if sv_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().rect_filled(
                        sv_r,
                        10.0,
                        if sv_resp.hovered() {
                            pal.play_hover
                        } else {
                            pal.play_bg
                        },
                    );
                    ui.painter().text(
                        sv_r.center(),
                        Align2::CENTER_CENTER,
                        t.save_btn,
                        FontId::new(12.5, FontFamily::Name("InterBold".into())),
                        pal.play_text,
                    );
                    if sv_resp.clicked() {
                        self.save_settings();
                    }

                    // Cancel
                    let (cn_r, cn_resp) =
                        ui.allocate_exact_size(vec2(96.0, 36.0), Sense::click());
                    if cn_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().rect(
                        cn_r,
                        10.0,
                        if cn_resp.hovered() {
                            pal.btn_sec_hover
                        } else {
                            pal.btn_sec_bg
                        },
                        Stroke::new(1.0, pal.btn_sec_border),
                        StrokeKind::Inside,
                    );
                    ui.painter().text(
                        cn_r.center(),
                        Align2::CENTER_CENTER,
                        t.cancel_btn,
                        FontId::new(12.5, FontFamily::Name("InterBold".into())),
                        pal.text_primary,
                    );
                    if cn_resp.clicked() {
                        self.cancel_settings();
                    }
                });
            });
    }

    fn draw_toast(&mut self, ctx: &Context, full_rect: Rect, pal: &Palette) {
        let Some((msg, until)) = self.toast.clone() else {
            return;
        };
        if Instant::now() >= until {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));

        egui::Area::new(Id::new("veil_toast_area"))
            .order(Order::Tooltip)
            .fixed_pos(pos2(full_rect.right() - 20.0, full_rect.bottom() - 20.0))
            .pivot(Align2::RIGHT_BOTTOM)
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(pal.toast_bg)
                    .stroke(Stroke::new(1.0, pal.glass_border))
                    .corner_radius(CornerRadius::same(11))
                    .inner_margin(Margin::symmetric(14, 9))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(msg)
                                .size(12.0)
                                .color(pal.text_primary)
                                .strong(),
                        );
                    });
            });
    }
}

impl eframe::App for VeilLauncherApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll_events(ctx);

        let now = Instant::now();

        // Auto-advance wallpapers every 7 seconds
        if now.duration_since(self.last_auto_slide) >= Duration::from_secs(7) {
            self.switch_slide(self.curr_slide + 1);
        }

        // Auto-advance facts every 10 seconds
        if now.duration_since(self.last_fact_tick) >= Duration::from_secs(10) {
            let n_facts = texts(self.lang()).facts.len();
            self.fact_idx = (self.fact_idx + 1) % n_facts;
            self.last_fact_tick = now;
        }

        // Poll server online counts every 12 seconds
        if now.duration_since(self.last_server_poll) >= Duration::from_secs(12) {
            self.last_server_poll = now;
            spawn_servers_query(self.tx.clone(), ctx.clone());
        }

        // Auto-hide update banner when scheduled
        if let Some(hide_at) = self.upd_banner_hide_at {
            if now >= hide_at {
                self.upd_banner_visible = false;
                self.upd_banner_hide_at = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }

        // Reset launching label after 2.2s
        if let Some(until) = self.launching_until {
            if now >= until {
                self.launching_until = None;
                self.status_mode = StatusMode::Ready;
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }

        // Smooth animation repaint while wallpaper crossfading
        if self.slide_changed_at.elapsed() < Duration::from_millis(1150) {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        let pal = Palette::for_dark(self.is_dark());
        let screen_rect = ctx.screen_rect();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(pal.window_bg))
            .show(ctx, |ui| {
                // 1. Background wallpaper + directional vignette
                self.draw_wallpaper_layer(ui.painter(), screen_rect, &pal);

                // 2. Left 68px sidebar
                let sidebar_w = 68.0;
                let sidebar_rect =
                    Rect::from_min_size(screen_rect.min, vec2(sidebar_w, screen_rect.height()));
                self.draw_sidebar(ui, sidebar_rect, &pal);

                // 3. Right main workspace
                let main_rect = Rect::from_min_max(
                    pos2(screen_rect.left() + sidebar_w, screen_rect.top()),
                    screen_rect.max,
                );
                let padded = main_rect.shrink2(vec2(38.0, 18.0));

                let mut main_ui = ui.new_child(egui::UiBuilder::new().max_rect(padded));
                main_ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    self.draw_top_bar(ui, ctx, &pal);

                    // Vertically center hero between top bar and bottom cards (height ~160px)
                    let bottom_total_h = 92.0 + 10.0 + 58.0 + 6.0;
                    let hero_h = 158.0;
                    let free_space = (ui.available_height() - bottom_total_h - hero_h).max(16.0);

                    // Background drag region above hero
                    let top_gap = free_space * 0.5;
                    let (gap1_r, gap1_resp) = ui.allocate_exact_size(
                        vec2(ui.available_width(), top_gap),
                        Sense::click_and_drag(),
                    );
                    let _ = gap1_r;
                    if gap1_resp.drag_started_by(egui::PointerButton::Primary) && !self.settings_open
                    {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }

                    self.draw_hero(ui, ctx, &pal);

                    let bot_gap = (ui.available_height() - bottom_total_h).max(8.0);
                    let (_, gap2_resp) = ui.allocate_exact_size(
                        vec2(ui.available_width(), bot_gap),
                        Sense::click_and_drag(),
                    );
                    if gap2_resp.drag_started_by(egui::PointerButton::Primary) && !self.settings_open
                    {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }

                    self.draw_bottom_cards(ui, &pal);
                });

                // Subtle 1px outer window border for crisp framing on borderless window
                ui.painter().rect_stroke(
                    screen_rect,
                    0.0,
                    Stroke::new(1.0, pal.sidebar_border),
                    StrokeKind::Inside,
                );
            });

        self.draw_settings_modal(ctx, screen_rect, &pal);
        self.draw_toast(ctx, screen_rect, &pal);
        self.draw_intro_splash(ctx, screen_rect);
    }
}
