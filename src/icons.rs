use egui::{pos2, Color32, ColorImage, Painter, Pos2, Rect, Shape, Stroke};

// Exact pure vector SVG strings for 100% crisp DPI-aware rendering via resvg!
pub const SVG_SIDEBAR_GHOST: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-10 0 120 120"><defs><mask id="eyes"><rect x="-10" y="0" width="120" height="120" fill="#fff"/><circle cx="32" cy="43" r="13.5" fill="#000"/><circle cx="68" cy="43" r="13.5" fill="#000"/></mask></defs><path fill="#ffffff" mask="url(#eyes)" d="M0 42C0 17 20 0 49 0C80 0 100 17 100 42V82C100 93 95 98.5 88 102C83 104.4 79 104.4 75 104.4C69 104.4 65 104 61 103C57 102 54.5 101.3 51.5 101.3C45 101.3 40.8 105 40.6 111V115C40.5 117.5 39.5 119 38 120H34.6C14 118 0 107 0 91Z"/></svg>"##;

pub const SVG_CART: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M7 18c-1.1 0-1.99.9-1.99 2S5.9 22 7 22s2-.9 2-2-.9-2-2-2zM1 2v2h2l3.6 7.59-1.35 2.45c-.16.28-.25.61-.25.96 0 1.1.9 2 2 2h12v-2H7.42c-.14 0-.25-.11-.25-.25l.03-.12.9-1.63h7.45c.75 0 1.41-.41 1.75-1.03l3.58-6.49A1.003 1.003 0 0020 4H5.21l-.94-2H1zm16 16c-1.1 0-1.99.9-1.99 2s.89 2 1.99 2 2-.9 2-2-.9-2-2-2z"/></svg>"##;

pub const SVG_TELEGRAM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M11.944 0A12 12 0 0 0 0 12a12 12 0 0 0 12 12 12 12 0 0 0 12-12A12 12 0 0 0 12 0a12 12 0 0 0-.056 0zm4.962 7.224c.1-.002.321.023.465.14a.506.506 0 0 1 .171.325c.016.093.036.306.02.472-.18 1.898-.962 6.502-1.36 8.627-.168.9-.499 1.201-.82 1.23-.696.065-1.225-.46-1.9-.902-1.056-.693-1.653-1.124-2.678-1.8-1.185-.78-.417-1.21.258-1.91.177-.184 3.247-2.977 3.307-3.23.007-.032.014-.15-.056-.212s-.174-.041-.249-.024c-.106.024-1.793 1.14-5.061 3.345-.48.33-.913.49-1.302.48-.428-.008-1.252-.241-1.865-.44-.752-.245-1.349-.374-1.297-.789.027-.216.325-.437.893-.663 3.498-1.524 5.83-2.529 6.998-3.014 3.332-1.386 4.025-1.627 4.476-1.635z"/></svg>"##;

pub const SVG_VK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M15.07 2H8.93C3.33 2 2 3.33 2 8.93v6.14C2 20.67 3.33 22 8.93 22h6.14c5.6 0 6.93-1.33 6.93-6.93V8.93C22 3.33 20.67 2 15.07 2zm3.08 14.27h-1.46c-.55 0-.72-.44-1.71-1.44-.86-.83-1.24-.94-1.45-.94-.3 0-.38.08-.38.49v1.31c0 .35-.11.56-1.04.56-1.54 0-3.25-.93-4.45-2.67-1.81-2.54-2.3-4.45-2.3-4.84 0-.21.08-.41.49-.41h1.46c.37 0 .51.17.65.56.71 2.06 1.91 3.86 2.4 3.86.19 0 .27-.08.27-.55v-2.14c-.06-.99-.58-1.07-.58-1.42 0-.17.14-.34.37-.34h2.29c.31 0 .42.16.42.53v2.89c0 .31.14.42.23.42.19 0 .34-.11.68-.45 1.05-1.18 1.8-2.99 1.8-2.99.1-.21.27-.41.64-.41h1.46c.44 0 .53.22.44.53-.18.84-1.95 3.34-1.95 3.34-.16.25-.22.37 0 .65.15.21.66.65 1 1.04.62.71 1.1 1.3 1.23 1.71.13.41-.07.62-.49.62z"/></svg>"##;

