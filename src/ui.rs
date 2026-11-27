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
use crate::icons::{
    self, generate_intro_ghost_textures, make_frosted_wallpaper, rasterize_svg_exact, SVG_CART,
    SVG_DISCORD, SVG_GEAR, SVG_SIDEBAR_GHOST, SVG_TELEGRAM, SVG_VK,
};
use egui::{
    pos2, vec2, Align, Align2, Color32, ColorImage, Context, CornerRadius, CursorIcon, FontFamily,
    FontId, Id, Key, Layout, Margin, Mesh, Order, Painter, Pos2, Rect, Response, Sense, Shape,
    Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, Vec2, ViewportCommand,
};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

const EASTER_EGG_URL: &str = "https://keifurukawafunnych.com/games/mud-pig-wash/";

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

/// Deep obsidian / crisp light slate palette — ZERO borders anywhere.
struct Palette {
    dark: bool,
    window_bg: Color32,
    glass_tint: Color32,
    ctrl_tint: Color32,
    ctrl_hover: Color32,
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
    settings_nav_tint: Color32,
    settings_main_tint: Color32,
    card_bg: Color32,
    input_bg: Color32,
    btn_sec_bg: Color32,
    btn_sec_hover: Color32,
    seg_bg: Color32,
    seg_active: Color32,
    toast_bg: Color32,
}

impl Palette {
    fn for_dark(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                window_bg: Color32::from_rgb(9, 11, 15),
                glass_tint: Color32::from_rgba_unmultiplied(9, 11, 16, 126),
                ctrl_tint: Color32::from_rgba_unmultiplied(12, 15, 22, 124),
                ctrl_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                text_primary: Color32::from_rgb(244, 246, 250),
                text_secondary: Color32::from_rgb(212, 216, 224),
                text_muted: Color32::from_rgb(148, 158, 174),
                text_subtle: Color32::from_rgb(104, 114, 130),
                play_bg: Color32::from_rgb(244, 246, 250),
                play_hover: Color32::from_rgb(255, 255, 255),
                play_text: Color32::from_rgb(10, 12, 16),
                progress_track: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                progress_fill: Color32::from_rgb(255, 255, 255),
                emerald: Color32::from_rgb(52, 211, 153),
                // Deep cool obsidian Mica tint over blurred wallpaper (no muddy warm-gray!)
                settings_nav_tint: Color32::from_rgba_unmultiplied(7, 9, 13, 242),
                settings_main_tint: Color32::from_rgba_unmultiplied(11, 13, 19, 232),
                card_bg: Color32::from_rgba_unmultiplied(20, 24, 33, 215),
                input_bg: Color32::from_rgba_unmultiplied(9, 11, 16, 235),
                btn_sec_bg: Color32::from_rgb(31, 37, 49),
                btn_sec_hover: Color32::from_rgb(43, 50, 66),
                seg_bg: Color32::from_rgba_unmultiplied(9, 11, 16, 235),
                seg_active: Color32::from_rgb(36, 43, 57),
                toast_bg: Color32::from_rgba_unmultiplied(14, 17, 24, 244),
            }
        } else {
            Self {
                dark: false,
                window_bg: Color32::from_rgb(241, 245, 249),
                glass_tint: Color32::from_rgba_unmultiplied(255, 255, 255, 182),
                ctrl_tint: Color32::from_rgba_unmultiplied(255, 255, 255, 206),
                ctrl_hover: Color32::from_rgba_unmultiplied(15, 23, 42, 18),
                text_primary: Color32::from_rgb(15, 23, 42),
                text_secondary: Color32::from_rgb(30, 41, 59),
                text_muted: Color32::from_rgb(71, 85, 105),
                text_subtle: Color32::from_rgb(100, 116, 139),
                play_bg: Color32::from_rgb(15, 23, 42),
                play_hover: Color32::from_rgb(30, 41, 59),
                play_text: Color32::from_rgb(255, 255, 255),
                progress_track: Color32::from_rgba_unmultiplied(15, 23, 42, 28),
                progress_fill: Color32::from_rgb(15, 23, 42),
                emerald: Color32::from_rgb(16, 185, 129),
                settings_nav_tint: Color32::from_rgba_unmultiplied(233, 239, 247, 244),
                settings_main_tint: Color32::from_rgba_unmultiplied(243, 246, 251, 238),
                card_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 242),
                input_bg: Color32::from_rgb(237, 242, 248),
                btn_sec_bg: Color32::from_rgb(228, 234, 243),
                btn_sec_hover: Color32::from_rgb(216, 225, 237),
                seg_bg: Color32::from_rgb(228, 234, 243),
                seg_active: Color32::from_rgb(255, 255, 255),
                toast_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 248),
            }
        }
    }
}

