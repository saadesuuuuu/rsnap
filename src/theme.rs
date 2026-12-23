use eframe::egui::{
    self, Color32, Context, CornerRadius, FontId, Id, Pos2, Rect, Response, RichText, Sense,
    Stroke, StrokeKind, TextStyle, Ui, Vec2, Visuals,
};

use crate::icons::{BiIcon, IconAtlas};

#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    pub dark: bool,
    pub bg_app: Color32,
    pub bg_card: Color32,
    pub bg_recessed: Color32,
    pub bg_elevated: Color32,
    pub bg_kb_chassis: Color32,
    pub bg_kb_plate: Color32,
    pub key_skirt: Color32,
    pub key_top: Color32,
    pub key_top_hover: Color32,
    pub key_border: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent_brand: Color32,   // Rust Orange
    pub accent_primary: Color32, // Crisp Silver/Cyan highlight
    pub accent_success: Color32, // Muted Emerald
    pub accent_warning: Color32, // Amber
    pub accent_danger: Color32,  // Rose
}

impl ThemeTokens {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                bg_app: Color32::from_rgb(10, 10, 11),         // #0A0A0B True Near-Black
                bg_card: Color32::from_rgb(18, 18, 20),        // #121214 Charcoal
                bg_recessed: Color32::from_rgb(13, 13, 15),    // #0D0D0F Deep Well
                bg_elevated: Color32::from_rgb(28, 28, 31),    // #1C1C1F Dark Gray Control
                bg_kb_chassis: Color32::from_rgb(20, 20, 22),  // #141416 Matte Case
                bg_kb_plate: Color32::from_rgb(10, 10, 12),    // #0A0A0C Recessed Plate
                key_skirt: Color32::from_rgb(22, 22, 25),
                key_top: Color32::from_rgb(36, 36, 40),
                key_top_hover: Color32::from_rgb(52, 52, 58),
                key_border: Color32::from_rgb(58, 58, 64),
                border_subtle: Color32::from_rgb(38, 38, 42),
                border_strong: Color32::from_rgb(68, 68, 74),
                text_primary: Color32::from_rgb(242, 242, 244),
                text_secondary: Color32::from_rgb(180, 180, 186),
                text_muted: Color32::from_rgb(128, 128, 136),
                accent_brand: Color32::from_rgb(224, 108, 42),   // Warm Rust Orange
                accent_primary: Color32::from_rgb(161, 161, 170),// Neutral Zinc/Gray
                accent_success: Color32::from_rgb(52, 211, 153), // Clean Emerald
                accent_warning: Color32::from_rgb(245, 158, 11), // Amber
                accent_danger: Color32::from_rgb(244, 63, 94),   // Rose
            }
        } else {
            Self {
                dark: false,
                bg_app: Color32::from_rgb(238, 238, 240),
                bg_card: Color32::from_rgb(252, 252, 253),
                bg_recessed: Color32::from_rgb(228, 228, 232),
                bg_elevated: Color32::from_rgb(242, 242, 245),
                bg_kb_chassis: Color32::from_rgb(220, 220, 225),
                bg_kb_plate: Color32::from_rgb(200, 200, 206),
                key_skirt: Color32::from_rgb(176, 176, 182),
                key_top: Color32::from_rgb(252, 252, 253),
                key_top_hover: Color32::from_rgb(235, 235, 239),
                key_border: Color32::from_rgb(168, 168, 176),
                border_subtle: Color32::from_rgb(212, 212, 218),
                border_strong: Color32::from_rgb(156, 156, 164),
                text_primary: Color32::from_rgb(20, 20, 22),
                text_secondary: Color32::from_rgb(64, 64, 70),
                text_muted: Color32::from_rgb(104, 104, 112),
                accent_brand: Color32::from_rgb(210, 88, 20),
                accent_primary: Color32::from_rgb(82, 82, 91),
                accent_success: Color32::from_rgb(5, 150, 105),
                accent_warning: Color32::from_rgb(217, 119, 6),
                accent_danger: Color32::from_rgb(225, 29, 72),
            }
        }
    }
}

pub const GROUP_PALETTE: &[Color32; 12] = &[
    Color32::from_rgb(224, 108, 42),  // 0: Rust Orange
    Color32::from_rgb(56, 189, 248),  // 1: Sky
    Color32::from_rgb(52, 211, 153),  // 2: Emerald
    Color32::from_rgb(167, 139, 250), // 3: Violet
    Color32::from_rgb(245, 158, 11),  // 4: Amber
    Color32::from_rgb(244, 63, 94),   // 5: Rose
    Color32::from_rgb(96, 165, 250),  // 6: Blue
    Color32::from_rgb(163, 230, 53),  // 7: Lime
    Color32::from_rgb(232, 121, 249), // 8: Fuchsia
    Color32::from_rgb(45, 212, 191),  // 9: Teal
    Color32::from_rgb(129, 140, 248), // 10: Indigo
    Color32::from_rgb(244, 114, 182), // 11: Pink
];