pub const SVG_DISCORD: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028c.462-.63.874-1.295 1.226-1.994.021-.041.001-.09-.041-.106a13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.928 1.793 8.18 1.793 12.062 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.892.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.028zM8.02 15.33c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.956-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.956 2.418-2.157 2.418zm7.975 0c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.955-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.946 2.418-2.157 2.418z"/></svg>"##;

pub const SVG_GEAR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="none" stroke="#ffffff" stroke-width="1.95" stroke-linecap="round" stroke-linejoin="round" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z"/><circle cx="12" cy="12" r="3" fill="none" stroke="#ffffff" stroke-width="1.95"/></svg>"##;

pub const SVG_INTRO_GHOST: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 120"><defs><mask id="eyes"><rect width="100" height="120" fill="#fff"/><circle cx="32" cy="43" r="13.5" fill="#000"/><circle cx="68" cy="43" r="13.5" fill="#000"/></mask></defs><path fill="#ffffff" mask="url(#eyes)" d="M0 42C0 17 20 0 49 0C80 0 100 17 100 42V82C100 93 95 98.5 88 102C83 104.4 79 104.4 75 104.4C69 104.4 65 104 61 103C57 102 54.5 101.3 51.5 101.3C45 101.3 40.8 105 40.6 111V115C40.5 117.5 39.5 119 38 120H34.6C14 118 0 107 0 91Z"/></svg>"##;

/// Renders an SVG string at exact pixel size `(px_w, px_h)` into a crisp pure-white alpha ColorImage.
pub fn rasterize_svg_exact(svg_str: &str, px_w: u32, px_h: u32) -> ColorImage {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(svg_str, &opt).expect("valid embedded SVG");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(px_w.max(1), px_h.max(1)).expect("pixmap");
    let ts = tree.size();
    let sx = px_w as f32 / ts.width();
    let sy = px_h as f32 / ts.height();
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(sx, sy),
        &mut pixmap.as_mut(),
    );

    let data = pixmap.data();
    let mut unmult = Vec::with_capacity(data.len());
    for chunk in data.chunks_exact(4) {
        let a = chunk[3];
        if a == 0 {
            unmult.extend_from_slice(&[0, 0, 0, 0]);
        } else {
            unmult.extend_from_slice(&[255, 255, 255, a]);
        }
    }
    ColorImage::from_rgba_unmultiplied([px_w as usize, px_h as usize], &unmult)
}