fn decode_image_bytes(bytes: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

/// Evaluates a CSS cubic-bezier(x1, y1, x2, y2) curve at progress `t` in [0..1].
fn cubic_bezier_1d(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 || t >= 1.0 {
        return t;
    }
    let sample_x = |u: f32| -> f32 {
        let inv = 1.0 - u;
        3.0 * inv * inv * u * x1 + 3.0 * inv * u * u * x2 + u * u * u
    };
    let sample_y = |u: f32| -> f32 {
        let inv = 1.0 - u;
        3.0 * inv * inv * u * y1 + 3.0 * inv * u * u * y2 + u * u * u
    };
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    let mut u = t;
    for _ in 0..14 {
        let x = sample_x(u);
        if (x - t).abs() < 1e-4 {
            break;
        }
        if x < t {
            lo = u;
        } else {
            hi = u;
        }
        u = 0.5 * (lo + hi);
    }
    sample_y(u)
}

/// Builds smooth rounded-rectangle boundary points (used for real frosted-glass textured meshes).
fn rounded_rect_pts(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    if r <= 0.5 {
        return vec![
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
    }
    let mut pts = Vec::with_capacity(36);
    let corners = [
        (
            pos2(rect.right() - r, rect.top() + r),
            -std::f32::consts::FRAC_PI_2,
            0.0,
        ),
        (
            pos2(rect.right() - r, rect.bottom() - r),
            0.0,
            std::f32::consts::FRAC_PI_2,
        ),
        (
            pos2(rect.left() + r, rect.bottom() - r),
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
        (
            pos2(rect.left() + r, rect.top() + r),
            std::f32::consts::PI,
            1.5 * std::f32::consts::PI,
        ),
    ];
    for (c, a0, a1) in corners {
        for i in 0..=6 {
            let a = a0 + (a1 - a0) * (i as f32 / 6.0);
            pts.push(pos2(c.x + a.cos() * r, c.y + a.sin() * r));
        }
    }
    pts
}

pub struct VeilLauncherApp {
    cfg: LauncherConfig,
    settings_open: bool,
    settings_tab: SettingsTab,
    settings_backup: Option<LauncherConfig>,

    ram_gb: u64,
    detected_dir: Option<String>,
    system_dark: bool,

    // Wallpapers: sharp + Gaussian-blurred pair per slide for real backdrop-filter blur!
    wallpapers: Vec<Option<(TextureHandle, TextureHandle)>>,
    wp_rx: Receiver<(usize, ColorImage, ColorImage)>,

    // Crisp 1:1 device-pixel SVG textures
    icons_ppp: f32,
    logo_tex: TextureHandle,
    intro_ghost_sharp: TextureHandle,
    intro_ghost_appear_blur: TextureHandle,
    intro_ghost_glow_halo: TextureHandle,
    icon_cart: TextureHandle,
    icon_tg: TextureHandle,
    icon_vk: TextureHandle,
    icon_dc: TextureHandle,
    icon_gear: TextureHandle,

    curr_slide: usize,
    prev_slide: usize,
    slide_changed_at: Instant,
    last_auto_slide: Instant,

    fact_idx: usize,
    last_fact_tick: Instant,

    intro_start: Instant,
    intro_dismissed: bool,

    logo_easter_clicks: u8,
    last_logo_click: Option<Instant>,

    tx: Sender<BackendEvent>,
    rx: Receiver<BackendEvent>,
    servers: ServersStatus,
    last_server_poll: Instant,

    is_verifying: bool,
    status_mode: StatusMode,
    verify_prog: Option<VerifyProgress>,
    last_verified_count: Option<usize>,
    status_error_msg: String,
    launching_until: Option<Instant>,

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

    toast: Option<(String, Instant)>,
}

impl VeilLauncherApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
        visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        visuals.widgets.active.bg_stroke = Stroke::NONE;
        visuals.window_stroke = Stroke::NONE;
        cc.egui_ctx.set_visuals(visuals);

        let cfg = load_config();
        let ram_gb = get_total_ram_gb();
        let detected_dir = detect_game_directory();
        let system_dark = is_system_dark_mode();

        let ppp = cc.egui_ctx.pixels_per_point().max(1.0);
        let logo_px = (28.0 * ppp).round() as u32;
        let ic_px = (19.0 * ppp).round() as u32;
        let gear_px = (20.0 * ppp).round() as u32;

        let logo_tex = cc.egui_ctx.load_texture(
            "veil_logo",
            rasterize_svg_exact(SVG_SIDEBAR_GHOST, logo_px, logo_px),
            TextureOptions::LINEAR,
        );

        let (ghost_sharp_ci, ghost_appear_ci, ghost_halo_ci) = generate_intro_ghost_textures();
        let intro_ghost_sharp =
            cc.egui_ctx
                .load_texture("intro_ghost_sharp", ghost_sharp_ci, TextureOptions::LINEAR);
        let intro_ghost_appear_blur = cc.egui_ctx.load_texture(
            "intro_ghost_appear_blur",
            ghost_appear_ci,
            TextureOptions::LINEAR,
        );
        let intro_ghost_glow_halo = cc.egui_ctx.load_texture(
            "intro_ghost_glow_halo",
            ghost_halo_ci,
            TextureOptions::LINEAR,
        );

        let icon_cart = cc.egui_ctx.load_texture(
            "ic_cart",
            rasterize_svg_exact(SVG_CART, ic_px, ic_px),
            TextureOptions::LINEAR,
        );
        let icon_tg = cc.egui_ctx.load_texture(
            "ic_tg",
            rasterize_svg_exact(SVG_TELEGRAM, ic_px, ic_px),
            TextureOptions::LINEAR,
        );
        let icon_vk = cc.egui_ctx.load_texture(
            "ic_vk",
            rasterize_svg_exact(SVG_VK, ic_px, ic_px),
            TextureOptions::LINEAR,
        );
        let icon_dc = cc.egui_ctx.load_texture(
            "ic_dc",
            rasterize_svg_exact(SVG_DISCORD, ic_px, ic_px),
            TextureOptions::LINEAR,
        );
        let icon_gear = cc.egui_ctx.load_texture(
            "ic_gear",
            rasterize_svg_exact(SVG_GEAR, gear_px, gear_px),
            TextureOptions::LINEAR,
        );

        let mut wallpapers: Vec<Option<(TextureHandle, TextureHandle)>> =
            (0..18).map(|_| None).collect();
        if let Some(ci0) = decode_image_bytes(WALLPAPER_BYTES[0]) {
            let blur0 = make_frosted_wallpaper(&ci0);
            let t_sharp = cc.egui_ctx.load_texture("wp_0", ci0, TextureOptions::LINEAR);
            let t_blur = cc.egui_ctx.load_texture("wp_blur_0", blur0, TextureOptions::LINEAR);
            wallpapers[0] = Some((t_sharp, t_blur));
        }

        let (wp_tx, wp_rx) = mpsc::channel();
        let ctx_wp = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            for (i, bytes) in WALLPAPER_BYTES.iter().enumerate().skip(1) {
                if let Some(ci) = decode_image_bytes(bytes) {
                    let blur_ci = make_frosted_wallpaper(&ci);
                    let _ = wp_tx.send((i, ci, blur_ci));
                    ctx_wp.request_repaint();
                }
            }
        });

        let (tx, rx) = mpsc::channel();
        let now = Instant::now();

        play_intro_sfx();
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
            ram_gb,
            detected_dir,
            system_dark,
            wallpapers,
            wp_rx,
            icons_ppp: ppp,
            logo_tex,
            intro_ghost_sharp,
            intro_ghost_appear_blur,
            intro_ghost_glow_halo,
            icon_cart,
            icon_tg,
            icon_vk,
            icon_dc,
            icon_gear,
            curr_slide: 0,
            prev_slide: 0,
            slide_changed_at: now - Duration::from_secs(5),
            last_auto_slide: now,
            fact_idx: 0,
            last_fact_tick: now,
            intro_start: now,
            intro_dismissed: false,
            logo_easter_clicks: 0,
            last_logo_click: None,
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

        app.upd_banner_text = texts(app.lang()).checking_updates.to_string();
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

    fn register_logo_click(&mut self) {
        let now = Instant::now();
        if let Some(prev) = self.last_logo_click {
            if now.duration_since(prev) > Duration::from_secs(15) {
                self.logo_easter_clicks = 0;
            }
        }
        self.last_logo_click = Some(now);
        self.logo_easter_clicks = self.logo_easter_clicks.saturating_add(1);
        if self.logo_easter_clicks >= 15 {
            self.logo_easter_clicks = 0;
            open_url(EASTER_EGG_URL);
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
        self.system_dark = is_system_dark_mode();
        self.settings_backup = Some(self.cfg.clone());
        self.settings_open = true;
    }

    fn cancel_settings(&mut self) {
        if let Some(b) = self.settings_backup.take() {
            self.cfg = b;
        }
        self.settings_open = false;
    }

    fn save_settings(&mut self) {
        self.settings_backup = None;
        let _ = save_config(&self.cfg);
        self.settings_open = false;
        let msg = texts(self.lang()).toast_saved;
        self.show_toast(msg);
    }

    fn poll_events(&mut self, ctx: &Context) {
        while let Ok((idx, sharp_ci, blur_ci)) = self.wp_rx.try_recv() {
            if idx < self.wallpapers.len() {
                let ts = ctx.load_texture(format!("wp_{}", idx), sharp_ci, TextureOptions::LINEAR);
                let tb =
                    ctx.load_texture(format!("wp_blur_{}", idx), blur_ci, TextureOptions::LINEAR);
                self.wallpapers[idx] = Some((ts, tb));
            }
        }

        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                BackendEvent::Servers(s) => self.servers = s,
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
                BackendEvent::UpdateProgress(pct) => self.upd_pct = Some(pct),
                BackendEvent::UpdateError(err) => {
                    self.upd_installing = false;
                    self.upd_pct = None;
                    self.show_toast(err);
                }
            }
        }
    }

    /// Computes cover-crop UV bounds for a texture filling `screen_rect` with `zoom`.
    fn cover_uv_rect(tex_size: Vec2, screen_rect: Rect, zoom: f32) -> Rect {
        let win_aspect = screen_rect.width() / screen_rect.height().max(1.0);
        let tex_aspect = tex_size.x / tex_size.y.max(1.0);
        let (mut uw, mut uh) = if win_aspect > tex_aspect {
            (1.0, tex_aspect / win_aspect)
        } else {
            (win_aspect / tex_aspect, 1.0)
        };
        uw /= zoom;
        uh /= zoom;
        let u0 = (1.0 - uw) * 0.5;
        let v0 = (1.0 - uh) * 0.5;
        Rect::from_min_max(pos2(u0, v0), pos2(u0 + uw, v0 + uh))
    }

    /// Draws a REAL frosted-glass rounded panel by sampling the Gaussian-blurred wallpaper texture
    /// at exact screen-space UVs, then applying the translucent glass tint (zero borders!).
    fn draw_frosted_panel(
        &self,
        painter: &Painter,
        panel_rect: Rect,
        rounding: f32,
        screen_rect: Rect,
        tint: Color32,
    ) {
        let pts = rounded_rect_pts(panel_rect, rounding);
        let center = panel_rect.center();

        let map_screen_to_uv = |p: Pos2, uv_bounds: Rect| -> Pos2 {
            let sx = ((p.x - screen_rect.left()) / screen_rect.width().max(1.0)).clamp(0.0, 1.0);
            let sy = ((p.y - screen_rect.top()) / screen_rect.height().max(1.0)).clamp(0.0, 1.0);
            pos2(
                uv_bounds.min.x + sx * uv_bounds.width(),
                uv_bounds.min.y + sy * uv_bounds.height(),
            )
        };

        let draw_blur_mesh = |blur_tex: &TextureHandle, alpha: f32, zoom: f32| {
            let uv_b = Self::cover_uv_rect(blur_tex.size_vec2(), screen_rect, zoom);
            let mut mesh = Mesh::with_texture(blur_tex.id());
            let c = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha * 255.0) as u8);
            mesh.vertices.push(egui::epaint::Vertex {
                pos: center,
                uv: map_screen_to_uv(center, uv_b),
                color: c,
            });
            for &pt in &pts {
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: pt,
                    uv: map_screen_to_uv(pt, uv_b),
                    color: c,
                });
            }
            let n = pts.len() as u32;
            for i in 0..n {
                mesh.add_triangle(0, 1 + i, 1 + ((i + 1) % n));
            }
            painter.add(mesh);
        };

        let fade_t = (self.slide_changed_at.elapsed().as_secs_f32() / 1.1).clamp(0.0, 1.0);
        let zoom_curr =
            1.04 - 0.04 * (self.slide_changed_at.elapsed().as_secs_f32() / 7.0).clamp(0.0, 1.0);

        if fade_t < 1.0 && self.prev_slide != self.curr_slide {
            if let Some(Some((_, prev_blur))) = self.wallpapers.get(self.prev_slide) {
                draw_blur_mesh(prev_blur, 1.0, 1.0);
            }
        }
        if let Some(Some((_, curr_blur))) = self.wallpapers.get(self.curr_slide) {
            draw_blur_mesh(curr_blur, fade_t, zoom_curr);
        } else if let Some(Some((_, first_blur))) = self.wallpapers.first() {
            draw_blur_mesh(first_blur, 1.0, 1.0);
        }

        painter.rect_filled(panel_rect, rounding, tint);
    }

    fn draw_wallpaper_layer(&self, painter: &Painter, rect: Rect, pal: &Palette) {
        painter.rect_filled(rect, 0.0, pal.window_bg);

        let draw_sharp = |tex: &TextureHandle, alpha: f32, zoom: f32| {
            let uv = Self::cover_uv_rect(tex.size_vec2(), rect, zoom);
            let tint = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha * 255.0) as u8);
            painter.image(tex.id(), rect, uv, tint);
        };

        let fade_t = (self.slide_changed_at.elapsed().as_secs_f32() / 1.1).clamp(0.0, 1.0);
        let zoom_curr =
            1.04 - 0.04 * (self.slide_changed_at.elapsed().as_secs_f32() / 7.0).clamp(0.0, 1.0);

        if fade_t < 1.0 && self.prev_slide != self.curr_slide {
            if let Some(Some((prev_tex, _))) = self.wallpapers.get(self.prev_slide) {
                draw_sharp(prev_tex, 1.0, 1.0);
            }
        }
        if let Some(Some((curr_tex, _))) = self.wallpapers.get(self.curr_slide) {
            draw_sharp(curr_tex, fade_t, zoom_curr);
        } else if let Some(Some((first_tex, _))) = self.wallpapers.first() {
            draw_sharp(first_tex, 1.0, 1.0);
        }

        let (tl, tr, bl, br) = if pal.dark {
            (
                Color32::from_rgba_unmultiplied(8, 10, 14, 128),
                Color32::from_rgba_unmultiplied(8, 10, 14, 28),
                Color32::from_rgba_unmultiplied(8, 10, 14, 155),
                Color32::from_rgba_unmultiplied(8, 10, 14, 95),
            )
        } else {
            (
                Color32::from_rgba_unmultiplied(15, 23, 42, 82),
                Color32::from_rgba_unmultiplied(15, 23, 42, 12),
                Color32::from_rgba_unmultiplied(15, 23, 42, 92),
                Color32::from_rgba_unmultiplied(15, 23, 42, 42),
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

    /// Faithful 1:1 recreation of the HTML intro animation with solid pure `#FFFFFF` ghost + dark eyes + Gaussian halo.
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

                painter.rect_filled(
                    full_rect,
                    0.0,
                    Color32::from_rgba_unmultiplied(13, 13, 14, a8),
                );
                let bg_op = ((t - 0.1) / 1.2).clamp(0.0, 1.0) * master_alpha;
                if bg_op > 0.005 {
                    let center = full_rect.center();
                    let rx = full_rect.width() * 0.65;
                    let ry = full_rect.height() * 0.65;
                    let mut bg_mesh = Mesh::default();
                    bg_mesh.colored_vertex(
                        center,
                        Color32::from_rgba_unmultiplied(38, 38, 40, (bg_op * 255.0) as u8),
                    );
                    let segs = 36;
                    for i in 0..=segs {
                        let ang = (i as f32 / segs as f32) * std::f32::consts::TAU;
                        let p = pos2(center.x + ang.cos() * rx, center.y + ang.sin() * ry);
                        bg_mesh.colored_vertex(p, Color32::from_rgba_unmultiplied(13, 13, 14, 0));
                    }
                    for i in 0..segs as u32 {
                        bg_mesh.add_triangle(0, 1 + i, 2 + i);
                    }
                    painter.add(bg_mesh);
                }

                let title_font = FontId::new(76.0, FontFamily::Name("RubikScribble".into()));
                let chars: Vec<char> = "VEIL RUST".chars().collect();
                let mut advances = Vec::with_capacity(chars.len());
                let mut total_text_w = 0.0f32;
                for &ch in &chars {
                    let adv = if ch == ' ' {
                        26.0
                    } else {
                        let g = painter.layout_no_wrap(
                            ch.to_string(),
                            title_font.clone(),
                            Color32::WHITE,
                        );
                        g.size().x + 3.0
                    };
                    advances.push(adv);
                    total_text_w += adv;
                }

                let show_u = ((t - 1.5) / 1.1).clamp(0.0, 1.0);
                let show_ease = cubic_bezier_1d(0.65, 0.0, 0.25, 1.0, show_u);
                let margin_left = 26.0
                    * cubic_bezier_1d(0.25, 0.1, 0.25, 1.0, ((t - 1.5) / 0.9).clamp(0.0, 1.0));
                let revealed_text_w = total_text_w * show_ease;

                let in_u = ((t - 0.1) / 0.9).clamp(0.0, 1.0);
                let in_ease = cubic_bezier_1d(0.2, 0.8, 0.2, 1.0, in_u);
                let logo_scale = 0.6 + 0.4 * in_ease;
                let base_logo_w = 132.0;
                let base_logo_h = 158.4;
                let stage_w = base_logo_w + margin_left + revealed_text_w;

                let center = full_rect.center();
                let stage_left = center.x - stage_w * 0.5;
                let logo_center = pos2(stage_left + base_logo_w * 0.5, center.y);

                // Ghost textures have 90px padding around 200x240 body (total 380x420)
                let draw_w = base_logo_w * logo_scale * (380.0 / 200.0);
                let draw_h = base_logo_h * logo_scale * (420.0 / 240.0);
                let ghost_rect = Rect::from_center_size(logo_center, vec2(draw_w, draw_h));
                let uv_full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

                // 1) Calibrated outer/inner Gaussian drop-shadow halo at t >= 1.0s
                if t >= 1.0 {
                    let glow_in = ((t - 1.0) / 0.22).clamp(0.0, 1.0);
                    let pulse = if t < 1.6 {
                        ((t - 1.0) / 0.6 * std::f32::consts::PI).sin()
                    } else {
                        0.0
                    };
                    let halo_a = (master_alpha * glow_in * (0.85 + 0.15 * pulse) * 255.0)
                        .clamp(0.0, 255.0) as u8;
                    painter.image(
                        self.intro_ghost_glow_halo.id(),
                        ghost_rect,
                        uv_full,
                        Color32::from_rgba_unmultiplied(255, 255, 255, halo_a),
                    );
                }

                // 2) Crisp pure #FFFFFF ghost body on top (eyes stay dark charcoal!)
                let sharp_t = in_u.powf(1.3);
                let blur_only_a = (master_alpha * in_u * (1.0 - sharp_t) * 255.0) as u8;
                let sharp_a = (master_alpha * in_u * sharp_t * 255.0) as u8;
                if blur_only_a > 0 {
                    painter.image(
                        self.intro_ghost_appear_blur.id(),
                        ghost_rect,
                        uv_full,
                        Color32::from_rgba_unmultiplied(255, 255, 255, blur_only_a),
                    );
                }
                if sharp_a > 0 {
                    painter.image(
                        self.intro_ghost_sharp.id(),
                        ghost_rect,
                        uv_full,
                        Color32::from_rgba_unmultiplied(255, 255, 255, sharp_a),
                    );
                }

                // 3) Text block clipped to expanding reveal box
                if t > 1.5 && revealed_text_w > 1.0 {
                    let text_left = stage_left + base_logo_w + margin_left;
                    let clip_r = Rect::from_min_max(
                        pos2(text_left - 60.0, center.y - 120.0),
                        pos2(text_left + revealed_text_w + 60.0, center.y + 120.0),
                    );
                    let tp = painter.with_clip_rect(clip_r);

                    let mut x_cur = text_left;
                    let title_y = center.y - 12.0;

                    for (i, &ch) in chars.iter().enumerate() {
                        let adv = advances[i];
                        let start_t = 1.85 + (i as f32) * 0.07;
                        let u = ((t - start_t) / 0.60).clamp(0.0, 1.0);

                        if u > 0.0 && ch != ' ' {
                            let (tx, skew_deg, alpha_f) = if u < 0.6 {
                                let k = cubic_bezier_1d(0.2, 0.9, 0.3, 1.0, u / 0.6);
                                (-40.0 + 44.0 * k, -18.0 + 24.0 * k, k)
                            } else {
                                let k = (u - 0.6) / 0.4;
                                let ease = 1.0 - (1.0 - k).powi(2);
                                (4.0 * (1.0 - ease), 6.0 * (1.0 - ease), 1.0)
                            };

                            let la = (master_alpha * alpha_f * 255.0) as u8;
                            let glow_a = (master_alpha * alpha_f * 58.0) as u8;
                            let shear = skew_deg.to_radians().tan();

                            let galley = tp.layout_no_wrap(
                                ch.to_string(),
                                title_font.clone(),
                                Color32::from_rgba_unmultiplied(255, 255, 255, la),
                            );
                            let base_pos = pos2(x_cur + tx, title_y - galley.size().y * 0.5);

                            let mut shapes_to_shear = Vec::with_capacity(5);
                            let glow_galley = tp.layout_no_wrap(
                                ch.to_string(),
                                title_font.clone(),
                                Color32::from_rgba_unmultiplied(255, 255, 255, glow_a),
                            );
                            for (ox, oy) in [(-2.5, 0.0), (2.5, 0.0), (0.0, -2.5), (0.0, 2.5)] {
                                shapes_to_shear.push(egui::epaint::ClippedShape {
                                    clip_rect: clip_r,
                                    shape: Shape::Text(egui::epaint::TextShape::new(
                                        base_pos + vec2(ox, oy),
                                        glow_galley.clone(),
                                        Color32::TRANSPARENT,
                                    )),
                                });
                            }
                            shapes_to_shear.push(egui::epaint::ClippedShape {
                                clip_rect: clip_r,
                                shape: Shape::Text(egui::epaint::TextShape::new(
                                    base_pos,
                                    galley,
                                    Color32::TRANSPARENT,
                                )),
                            });

                            let ppp = ctx.pixels_per_point();
                            let prims = ctx.tessellate(shapes_to_shear, ppp);
                            for prim in prims {
                                if let egui::epaint::Primitive::Mesh(mut m) = prim.primitive {
                                    for v in &mut m.vertices {
                                        v.pos.x += (v.pos.y - title_y) * shear;
                                    }
                                    tp.add(Shape::Mesh(std::sync::Arc::new(m)));
                                }
                            }
                        }
                        x_cur += adv;
                    }

                    if t > 2.80 {
                        let su = ((t - 2.80) / 0.80).clamp(0.0, 1.0);
                        let se = 1.0 - (1.0 - su).powi(3);
                        let sa = (master_alpha * se * 220.0) as u8;
                        let y_off = 8.0 * (1.0 - se);
                        let sub_txt = texts(self.lang()).intro_sub;
                        tp.text(
                            pos2(text_left + 38.0, center.y + 42.0 + y_off),
                            Align2::LEFT_CENTER,
                            sub_txt,
                            FontId::new(15.5, FontFamily::Name("RubikDistressed".into())),
                            Color32::from_rgba_unmultiplied(217, 217, 217, sa),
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

    fn refresh_icons_for_ppp(&mut self, ctx: &Context) {
        let ppp = ctx.pixels_per_point().max(1.0);
        if (ppp - self.icons_ppp).abs() < 0.01 {
            return;
        }
        self.icons_ppp = ppp;
        let logo_px = (28.0 * ppp).round() as u32;
        let ic_px = (19.0 * ppp).round() as u32;
        let gear_px = (20.0 * ppp).round() as u32;

        self.logo_tex = ctx.load_texture(
            "veil_logo",
            rasterize_svg_exact(SVG_SIDEBAR_GHOST, logo_px, logo_px),
            TextureOptions::LINEAR,
        );
        self.icon_cart = ctx.load_texture(
            "ic_cart",
            rasterize_svg_exact(SVG_CART, ic_px, ic_px),
            TextureOptions::LINEAR,
        );
        self.icon_tg = ctx.load_texture(
            "ic_tg",
            rasterize_svg_exact(SVG_TELEGRAM, ic_px, ic_px),
            TextureOptions::LINEAR,
        );
        self.icon_vk = ctx.load_texture(
            "ic_vk",
            rasterize_svg_exact(SVG_VK, ic_px, ic_px),
            TextureOptions::LINEAR,
        );
        self.icon_dc = ctx.load_texture(
            "ic_dc",
            rasterize_svg_exact(SVG_DISCORD, ic_px, ic_px),
            TextureOptions::LINEAR,
        );
        self.icon_gear = ctx.load_texture(
            "ic_gear",
            rasterize_svg_exact(SVG_GEAR, gear_px, gear_px),
            TextureOptions::LINEAR,
        );
    }

    fn snap_rect_to_pixels(center: Pos2, size_pts: f32, ppp: f32) -> Rect {
        let px_size = (size_pts * ppp).round();
        let pt_size = px_size / ppp;
        let x0 = ((center.x - pt_size * 0.5) * ppp).round() / ppp;
        let y0 = ((center.y - pt_size * 0.5) * ppp).round() / ppp;
        Rect::from_min_size(pos2(x0, y0), vec2(pt_size, pt_size))
    }

    /// Draws the `— ▢ ×` window controls inside `win_cap_rect`.
    fn draw_window_controls_in_rect(
        &self,
        ui: &mut Ui,
        ctx: &Context,
        win_cap_rect: Rect,
        pal: &Palette,
    ) {
        let t = texts(self.lang());
        let mut wc_ui = ui.new_child(egui::UiBuilder::new().max_rect(win_cap_rect.shrink(3.0)));
        wc_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if Self::icon_button(
                ui,
                vec2(30.0, 28.0),
                7.0,
                pal.ctrl_hover,
                t.minimize_title,
                |p, r, h| {
                    let c = if h { pal.text_primary } else { pal.text_secondary };
                    icons::draw_minimize(p, r.center(), 12.0, c);
                },
            )
            .clicked()
            {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }

            if Self::icon_button(
                ui,
                vec2(30.0, 28.0),
                7.0,
                pal.ctrl_hover,
                t.maximize_title,
                |p, r, h| {
                    let c = if h { pal.text_primary } else { pal.text_secondary };
                    icons::draw_maximize(p, r.center(), 12.0, c);
                },
            )
            .clicked()
            {
                let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
            }

            let close_hover = Color32::from_rgba_unmultiplied(239, 68, 68, 48);
            if Self::icon_button(
                ui,
                vec2(30.0, 28.0),
                7.0,
                close_hover,
                t.close_title,
                |p, r, h| {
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
                },
            )
            .clicked()
            {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        });
    }

    fn draw_sidebar(&mut self, ui: &mut Ui, rect: Rect, screen_rect: Rect, pal: &Palette) {
        self.draw_frosted_panel(ui.painter(), rect, 0.0, screen_rect, pal.glass_tint);

        let t = texts(self.lang());
        let hover_bg = pal.ctrl_hover;
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let ppp = ui.ctx().pixels_per_point().max(1.0);

        let mut child =
            ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(0.0, 22.0))));
        child.with_layout(Layout::top_down(Align::Center), |ui| {
            let logo_id = self.logo_tex.id();
            let home_resp = Self::icon_button(
                ui,
                vec2(40.0, 40.0),
                11.0,
                hover_bg,
                "",
                |p, r, h| {
                    let img_r = Self::snap_rect_to_pixels(r.center(), 28.0, ppp);
                    let c = if h { pal.text_primary } else { pal.text_secondary };
                    p.image(logo_id, img_r, uv, c);
                },
            );
            if home_resp.clicked() {
                self.register_logo_click();
            }

            let avail_h = ui.available_height();
            let center_block_h = 40.0 * 4.0 + 6.0 * 3.0 + 12.0;
            let top_pad = ((avail_h - center_block_h - 40.0) * 0.5).max(12.0);
            ui.add_space(top_pad);

            let ic_cart = self.icon_cart.id();
            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, t.shop_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                p.image(ic_cart, Self::snap_rect_to_pixels(r.center(), 19.0, ppp), uv, c);
            })
            .clicked()
            {
                open_url("https://veilrust.gamestores.app/");
            }

            ui.add_space(10.0);

            let ic_tg = self.icon_tg.id();
            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, "Telegram", |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                p.image(ic_tg, Self::snap_rect_to_pixels(r.center(), 19.0, ppp), uv, c);
            })
            .clicked()
            {
                open_url("https://t.me/VEILRUST");
            }
            ui.add_space(4.0);

            let ic_vk = self.icon_vk.id();
            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, t.vk_title, |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                p.image(ic_vk, Self::snap_rect_to_pixels(r.center(), 19.0, ppp), uv, c);
            })
            .clicked()
            {
                open_url("https://vk.com/veilrust");
            }
            ui.add_space(4.0);

            let ic_dc = self.icon_dc.id();
            if Self::icon_button(ui, vec2(40.0, 40.0), 11.0, hover_bg, "Discord", |p, r, h| {
                let c = if h { pal.text_primary } else { pal.text_secondary };
                p.image(ic_dc, Self::snap_rect_to_pixels(r.center(), 19.0, ppp), uv, c);
            })
            .clicked()
            {
                open_url("https://discord.com/invite/7yXJw6WtF3");
            }

            let rem = (ui.available_height() - 40.0).max(8.0);
            ui.add_space(rem);

            let ic_gear = self.icon_gear.id();
            if Self::icon_button(
                ui,
                vec2(40.0, 40.0),
                11.0,
                hover_bg,
                t.settings_title,
                |p, r, h| {
                    let c = if h { pal.text_primary } else { pal.text_secondary };
                    p.image(ic_gear, Self::snap_rect_to_pixels(r.center(), 20.0, ppp), uv, c);
                },
            )
            .clicked()
            {
                self.open_settings();
            }
        });
    }

    fn draw_top_bar(&mut self, ui: &mut Ui, ctx: &Context, screen_rect: Rect, pal: &Palette) {
        let t = texts(self.lang());
        let bar_h = 34.0;
        let (bar_rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), bar_h), Sense::hover());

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
            let extra_btn_w = if self.upd_has_update { 84.0 } else { 0.0 };
            let banner_w = (text_galley.size().x + 56.0 + extra_btn_w)
                .min(bg_cap_rect.left() - bar_rect.left() - 12.0);
            let banner_rect = Rect::from_min_size(bar_rect.left_top(), vec2(banner_w, bar_h));
            drag_left = banner_rect.right() + 8.0;

            self.draw_frosted_panel(ui.painter(), banner_rect, 10.0, screen_rect, pal.ctrl_tint);

            let mut b_ui =
                ui.new_child(egui::UiBuilder::new().max_rect(banner_rect.shrink2(vec2(10.0, 3.0))));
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
                    let (ub_r, ub_resp) =
                        ui.allocate_exact_size(vec2(74.0, 22.0), Sense::click());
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

        // Frosted Capsule 1: < >
        self.draw_frosted_panel(ui.painter(), bg_cap_rect, 10.0, screen_rect, pal.ctrl_tint);
        let mut bg_ui = ui.new_child(egui::UiBuilder::new().max_rect(bg_cap_rect.shrink(3.0)));
        bg_ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if Self::icon_button(
                ui,
                vec2(30.0, 28.0),
                7.0,
                pal.ctrl_hover,
                t.prev_bg_title,
                |p, r, h| {
                    let c = if h { pal.text_primary } else { pal.text_secondary };
                    icons::draw_chevron_left(p, r.center(), 11.0, c);
                },
            )
            .clicked()
            {
                let prev = (self.curr_slide + self.wallpapers.len() - 1) % self.wallpapers.len();
                self.switch_slide(prev);
            }
            if Self::icon_button(
                ui,
                vec2(30.0, 28.0),
                7.0,
                pal.ctrl_hover,
                t.next_bg_title,
                |p, r, h| {
                    let c = if h { pal.text_primary } else { pal.text_secondary };
                    icons::draw_chevron_right(p, r.center(), 11.0, c);
                },
            )
            .clicked()
            {
                self.switch_slide(self.curr_slide + 1);
            }
        });

        // Frosted Capsule 2: — ▢ ×
        self.draw_frosted_panel(ui.painter(), win_cap_rect, 10.0, screen_rect, pal.ctrl_tint);
        self.draw_window_controls_in_rect(ui, ctx, win_cap_rect, pal);
    }

    fn draw_hero(&mut self, ui: &mut Ui, ctx: &Context, screen_rect: Rect, pal: &Palette) {
        let t = texts(self.lang());

        let badge_w = 112.0;
        let badge_h = 24.0;
        let (badge_rect, _) = ui.allocate_exact_size(vec2(badge_w, badge_h), Sense::hover());
        self.draw_frosted_panel(ui.painter(), badge_rect, 12.0, screen_rect, pal.ctrl_tint);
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

        let title_font = FontId::new(62.0, FontFamily::Name("InterExtraBold".into()));
        let title_galley = ui.painter().layout_no_wrap(
            "VEIL RUST".to_string(),
            title_font.clone(),
            Color32::WHITE,
        );
        let (title_rect, title_resp) =
            ui.allocate_exact_size(vec2(title_galley.size().x + 8.0, 68.0), Sense::click());
        if title_resp.clicked() {
            self.register_logo_click();
        }
        ui.painter().text(
            title_rect.left_center() + vec2(0.0, 3.0),
            Align2::LEFT_CENTER,
            "VEIL RUST",
            title_font.clone(),
            Color32::from_rgba_unmultiplied(0, 0, 0, 110),
        );
        ui.painter().text(
            title_rect.left_center(),
            Align2::LEFT_CENTER,
            "VEIL RUST",
            title_font,
            Color32::WHITE,
        );

        ui.add_space(20.0);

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
            let tri_c = pos2(
                play_rect.center().x - play_galley.size().x * 0.5 - 10.0,
                play_rect.center().y,
            );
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
                        Err(err) => self.show_toast(err),
                    }
                }
            }

            // Frosted Verify files button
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
            self.draw_frosted_panel(ui.painter(), ver_rect, 10.0, screen_rect, pal.ctrl_tint);
            if ver_resp.hovered() && !self.is_verifying {
                ui.painter().rect_filled(ver_rect, 10.0, pal.ctrl_hover);
            }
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

            // Frosted informational pills: MAIN & COMBAT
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
                let pill_w = name_g.size().x + cnt_g.size().x + 46.0;
                let (pill_r, _) = ui.allocate_exact_size(vec2(pill_w, 44.0), Sense::hover());
                self.draw_frosted_panel(ui.painter(), pill_r, 10.0, screen_rect, pal.ctrl_tint);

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
                x += 11.0;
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

    fn draw_bottom_cards(&mut self, ui: &mut Ui, screen_rect: Rect, pal: &Palette) {
        let t = texts(self.lang());
        let w = ui.available_width();

        let status_h = 92.0;
        let (card1_rect, _) = ui.allocate_exact_size(vec2(w, status_h), Sense::hover());
        self.draw_frosted_panel(ui.painter(), card1_rect, 14.0, screen_rect, pal.glass_tint);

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
                format!(
                    "{} {}",
                    t.updated_files,
                    self.last_verified_count.unwrap_or(2427)
                ),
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
                format!(
                    "{} {}",
                    t.updated_files,
                    self.last_verified_count.unwrap_or(2427)
                ),
                100u8,
                None,
                4u8,
                true,
            ),
        };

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
        let mut right_limit = inner1.right() - pct_g.size().x - 12.0;
        if let Some(spd_txt) = speed_opt {
            let spd_g = ui.painter().layout_no_wrap(
                spd_txt.clone(),
                FontId::new(12.0, FontFamily::Proportional),
                pal.text_muted,
            );
            ui.painter().text(
                pos2(right_limit, row1_y),
                Align2::RIGHT_CENTER,
                &spd_txt,
                FontId::new(12.0, FontFamily::Proportional),
                pal.text_muted,
            );
            right_limit -= spd_g.size().x + 12.0;
        }

        let sub_clip = ui.painter().with_clip_rect(Rect::from_min_max(
            pos2(dot_x + 8.0, inner1.top()),
            pos2(right_limit.max(dot_x + 20.0), inner1.top() + 22.0),
        ));
        sub_clip.text(
            pos2(dot_x + 10.0, row1_y),
            Align2::LEFT_CENTER,
            &sub_str,
            FontId::new(12.0, FontFamily::Proportional),
            pal.text_muted,
        );

        let bar_y = inner1.top() + 31.0;
        let bar_rect = Rect::from_min_size(pos2(inner1.left(), bar_y), vec2(inner1.width(), 3.2));
        ui.painter().rect_filled(bar_rect, 2.0, pal.progress_track);
        let fill_w = inner1.width() * (pct_val as f32 / 100.0).clamp(0.0, 1.0);
        if fill_w > 0.5 {
            let fill_rect = Rect::from_min_size(bar_rect.min, vec2(fill_w, 3.2));
            ui.painter().rect_filled(fill_rect, 2.0, pal.progress_fill);
        }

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
                ui.painter()
                    .circle_stroke(icon_c, 2.8, Stroke::new(1.1_f32, pal.text_subtle));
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
            let step_clip = ui.painter().with_clip_rect(Rect::from_min_max(
                pos2(sx + 13.0, step_y - 10.0),
                pos2(sx + col_w - 4.0, step_y + 10.0),
            ));
            step_clip.text(
                pos2(sx + 15.0, step_y),
                Align2::LEFT_CENTER,
                t.steps[idx],
                font,
                txt_color,
            );
        }

        ui.add_space(10.0);

        let facts_h = 58.0;
        let (card2_rect, _) = ui.allocate_exact_size(vec2(w, facts_h), Sense::hover());
        self.draw_frosted_panel(ui.painter(), card2_rect, 14.0, screen_rect, pal.glass_tint);

        let inner2 = card2_rect.shrink2(vec2(16.0, 10.0));
        let left_btn_rect = Rect::from_center_size(
            pos2(inner2.left() + 16.0, card2_rect.center().y),
            vec2(32.0, 32.0),
        );
        let right_btn_rect = Rect::from_center_size(
            pos2(inner2.right() - 16.0, card2_rect.center().y),
            vec2(32.0, 32.0),
        );

        let arrow_hover = pal.ctrl_hover;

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
        let fact_clip = ui.painter().with_clip_rect(Rect::from_min_max(
            pos2(left_btn_rect.right() + 8.0, card2_rect.top()),
            pos2(right_btn_rect.left() - 8.0, card2_rect.bottom()),
        ));
        fact_clip.text(
            pos2(card2_rect.center().x, card2_rect.center().y - 10.0),
            Align2::CENTER_CENTER,
            f_num,
            FontId::new(11.0, FontFamily::Proportional),
            pal.text_muted,
        );
        fact_clip.text(
            pos2(card2_rect.center().x, card2_rect.center().y + 8.5),
            Align2::CENTER_CENTER,
            f_txt,
            FontId::new(12.5, FontFamily::Name("InterBold".into())),
            pal.text_primary,
        );
    }

    fn draw_theme_preview_card(
        ui: &mut Ui,
        card_w: f32,
        mode: &str,
        label: &str,
        selected: bool,
        pal: &Palette,
    ) -> bool {
        let (full_r, resp) = ui.allocate_exact_size(vec2(card_w, 134.0), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let preview_r = Rect::from_min_size(full_r.min, vec2(card_w, 102.0));
        let clipped = ui.painter().with_clip_rect(preview_r);

        let draw_mini_window = |p: &Painter, r: Rect, light: bool| {
            let bg = if light {
                Color32::from_rgb(241, 245, 249)
            } else {
                Color32::from_rgb(13, 16, 22)
            };
            let side_bg = if light {
                Color32::from_rgb(228, 234, 243)
            } else {
                Color32::from_rgb(9, 11, 16)
            };
            let bar = if light {
                Color32::from_rgb(188, 198, 212)
            } else {
                Color32::from_rgb(56, 64, 80)
            };
            let tile = if light {
                Color32::from_rgb(255, 255, 255)
            } else {
                Color32::from_rgb(24, 29, 40)
            };

            p.rect_filled(r, 12.0, bg);
            let side_w = 42.0;
            p.rect_filled(
                Rect::from_min_size(r.min, vec2(side_w, r.height())),
                CornerRadius {
                    nw: 12,
                    sw: 12,
                    ne: 0,
                    se: 0,
                },
                side_bg,
            );

            let dots = [
                Color32::from_rgb(255, 95, 86),
                Color32::from_rgb(255, 189, 46),
                Color32::from_rgb(39, 201, 63),
            ];
            for (i, dc) in dots.iter().enumerate() {
                p.circle_filled(
                    pos2(r.left() + 12.0 + (i as f32) * 8.0, r.top() + 14.0),
                    2.5,
                    *dc,
                );
            }
            for (k, w_bar) in [(0, 20.0), (1, 24.0), (2, 16.0)] {
                p.rect_filled(
                    Rect::from_min_size(
                        pos2(r.left() + 10.0, r.top() + 30.0 + (k as f32) * 10.0),
                        vec2(w_bar, 4.5),
                    ),
                    2.0,
                    bar,
                );
            }
            p.rect_filled(
                Rect::from_min_size(pos2(r.left() + 10.0, r.bottom() - 22.0), vec2(22.0, 10.0)),
                3.0,
                tile,
            );

            let gx = r.left() + side_w + 12.0;
            let gw = (r.right() - gx - 12.0).max(24.0);
            let cell_w = (gw - 8.0) * 0.5;
            p.rect_filled(
                Rect::from_min_size(pos2(gx, r.top() + 14.0), vec2(gw * 0.45, 6.0)),
                3.0,
                bar,
            );
            for row in 0..2 {
                for col in 0..2 {
                    let cx = gx + (col as f32) * (cell_w + 8.0);
                    let cy = r.top() + 30.0 + (row as f32) * 28.0;
                    p.rect_filled(Rect::from_min_size(pos2(cx, cy), vec2(cell_w, 22.0)), 5.0, tile);
                }
            }
        };

        match mode {
            "light" => draw_mini_window(&clipped, preview_r, true),
            "dark" => draw_mini_window(&clipped, preview_r, false),
            _ => {
                let mid_x = preview_r.center().x;
                let left_clip = clipped.with_clip_rect(Rect::from_min_max(
                    preview_r.min,
                    pos2(mid_x, preview_r.bottom()),
                ));
                let right_clip = clipped.with_clip_rect(Rect::from_min_max(
                    pos2(mid_x, preview_r.top()),
                    preview_r.max,
                ));
                draw_mini_window(&left_clip, preview_r, true);
                draw_mini_window(&right_clip, preview_r, false);
            }
        }

        let painter = ui.painter();
        if selected {
            let badge_c = pos2(preview_r.right() - 16.0, preview_r.top() + 16.0);
            painter.circle_filled(badge_c, 10.5, pal.emerald);
            icons::draw_checkmark(painter, badge_c, 9.5, Color32::WHITE);
        } else if resp.hovered() {
            painter.rect_filled(
                preview_r,
                12.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, 10),
            );
        }

        let lbl_clip = painter.with_clip_rect(full_r);
        lbl_clip.text(
            pos2(full_r.left() + 2.0, preview_r.bottom() + 18.0),
            Align2::LEFT_CENTER,
            label,
            if selected {
                FontId::new(13.5, FontFamily::Name("InterBold".into()))
            } else {
                FontId::new(13.5, FontFamily::Proportional)
            },
            if selected {
                pal.text_primary
            } else {
                pal.text_muted
            },
        );

        resp.clicked()
    }

    /// Helper: renders a clean two-column segmented row where the left title+subtitle wraps cleanly
    /// and NEVER collides with the right-hand segmented toggle!
    fn draw_segmented_setting_row(
        ui: &mut Ui,
        total_w: f32,
        title: &str,
        subtitle: &str,
        options: &[(&str, &str)],
        current_val: &mut String,
        pal: &Palette,
    ) -> bool {
        let mut changed = false;
        let mut btn_widths = Vec::with_capacity(options.len());
        let mut seg_inner_w = 0.0f32;
        for (_, lbl) in options {
            let g = ui.painter().layout_no_wrap(
                (*lbl).to_string(),
                FontId::new(12.5, FontFamily::Name("InterBold".into())),
                pal.text_primary,
            );
            let bw = (g.size().x + 34.0).max(108.0);
            btn_widths.push(bw);
            seg_inner_w += bw;
        }
        seg_inner_w += (options.len().saturating_sub(1) as f32) * 4.0;
        let seg_total_w = seg_inner_w + 8.0;
        let left_w = (total_w - seg_total_w - 28.0).max(160.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                vec2(left_w, 38.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_max_width(left_w);
                    ui.label(
                        egui::RichText::new(title)
                            .size(14.5)
                            .color(pal.text_primary)
                            .strong(),
                    );
                    ui.add_space(2.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(subtitle)
                                .size(12.0)
                                .color(pal.text_muted),
                        )
                        .wrap(),
                    );
                },
            );

            let spacer = (total_w - left_w - seg_total_w).max(12.0);
            ui.add_space(spacer);

            egui::Frame::NONE
                .fill(pal.seg_bg)
                .corner_radius(CornerRadius::same(11))
                .inner_margin(Margin::same(4))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (idx, (code, lbl)) in options.iter().enumerate() {
                        let active = current_val == *code;
                        let (r, resp) =
                            ui.allocate_exact_size(vec2(btn_widths[idx], 32.0), Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if active {
                            ui.painter().rect_filled(r, 8.0, pal.seg_active);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(r, 8.0, pal.ctrl_hover);
                        }
                        ui.painter().text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            *lbl,
                            if active {
                                FontId::new(12.5, FontFamily::Name("InterBold".into()))
                            } else {
                                FontId::new(12.5, FontFamily::Proportional)
                            },
                            if active {
                                pal.text_primary
                            } else {
                                pal.text_muted
                            },
                        );
                        if resp.clicked() && !active {
                            *current_val = (*code).to_string();
                            changed = true;
                        }
                    }
                });
        });

        changed
    }

    /// Full-window Settings Screen (occupies 100% of the launcher window, deep obsidian Mica backdrop, zero borders, zero text overflow!).
    fn draw_settings_screen(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        screen_rect: Rect,
        pal: &Palette,
    ) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.cancel_settings();
            return;
        }

        let nav_w = 248.0;
        let nav_rect = Rect::from_min_size(screen_rect.min, vec2(nav_w, screen_rect.height()));
        let content_rect = Rect::from_min_max(
            pos2(screen_rect.left() + nav_w, screen_rect.top()),
            screen_rect.max,
        );

        // Soft Mica-blurred wallpaper base with rich deep obsidian tint (no flat muddy gray!)
        self.draw_frosted_panel(ui.painter(), nav_rect, 0.0, screen_rect, pal.settings_nav_tint);
        self.draw_frosted_panel(
            ui.painter(),
            content_rect,
            0.0,
            screen_rect,
            pal.settings_main_tint,
        );

        let t = texts(self.lang());

        // ================= LEFT NAVIGATION SIDEBAR =================
        let mut nav_ui = ui.new_child(egui::UiBuilder::new().max_rect(nav_rect.shrink(20.0)));
        nav_ui.with_layout(Layout::top_down(Align::Min), |ui| {
            // Back button (`← Назад`)
            let (back_r, back_resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
            if back_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter().rect_filled(back_r, 10.0, pal.ctrl_hover);
            }
            let back_col = if back_resp.hovered() {
                pal.text_primary
            } else {
                pal.text_secondary
            };
            icons::draw_arrow_left(
                ui.painter(),
                pos2(back_r.left() + 16.0, back_r.center().y),
                12.0,
                back_col,
            );
            ui.painter().text(
                pos2(back_r.left() + 32.0, back_r.center().y),
                Align2::LEFT_CENTER,
                t.back_btn,
                FontId::new(13.5, FontFamily::Name("InterBold".into())),
                back_col,
            );
            if back_resp.clicked() {
                self.cancel_settings();
                return;
            }

            ui.add_space(20.0);
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(t.settings_header)
                    .size(11.0)
                    .color(pal.text_subtle)
                    .strong(),
            );
            ui.add_space(10.0);

            for (tab, title) in [
                (SettingsTab::Appearance, t.tab_appearance),
                (SettingsTab::Game, t.tab_game),
            ] {
                let active = self.settings_tab == tab;
                let (r, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if active {
                    ui.painter().rect_filled(r, 10.0, pal.seg_active);
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, 10.0, pal.ctrl_hover);
                }
                ui.painter().text(
                    pos2(r.left() + 14.0, r.center().y),
                    Align2::LEFT_CENTER,
                    title,
                    if active {
                        FontId::new(13.5, FontFamily::Name("InterBold".into()))
                    } else {
                        FontId::new(13.5, FontFamily::Proportional)
                    },
                    if active {
                        pal.text_primary
                    } else {
                        pal.text_muted
                    },
                );
                if resp.clicked() {
                    self.settings_tab = tab;
                }
                ui.add_space(4.0);
            }

            let rem = (ui.available_height() - 62.0).max(12.0);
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
                ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
            if ub_resp.hovered() && !self.upd_installing {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.painter().rect_filled(
                ub_r,
                10.0,
                if ub_resp.hovered() {
                    pal.btn_sec_hover
                } else {
                    pal.btn_sec_bg
                },
            );
            let ub_clip = ui.painter().with_clip_rect(ub_r.shrink2(vec2(8.0, 0.0)));
            ub_clip.text(
                ub_r.center(),
                Align2::CENTER_CENTER,
                &upd_btn_txt,
                FontId::new(12.0, FontFamily::Name("InterBold".into())),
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

            ui.add_space(8.0);
            let ver_line = if self.upd_has_update {
                format!("v{} -> v{}", env!("CARGO_PKG_VERSION"), self.upd_latest_ver)
            } else {
                format!("VEIL RUST Client v{}", env!("CARGO_PKG_VERSION"))
            };
            ui.label(
                egui::RichText::new(ver_line)
                    .size(11.5)
                    .color(pal.text_subtle),
            );
        });

        // ================= RIGHT FULL-HEIGHT CONTENT PANE =================
        let header_h = 84.0;
        let footer_h = 72.0;
        let header_r = Rect::from_min_size(content_rect.min, vec2(content_rect.width(), header_h));
        let footer_r = Rect::from_min_size(
            pos2(content_rect.left(), content_rect.bottom() - footer_h),
            vec2(content_rect.width(), footer_h),
        );
        let body_r = Rect::from_min_max(
            pos2(content_rect.left(), header_r.bottom()),
            pos2(content_rect.right(), footer_r.top()),
        );

        // Top Window Controls (`— ▢ ×`) + Drag Zone in Settings Header
        let win_cap_rect = Rect::from_min_size(
            pos2(header_r.right() - 38.0 - 96.0, header_r.top() + 18.0),
            vec2(96.0, 34.0),
        );
        let drag_zone = Rect::from_min_max(
            pos2(screen_rect.left(), screen_rect.top()),
            pos2(win_cap_rect.left() - 8.0, screen_rect.top() + 52.0),
        );
        let drag_resp = ui.interact(
            drag_zone,
            Id::new("settings_top_drag"),
            Sense::click_and_drag(),
        );
        if drag_resp.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag_resp.double_clicked() {
            let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
        }

        ui.painter()
            .rect_filled(win_cap_rect, 10.0, pal.btn_sec_bg);
        self.draw_window_controls_in_rect(ui, ctx, win_cap_rect, pal);

        let (sec_title, sec_sub) = match self.settings_tab {
            SettingsTab::Appearance => (t.sec_appearance_title, t.sec_appearance_sub),
            SettingsTab::Game => (t.sec_game_title, t.sec_game_sub),
        };
        ui.painter().text(
            pos2(header_r.left() + 36.0, header_r.top() + 32.0),
            Align2::LEFT_CENTER,
            sec_title,
            FontId::new(22.0, FontFamily::Name("InterBold".into())),
            pal.text_primary,
        );
        ui.painter().text(
            pos2(header_r.left() + 36.0, header_r.top() + 58.0),
            Align2::LEFT_CENTER,
            sec_sub,
            FontId::new(13.0, FontFamily::Proportional),
            pal.text_muted,
        );

        // Scrollable Spacious Settings Body
        let inner_body_rect = body_r.shrink2(vec2(36.0, 4.0));
        let content_max_w = inner_body_rect.width().min(920.0);
        let card_pad = 20;
        let card_inner_w = (content_max_w - (card_pad as f32) * 2.0).max(320.0);

        let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner_body_rect));
        egui::ScrollArea::vertical()
            .max_height(inner_body_rect.height())
            .auto_shrink([false, false])
            .show(&mut body_ui, |ui| {
                ui.set_max_width(content_max_w);

                match self.settings_tab {
                    SettingsTab::Appearance => {
                        // Card 1: Language
                        egui::Frame::NONE
                            .fill(pal.card_bg)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::same(card_pad))
                            .show(ui, |ui| {
                                ui.set_min_width(card_inner_w);
                                ui.set_max_width(card_inner_w);
                                Self::draw_segmented_setting_row(
                                    ui,
                                    card_inner_w,
                                    t.lang_title,
                                    t.lang_sub,
                                    &[("ru", "Русский"), ("en", "English")],
                                    &mut self.cfg.lang,
                                    pal,
                                );
                            });

                        ui.add_space(14.0);

                        // Card 2: Theme Preview Cards
                        egui::Frame::NONE
                            .fill(pal.card_bg)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::same(card_pad))
                            .show(ui, |ui| {
                                ui.set_min_width(card_inner_w);
                                ui.set_max_width(card_inner_w);
                                ui.label(
                                    egui::RichText::new(t.theme_title)
                                        .size(14.5)
                                        .color(pal.text_primary)
                                        .strong(),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    egui::RichText::new(t.theme_sub)
                                        .size(12.0)
                                        .color(pal.text_muted),
                                );
                                ui.add_space(14.0);

                                let cur_theme = self.cfg.theme_mode.clone();
                                let card_w = ((card_inner_w - 28.0) / 3.0).max(140.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 14.0;
                                    for (m, lbl) in [
                                        ("system", t.theme_system),
                                        ("light", t.theme_light),
                                        ("dark", t.theme_dark),
                                    ] {
                                        if Self::draw_theme_preview_card(
                                            ui,
                                            card_w,
                                            m,
                                            lbl,
                                            cur_theme == m,
                                            pal,
                                        ) {
                                            self.cfg.theme_mode = m.to_string();
                                            if m == "system" {
                                                self.system_dark = is_system_dark_mode();
                                            }
                                        }
                                    }
                                });
                            });
                    }
                    SettingsTab::Game => {
                        // Card 1: Mirror (Россия / Нидерланды) — explicit split, zero text overlap!
                        egui::Frame::NONE
                            .fill(pal.card_bg)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::same(card_pad))
                            .show(ui, |ui| {
                                ui.set_min_width(card_inner_w);
                                ui.set_max_width(card_inner_w);
                                Self::draw_segmented_setting_row(
                                    ui,
                                    card_inner_w,
                                    t.mirror_title,
                                    t.mirror_hint,
                                    &[("ru", t.mirror_ru), ("nl", t.mirror_nl)],
                                    &mut self.cfg.mirror,
                                    pal,
                                );
                            });

                        ui.add_space(12.0);

                        // Card 2: Game Directory
                        egui::Frame::NONE
                            .fill(pal.card_bg)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::same(card_pad))
                            .show(ui, |ui| {
                                ui.set_min_width(card_inner_w);
                                ui.set_max_width(card_inner_w);
                                ui.label(
                                    egui::RichText::new(t.folder_title)
                                        .size(14.5)
                                        .color(pal.text_primary)
                                        .strong(),
                                );
                                ui.add_space(10.0);

                                let browse_g = ui.painter().layout_no_wrap(
                                    t.browse_btn.to_string(),
                                    FontId::new(12.5, FontFamily::Name("InterBold".into())),
                                    pal.text_primary,
                                );
                                let browse_w = (browse_g.size().x + 38.0).max(104.0);
                                let input_outer_w = (card_inner_w - browse_w - 10.0).max(180.0);

                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 10.0;
                                    egui::Frame::NONE
                                        .fill(pal.input_bg)
                                        .corner_radius(CornerRadius::same(10))
                                        .inner_margin(Margin::symmetric(14, 9))
                                        .show(ui, |ui| {
                                            let inner_edit_w = (input_outer_w - 28.0).max(140.0);
                                            ui.add_sized(
                                                vec2(inner_edit_w, 20.0),
                                                egui::TextEdit::singleline(&mut self.cfg.game_path)
                                                    .desired_width(inner_edit_w)
                                                    .frame(false)
                                                    .text_color(pal.text_primary)
                                                    .font(FontId::new(
                                                        12.5,
                                                        FontFamily::Proportional,
                                                    )),
                                            );
                                        });

                                    let (br_r, br_resp) = ui
                                        .allocate_exact_size(vec2(browse_w, 38.0), Sense::click());
                                    if br_resp.hovered() {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    }
                                    ui.painter().rect_filled(
                                        br_r,
                                        10.0,
                                        if br_resp.hovered() {
                                            pal.btn_sec_hover
                                        } else {
                                            pal.btn_sec_bg
                                        },
                                    );
                                    ui.painter().text(
                                        br_r.center(),
                                        Align2::CENTER_CENTER,
                                        t.browse_btn,
                                        FontId::new(12.5, FontFamily::Name("InterBold".into())),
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
                                    ui.add_space(6.0);
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(format!(
                                                "{} {}",
                                                t.folder_auto_prefix, det
                                            ))
                                            .size(11.5)
                                            .color(pal.text_muted),
                                        )
                                        .wrap(),
                                    );
                                }
                            });

                        ui.add_space(12.0);

                        // Card 3: Launch Arguments (wrapping 2-row input so long flags NEVER cut off!)
                        egui::Frame::NONE
                            .fill(pal.card_bg)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::same(card_pad))
                            .show(ui, |ui| {
                                ui.set_min_width(card_inner_w);
                                ui.set_max_width(card_inner_w);
                                ui.label(
                                    egui::RichText::new(t.launch_title)
                                        .size(14.5)
                                        .color(pal.text_primary)
                                        .strong(),
                                );
                                ui.add_space(10.0);

                                egui::Frame::NONE
                                    .fill(pal.input_bg)
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(14, 10))
                                    .show(ui, |ui| {
                                        let args_w = (card_inner_w - 28.0).max(160.0);
                                        let edit_resp = ui.add(
                                            egui::TextEdit::multiline(&mut self.cfg.launch_args)
                                                .desired_rows(2)
                                                .desired_width(args_w)
                                                .frame(false)
                                                .text_color(pal.text_primary)
                                                .font(FontId::new(12.0, FontFamily::Monospace)),
                                        );
                                        if edit_resp.changed()
                                            && self.cfg.launch_args.contains(['\r', '\n'])
                                        {
                                            self.cfg.launch_args = self
                                                .cfg
                                                .launch_args
                                                .replace(['\r', '\n'], " ");
                                        }
                                    });

                                ui.add_space(8.0);
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(format_ram_hint(
                                            self.lang(),
                                            self.ram_gb,
                                        ))
                                        .size(12.0)
                                        .color(pal.text_muted),
                                    )
                                    .wrap(),
                                );
                                ui.add_space(10.0);

                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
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
                                            FontId::new(12.0, FontFamily::Name("InterBold".into())),
                                            pal.text_primary,
                                        );
                                        let (pr, presp) = ui.allocate_exact_size(
                                            vec2(g.size().x + 28.0, 32.0),
                                            Sense::click(),
                                        );
                                        if presp.hovered() {
                                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                        }
                                        ui.painter().rect_filled(
                                            pr,
                                            8.0,
                                            if presp.hovered() {
                                                pal.btn_sec_hover
                                            } else {
                                                pal.btn_sec_bg
                                            },
                                        );
                                        ui.painter().text(
                                            pr.center(),
                                            Align2::CENTER_CENTER,
                                            lbl,
                                            FontId::new(12.0, FontFamily::Name("InterBold".into())),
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

                                ui.add_space(8.0);
                                ui.collapsing(
                                    egui::RichText::new(t.acc_meaning)
                                        .size(12.0)
                                        .color(pal.text_secondary),
                                    |ui| {
                                        for line in [
                                            format!("-gc.buffer 2048 — {}", t.arg_gc),
                                            format!("-high — {}", t.arg_high),
                                            format!("-graphics.waves 0 — {}", t.arg_waves),
                                        ] {
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(line)
                                                        .size(11.5)
                                                        .color(pal.text_muted),
                                                )
                                                .wrap(),
                                            );
                                        }
                                    },
                                );
                                ui.collapsing(
                                    egui::RichText::new(t.acc_full_list)
                                        .size(12.0)
                                        .color(pal.text_secondary),
                                    |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(
                                                    "-window-mode exclusive -nolog -gc.buffer 2048 -high -malloc=system -graphics.waves 0 -effects.maxgibs 0 -force-d3d11",
                                                )
                                                .size(11.5)
                                                .monospace()
                                                .color(pal.text_muted),
                                            )
                                            .wrap(),
                                        );
                                    },
                                );
                            });

                        ui.add_space(8.0);
                    }
                }
            });

        // Pinned Bottom Action Bar (`Отмена` / `Сохранить`)
        let mut f_ui =
            ui.new_child(egui::UiBuilder::new().max_rect(footer_r.shrink2(vec2(36.0, 14.0))));
        f_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 12.0;

            let sv_g = ui.painter().layout_no_wrap(
                t.save_btn.to_string(),
                FontId::new(13.0, FontFamily::Name("InterBold".into())),
                pal.play_text,
            );
            let sv_w = (sv_g.size().x + 44.0).max(124.0);
            let (sv_r, sv_resp) = ui.allocate_exact_size(vec2(sv_w, 40.0), Sense::click());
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
                FontId::new(13.0, FontFamily::Name("InterBold".into())),
                pal.play_text,
            );
            if sv_resp.clicked() {
                self.save_settings();
            }

            let cn_g = ui.painter().layout_no_wrap(
                t.cancel_btn.to_string(),
                FontId::new(13.0, FontFamily::Name("InterBold".into())),
                pal.text_primary,
            );
            let cn_w = (cn_g.size().x + 40.0).max(110.0);
            let (cn_r, cn_resp) = ui.allocate_exact_size(vec2(cn_w, 40.0), Sense::click());
            if cn_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.painter().rect_filled(
                cn_r,
                10.0,
                if cn_resp.hovered() {
                    pal.btn_sec_hover
                } else {
                    pal.btn_sec_bg
                },
            );
            ui.painter().text(
                cn_r.center(),
                Align2::CENTER_CENTER,
                t.cancel_btn,
                FontId::new(13.0, FontFamily::Name("InterBold".into())),
                pal.text_primary,
            );
            if cn_resp.clicked() {
                self.cancel_settings();
            }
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
        self.refresh_icons_for_ppp(ctx);
        self.poll_events(ctx);

        let now = Instant::now();

        if now.duration_since(self.last_auto_slide) >= Duration::from_secs(7) {
            self.switch_slide(self.curr_slide + 1);
        }

        if now.duration_since(self.last_fact_tick) >= Duration::from_secs(10) {
            let n_facts = texts(self.lang()).facts.len();
            self.fact_idx = (self.fact_idx + 1) % n_facts;
            self.last_fact_tick = now;
        }

        if now.duration_since(self.last_server_poll) >= Duration::from_secs(12) {
            self.last_server_poll = now;
            spawn_servers_query(self.tx.clone(), ctx.clone());
        }

        if let Some(hide_at) = self.upd_banner_hide_at {
            if now >= hide_at {
                self.upd_banner_visible = false;
                self.upd_banner_hide_at = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }

        if let Some(until) = self.launching_until {
            if now >= until {
                self.launching_until = None;
                self.status_mode = StatusMode::Ready;
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }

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
                self.draw_wallpaper_layer(ui.painter(), screen_rect, &pal);

                if self.settings_open {
                    self.draw_settings_screen(ui, ctx, screen_rect, &pal);
                } else {
                    let sidebar_w = 68.0;
                    let sidebar_rect =
                        Rect::from_min_size(screen_rect.min, vec2(sidebar_w, screen_rect.height()));
                    self.draw_sidebar(ui, sidebar_rect, screen_rect, &pal);

                    let main_rect = Rect::from_min_max(
                        pos2(screen_rect.left() + sidebar_w, screen_rect.top()),
                        screen_rect.max,
                    );
                    let padded = main_rect.shrink2(vec2(38.0, 18.0));

                    let mut main_ui = ui.new_child(egui::UiBuilder::new().max_rect(padded));
                    main_ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        self.draw_top_bar(ui, ctx, screen_rect, &pal);

                        let bottom_total_h = 92.0 + 10.0 + 58.0 + 6.0;
                        let hero_h = 158.0;
                        let free_space =
                            (ui.available_height() - bottom_total_h - hero_h).max(16.0);

                        let top_gap = free_space * 0.5;
                        let (_, gap1_resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), top_gap),
                            Sense::click_and_drag(),
                        );
                        if gap1_resp.drag_started_by(egui::PointerButton::Primary) {
                            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                        }

                        self.draw_hero(ui, ctx, screen_rect, &pal);

                        let bot_gap = (ui.available_height() - bottom_total_h).max(8.0);
                        let (_, gap2_resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), bot_gap),
                            Sense::click_and_drag(),
                        );
                        if gap2_resp.drag_started_by(egui::PointerButton::Primary) {
                            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                        }

                        self.draw_bottom_cards(ui, screen_rect, &pal);
                    });
                }
            });

        self.draw_toast(ctx, screen_rect, &pal);
        self.draw_intro_splash(ctx, screen_rect);
    }
}