#[inline]
pub fn group_color(idx: u8) -> Color32 {
    GROUP_PALETTE[(idx as usize) % GROUP_PALETTE.len()]
}

#[inline]
pub fn blend(base: Color32, tint: Color32, factor: f32) -> Color32 {
    let f = factor.clamp(0.0, 1.0);
    let inv = 1.0 - f;
    Color32::from_rgba_unmultiplied(
        (base.r() as f32 * inv + tint.r() as f32 * f).round() as u8,
        (base.g() as f32 * inv + tint.g() as f32 * f).round() as u8,
        (base.b() as f32 * inv + tint.b() as f32 * f).round() as u8,
        (base.a() as f32 * inv + tint.a() as f32 * f).round() as u8,
    )
}

#[inline]
pub fn ease_out_cubic(t: f32) -> f32 {
    let x = 1.0 - t.clamp(0.0, 1.0);
    1.0 - x * x * x
}

#[inline]
pub fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn apply_theme(ctx: &Context, dark: bool) {
    let tokens = ThemeTokens::for_mode(dark);
    let mut style = (*ctx.style()).clone();

    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(12);
    style.animation_time = 0.16;

    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(18.5));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(13.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(12.5));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(11.5));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::monospace(12.0));

    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = tokens.bg_app;
    visuals.window_fill = tokens.bg_card;
    visuals.extreme_bg_color = tokens.bg_recessed;
    visuals.faint_bg_color = tokens.bg_elevated;
    visuals.override_text_color = Some(tokens.text_primary);

    let cr = CornerRadius::same(7);
    visuals.widgets.noninteractive.bg_fill = tokens.bg_card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0f32, tokens.border_subtle);
    visuals.widgets.noninteractive.corner_radius = cr;

    visuals.widgets.inactive.bg_fill = tokens.bg_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0f32, tokens.border_subtle);
    visuals.widgets.inactive.corner_radius = cr;

    visuals.widgets.hovered.bg_fill = blend(tokens.bg_elevated, tokens.border_strong, 0.35);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2f32, tokens.border_strong);
    visuals.widgets.hovered.corner_radius = cr;

    visuals.widgets.active.bg_fill = blend(tokens.bg_elevated, tokens.border_strong, 0.55);
    visuals.widgets.active.bg_stroke = Stroke::new(1.4f32, tokens.text_secondary);
    visuals.widgets.active.corner_radius = cr;

    visuals.selection.bg_fill = blend(tokens.bg_elevated, tokens.accent_brand, 0.32);
    visuals.selection.stroke = Stroke::new(1.2f32, tokens.accent_brand);

    style.visuals = visuals;
    ctx.set_style(style);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BtnVariant {
    Primary,
    Brand,
    Subtle,
    DangerSubtle,
}

/// Smooth-animated pill toggle switch (`34x19px`).
pub fn animated_switch(
    ui: &mut Ui,
    id_source: impl std::hash::Hash,
    value: &mut bool,
    active_color: Color32,
    tokens: ThemeTokens,
) -> Response {
    let size = Vec2::new(34.0, 19.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }

    let id = ui.make_persistent_id(id_source);
    let t = smoothstep(ui.ctx().animate_bool_with_time(id, *value, 0.16));
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(id.with("hov"), resp.hovered(), 0.12);

    let off_bg = blend(tokens.bg_recessed, tokens.border_strong, 0.35);
    let track_fill = blend(off_bg, active_color, t);
    let border_col = blend(
        tokens.border_strong,
        active_color,
        (t + hover_t * 0.4).clamp(0.0, 1.0),
    );

    let radius = rect.height() * 0.5;
    ui.painter().rect(
        rect,
        CornerRadius::same(radius as u8),
        track_fill,
        Stroke::new(1.0f32, border_col),
        StrokeKind::Inside,
    );

    let pad = 2.6;
    let thumb_r = radius - pad;
    let min_x = rect.min.x + radius;
    let max_x = rect.max.x - radius;
    let cx = min_x + (max_x - min_x) * t;
    ui.painter()
        .circle_filled(Pos2::new(cx, rect.center().y), thumb_r, Color32::WHITE);

    resp
}