/// Fast separable 3-pass box blur on RGBA image.
pub fn blur_rgba(img: &mut [u8], w: usize, h: usize, radius: usize) {
    if radius == 0 || w == 0 || h == 0 {
        return;
    }
    let mut tmp = img.to_vec();
    let r = radius as isize;
    let diam = (2 * radius + 1) as u32;

    for _ in 0..3 {
        for y in 0..h {
            let row = y * w;
            let (mut sr, mut sg, mut sb, mut sa) = (0u32, 0u32, 0u32, 0u32);
            for ix in -r..=r {
                let cx = ix.clamp(0, (w - 1) as isize) as usize;
                let p = (row + cx) * 4;
                sr += img[p] as u32;
                sg += img[p + 1] as u32;
                sb += img[p + 2] as u32;
                sa += img[p + 3] as u32;
            }
            for x in 0..w {
                let out_p = (row + x) * 4;
                tmp[out_p] = (sr / diam) as u8;
                tmp[out_p + 1] = (sg / diam) as u8;
                tmp[out_p + 2] = (sb / diam) as u8;
                tmp[out_p + 3] = (sa / diam) as u8;

                let left_x = (x as isize - r).clamp(0, (w - 1) as isize) as usize;
                let right_x = (x as isize + r + 1).clamp(0, (w - 1) as isize) as usize;
                let lp = (row + left_x) * 4;
                let rp = (row + right_x) * 4;
                sr = sr + img[rp] as u32 - img[lp] as u32;
                sg = sg + img[rp + 1] as u32 - img[lp + 1] as u32;
                sb = sb + img[rp + 2] as u32 - img[lp + 2] as u32;
                sa = sa + img[rp + 3] as u32 - img[lp + 3] as u32;
            }
        }

        for x in 0..w {
            let (mut sr, mut sg, mut sb, mut sa) = (0u32, 0u32, 0u32, 0u32);
            for iy in -r..=r {
                let cy = iy.clamp(0, (h - 1) as isize) as usize;
                let p = (cy * w + x) * 4;
                sr += tmp[p] as u32;
                sg += tmp[p + 1] as u32;
                sb += tmp[p + 2] as u32;
                sa += tmp[p + 3] as u32;
            }
            for y in 0..h {
                let out_p = (y * w + x) * 4;
                img[out_p] = (sr / diam) as u8;
                img[out_p + 1] = (sg / diam) as u8;
                img[out_p + 2] = (sb / diam) as u8;
                img[out_p + 3] = (sa / diam) as u8;

                let top_y = (y as isize - r).clamp(0, (h - 1) as isize) as usize;
                let bot_y = (y as isize + r + 1).clamp(0, (h - 1) as isize) as usize;
                let tp = (top_y * w + x) * 4;
                let bp = (bot_y * w + x) * 4;
                sr = sr + tmp[bp] as u32 - tmp[tp] as u32;
                sg = sg + tmp[bp + 1] as u32 - tmp[tp + 1] as u32;
                sb = sb + tmp[bp + 2] as u32 - tmp[tp + 2] as u32;
                sa = sa + tmp[bp + 3] as u32 - tmp[tp + 3] as u32;
            }
        }
    }
}

/// True separable 1D Gaussian blur on a floating-point alpha channel `alpha[w * h]`.
fn gaussian_blur_alpha(src: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    if sigma <= 0.1 {
        return src.to_vec();
    }
    let radius = (sigma * 3.0).ceil() as isize;
    let mut kernel = Vec::with_capacity((2 * radius + 1) as usize);
    let mut sum = 0.0f32;
    for k in -radius..=radius {
        let v = (-(k as f32 * k as f32) / (2.0 * sigma * sigma)).exp();
        kernel.push(v);
        sum += v;
    }
    for v in &mut kernel {
        *v /= sum;
    }

    let mut tmp = vec![0.0f32; w * h];
    let mut out = vec![0.0f32; w * h];

    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut acc = 0.0f32;
            for (ki, k) in (-radius..=radius).enumerate() {
                let cx = (x as isize + k).clamp(0, (w - 1) as isize) as usize;
                acc += src[row + cx] * kernel[ki];
            }
            tmp[row + x] = acc;
        }
    }

    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut acc = 0.0f32;
            for (ki, k) in (-radius..=radius).enumerate() {
                let cy = (y as isize + k).clamp(0, (h - 1) as isize) as usize;
                acc += tmp[cy * w + x] * kernel[ki];
            }
            out[row + x] = acc;
        }
    }

    out
}

