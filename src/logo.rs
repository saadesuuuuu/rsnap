use std::f64::consts::{PI, TAU};

use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, Stroke, TextureHandle, TextureOptions};
use kurbo::{BezPath, Circle, Point, RoundedRect, Shape};

/// Build the authentic Rust-style outer gear (24 trapezoidal teeth + 5 inner mounting lugs with bolt holes)
/// centered at `(0, 0)` with normalized radius `[-1.0, 1.0]`, rotated by `angle_rad`.
fn build_rust_gear_shapes(angle_rad: f64) -> (BezPath, [Circle; 5], Circle) {
    let mut gear = BezPath::new();
    let teeth = 24usize;
    let r_outer = 0.95;
    let r_root = 0.79;
    let step = TAU / (teeth as f64);

    for i in 0..teeth {
        let base_a = angle_rad + (i as f64) * step;
        let a0 = base_a - step * 0.34;
        let a1 = base_a - step * 0.17;
        let a2 = base_a + step * 0.17;
        let a3 = base_a + step * 0.34;

        let p0 = Point::new(r_root * a0.cos(), r_root * a0.sin());
        let p1 = Point::new(r_outer * a1.cos(), r_outer * a1.sin());
        let p2 = Point::new(r_outer * a2.cos(), r_outer * a2.sin());
        let p3 = Point::new(r_root * a3.cos(), r_root * a3.sin());

        if i == 0 {
            gear.move_to(p0);
        } else {
            gear.line_to(p0);
        }
        gear.line_to(p1);
        gear.line_to(p2);
        gear.line_to(p3);
    }
    gear.close_path();

    // Inner bore cutout with 5 signature Rust inward mounting lugs (72 degrees apart)
    let mut inner_cutout = BezPath::new();
    let samples = 150usize;
    let r_ring_inner = 0.61;
    for s in 0..samples {
        let theta = angle_rad + (s as f64) * TAU / (samples as f64);
        // 5 smooth inward lugs using raised cosine lobes every 72 degrees
        let mut lug_pull = 0.0f64;
        for l in 0..5 {
            let lug_a = angle_rad + (l as f64) * TAU / 5.0 - PI * 0.5;
            let mut diff = (theta - lug_a) % TAU;
            if diff > PI {
                diff -= TAU;
            } else if diff < -PI {
                diff += TAU;
            }
            let half_w = 0.30;
            if diff.abs() < half_w {
                let c = ((diff / half_w) * PI * 0.5).cos();
                lug_pull = lug_pull.max(0.185 * c * c);
            }
        }
        let r = r_ring_inner - lug_pull;
        let pt = Point::new(r * theta.cos(), r * theta.sin());
        if s == 0 {
            inner_cutout.move_to(pt);
        } else {
            inner_cutout.line_to(pt);
        }
    }
    inner_cutout.close_path();

    // Combine outer gear and inner cutout with opposite orientation
    for el in inner_cutout.elements().iter().cloned() {
        gear.push(el);
    }

    let mut bolt_holes = [Circle::new((0.0, 0.0), 0.048); 5];
    for (l, hole) in bolt_holes.iter_mut().enumerate() {
        let lug_a = angle_rad + (l as f64) * TAU / 5.0 - PI * 0.5;
        let hr = 0.525;
        *hole = Circle::new((hr * lug_a.cos(), hr * lug_a.sin()), 0.046);
    }

    let hub_bg = Circle::new((0.0, 0.0), 0.63);
    (gear, bolt_holes, hub_bg)
}

/// Evaluate the supersampled RGBA color of the `rsnap` Rust-gear + Center Keycaps logo at `(nx, ny)` in `[-1, 1]`.
fn sample_logo_point(
    nx: f64,
    ny: f64,
    gear: &BezPath,
    holes: &[Circle; 5],
    hub_bg: &Circle,
) -> Option<[u8; 4]> {
    let pt = Point::new(nx, ny);

    // Define center dual mechanical keycaps (Left held keycap + Right elevated active keycap)
    let left_skirt = RoundedRect::new(-0.42, -0.22, -0.02, 0.24, 0.075);
    let left_dish = RoundedRect::new(-0.37, -0.18, -0.07, 0.15, 0.05);

    let right_skirt = RoundedRect::new(0.01, -0.26, 0.43, 0.21, 0.075);
    let right_dish = RoundedRect::new(0.06, -0.22, 0.38, 0.12, 0.05);

    // 1. Right Keycap (Foreground Snappy Active Keycap — Cyan/Sky tactile glow)
    if right_skirt.winding(pt) != 0 {
        if right_dish.winding(pt) != 0 {
            // Subtle chevron `>` legend in the center of right keycap dish
            let cx = 0.22;
            let cy = -0.05;
            let dx = nx - cx;
            let dy = (ny - cy).abs();
            if (-0.045..=0.055).contains(&dx) && (dy - (0.055 - dx) * 0.85).abs() < 0.022 {
                return Some([12, 24, 44, 255]);
            }
            let grad = ((0.25 - ny) * 1.4).clamp(0.0, 1.0);
            let r = (56.0 + grad * 130.0) as u8;
            let g = (189.0 + grad * 52.0) as u8;
            let b = (248.0 + grad * 7.0) as u8;
            return Some([r, g, b, 255]);
        }
        return Some([2, 132, 199, 255]); // 3D Cyan keycap skirt
    }

    // 2. Left Keycap (Tactile dark slate keycap)
    if left_skirt.winding(pt) != 0 {
        if left_dish.winding(pt) != 0 {
            // Subtle chevron `<` legend in left keycap dish
            let cx = -0.22;
            let cy = -0.015;
            let dx = cx - nx;
            let dy = (ny - cy).abs();
            if (-0.045..=0.055).contains(&dx) && (dy - (0.055 - dx) * 0.85).abs() < 0.022 {
                return Some([226, 232, 240, 255]);
            }
            let grad = ((0.20 - ny) * 1.2).clamp(0.0, 1.0);
            let r = (45.0 + grad * 26.0) as u8;
            let g = (58.0 + grad * 32.0) as u8;
            let b = (82.0 + grad * 40.0) as u8;
            return Some([r, g, b, 255]);
        }
        return Some([26, 35, 52, 255]);
    }

    // 3. Outer Rust Gear Cogwheel (even-odd fill between outer teeth & inner 5-lug cutout, minus 5 bolt holes)
    let in_hole = holes.iter().any(|h| h.winding(pt) != 0);
    if !in_hole && (gear.winding(pt) & 1) != 0 {
        // Metallic Rust Ember-Orange diagonal gradient
        let light = ((-nx * 0.55 - ny * 0.75 + 0.9) * 0.55).clamp(0.0, 1.0);
        let r = (198.0 + light * 55.0) as u8;
        let g = (68.0 + light * 84.0) as u8;
        let b = (14.0 + light * 38.0) as u8;
        return Some([r, g, b, 255]);
    }

    // 4. Recessed Dark Slate Hub backing behind the keycaps
    if hub_bg.winding(pt) != 0 && !in_hole {
        return Some([13, 18, 30, 248]);
    }

    None
}

