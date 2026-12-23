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
    pub accent_brand: Color32,   // Rust Ember Orange
    pub accent_primary: Color32, // Tactical Sky Cyan
    pub accent_success: Color32, // Emerald
    pub accent_warning: Color32, // Amber
    pub accent_danger: Color32,  // Rose
}

impl ThemeTokens {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                bg_app: Color32::from_rgb(9, 12, 18),           // #090C12 Deep Obsidian
                bg_card: Color32::from_rgb(15, 20, 30),         // #0F141E Studio Surface
                bg_recessed: Color32::from_rgb(11, 15, 23),     // #0B0F17 Track / Well
                bg_elevated: Color32::from_rgb(23, 30, 45),     // #171E2D Control Fill
                bg_kb_chassis: Color32::from_rgb(17, 23, 35),   // #111723 Machined Case
                bg_kb_plate: Color32::from_rgb(8, 11, 17),      // #080B11 Switch Plate
                key_skirt: Color32::from_rgb(19, 25, 38),
                key_top: Color32::from_rgb(30, 39, 58),
                key_top_hover: Color32::from_rgb(44, 58, 84),
                key_border: Color32::from_rgb(48, 62, 90),
                border_subtle: Color32::from_rgb(30, 40, 58),
                border_strong: Color32::from_rgb(56, 73, 105),
                text_primary: Color32::from_rgb(245, 248, 252),   // >15:1
                text_secondary: Color32::from_rgb(176, 190, 212), // >7.5:1
                text_muted: Color32::from_rgb(126, 142, 168),     // >4.7:1
                accent_brand: Color32::from_rgb(249, 115, 22),    // Rust Orange #F97316
                accent_primary: Color32::from_rgb(14, 165, 233),  // Tactical Cyan #0EA5E9
                accent_success: Color32::from_rgb(16, 185, 129),  // Emerald #10B981
                accent_warning: Color32::from_rgb(245, 158, 11),  // Amber #F59E0B
                accent_danger: Color32::from_rgb(244, 63, 94),    // Rose #F43F5E
            }
        } else {
            Self {
                dark: false,
                bg_app: Color32::from_rgb(242, 245, 250),         // #F2F5FA
                bg_card: Color32::from_rgb(255, 255, 255),        // #FFFFFF
                bg_recessed: Color32::from_rgb(233, 238, 246),    // #E9EEF6
                bg_elevated: Color32::from_rgb(244, 247, 252),    // #F4F7FC
                bg_kb_chassis: Color32::from_rgb(225, 232, 242),  // #E1E8F2
                bg_kb_plate: Color32::from_rgb(202, 212, 226),    // #CAD4E2
                key_skirt: Color32::from_rgb(178, 191, 209),
                key_top: Color32::from_rgb(253, 254, 255),
                key_top_hover: Color32::from_rgb(236, 243, 253),
                key_border: Color32::from_rgb(165, 179, 199),
                border_subtle: Color32::from_rgb(214, 222, 234),
                border_strong: Color32::from_rgb(152, 167, 188),
                text_primary: Color32::from_rgb(15, 23, 42),    // #0F172A >15:1
                text_secondary: Color32::from_rgb(51, 65, 85),  // #334155 >8:1
                text_muted: Color32::from_rgb(84, 100, 124),    // >4.8:1
                accent_brand: Color32::from_rgb(234, 88, 12),   // Deep Rust #EA580C
                accent_primary: Color32::from_rgb(2, 132, 199), // Deep Cyan #0284C7
                accent_success: Color32::from_rgb(5, 150, 105), // Deep Emerald #059669
                accent_warning: Color32::from_rgb(217, 119, 6), // Deep Amber #D97706
                accent_danger: Color32::from_rgb(225, 29, 72),  // Deep Rose #E11D48
            }
        }
    }
}

pub const GROUP_PALETTE: &[Color32; 12] = &[
    Color32::from_rgb(14, 165, 233),  // 0: Sky Cyan
    Color32::from_rgb(16, 185, 129),  // 1: Emerald
    Color32::from_rgb(249, 115, 22),  // 2: Rust Orange
    Color32::from_rgb(139, 92, 246),  // 3: Violet
    Color32::from_rgb(245, 158, 11),  // 4: Amber
    Color32::from_rgb(244, 63, 94),   // 5: Rose
    Color32::from_rgb(59, 130, 246),  // 6: Royal Blue
    Color32::from_rgb(132, 204, 22),  // 7: Lime
    Color32::from_rgb(217, 70, 239),  // 8: Fuchsia
    Color32::from_rgb(20, 184, 166),  // 9: Teal
    Color32::from_rgb(99, 102, 241),  // 10: Indigo
    Color32::from_rgb(236, 72, 153),  // 11: Pink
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

    visuals.widgets.hovered.bg_fill = blend(tokens.bg_elevated, tokens.accent_primary, 0.16);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2f32, tokens.accent_primary);
    visuals.widgets.hovered.corner_radius = cr;

    visuals.widgets.active.bg_fill = blend(tokens.bg_elevated, tokens.accent_primary, 0.28);
    visuals.widgets.active.bg_stroke = Stroke::new(1.4f32, tokens.accent_primary);
    visuals.widgets.active.corner_radius = cr;

    visuals.selection.bg_fill = blend(tokens.bg_elevated, tokens.accent_primary, 0.30);
    visuals.selection.stroke = Stroke::new(1.2f32, tokens.accent_primary);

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

/// Smooth-animated pill toggle switch (`34x19px`). Returns `true` if toggled on this frame.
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
    ui.painter().circle_filled(
        Pos2::new(cx, rect.center().y),
        thumb_r,
        Color32::WHITE,
    );

    resp
}

/// Studio button combining a crisp Bootstrap Icon + label with smooth hover transition.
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
            tokens.accent_primary,
            blend(tokens.accent_primary, Color32::WHITE, 0.15),
            tokens.accent_primary,
            Color32::WHITE,
        ),
        BtnVariant::Brand => (
            tokens.accent_brand,
            blend(tokens.accent_brand, Color32::WHITE, 0.15),
            tokens.accent_brand,
            Color32::WHITE,
        ),
        BtnVariant::Subtle => (
            tokens.bg_elevated,
            blend(tokens.bg_elevated, tokens.accent_primary, 0.18),
            blend(tokens.border_subtle, tokens.accent_primary, hov * 0.85),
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

/// Compact square `29x29px` Bootstrap Icon toolbar button with smooth hover glow.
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
        tokens.accent_primary
    };
    let fill = blend(tokens.bg_elevated, accent, hov * 0.22);
    let stroke_c = blend(tokens.border_subtle, accent, hov * 0.85);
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