/// Generates 3 exact-aligned textures for the Intro Ghost (all sharing identical `380x420` canvas):
/// 1. `sharp`: crisp pure `#FFFFFF` SVG ghost (`200x240` inside `380x420` padded canvas)
/// 2. `appear_blur`: CSS `filter: blur(14px)` for the `0.1s..1.0s` blur-to-sharp entrance
/// 3. `glow_halo`: calibrated CSS `drop-shadow(0 0 10px .9) drop-shadow(0 0 40px .55)` in sRGB space
///    so the ghost stays 100% solid `#FFFFFF` while the dark eyes keep deep charcoal centers (`~#464648`)
///    with a soft luminous inner/outer rim — matching the reference screenshot 1:1!
pub fn generate_intro_ghost_textures() -> (ColorImage, ColorImage, ColorImage) {
    let body_w = 200usize;
    let body_h = 240usize; // 100:120 aspect
    let pad = 90usize; // 90px padding on all sides so wide Gaussian aura never clips
    let total_w = body_w + pad * 2;
    let total_h = body_h + pad * 2;

    let body_ci = rasterize_svg_exact(SVG_INTRO_GHOST, body_w as u32, body_h as u32);
    let mut base_alpha = vec![0.0f32; total_w * total_h];
    for y in 0..body_h {
        for x in 0..body_w {
            let a = body_ci.pixels[y * body_w + x].a() as f32 / 255.0;
            base_alpha[(y + pad) * total_w + (x + pad)] = a;
        }
    }

    let alpha_to_white_ci = |alpha_buf: &[f32]| -> ColorImage {
        let mut rgba = Vec::with_capacity(total_w * total_h * 4);
        for &a in alpha_buf {
            let a8 = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
            if a8 == 0 {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                rgba.extend_from_slice(&[255, 255, 255, a8]);
            }
        }
        ColorImage::from_rgba_unmultiplied([total_w, total_h], &rgba)
    };

    let sharp_ci = alpha_to_white_ci(&base_alpha);

    let appear_alpha = gaussian_blur_alpha(&base_alpha, total_w, total_h, 10.5);
    let appear_blur_ci = alpha_to_white_ci(&appear_alpha);

    let shadow1 = gaussian_blur_alpha(&base_alpha, total_w, total_h, 5.2);
    let shadow2 = gaussian_blur_alpha(&base_alpha, total_w, total_h, 24.0);
    let mut halo_alpha = vec![0.0f32; total_w * total_h];
    for i in 0..(total_w * total_h) {
        let s1 = shadow1[i] * 0.82;
        let s2 = shadow2[i] * 0.28;
        let combined = s1 + s2 * (1.0 - s1);
        halo_alpha[i] = combined.clamp(0.0, 1.0);
    }
    let glow_halo_ci = alpha_to_white_ci(&halo_alpha);

    (sharp_ci, appear_blur_ci, glow_halo_ci)
}

/// Creates pre-composited dark & light Gaussian-blurred frosted glass textures `(dark_frosted, light_frosted)`
/// so frosted UI blocks render in a SINGLE anti-aliased pass with ZERO glowing border/fringe!
pub fn make_frosted_wallpapers(src: &ColorImage) -> (ColorImage, ColorImage) {
    let sw = src.size[0];
    let sh = src.size[1];
    let dw = (sw / 4).max(64);
    let dh = (sh / 4).max(64);
    let mut raw = vec![0u8; dw * dh * 4];

    for dy in 0..dh {
        let sy0 = dy * sh / dh;
        let sy1 = ((dy + 1) * sh / dh).max(sy0 + 1).min(sh);
        for dx in 0..dw {
            let sx0 = dx * sw / dw;
            let sx1 = ((dx + 1) * sw / dw).max(sx0 + 1).min(sw);
            let (mut r, mut g, mut b, mut cnt) = (0u32, 0u32, 0u32, 0u32);
            for sy in sy0..sy1 {
                for sx in sx0..sx1 {
                    let c = src.pixels[sy * sw + sx];
                    r += c.r() as u32;
                    g += c.g() as u32;
                    b += c.b() as u32;
                    cnt += 1;
                }
            }
            let p = (dy * dw + dx) * 4;
            raw[p] = (r / cnt) as u8;
            raw[p + 1] = (g / cnt) as u8;
            raw[p + 2] = (b / cnt) as u8;
            raw[p + 3] = 255;
        }
    }

    blur_rgba(&mut raw, dw, dh, 8);

    // Pre-composite smoky dark glass (rgba(10, 10, 12, 0.72) over blurred wallpaper)
    // and clean light glass (rgba(255, 255, 255, 0.80) over blurred wallpaper)
    let mut dark_raw = vec![0u8; dw * dh * 4];
    let mut light_raw = vec![0u8; dw * dh * 4];
    for i in 0..(dw * dh) {
        let p = i * 4;
        let r = raw[p] as f32;
        let g = raw[p + 1] as f32;
        let b = raw[p + 2] as f32;

        // Dark smoky glass (matches sidebar & facts block across both dark and bright wallpapers)
        dark_raw[p] = (r * 0.26 + 10.0 * 0.74).round().clamp(0.0, 255.0) as u8;
        dark_raw[p + 1] = (g * 0.26 + 10.0 * 0.74).round().clamp(0.0, 255.0) as u8;
        dark_raw[p + 2] = (b * 0.26 + 11.0 * 0.74).round().clamp(0.0, 255.0) as u8;
        dark_raw[p + 3] = 255;

        // Light frosted glass
        light_raw[p] = (r * 0.20 + 255.0 * 0.80).round().clamp(0.0, 255.0) as u8;
        light_raw[p + 1] = (g * 0.20 + 255.0 * 0.80).round().clamp(0.0, 255.0) as u8;
        light_raw[p + 2] = (b * 0.20 + 255.0 * 0.80).round().clamp(0.0, 255.0) as u8;
        light_raw[p + 3] = 255;
    }

    (
        ColorImage::from_rgba_unmultiplied([dw, dh], &dark_raw),
        ColorImage::from_rgba_unmultiplied([dw, dh], &light_raw),
    )
}