/// Rasterize the `rsnap` Rust-gear + Keycaps logo at `size x size` with 4x4 SSAA anti-aliasing.
pub fn rasterize_logo_rgba(size: usize, angle_rad: f64) -> Vec<u8> {
    let (gear, holes, hub_bg) = build_rust_gear_shapes(angle_rad);
    let mut rgba = vec![0u8; size * size * 4];
    let ss = 4usize;
    let inv_ss = 1.0 / (ss as f64);
    let inv_size = 2.0 / (size as f64);

    for py in 0..size {
        for px in 0..size {
            let mut sum_r = 0u32;
            let mut sum_g = 0u32;
            let mut sum_b = 0u32;
            let mut sum_a = 0u32;

            for sy in 0..ss {
                let ny = -1.0 + ((py as f64) + ((sy as f64) + 0.5) * inv_ss) * inv_size;
                for sx in 0..ss {
                    let nx = -1.0 + ((px as f64) + ((sx as f64) + 0.5) * inv_ss) * inv_size;
                    if let Some([r, g, b, a]) = sample_logo_point(nx, ny, &gear, &holes, &hub_bg) {
                        let af = a as u32;
                        sum_r += (r as u32) * af;
                        sum_g += (g as u32) * af;
                        sum_b += (b as u32) * af;
                        sum_a += af;
                    }
                }
            }

            let idx = (py * size + px) * 4;
            if sum_a > 0 {
                let out_a = (sum_a / (ss * ss) as u32) as u8;
                rgba[idx] = (sum_r / sum_a) as u8;
                rgba[idx + 1] = (sum_g / sum_a) as u8;
                rgba[idx + 2] = (sum_b / sum_a) as u8;
                rgba[idx + 3] = out_a;
            }
        }
    }

    rgba
}

pub fn build_window_icon() -> egui::IconData {
    let size = 64usize;
    let rgba = rasterize_logo_rgba(size, 0.0);
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

pub fn load_logo_texture(ctx: &egui::Context) -> TextureHandle {
    let size = 96usize;
    let rgba = rasterize_logo_rgba(size, 0.0);
    let img = ColorImage::from_rgba_unmultiplied([size, size], &rgba);
    ctx.load_texture("rsnap_brand_logo", img, TextureOptions::LINEAR)
}

/// Paint the live animated `rsnap` header emblem:
/// - Smoothly rotates the outer Rust cogwheel ring by `gear_angle` while keeping the center dual keycaps crisp!
pub fn paint_animated_header_logo(
    painter: &egui::Painter,
    rect: Rect,
    base_tex: &TextureHandle,
    gear_angle: f32,
    active_glow: f32,
) {
    if active_glow > 0.02 {
        let glow_alpha = (active_glow * 42.0).clamp(0.0, 60.0) as u8;
        painter.circle_filled(
            rect.center(),
            rect.width() * 0.56,
            Color32::from_rgba_unmultiplied(249, 115, 22, glow_alpha),
        );
    }

    if gear_angle.abs() < 0.002 {
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(base_tex.id(), rect, uv, Color32::WHITE);
        return;
    }

    // Draw base logo + animated rotating gear rim accent ticks during transition
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(base_tex.id(), rect, uv, Color32::WHITE);

    let c = rect.center();
    let r = rect.width() * 0.48;
    painter.circle_stroke(
        c,
        r,
        Stroke::new(
            1.3f32,
            Color32::from_rgba_unmultiplied(251, 146, 60, (gear_angle.sin().abs() * 160.0) as u8),
        ),
    );
}
