use egui::{pos2, Color32, ColorImage, Painter, Pos2, Rect, Shape, Stroke};

/// Fast separable 3-pass box blur (approximates true Gaussian blur) on RGBA image.
pub fn blur_rgba(img: &mut [u8], w: usize, h: usize, radius: usize) {
    if radius == 0 || w == 0 || h == 0 {
        return;
    }
    let mut tmp = img.to_vec();
    let r = radius as isize;
    let diam = (2 * radius + 1) as u32;

    for _ in 0..3 {
        // Horizontal pass: img -> tmp
        for y in 0..h {
            let row = y * w;
            let mut sr = 0u32;
            let mut sg = 0u32;
            let mut sb = 0u32;
            let mut sa = 0u32;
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

        // Vertical pass: tmp -> img
        for x in 0..w {
            let mut sr = 0u32;
            let mut sg = 0u32;
            let mut sb = 0u32;
            let mut sa = 0u32;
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

/// Creates a downsampled + Gaussian-blurred copy of a wallpaper ColorImage for real frosted glass!
pub fn make_frosted_wallpaper(src: &ColorImage) -> ColorImage {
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
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            let mut cnt = 0u32;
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

    blur_rgba(&mut raw, dw, dh, 7); // 7px at 1/4 scale = ~28px full-screen Gaussian blur!
    ColorImage::from_rgba_unmultiplied([dw, dh], &raw)
}

fn cubic_pt(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let b0 = u * u * u;
    let b1 = 3.0 * u * u * t;
    let b2 = 3.0 * u * t * t;
    let b3 = t * t * t;
    (
        b0 * p0.0 + b1 * p1.0 + b2 * p2.0 + b3 * p3.0,
        b0 * p0.1 + b1 * p1.1 + b2 * p2.1 + b3 * p3.1,
    )
}

/// Rasterizes a closed polygon with 4x4 supersampling into a white-RGB alpha ColorImage.
fn rasterize_polygons_ssaa(
    w: usize,
    h: usize,
    pad: usize,
    vb_w: f32,
    vb_h: f32,
    polys: &[Vec<(f32, f32)>],
    cutout_circles: &[(f32, f32, f32)],
) -> ColorImage {
    let total_w = w + pad * 2;
    let total_h = h + pad * 2;
    let mut raw = vec![0u8; total_w * total_h * 4];
    let inner_w = w as f32;
    let inner_h = h as f32;

    let point_in_poly = |px: f32, py: f32, poly: &[(f32, f32)]| -> bool {
        let mut inside = false;
        let n = poly.len();
        if n < 3 {
            return false;
        }
        let mut j = n - 1;
        for i in 0..n {
            let (xi, yi) = poly[i];
            let (xj, yj) = poly[j];
            if ((yi > py) != (yj > py))
                && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-9) + xi)
            {
                inside = !inside;
            }
            j = i;
        }
        inside
    };

    for y in 0..h {
        for x in 0..w {
            let mut hits = 0u32;
            for sy in 0..4 {
                let vy = ((y as f32 + (sy as f32 + 0.5) * 0.25) / inner_h) * vb_h;
                for sx in 0..4 {
                    let vx = ((x as f32 + (sx as f32 + 0.5) * 0.25) / inner_w) * vb_w;
                    let mut covered = false;
                    for poly in polys {
                        if point_in_poly(vx, vy, poly) {
                            covered = !covered; // even-odd rule
                        }
                    }
                    if covered {
                        for &(cx, cy, cr) in cutout_circles {
                            let dx = vx - cx;
                            let dy = vy - cy;
                            if dx * dx + dy * dy <= cr * cr {
                                covered = false;
                                break;
                            }
                        }
                    }
                    if covered {
                        hits += 1;
                    }
                }
            }
            if hits > 0 {
                let p = ((y + pad) * total_w + (x + pad)) * 4;
                raw[p] = 255;
                raw[p + 1] = 255;
                raw[p + 2] = 255;
                raw[p + 3] = ((hits * 255) / 16) as u8;
            }
        }
    }

    ColorImage::from_rgba_unmultiplied([total_w, total_h], &raw)
}

/// Generates (sharp_ghost, blurred_glow_ghost) from the exact SVG path in the user's intro!
pub fn generate_intro_ghost_textures() -> (ColorImage, ColorImage) {
    // Exact SVG path:
    // M0 42 C0 17 20 0 49 0 C80 0 100 17 100 42 V82 C100 93 95 98.5 88 102
    // C83 104.4 79 104.4 75 104.4 C69 104.4 65 104 61 103 C57 102 54.5 101.3 51.5 101.3
    // C45 101.3 40.8 105 40.6 111 V115 C40.5 117.5 39.5 119 38 120 H34.6 C14 118 0 107 0 91 Z
    let mut poly = Vec::new();
    let push_cubic = |poly: &mut Vec<(f32, f32)>, p0, p1, p2, p3, steps: usize| {
        for i in 1..=steps {
            poly.push(cubic_pt(p0, p1, p2, p3, i as f32 / steps as f32));
        }
    };

    poly.push((0.0, 42.0));
    push_cubic(&mut poly, (0.0, 42.0), (0.0, 17.0), (20.0, 0.0), (49.0, 0.0), 24);
    push_cubic(&mut poly, (49.0, 0.0), (80.0, 0.0), (100.0, 17.0), (100.0, 42.0), 24);
    poly.push((100.0, 82.0));
    push_cubic(&mut poly, (100.0, 82.0), (100.0, 93.0), (95.0, 98.5), (88.0, 102.0), 14);
    push_cubic(&mut poly, (88.0, 102.0), (83.0, 104.4), (79.0, 104.4), (75.0, 104.4), 10);
    push_cubic(&mut poly, (75.0, 104.4), (69.0, 104.4), (65.0, 104.0), (61.0, 103.0), 10);
    push_cubic(&mut poly, (61.0, 103.0), (57.0, 102.0), (54.5, 101.3), (51.5, 101.3), 10);
    push_cubic(&mut poly, (51.5, 101.3), (45.0, 101.3), (40.8, 105.0), (40.6, 111.0), 14);
    poly.push((40.6, 115.0));
    push_cubic(&mut poly, (40.6, 115.0), (40.5, 117.5), (39.5, 119.0), (38.0, 120.0), 8);
    poly.push((34.6, 120.0));
    push_cubic(&mut poly, (34.6, 120.0), (14.0, 118.0), (0.0, 107.0), (0.0, 91.0), 20);

    let eyes = [(32.0, 43.0, 13.5), (68.0, 43.0, 13.5)];
    let pad = 42; // generous padding so 24px Gaussian glow never clips!
    let sharp = rasterize_polygons_ssaa(200, 240, pad, 100.0, 120.0, &[poly], &eyes);

    let bw = sharp.size[0];
    let bh = sharp.size[1];
    let mut raw = Vec::with_capacity(bw * bh * 4);
    for px in &sharp.pixels {
        raw.extend_from_slice(&[255, 255, 255, px.a()]);
    }
    blur_rgba(&mut raw, bw, bh, 18);
    // Keep RGB=255 in blurred mask so tinting is pure white
    for chunk in raw.chunks_exact_mut(4) {
        chunk[0] = 255;
        chunk[1] = 255;
        chunk[2] = 255;
    }
    let blurred = ColorImage::from_rgba_unmultiplied([bw, bh], &raw);
    (sharp, blurred)
}

/// Generates crisp 64x64 SSAA icon textures matching the SVG icons in index.html!
pub fn generate_sidebar_icons() -> (ColorImage, ColorImage, ColorImage, ColorImage, ColorImage) {
    // 1. Shopping Cart (viewBox 0 0 24 24)
    let cart_body = vec![
        (1.0, 2.5),
        (5.1, 2.5),
        (6.0, 4.5),
        (20.6, 4.5),
        (17.1, 11.5),
        (8.4, 11.5),
        (7.3, 13.6),
        (19.0, 13.6),
        (19.0, 15.6),
        (6.2, 15.6),
        (5.4, 13.8),
        (6.7, 11.3),
        (3.4, 4.5),
        (1.0, 4.5),
    ];
    let mut wheel1 = Vec::new();
    let mut wheel2 = Vec::new();
    for i in 0..16 {
        let a = (i as f32 / 16.0) * std::f32::consts::TAU;
        wheel1.push((7.2 + a.cos() * 1.9, 19.5 + a.sin() * 1.9));
        wheel2.push((17.0 + a.cos() * 1.9, 19.5 + a.sin() * 1.9));
    }
    let cart_ci = rasterize_polygons_ssaa(64, 64, 2, 24.0, 24.0, &[cart_body, wheel1, wheel2], &[]);

    // 2. Telegram circle + paper plane cutout (viewBox 0 0 24 24)
    let mut tg_circle = Vec::new();
    for i in 0..48 {
        let a = (i as f32 / 48.0) * std::f32::consts::TAU;
        tg_circle.push((12.0 + a.cos() * 11.2, 12.0 + a.sin() * 11.2));
    }
    let tg_plane = vec![
        (17.4, 7.3),
        (15.3, 17.2),
        (11.6, 14.5),
        (9.6, 16.2),
        (9.3, 13.3),
        (14.8, 8.9),
        (8.2, 12.7),
        (5.3, 11.7),
    ];
    let tg_ci = rasterize_polygons_ssaa(64, 64, 2, 24.0, 24.0, &[tg_circle, tg_plane], &[]);

    // 3. VK rounded square + VK monogram cutout (viewBox 0 0 24 24)
    let mut vk_sq = Vec::new();
    for &(cx, cy, a0) in &[
        (17.5f32, 6.5f32, -std::f32::consts::FRAC_PI_2),
        (17.5, 17.5, 0.0),
        (6.5, 17.5, std::f32::consts::FRAC_PI_2),
        (6.5, 6.5, std::f32::consts::PI),
    ] {
        for i in 0..=8 {
            let a = a0 + (i as f32 / 8.0) * std::f32::consts::FRAC_PI_2;
            vk_sq.push((cx + a.cos() * 4.5, cy + a.sin() * 4.5));
        }
    }
    let vk_letter = vec![
        (5.4, 8.2),
        (7.5, 8.2),
        (9.8, 12.6),
        (10.8, 12.6),
        (10.8, 8.2),
        (13.1, 8.2),
        (13.1, 11.8),
        (16.1, 8.2),
        (18.5, 8.2),
        (15.3, 12.0),
        (18.8, 16.2),
        (16.2, 16.2),
        (13.1, 12.7),
        (13.1, 16.2),
        (10.4, 16.2),
        (7.4, 13.4),
    ];
    let vk_ci = rasterize_polygons_ssaa(64, 64, 2, 24.0, 24.0, &[vk_sq, vk_letter], &[]);

    // 4. Discord controller silhouette with eyes cut out (viewBox 0 0 24 24)
    let mut dc_body = Vec::new();
    let push_c = |poly: &mut Vec<(f32, f32)>, p0, p1, p2, p3| {
        for i in 1..=10 {
            poly.push(cubic_pt(p0, p1, p2, p3, i as f32 / 10.0));
        }
    };
    dc_body.push((4.2, 5.2));
    push_c(&mut dc_body, (4.2, 5.2), (7.0, 3.8), (8.8, 3.6), (9.6, 3.6));
    dc_body.push((10.2, 4.8));
    push_c(&mut dc_body, (10.2, 4.8), (11.4, 4.6), (12.6, 4.6), (13.8, 4.8));
    dc_body.push((14.4, 3.6));
    push_c(&mut dc_body, (14.4, 3.6), (15.2, 3.6), (17.0, 3.8), (19.8, 5.2));
    push_c(&mut dc_body, (19.8, 5.2), (22.2, 9.2), (22.8, 13.6), (22.2, 17.8));
    push_c(&mut dc_body, (22.2, 17.8), (20.2, 19.6), (18.0, 20.5), (16.4, 20.8));
    dc_body.push((15.3, 18.9));
    push_c(&mut dc_body, (15.3, 18.9), (13.4, 19.5), (10.6, 19.5), (8.7, 18.9));
    dc_body.push((7.6, 20.8));
    push_c(&mut dc_body, (7.6, 20.8), (6.0, 20.5), (3.8, 19.6), (1.8, 17.8));
    push_c(&mut dc_body, (1.8, 17.8), (1.2, 13.6), (1.8, 9.2), (4.2, 5.2));
    let dc_eyes = [(8.6, 12.8, 2.05), (15.4, 12.8, 2.05)];
    let dc_ci = rasterize_polygons_ssaa(64, 64, 2, 24.0, 24.0, &[dc_body], &dc_eyes);

    // 5. Crisp Gear icon (8 teeth + outer ring + inner hole, viewBox 0 0 24 24)
    let mut gear_outer = Vec::new();
    for i in 0..8 {
        let base_a = (i as f32 / 8.0) * std::f32::consts::TAU;
        let step = std::f32::consts::TAU / 32.0;
        let pts = [
            (base_a - step * 1.5, 8.1),
            (base_a - step * 0.9, 10.4),
            (base_a + step * 0.9, 10.4),
            (base_a + step * 1.5, 8.1),
        ];
        for (a, r) in pts {
            gear_outer.push((12.0 + a.cos() * r, 12.0 + a.sin() * r));
        }
    }
    let gear_ci = rasterize_polygons_ssaa(64, 64, 2, 24.0, 24.0, &[gear_outer], &[(12.0, 12.0, 3.8)]);

    (cart_ci, tg_ci, vk_ci, dc_ci, gear_ci)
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