pub fn draw_play_triangle(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.5;
    let p1 = pos2(center.x - r * 0.52, center.y - r * 0.74);
    let p2 = pos2(center.x + r * 0.80, center.y);
    let p3 = pos2(center.x - r * 0.52, center.y + r * 0.74);
    painter.add(Shape::convex_polygon(vec![p1, p2, p3], color, Stroke::NONE));
    let stroke = Stroke::new(size * 0.24, color);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
    painter.line_segment([p3, p1], stroke);
    for p in [p1, p2, p3] {
        painter.circle_filled(p, size * 0.12, color);
    }
}

pub fn draw_chevron_left(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.7_f32, color);
    let p1 = pos2(center.x + s * 0.25, center.y - s * 0.5);
    let p2 = pos2(center.x - s * 0.25, center.y);
    let p3 = pos2(center.x + s * 0.25, center.y + s * 0.5);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}

pub fn draw_chevron_right(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.7_f32, color);
    let p1 = pos2(center.x - s * 0.25, center.y - s * 0.5);
    let p2 = pos2(center.x + s * 0.25, center.y);
    let p3 = pos2(center.x - s * 0.25, center.y + s * 0.5);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}

pub fn draw_arrow_left(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.75_f32, color);
    let left = pos2(center.x - s * 0.45, center.y);
    let right = pos2(center.x + s * 0.45, center.y);
    painter.line_segment([left, right], stroke);
    painter.line_segment([left, pos2(center.x - s * 0.08, center.y - s * 0.36)], stroke);
    painter.line_segment([left, pos2(center.x - s * 0.08, center.y + s * 0.36)], stroke);
}

pub fn draw_minimize(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    painter.line_segment(
        [
            pos2(center.x - s * 0.45, center.y),
            pos2(center.x + s * 0.45, center.y),
        ],
        Stroke::new(1.7_f32, color),
    );
}

pub fn draw_maximize(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let rect = Rect::from_center_size(center, egui::vec2(s * 0.82, s * 0.82));
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(1.6_f32, color),
        egui::StrokeKind::Inside,
    );
}

pub fn draw_close(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let d = s * 0.4;
    let stroke = Stroke::new(1.7_f32, color);
    painter.line_segment(
        [
            pos2(center.x - d, center.y - d),
            pos2(center.x + d, center.y + d),
        ],
        stroke,
    );
    painter.line_segment(
        [
            pos2(center.x + d, center.y - d),
            pos2(center.x - d, center.y + d),
        ],
        stroke,
    );
}

pub fn draw_checkmark(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.9_f32, color);
    let p1 = pos2(center.x - s * 0.42, center.y + s * 0.02);
    let p2 = pos2(center.x - s * 0.10, center.y + s * 0.34);
    let p3 = pos2(center.x + s * 0.45, center.y - s * 0.32);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}
