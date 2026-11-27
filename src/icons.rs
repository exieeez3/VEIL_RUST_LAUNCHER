use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke};

/// Draws the VEIL ghost silhouette with eyes cut out (for Intro Splash & Sidebar).
pub fn draw_ghost_logo(
    painter: &Painter,
    rect: Rect,
    fill: Color32,
    eye_cutout: Color32,
    glow_alpha: f32,
) {
    let sx = rect.width() / 100.0;
    let sy = rect.height() / 120.0;
    let map = |x: f32, y: f32| -> Pos2 { pos2(rect.min.x + x * sx, rect.min.y + y * sy) };

    // Smooth polygon approximation of the SVG ghost silhouette (viewBox 0 0 100 120)
    let mut pts = Vec::with_capacity(64);
    // Top dome: from (0, 44) around top to (100, 44)
    for i in 0..=20 {
        let t = std::f32::consts::PI * (1.0 - (i as f32 / 20.0));
        let x = 50.0 + 50.0 * t.cos();
        let y = 44.0 - 44.0 * t.sin();
        pts.push(map(x, y));
    }
    // Right side down to rounded bottom-right tail
    pts.push(map(100.0, 82.0));
    pts.push(map(98.5, 91.0));
    pts.push(map(94.0, 98.0));
    pts.push(map(88.0, 102.0));
    pts.push(map(81.0, 104.2));
    pts.push(map(74.0, 104.4));
    pts.push(map(66.0, 103.6));
    pts.push(map(58.0, 102.0));
    pts.push(map(51.5, 101.3));
    pts.push(map(46.0, 102.5));
    pts.push(map(42.0, 106.0));
    pts.push(map(40.6, 111.0));
    pts.push(map(40.4, 116.0));
    pts.push(map(38.0, 119.8));
    pts.push(map(34.6, 119.8));
    pts.push(map(24.0, 117.2));
    pts.push(map(14.0, 112.0));
    pts.push(map(6.0, 104.0));
    pts.push(map(1.5, 96.5));
    pts.push(map(0.0, 89.0));

    if glow_alpha > 0.01 {
        let cx = rect.center();
        for (r_mul, a_mul) in [(0.95, 0.16), (0.72, 0.28), (0.52, 0.42)] {
            let a = (glow_alpha * a_mul * 255.0).clamp(0.0, 255.0) as u8;
            let c = Color32::from_rgba_unmultiplied(255, 255, 255, a);
            painter.circle_filled(cx, rect.width() * r_mul, c);
        }
    }

    painter.add(Shape::convex_polygon(pts[0..22].to_vec(), fill, Stroke::NONE));
    // Fill lower body cleanly using fan from center (50, 68) since bottom notch is concave
    let pivot = map(50.0, 65.0);
    for w in pts.windows(2) {
        painter.add(Shape::convex_polygon(
            vec![pivot, w[0], w[1]],
            fill,
            Stroke::NONE,
        ));
    }
    painter.add(Shape::convex_polygon(
        vec![pivot, *pts.last().unwrap(), pts[0]],
        fill,
        Stroke::NONE,
    ));

    // Eyes
    let eye_r = 13.2 * sx.min(sy);
    painter.circle_filled(map(32.0, 43.0), eye_r, eye_cutout);
    painter.circle_filled(map(68.0, 43.0), eye_r, eye_cutout);
}

pub fn draw_play_triangle(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.5;
    let p1 = pos2(center.x - r * 0.55, center.y - r * 0.78);
    let p2 = pos2(center.x + r * 0.82, center.y);
    let p3 = pos2(center.x - r * 0.55, center.y + r * 0.78);
    painter.add(Shape::convex_polygon(vec![p1, p2, p3], color, Stroke::NONE));
    // Rounded stroke joins to give soft non-sharp corners as requested
    let stroke = Stroke::new(size * 0.22, color);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
    painter.line_segment([p3, p1], stroke);
    for p in [p1, p2, p3] {
        painter.circle_filled(p, size * 0.11, color);
    }
}

pub fn draw_chevron_left(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    let p1 = pos2(center.x + s * 0.25, center.y - s * 0.5);
    let p2 = pos2(center.x - s * 0.25, center.y);
    let p3 = pos2(center.x + s * 0.25, center.y + s * 0.5);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}

pub fn draw_chevron_right(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    let p1 = pos2(center.x - s * 0.25, center.y - s * 0.5);
    let p2 = pos2(center.x + s * 0.25, center.y);
    let p3 = pos2(center.x - s * 0.25, center.y + s * 0.5);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}

pub fn draw_minimize(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    painter.line_segment(
        [pos2(center.x - s * 0.45, center.y), pos2(center.x + s * 0.45, center.y)],
        Stroke::new(1.7, color),
    );
}