/// Studio button combining a Bootstrap Icon + label with smooth hover transition.
pub fn icon_label_button(
    ui: &mut Ui,
    icons: &IconAtlas,
    id_source: impl std::hash::Hash,
    icon: BiIcon,
    label: &str,
    variant: BtnVariant,
    tokens: ThemeTokens,
) -> Response {
    let font = FontId::proportional(12.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, tokens.text_primary);
    let icon_sz = 13.5;
    let gap = 6.5;
    let pad_x = 10.5;
    let h = 29.0;
    let w = pad_x * 2.0 + icon_sz + gap + galley.size().x;

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let id = ui.make_persistent_id(id_source);
    let hov = smoothstep(
        ui.ctx()
            .animate_bool_with_time(id.with("h"), resp.hovered(), 0.13),
    );
    let press = ui
        .ctx()
        .animate_bool_with_time(id.with("p"), resp.is_pointer_button_down_on(), 0.06);

    let (base_bg, hover_bg, border_c, fg_c) = match variant {
        BtnVariant::Primary => (
            if tokens.dark {
                Color32::from_rgb(63, 63, 70)
            } else {
                Color32::from_rgb(39, 39, 42)
            },
            if tokens.dark {
                Color32::from_rgb(82, 82, 91)
            } else {
                Color32::from_rgb(63, 63, 70)
            },
            if tokens.dark {
                Color32::from_rgb(96, 96, 106)
            } else {
                Color32::from_rgb(39, 39, 42)
            },
            Color32::WHITE,
        ),
        BtnVariant::Brand => (
            tokens.accent_brand,
            blend(tokens.accent_brand, Color32::WHITE, 0.14),
            tokens.accent_brand,
            Color32::WHITE,
        ),
        BtnVariant::Subtle => (
            tokens.bg_elevated,
            blend(tokens.bg_elevated, tokens.border_strong, 0.45),
            blend(tokens.border_subtle, tokens.border_strong, hov),
            tokens.text_primary,
        ),
        BtnVariant::DangerSubtle => (
            blend(tokens.bg_elevated, tokens.accent_danger, 0.10),
            blend(tokens.bg_elevated, tokens.accent_danger, 0.24),
            blend(tokens.border_subtle, tokens.accent_danger, 0.45 + hov * 0.55),
            tokens.accent_danger,
        ),
    };

    let fill = blend(blend(base_bg, hover_bg, hov), Color32::BLACK, press * 0.10);
    ui.painter().rect(
        rect,
        CornerRadius::same(7),
        fill,
        Stroke::new(1.0f32, border_c),
        StrokeKind::Inside,
    );

    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.min.x + pad_x + icon_sz * 0.5, rect.center().y),
        Vec2::splat(icon_sz),
    );
    icons.paint(ui.painter(), icon, icon_rect, fg_c);

    ui.painter().text(
        Pos2::new(icon_rect.max.x + gap, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        fg_c,
    );

    resp
}

/// Compact square `29x29px` Bootstrap Icon toolbar button with smooth hover transition.
pub fn icon_square_button(
    ui: &mut Ui,
    icons: &IconAtlas,
    id_source: impl std::hash::Hash,
    icon: BiIcon,
    tooltip: &str,
    danger: bool,
    tokens: ThemeTokens,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(29.0, 29.0), Sense::click());
    let id = Id::new(id_source);
    let hov = smoothstep(
        ui.ctx()
            .animate_bool_with_time(id.with("sq_h"), resp.hovered(), 0.13),
    );

    let accent = if danger {
        tokens.accent_danger
    } else {
        tokens.border_strong
    };
    let fill = blend(
        tokens.bg_elevated,
        accent,
        if danger { hov * 0.22 } else { hov * 0.45 },
    );
    let stroke_c = blend(tokens.border_subtle, accent, hov * 0.9);
    let icon_c = if danger {
        blend(tokens.text_secondary, tokens.accent_danger, 0.55 + hov * 0.45)
    } else {
        blend(tokens.text_secondary, tokens.text_primary, hov)
    };

    ui.painter().rect(
        rect,
        CornerRadius::same(7),
        fill,
        Stroke::new(1.0f32, stroke_c),
        StrokeKind::Inside,
    );
    let ir = Rect::from_center_size(rect.center(), Vec2::splat(13.5));
    icons.paint(ui.painter(), icon, ir, icon_c);

    resp.on_hover_ui(|ui| {
        ui.label(RichText::new(tooltip).size(12.0));
    })
}