pub fn draw_maximize(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let rect = Rect::from_center_size(center, vec2(s * 0.82, s * 0.82));
    painter.rect_stroke(rect, 2.0, Stroke::new(1.6, color), egui::StrokeKind::Inside);
}

pub fn draw_close(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let d = s * 0.4;
    let stroke = Stroke::new(1.7, color);
    painter.line_segment([pos2(center.x - d, center.y - d), pos2(center.x + d, center.y + d)], stroke);
    painter.line_segment([pos2(center.x + d, center.y - d), pos2(center.x - d, center.y + d)], stroke);
}

pub fn draw_checkmark(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.9, color);
    let p1 = pos2(center.x - s * 0.42, center.y + s * 0.02);
    let p2 = pos2(center.x - s * 0.10, center.y + s * 0.34);
    let p3 = pos2(center.x + s * 0.45, center.y - s * 0.32);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
}

pub fn draw_cart(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.6, color);
    let p0 = pos2(center.x - s * 0.52, center.y - s * 0.42);
    let p1 = pos2(center.x - s * 0.34, center.y - s * 0.42);
    let p2 = pos2(center.x - s * 0.18, center.y + s * 0.16);
    let p3 = pos2(center.x + s * 0.38, center.y + s * 0.16);
    let p4 = pos2(center.x + s * 0.48, center.y - s * 0.24);
    let p5 = pos2(center.x - s * 0.28, center.y - s * 0.24);
    painter.line_segment([p0, p1], stroke);
    painter.line_segment([p1, p2], stroke);
    painter.line_segment([p2, p3], stroke);
    painter.line_segment([p3, p4], stroke);
    painter.line_segment([p4, p5], stroke);
    painter.circle_filled(pos2(center.x - s * 0.14, center.y + s * 0.38), s * 0.09, color);
    painter.circle_filled(pos2(center.x + s * 0.32, center.y + s * 0.38), s * 0.09, color);
}

pub fn draw_telegram(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    painter.circle_filled(center, s * 0.52, color);
    let cut = Color32::from_rgba_unmultiplied(16, 18, 24, 230);
    // Paper plane inside circle
    let tip = pos2(center.x + s * 0.24, center.y - s * 0.20);
    let left = pos2(center.x - s * 0.28, center.y + s * 0.02);
    let bot = pos2(center.x + s * 0.08, center.y + s * 0.24);
    painter.add(Shape::convex_polygon(vec![tip, left, bot], cut, Stroke::NONE));
}

pub fn draw_vk(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let rect = Rect::from_center_size(center, vec2(s * 0.96, s * 0.96));
    painter.rect_filled(rect, s * 0.24, color);
    let cut = Stroke::new(1.6, Color32::from_rgba_unmultiplied(16, 18, 24, 235));
    // Stylized "K" / "VK" curves inside rounded square
    painter.line_segment(
        [pos2(center.x - s * 0.28, center.y - s * 0.18), pos2(center.x - s * 0.06, center.y + s * 0.20)],
        cut,
    );
    painter.line_segment(
        [pos2(center.x + s * 0.02, center.y - s * 0.20), pos2(center.x + s * 0.02, center.y + s * 0.20)],
        cut,
    );
    painter.line_segment(
        [pos2(center.x + s * 0.26, center.y - s * 0.18), pos2(center.x + s * 0.04, center.y + s * 0.02)],
        cut,
    );
    painter.line_segment(
        [pos2(center.x + s * 0.04, center.y + s * 0.02), pos2(center.x + s * 0.28, center.y + s * 0.20)],
        cut,
    );
}

pub fn draw_discord(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let rect = Rect::from_center_size(center, vec2(s * 1.02, s * 0.76));
    painter.rect_filled(rect, s * 0.28, color);
    let eye_c = Color32::from_rgba_unmultiplied(16, 18, 24, 235);
    painter.circle_filled(pos2(center.x - s * 0.18, center.y + s * 0.02), s * 0.10, eye_c);
    painter.circle_filled(pos2(center.x + s * 0.18, center.y + s * 0.02), s * 0.10, eye_c);
}

pub fn draw_gear(painter: &Painter, center: Pos2, s: f32, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    painter.circle_stroke(center, s * 0.34, stroke);
    painter.circle_stroke(center, s * 0.14, Stroke::new(1.5, color));
    for i in 0..8 {
        let a = (i as f32) * std::f32::consts::FRAC_PI_4;
        let p1 = pos2(center.x + a.cos() * s * 0.34, center.y + a.sin() * s * 0.34);
        let p2 = pos2(center.x + a.cos() * s * 0.48, center.y + a.sin() * s * 0.48);
        painter.line_segment([p1, p2], stroke);
    }
}
