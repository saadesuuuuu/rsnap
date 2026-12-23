use std::collections::HashMap;
use std::fs;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Id, Margin, Pos2, Rect, RichText,
    Sense, Stroke, StrokeKind, TextureHandle, Vec2,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::config::{AppConfig, KeyGroup, Profile, SocdMode};
use crate::engine::{EngineHandle, TelemetrySnapshot};
use crate::icons::{BiIcon, IconAtlas};
use crate::keys::{all_keys, key_full_name, key_short_label, KeyCategory, KeyId};
use crate::layouts::{build_layout, KeyboardGeometry, KeyboardLayoutKind};
use crate::logo::{load_logo_texture, paint_animated_header_logo};
use crate::theme::{
    animated_switch, apply_theme, blend, ease_out_cubic, group_color, icon_label_button,
    icon_square_button, smoothstep, BtnVariant, ThemeTokens, GROUP_PALETTE,
};
use crate::tray::{TrayEvent, TrayHandle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BindingTarget {
    None,
    ReplaceSlot { group_idx: usize, slot_idx: usize },
    AppendToGroup { group_idx: usize },
    MasterHotkey,
    QuickPairFirstKey(KeyId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RightPanelTab {
    LiveMonitor,
    AllKeysCatalog,
}

pub struct RsnapApp {
    config: AppConfig,
    engine: EngineHandle,
    tray: TrayHandle,
    icons: IconAtlas,
    brand_logo_tex: TextureHandle,
    cached_layout_kind: KeyboardLayoutKind,
    cached_geometry: KeyboardGeometry,
    layout_switched_at: f64,
    last_interventions_seen: u64,
    gear_spin_target: f32,
    binding_target: BindingTarget,
    selected_group_idx: Option<usize>,
    right_tab: RightPanelTab,
    catalog_search: String,
    catalog_category: Option<KeyCategory>,
    custom_hex_input: String,
    test_typing_buffer: String,
    rename_profile_modal: bool,
    rename_profile_buf: String,
    status_toast: Option<(String, f64, f64)>,
}

fn extract_win32_hwnd(cc: &eframe::CreationContext<'_>) -> Option<isize> {
    if let Ok(handle) = cc.window_handle() {
        if let RawWindowHandle::Win32(w) = handle.as_raw() {
            return Some(w.hwnd.get());
        }
    }
    None
}

impl RsnapApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        apply_theme(&cc.egui_ctx, config.dark_mode);

        let icons = IconAtlas::new(&cc.egui_ctx);
        let brand_logo_tex = load_logo_texture(&cc.egui_ctx);

        let engine = EngineHandle::start();
        engine.bind_egui_context(cc.egui_ctx.clone());
        engine.sync_config(
            config.master_enabled,
            config.toggle_hotkey,
            &config.active_profile().groups,
        );

        let main_hwnd = extract_win32_hwnd(cc);
        let tray = TrayHandle::start(main_hwnd, cc.egui_ctx.clone(), config.master_enabled);

        let layout_kind = config.active_profile().layout;
        let cached_geometry = build_layout(layout_kind);

        Self {
            config,
            engine,
            tray,
            icons,
            brand_logo_tex,
            cached_layout_kind: layout_kind,
            cached_geometry,
            layout_switched_at: 0.0,
            last_interventions_seen: 0,
            gear_spin_target: 0.0,
            binding_target: BindingTarget::None,
            selected_group_idx: Some(0),
            right_tab: RightPanelTab::LiveMonitor,
            catalog_search: String::new(),
            catalog_category: None,
            custom_hex_input: "0x7C".to_string(),
            test_typing_buffer: String::new(),
            rename_profile_modal: false,
            rename_profile_buf: String::new(),
            status_toast: None,
        }
    }

    fn show_toast(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        let now = ctx.input(|i| i.time);
        self.status_toast = Some((msg.into(), now, now + 3.4));
    }

    fn persist_and_sync(&mut self) {
        self.engine.sync_config(
            self.config.master_enabled,
            self.config.toggle_hotkey,
            &self.config.active_profile().groups,
        );
        self.tray.sync_master_state(self.config.master_enabled);
        let _ = self.config.save();
    }

    fn start_binding(&mut self, target: BindingTarget) {
        self.binding_target = target;
        let wants_phys_capture = !matches!(target, BindingTarget::None);
        self.engine.set_capture_mode(wants_phys_capture);
    }

    fn cancel_binding(&mut self) {
        self.binding_target = BindingTarget::None;
        self.engine.set_capture_mode(false);
    }

    fn commit_bound_key(&mut self, ctx: &egui::Context, key: KeyId) {
        let target = self.binding_target;
        self.engine.set_capture_mode(false);
        self.binding_target = BindingTarget::None;

        match target {
            BindingTarget::None => {}
            BindingTarget::MasterHotkey => {
                self.config.toggle_hotkey = Some(key);
                self.persist_and_sync();
                self.show_toast(
                    ctx,
                    format!("Hotkey Master diubah ke [{}]", key_short_label(key)),
                );
            }
            BindingTarget::ReplaceSlot {
                group_idx,
                slot_idx,
            } => {
                let profile = self.config.active_profile_mut();
                profile.remove_key_everywhere(key, Some((group_idx, slot_idx)));
                if let Some(g) = profile.groups.get_mut(group_idx) {
                    if slot_idx < g.keys.len() {
                        g.keys[slot_idx] = key;
                    } else {
                        g.keys.push(key);
                    }
                    g.refresh_auto_name();
                }
                self.cleanup_empty_groups();
                self.persist_and_sync();
                self.gear_spin_target += 0.45;
                self.show_toast(
                    ctx,
                    format!("Tombol [{}] berhasil dipasang", key_short_label(key)),
                );
            }
            BindingTarget::AppendToGroup { group_idx } => {
                let profile = self.config.active_profile_mut();
                profile.remove_key_everywhere(key, None);
                if let Some(g) = profile.groups.get_mut(group_idx) {
                    if !g.keys.contains(&key) {
                        g.keys.push(key);
                        g.refresh_auto_name();
                    }
                }
                self.cleanup_empty_groups();
                self.persist_and_sync();
                self.gear_spin_target += 0.45;
                self.show_toast(
                    ctx,
                    format!("Tombol [{}] ditambahkan ke grup", key_short_label(key)),
                );
            }
            BindingTarget::QuickPairFirstKey(first_key) => {
                if first_key == key {
                    self.show_toast(ctx, "Pemilihan pasangan dibatalkan (tombol sama).");
                    return;
                }
                self.add_pair_internal(ctx, first_key, key);
            }
        }
    }

    fn cleanup_empty_groups(&mut self) {
        self.config
            .active_profile_mut()
            .groups
            .retain(|g| !g.keys.is_empty());
    }

    fn add_pair_internal(&mut self, ctx: &egui::Context, k1: KeyId, k2: KeyId) {
        if k1 == k2 {
            return;
        }
        let profile = self.config.active_profile_mut();
        profile.remove_key_everywhere(k1, None);
        profile.remove_key_everywhere(k2, None);
        profile.groups.retain(|g| g.keys.len() >= 2);

        let id = profile.next_group_id();
        let color = profile.next_color_idx();
        let group = KeyGroup::new_pair(id, k1, k2, color);
        profile.groups.push(group);
        let new_idx = profile.groups.len().saturating_sub(1);
        self.selected_group_idx = Some(new_idx);
        self.persist_and_sync();
        self.gear_spin_target += 0.65;
        self.show_toast(
            ctx,
            format!(
                "Pasangan rsnap baru: [{}] <-> [{}]",
                key_short_label(k1),
                key_short_label(k2)
            ),
        );
    }

    fn export_config_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Ekspor Profil & Konfigurasi rsnap")
            .set_file_name("rsnap_profiles.json")
            .add_filter("JSON Config", &["json"])
            .save_file()
        {
            match serde_json::to_string_pretty(&self.config) {
                Ok(json) => match fs::write(&path, json) {
                    Ok(_) => self.show_toast(ctx, format!("Berhasil diekspor ke {}", path.display())),
                    Err(e) => self.show_toast(ctx, format!("Gagal menyimpan file: {}", e)),
                },
                Err(e) => self.show_toast(ctx, format!("Gagal serialisasi JSON: {}", e)),
            }
        }
    }

    fn import_config_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Impor Profil & Konfigurasi rsnap")
            .add_filter("JSON Config", &["json"])
            .pick_file()
        {
            match fs::read_to_string(&path) {
                Ok(raw) => match serde_json::from_str::<AppConfig>(&raw) {
                    Ok(mut imported) => {
                        if imported.profiles.is_empty() {
                            self.show_toast(ctx, "File JSON tidak memiliki profil.");
                            return;
                        }
                        if imported.active_profile_idx >= imported.profiles.len() {
                            imported.active_profile_idx = 0;
                        }
                        apply_theme(ctx, imported.dark_mode);
                        self.config = imported;
                        self.cancel_binding();
                        self.persist_and_sync();
                        self.show_toast(ctx, "Konfigurasi rsnap berhasil diimpor!");
                    }
                    Err(e) => self.show_toast(ctx, format!("Format JSON tidak valid: {}", e)),
                },
                Err(e) => self.show_toast(ctx, format!("Gagal membaca file: {}", e)),
            }
        }
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui, tokens: ThemeTokens) {
        let ctx = ui.ctx().clone();
        let (hook_ok, hook_err) = self.engine.hook_status();

        let gear_anim = ctx.animate_value_with_time(
            Id::new("rsnap_header_gear_spin"),
            self.gear_spin_target,
            0.35,
        );
        let active_glow = ctx.animate_bool_with_time(
            Id::new("rsnap_header_active_glow"),
            self.config.master_enabled,
            0.25,
        );

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 7.0;

            // 1. Rust Gear + Center Keycaps Brand Logo + `rsnap` Wordmark
            let (logo_rect, logo_resp) =
                ui.allocate_exact_size(Vec2::new(34.0, 34.0), Sense::click());
            paint_animated_header_logo(
                ui.painter(),
                logo_rect,
                &self.brand_logo_tex,
                gear_anim - self.gear_spin_target,
                active_glow,
            );
            if logo_resp
                .on_hover_text("rsnap — Open-Source Rust SOCD & Keycap Studio")
                .clicked()
            {
                self.gear_spin_target += 1.2;
            }

            ui.label(
                RichText::new("rsnap")
                    .size(20.0)
                    .strong()
                    .color(tokens.text_primary),
            );

            Frame::NONE
                .fill(tokens.bg_elevated)
                .stroke(Stroke::new(1.0f32, tokens.border_subtle))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(7, 2))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("v1.0")
                            .size(10.5)
                            .strong()
                            .color(tokens.accent_brand),
                    );
                });

            // Low-Level Hook Status Pill with Bootstrap `bi-shield-check`
            let (pill_bg, pill_fg, pill_txt) = if hook_ok {
                (
                    blend(tokens.bg_elevated, tokens.accent_success, 0.18),
                    tokens.accent_success,
                    "LL-HOOK",
                )
            } else {
                (
                    blend(tokens.bg_elevated, tokens.accent_danger, 0.22),
                    tokens.accent_danger,
                    "HOOK ERR",
                )
            };
            Frame::NONE
                .fill(pill_bg)
                .stroke(Stroke::new(1.0f32, blend(tokens.border_subtle, pill_fg, 0.65)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        self.icons.ui_icon(ui, BiIcon::ShieldCheck, 12.0, pill_fg);
                        let resp =
                            ui.label(RichText::new(pill_txt).size(10.5).strong().color(pill_fg));
                        if let Some(err) = &hook_err {
                            resp.on_hover_text(err);
                        } else {
                            resp.on_hover_text(
                                "Windows WH_KEYBOARD_LL & WH_MOUSE_LL aktif (<0.05ms di thread prioritas tertinggi).",
                            );
                        }
                    });
                });

            ui.separator();

            // 2. Master SOCD Animated Switch + Global Hotkey Pill
            Frame::NONE
                .fill(tokens.bg_recessed)
                .stroke(Stroke::new(1.0f32, tokens.border_subtle))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(9, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let ic_col = if self.config.master_enabled {
                            tokens.accent_success
                        } else {
                            tokens.text_muted
                        };
                        self.icons
                            .ui_icon(ui, BiIcon::LightningCharge, 13.0, ic_col);

                        let mut master_on = self.config.master_enabled;
                        if animated_switch(
                            ui,
                            "master_socd_switch",
                            &mut master_on,
                            tokens.accent_success,
                            tokens,
                        )
                        .on_hover_text("Aktifkan atau matikan pemrosesan SOCD secara global")
                        .changed()
                        {
                            self.config.master_enabled = master_on;
                            self.gear_spin_target += 0.8;
                            self.persist_and_sync();
                        }

                        ui.label(
                            RichText::new(if self.config.master_enabled {
                                "AKTIF"
                            } else {
                                "OFF"
                            })
                            .size(11.5)
                            .strong()
                            .color(ic_col),
                        );
                    });
                });

            // Global Hotkey Selector
            let is_listening_hk = self.binding_target == BindingTarget::MasterHotkey;
            let hk_text = if is_listening_hk {
                "Tekan Tombol...".to_string()
            } else if let Some(hk) = self.config.toggle_hotkey {
                format!("Hotkey: {}", key_short_label(hk))
            } else {
                "Hotkey: Nonaktif".to_string()
            };
            if icon_label_button(
                ui,
                &self.icons,
                "btn_master_hotkey",
                BiIcon::Sliders,
                &hk_text,
                if is_listening_hk {
                    BtnVariant::Brand
                } else {
                    BtnVariant::Subtle
                },
                tokens,
            )
            .on_hover_text("Klik untuk mengganti tombol pintas ON/OFF global di dalam game")
            .clicked()
            {
                if is_listening_hk {
                    self.cancel_binding();
                } else {
                    self.start_binding(BindingTarget::MasterHotkey);
                }
            }

            if self.config.toggle_hotkey.is_some()
                && icon_square_button(
                    ui,
                    &self.icons,
                    "btn_clear_hk",
                    BiIcon::XLg,
                    "Matikan hotkey global",
                    false,
                    tokens,
                )
                .clicked()
            {
                self.config.toggle_hotkey = None;
                self.persist_and_sync();
            }

            ui.separator();

            // 3. Profile Studio Controls (ComboBox + Bootstrap Icon Actions)
            let current_prof_name = self.config.active_profile().name.clone();
            let mut switched_idx = None;
            egui::ComboBox::from_id_salt("profile_selector")
                .selected_text(RichText::new(&current_prof_name).size(12.5).strong())
                .width(168.0)
                .show_ui(ui, |ui| {
                    for (idx, p) in self.config.profiles.iter().enumerate() {
                        if ui
                            .selectable_label(idx == self.config.active_profile_idx, &p.name)
                            .clicked()
                        {
                            switched_idx = Some(idx);
                        }
                    }
                });
            if let Some(idx) = switched_idx {
                self.config.active_profile_idx = idx;
                self.selected_group_idx = Some(0);
                self.cancel_binding();
                self.persist_and_sync();
            }

            if icon_square_button(
                ui,
                &self.icons,
                "prof_new",
                BiIcon::PlusLg,
                "Buat profil baru",
                false,
                tokens,
            )
            .clicked()
            {
                let n = self.config.profiles.len() + 1;
                let layout = self.config.active_profile().layout;
                self.config.profiles.push(Profile {
                    name: format!("Profil Custom #{}", n),
                    layout,
                    groups: vec![KeyGroup::new_pair(1, 0x41, 0x44, 0)],
                });
                self.config.active_profile_idx = self.config.profiles.len() - 1;
                self.persist_and_sync();
            }

            if icon_square_button(
                ui,
                &self.icons,
                "prof_rename",
                BiIcon::PencilSquare,
                "Ubah nama profil aktif",
                false,
                tokens,
            )
            .clicked()
            {
                self.rename_profile_buf = self.config.active_profile().name.clone();
                self.rename_profile_modal = true;
            }

            if icon_square_button(
                ui,
                &self.icons,
                "prof_dup",
                BiIcon::Copy,
                "Duplikat profil aktif",
                false,
                tokens,
            )
            .clicked()
            {
                let mut cloned = self.config.active_profile().clone();
                cloned.name = format!("{} (Copy)", cloned.name);
                self.config.profiles.push(cloned);
                self.config.active_profile_idx = self.config.profiles.len() - 1;
                self.persist_and_sync();
            }

            if self.config.profiles.len() > 1
                && icon_square_button(
                    ui,
                    &self.icons,
                    "prof_del",
                    BiIcon::Trash3,
                    "Hapus profil aktif",
                    true,
                    tokens,
                )
                .clicked()
            {
                self.config.profiles.remove(self.config.active_profile_idx);
                if self.config.active_profile_idx >= self.config.profiles.len() {
                    self.config.active_profile_idx = self.config.profiles.len() - 1;
                }
                self.persist_and_sync();
            }

            if icon_square_button(
                ui,
                &self.icons,
                "prof_import",
                BiIcon::Download,
                "Impor profil JSON",
                false,
                tokens,
            )
            .clicked()
            {
                self.import_config_dialog(&ctx);
            }

            if icon_square_button(
                ui,
                &self.icons,
                "prof_export",
                BiIcon::Upload,
                "Ekspor profil JSON",
                false,
                tokens,
            )
            .clicked()
            {
                self.export_config_dialog(&ctx);
            }

            ui.separator();

            // 4. System Tray Minimize + Theme Switch + Explicit Quit
            if icon_square_button(
                ui,
                &self.icons,
                "btn_hide_to_tray",
                BiIcon::TrayMinimize,
                "Sembunyikan ke System Tray sekarang (rsnap tetap berjalan di latar belakang)",
                false,
                tokens,
            )
            .clicked()
            {
                self.tray.hide_to_tray();
            }

            let theme_icon = if self.config.dark_mode {
                BiIcon::Sun
            } else {
                BiIcon::MoonStars
            };
            if icon_square_button(
                ui,
                &self.icons,
                "btn_theme_toggle",
                theme_icon,
                "Ganti Tema Mode Gelap / Mode Terang",
                false,
                tokens,
            )
            .clicked()
            {
                self.config.dark_mode = !self.config.dark_mode;
                apply_theme(&ctx, self.config.dark_mode);
                let _ = self.config.save();
            }

            if icon_square_button(
                ui,
                &self.icons,
                "btn_quit_app",
                BiIcon::Power,
                "Keluar sepenuhnya dari rsnap (matikan hook & tutup proses)",
                true,
                tokens,
            )
            .clicked()
            {
                self.tray.request_quit(&ctx);
            }
        });
    }

    fn render_keyboard_section(
        &mut self,
        ui: &mut egui::Ui,
        tokens: ThemeTokens,
        snap: &TelemetrySnapshot,
    ) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);

        Frame::NONE
            .fill(tokens.bg_card)
            .stroke(Stroke::new(1.0f32, tokens.border_subtle))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(14, 12))
            .show(ui, |ui| {
                // Top Deck Header: Bootstrap Keyboard Icon + Segmented Layout Pill Bar
                ui.horizontal_wrapped(|ui| {
                    self.icons
                        .ui_icon(ui, BiIcon::Keyboard, 16.0, tokens.accent_brand);
                    ui.label(
                        RichText::new("Layout Keyboard:")
                            .size(13.5)
                            .strong()
                            .color(tokens.text_primary),
                    );

                    // Recessed Segmented Layout Track
                    let mut chosen_layout = None;
                    let current_layout = self.config.active_profile().layout;

                    Frame::NONE
                        .fill(tokens.bg_recessed)
                        .stroke(Stroke::new(1.0f32, tokens.border_subtle))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(4, 3))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for &kind in KeyboardLayoutKind::ALL {
                                let selected = kind == current_layout;
                                let pill_id = Id::new(("layout_seg", kind as u8));
                                let sel_t = smoothstep(ctx.animate_bool_with_time(
                                    pill_id,
                                    selected,
                                    0.16,
                                ));

                                let font = FontId::proportional(11.8);
                                let galley = ui.painter().layout_no_wrap(
                                    kind.short_name().to_string(),
                                    font.clone(),
                                    tokens.text_primary,
                                );
                                let sz = Vec2::new(galley.size().x + 16.0, 24.0);
                                let (r, resp) = ui.allocate_exact_size(sz, Sense::click());
                                let hov_t = ctx.animate_bool_with_time(
                                    pill_id.with("h"),
                                    resp.hovered(),
                                    0.12,
                                );

                                let bg = if sel_t > 0.01 {
                                    blend(tokens.bg_recessed, tokens.accent_primary, sel_t)
                                } else {
                                    blend(tokens.bg_recessed, tokens.bg_elevated, hov_t * 0.85)
                                };
                                ui.painter().rect_filled(r, CornerRadius::same(6), bg);
                                let fg = if sel_t > 0.55 {
                                    Color32::WHITE
                                } else {
                                    blend(tokens.text_secondary, tokens.text_primary, hov_t)
                                };
                                ui.painter().text(
                                    r.center(),
                                    Align2::CENTER_CENTER,
                                    kind.short_name(),
                                    font,
                                    fg,
                                );

                                if resp.on_hover_text(kind.description()).clicked() && !selected {
                                    chosen_layout = Some(kind);
                                }
                            }
                        });

                    if let Some(new_kind) = chosen_layout {
                        self.config.active_profile_mut().layout = new_kind;
                        self.cached_layout_kind = new_kind;
                        self.cached_geometry = build_layout(new_kind);
                        self.layout_switched_at = now;
                        let _ = self.config.save();
                    }
                });

                let active_layout = self.config.active_profile().layout;
                if active_layout != self.cached_layout_kind {
                    self.cached_layout_kind = active_layout;
                    self.cached_geometry = build_layout(active_layout);
                    self.layout_switched_at = now;
                }

                ui.add_space(4.0);
                self.draw_visual_keyboard_canvas(ui, tokens, snap, &ctx, now);
                ui.add_space(4.0);

                // Clean Bottom Deck Controls & Interactive Legend Strip
                ui.horizontal_wrapped(|ui| {
                    match self.binding_target {
                        BindingTarget::None => {
                            let mut qp = self.config.quick_pair_mode;
                            if animated_switch(
                                ui,
                                "quick_pair_switch",
                                &mut qp,
                                tokens.accent_primary,
                                tokens,
                            )
                            .on_hover_text(
                                "Klik 2 tombol apa saja pada gambar keyboard untuk otomatis membuat pasangan baru",
                            )
                            .changed()
                            {
                                self.config.quick_pair_mode = qp;
                                let _ = self.config.save();
                            }
                            ui.label(
                                RichText::new("Klik Cepat Pasangan")
                                    .size(12.0)
                                    .strong()
                                    .color(tokens.text_primary),
                            );

                            ui.separator();

                            let mut c2t = self.config.close_to_tray;
                            if animated_switch(
                                ui,
                                "close_to_tray_switch",
                                &mut c2t,
                                tokens.accent_brand,
                                tokens,
                            )
                            .on_hover_text(
                                "Jika aktif, menutup jendela [X] akan menaruh rsnap ke System Tray tanpa mematikan SOCD",
                            )
                            .changed()
                            {
                                self.config.close_to_tray = c2t;
                                let _ = self.config.save();
                            }
                            ui.label(
                                RichText::new("Tutup [X] ke Tray")
                                    .size(12.0)
                                    .strong()
                                    .color(tokens.text_primary),
                            );

                            ui.separator();

                            // Status Legend Dots
                            let draw_dot = |ui: &mut egui::Ui, c: Color32, text: &str| {
                                let (dr, _) =
                                    ui.allocate_exact_size(Vec2::new(9.0, 14.0), Sense::hover());
                                ui.painter().circle_filled(dr.center(), 3.6, c);
                                ui.label(
                                    RichText::new(text).size(11.5).color(tokens.text_muted),
                                );
                            };
                            draw_dot(ui, tokens.accent_success, "Aktif (ON)");
                            draw_dot(ui, tokens.accent_warning, "Ditahan SOCD (HOLD)");
                            ui.label(
                                RichText::new("• Klik Kiri 2 Tombol = Pasangkan • Klik Kanan = Lepas")
                                    .size(11.5)
                                    .color(tokens.text_muted),
                            );
                        }
                        BindingTarget::QuickPairFirstKey(k1) => {
                            Frame::NONE
                                .fill(blend(tokens.bg_elevated, tokens.accent_warning, 0.18))
                                .stroke(Stroke::new(1.2f32, tokens.accent_warning))
                                .corner_radius(CornerRadius::same(7))
                                .inner_margin(Margin::symmetric(10, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        self.icons.ui_icon(
                                            ui,
                                            BiIcon::LightningCharge,
                                            13.0,
                                            tokens.accent_warning,
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Tombol #1 [{}] dipilih — Klik tombol ke-2 di gambar keyboard atau tekan tombol fisik!",
                                                key_short_label(k1)
                                            ))
                                            .size(12.0)
                                            .strong()
                                            .color(tokens.accent_warning),
                                        );
                                        if ui.small_button("Batal").clicked() {
                                            self.cancel_binding();
                                        }
                                    });
                                });
                        }
                        other => {
                            let desc = match other {
                                BindingTarget::ReplaceSlot {
                                    group_idx,
                                    slot_idx,
                                } => format!(
                                    "Menunggu tombol untuk Grup G{} (Slot #{}) — Tekan tombol fisik apa saja atau klik di gambar keyboard!",
                                    group_idx + 1,
                                    slot_idx + 1
                                ),
                                BindingTarget::AppendToGroup { group_idx } => format!(
                                    "Tambah tombol ke Grup G{} — Tekan tombol fisik apa saja atau klik di gambar keyboard!",
                                    group_idx + 1
                                ),
                                BindingTarget::MasterHotkey => {
                                    "Menunggu Hotkey Global — Tekan tombol fisik apa saja atau klik di gambar keyboard!"
                                        .to_string()
                                }
                                _ => String::new(),
                            };

                            Frame::NONE
                                .fill(blend(tokens.bg_elevated, tokens.accent_primary, 0.20))
                                .stroke(Stroke::new(1.2f32, tokens.accent_primary))
                                .corner_radius(CornerRadius::same(7))
                                .inner_margin(Margin::symmetric(10, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        self.icons.ui_icon(
                                            ui,
                                            BiIcon::Keyboard,
                                            14.0,
                                            tokens.accent_primary,
                                        );
                                        ui.label(
                                            RichText::new(desc)
                                                .size(12.0)
                                                .strong()
                                                .color(tokens.text_primary),
                                        );
                                        if ui.small_button("Katalog 250+ VK").clicked() {
                                            self.right_tab = RightPanelTab::AllKeysCatalog;
                                        }
                                        if ui.small_button("Batal").clicked() {
                                            self.cancel_binding();
                                        }
                                    });
                                });
                        }
                    }
                });
            });
    }

    fn draw_visual_keyboard_canvas(
        &mut self,
        ui: &mut egui::Ui,
        tokens: ThemeTokens,
        snap: &TelemetrySnapshot,
        ctx: &egui::Context,
        now: f64,
    ) {
        let mut owner_map: HashMap<KeyId, (usize, usize, u8, bool)> = HashMap::with_capacity(64);
        for (gi, g) in self.config.active_profile().groups.iter().enumerate() {
            for (si, &k) in g.keys.iter().enumerate() {
                owner_map.insert(k, (gi, si, g.color_idx, g.enabled));
            }
        }

        // Smooth cubic layout-switch settle animation (0.18s)
        let elapsed_switch = ((now - self.layout_switched_at) as f32 / 0.18).clamp(0.0, 1.0);
        if elapsed_switch < 1.0 {
            ctx.request_repaint();
        }
        let layout_scale = 0.965 + 0.035 * ease_out_cubic(elapsed_switch);

        // Smooth breathing pulse when waiting for user key selection
        let pulse_wave = if self.binding_target != BindingTarget::None {
            ctx.request_repaint_after(std::time::Duration::from_millis(24));
            ((now * 5.2).sin() as f32 * 0.5) + 0.5
        } else {
            0.5
        };

        let geom = &self.cached_geometry;
        let avail_w = ui.available_width().max(640.0);
        let pad_chassis = 12.0;
        let base_unit_px = ((avail_w - pad_chassis * 2.0) / geom.total_w).clamp(32.0, 55.0);
        let unit_px = base_unit_px * layout_scale;
        let board_w = geom.total_w * base_unit_px + pad_chassis * 2.0;
        let board_h = geom.total_h * base_unit_px + pad_chassis * 2.0;

        let mut clicked_key: Option<KeyId> = None;
        let mut right_clicked_key: Option<KeyId> = None;
        let mut cancel_on_chassis = false;

        ui.horizontal(|ui| {
            let extra_space = ((ui.available_width() - board_w) * 0.5).max(0.0);
            if extra_space > 1.0 {
                ui.add_space(extra_space);
            }

            let (chassis_rect, chassis_resp) =
                ui.allocate_exact_size(Vec2::new(board_w, board_h), Sense::click());
            if chassis_resp.secondary_clicked() && self.binding_target != BindingTarget::None {
                cancel_on_chassis = true;
            }

            let painter = ui.painter();

            // Machined Keyboard Chassis + Subtle Inner Chamfer + Switch Plate
            painter.rect(
                chassis_rect,
                CornerRadius::same(12),
                tokens.bg_kb_chassis,
                Stroke::new(1.5f32, tokens.border_strong),
                StrokeKind::Inside,
            );
            let plate_rect = chassis_rect.shrink(6.0);
            painter.rect(
                plate_rect,
                CornerRadius::same(8),
                tokens.bg_kb_plate,
                Stroke::new(1.0f32, tokens.border_subtle),
                StrokeKind::Inside,
            );

            // Center scaled keys smoothly inside chassis during layout switch
            let content_w = geom.total_w * unit_px;
            let content_h = geom.total_h * unit_px;
            let origin = Pos2::new(
                chassis_rect.center().x - content_w * 0.5,
                chassis_rect.center().y - content_h * 0.5,
            );
            let gap = 2.2;

            for vk in &geom.keys {
                let k_rect = Rect::from_min_size(
                    Pos2::new(origin.x + vk.x * unit_px, origin.y + vk.y * unit_px),
                    Vec2::new(vk.w * unit_px, vk.h * unit_px),
                )
                .shrink(gap);

                let id = Id::new((
                    "rsnap_vk",
                    self.cached_layout_kind as u8,
                    vk.id,
                    vk.x.to_bits(),
                    vk.y.to_bits(),
                ));
                let resp = ui.interact(k_rect, id, Sense::click());

                if resp.clicked() {
                    clicked_key = Some(vk.id);
                }
                if resp.secondary_clicked() {
                    right_clicked_key = Some(vk.id);
                }

                let is_phys = snap.is_phys_down(vk.id);
                let is_virt = snap.is_virt_down(vk.id);
                let is_supp = snap.is_suppressed(vk.id);
                let owner = owner_map.get(&vk.id).copied();

                // Smooth per-keycap animations!
                let press_t = ease_out_cubic(ctx.animate_bool_with_time(
                    id.with("pr"),
                    is_phys || is_virt,
                    0.09,
                ));
                let hov_t = smoothstep(ctx.animate_bool_with_time(
                    id.with("hv"),
                    resp.hovered(),
                    0.13,
                ));
                let virt_t = smoothstep(ctx.animate_bool_with_time(
                    id.with("vt"),
                    is_virt,
                    0.11,
                ));
                let supp_t = smoothstep(ctx.animate_bool_with_time(
                    id.with("sp"),
                    is_supp,
                    0.11,
                ));

                let is_target_slot = match self.binding_target {
                    BindingTarget::QuickPairFirstKey(k1) => k1 == vk.id,
                    BindingTarget::ReplaceSlot {
                        group_idx,
                        slot_idx,
                    } => owner.map(|(gi, si, _, _)| (gi, si)) == Some((group_idx, slot_idx)),
                    _ => false,
                };

                // Base colors
                let (skirt_fill, mut top_fill, mut border_col, mut border_w, mut label_color) =
                    if let Some((gi, _si, c_idx, g_enabled)) = owner {
                        let gc = group_color(c_idx);
                        let active_group = g_enabled && self.config.master_enabled;
                        let factor = if active_group {
                            if tokens.dark { 0.30 } else { 0.22 }
                        } else {
                            0.08
                        };
                        let w: f32 = if self.selected_group_idx == Some(gi) {
                            1.8
                        } else {
                            1.25
                        };
                        (
                            blend(tokens.key_skirt, gc, factor * 0.75),
                            blend(tokens.key_top, gc, factor),
                            if active_group {
                                gc
                            } else {
                                tokens.border_strong
                            },
                            w,
                            tokens.text_primary,
                        )
                    } else {
                        (
                            tokens.key_skirt,
                            tokens.key_top,
                            tokens.key_border,
                            1.0f32,
                            tokens.text_primary,
                        )
                    };

                // Hover interpolation
                if hov_t > 0.01 {
                    top_fill = blend(top_fill, tokens.key_top_hover, hov_t * 0.75);
                    border_col = blend(border_col, tokens.accent_primary, hov_t * 0.85);
                    border_w = border_w.max(1.0 + hov_t * 0.6);
                }

                // Smooth physical press (unmapped)
                if press_t > 0.01 && virt_t < 0.05 && supp_t < 0.05 {
                    top_fill = blend(top_fill, tokens.accent_primary, press_t * 0.32);
                    border_col = blend(border_col, tokens.accent_primary, press_t * 0.85);
                }

                // Smooth active virtual glow + plate halo
                if virt_t > 0.01 {
                    let glow = owner
                        .map(|(_, _, c_idx, _)| group_color(c_idx))
                        .unwrap_or(tokens.accent_success);
                    let halo_alpha = (virt_t * 58.0) as u8;
                    painter.rect_filled(
                        k_rect.expand(2.2 * virt_t),
                        CornerRadius::same(7),
                        Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), halo_alpha),
                    );
                    top_fill = blend(
                        top_fill,
                        glow,
                        virt_t * (if tokens.dark { 0.60 } else { 0.44 }),
                    );
                    border_col = blend(border_col, glow, virt_t);
                    border_w = border_w.max(1.2 + virt_t * 1.0);
                    if tokens.dark && virt_t > 0.5 {
                        label_color = Color32::WHITE;
                    }
                }

                // Smooth SOCD Suppressed (HOLD) transition
                if supp_t > 0.01 {
                    top_fill = blend(top_fill, tokens.accent_warning, supp_t * 0.38);
                    border_col = blend(border_col, tokens.accent_warning, supp_t);
                    border_w = border_w.max(1.2 + supp_t * 0.9);
                }

                // Smooth breathing target capture pulse
                if is_target_slot {
                    let p_col = tokens.accent_brand;
                    let halo_a = (40.0 + pulse_wave * 65.0) as u8;
                    painter.rect_filled(
                        k_rect.expand(1.5 + pulse_wave * 2.0),
                        CornerRadius::same(7),
                        Color32::from_rgba_unmultiplied(p_col.r(), p_col.g(), p_col.b(), halo_a),
                    );
                    top_fill = blend(top_fill, p_col, 0.28 + pulse_wave * 0.18);
                    border_col = p_col;
                    border_w = 2.2;
                }

                // 3D Keycap Base Skirt
                painter.rect(
                    k_rect,
                    CornerRadius::same(6),
                    skirt_fill,
                    Stroke::new(border_w, border_col),
                    StrokeKind::Inside,
                );

                // Smooth Tactile Top Dish Travel (`0.0 .. 2.3px` downward depression!)
                let press_offset = press_t * 2.3;
                let top_rect = Rect::from_min_max(
                    Pos2::new(k_rect.min.x + 2.0, k_rect.min.y + 1.5 + press_offset),
                    Pos2::new(
                        k_rect.max.x - 2.0,
                        (k_rect.max.y - 3.8 + press_offset).min(k_rect.max.y - 1.2),
                    ),
                );
                painter.rect_filled(top_rect, CornerRadius::same(4), top_fill);

                // Subtle top specular highlight edge on keycap dish
                let spec_alpha = if tokens.dark { 22 } else { 110 };
                painter.line_segment(
                    [
                        Pos2::new(top_rect.min.x + 3.0, top_rect.min.y + 0.8),
                        Pos2::new(top_rect.max.x - 3.0, top_rect.min.y + 0.8),
                    ],
                    Stroke::new(1.0f32, Color32::from_white_alpha(spec_alpha)),
                );

                // Group Tag Badge (`G1`, `G2`...)
                if let Some((gi, _si, c_idx, g_enabled)) = owner {
                    let gc = if g_enabled && self.config.master_enabled {
                        group_color(c_idx)
                    } else {
                        tokens.text_muted
                    };
                    painter.text(
                        Pos2::new(top_rect.max.x - 2.8, top_rect.min.y + 1.8),
                        Align2::RIGHT_TOP,
                        format!("G{}", gi + 1),
                        FontId::proportional((unit_px * 0.195).clamp(8.2, 10.2)),
                        gc,
                    );
                }

                // Live State Micro-Indicator (HOLD / ON LED)
                if supp_t > 0.35 {
                    painter.text(
                        Pos2::new(top_rect.min.x + 3.0, top_rect.max.y - 1.5),
                        Align2::LEFT_BOTTOM,
                        "HOLD",
                        FontId::proportional((unit_px * 0.185).clamp(7.8, 9.4)),
                        tokens.accent_warning,
                    );
                } else if virt_t > 0.25 {
                    painter.circle_filled(
                        Pos2::new(top_rect.min.x + 5.5, top_rect.max.y - 4.8),
                        2.5 * virt_t.max(0.6),
                        tokens.accent_success,
                    );
                }

                // Main Keycap Legend
                let font_px = if vk.label.len() <= 2 {
                    (unit_px * 0.30).clamp(10.2, 14.8)
                } else if vk.label.len() <= 4 {
                    (unit_px * 0.235).clamp(8.8, 12.2)
                } else {
                    (unit_px * 0.205).clamp(8.0, 10.8)
                };
                painter.text(
                    top_rect.center(),
                    Align2::CENTER_CENTER,
                    vk.label,
                    FontId::proportional(font_px),
                    label_color,
                );

                if resp.hovered() {
                    resp.on_hover_ui(|ui| {
                        ui.label(RichText::new(key_full_name(vk.id)).strong());
                        if let Some((gi, si, _, _)) = owner {
                            if let Some(g) = self.config.active_profile().groups.get(gi) {
                                ui.label(
                                    RichText::new(format!(
                                        "Grup G{}: {} (Slot #{}, {})",
                                        gi + 1,
                                        g.name,
                                        si + 1,
                                        g.mode.short_label()
                                    ))
                                    .color(group_color(g.color_idx)),
                                );
                            }
                            ui.label(
                                RichText::new("Klik Kiri: Ganti tombol  •  Klik Kanan: Lepas dari grup")
                                    .size(11.5)
                                    .color(tokens.text_muted),
                            );
                        } else if self.config.quick_pair_mode {
                            ui.label(
                                RichText::new("Klik Kiri: Pilih untuk membuat pasangan rsnap baru")
                                    .size(11.5)
                                    .color(tokens.accent_primary),
                            );
                        }
                    });
                }
            }
        });

        if cancel_on_chassis {
            self.cancel_binding();
        }
        if let Some(k) = right_clicked_key {
            if self.binding_target != BindingTarget::None {
                self.cancel_binding();
            } else if let Some((gi, si)) = self.config.active_profile().find_key(k) {
                let removed_group = {
                    let profile = self.config.active_profile_mut();
                    let mut drop_whole = false;
                    if let Some(g) = profile.groups.get_mut(gi) {
                        if g.keys.len() <= 2 {
                            drop_whole = true;
                        } else {
                            g.keys.remove(si);
                            g.refresh_auto_name();
                        }
                    }
                    if drop_whole {
                        profile.groups.remove(gi);
                    }
                    drop_whole
                };
                self.persist_and_sync();
                if removed_group {
                    self.show_toast(
                        ctx,
                        format!(
                            "Pasangan Grup G{} dihapus lewat klik kanan pada [{}]",
                            gi + 1,
                            key_short_label(k)
                        ),
                    );
                } else {
                    self.show_toast(
                        ctx,
                        format!("Tombol [{}] dilepas dari Grup G{}", key_short_label(k), gi + 1),
                    );
                }
            }
        } else if let Some(k) = clicked_key {
            match self.binding_target {
                BindingTarget::None => {
                    if let Some((gi, si)) = self.config.active_profile().find_key(k) {
                        self.selected_group_idx = Some(gi);
                        self.start_binding(BindingTarget::ReplaceSlot {
                            group_idx: gi,
                            slot_idx: si,
                        });
                    } else if self.config.quick_pair_mode {
                        self.start_binding(BindingTarget::QuickPairFirstKey(k));
                    } else if let Some(sel_gi) = self.selected_group_idx {
                        if sel_gi < self.config.active_profile().groups.len() {
                            self.binding_target =
                                BindingTarget::AppendToGroup { group_idx: sel_gi };
                            self.commit_bound_key(ctx, k);
                        } else {
                            self.start_binding(BindingTarget::QuickPairFirstKey(k));
                        }
                    } else {
                        self.start_binding(BindingTarget::QuickPairFirstKey(k));
                    }
                }
                _ => {
                    self.commit_bound_key(ctx, k);
                }
            }
        }
    }

    fn render_groups_panel(
        &mut self,
        ui: &mut egui::Ui,
        tokens: ThemeTokens,
        snap: &TelemetrySnapshot,
    ) {
        let ctx = ui.ctx().clone();

        Frame::NONE
            .fill(tokens.bg_card)
            .stroke(Stroke::new(1.0f32, tokens.border_subtle))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                // Studio Header Row
                ui.horizontal_wrapped(|ui| {
                    self.icons
                        .ui_icon(ui, BiIcon::Sliders, 15.0, tokens.accent_primary);

                    let group_count = self.config.active_profile().groups.len();
                    let total_mapped_keys: usize = self
                        .config
                        .active_profile()
                        .groups
                        .iter()
                        .map(|g| g.keys.len())
                        .sum();

                    ui.label(
                        RichText::new("Grup & Pasangan Key")
                            .size(15.0)
                            .strong()
                            .color(tokens.text_primary),
                    );

                    Frame::NONE
                        .fill(tokens.bg_elevated)
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} Grup • {} Tombol",
                                    group_count, total_mapped_keys
                                ))
                                .size(11.0)
                                .strong()
                                .color(tokens.text_secondary),
                            );
                        });

                    if icon_label_button(
                        ui,
                        &self.icons,
                        "btn_add_new_pair",
                        BiIcon::PlusLg,
                        "Pasangan Baru",
                        BtnVariant::Primary,
                        tokens,
                    )
                    .on_hover_text(
                        "Buat pasangan baru dan langsung pilih tombol pertama lewat fisik atau klik keyboard",
                    )
                    .clicked()
                    {
                        let (k1, k2) = self.find_first_unused_pair();
                        self.add_pair_internal(&ctx, k1, k2);
                        let new_gi = self.config.active_profile().groups.len() - 1;
                        self.start_binding(BindingTarget::ReplaceSlot {
                            group_idx: new_gi,
                            slot_idx: 0,
                        });
                    }

                    if icon_label_button(
                        ui,
                        &self.icons,
                        "btn_open_all_vk",
                        BiIcon::Grid3x3Gap,
                        "Katalog 250+ VK",
                        BtnVariant::Subtle,
                        tokens,
                    )
                    .on_hover_text("Buka katalog lengkap semua kode tombol Windows (F13-F24, Media, Numpad, Simbol, Hex)")
                    .clicked()
                    {
                        self.right_tab = RightPanelTab::AllKeysCatalog;
                    }

                    if !self.config.active_profile().groups.is_empty()
                        && icon_label_button(
                            ui,
                            &self.icons,
                            "btn_clear_all_groups",
                            BiIcon::Trash3,
                            "Reset",
                            BtnVariant::DangerSubtle,
                            tokens,
                        )
                        .on_hover_text("Hapus seluruh pasangan tombol pada profil ini")
                        .clicked()
                    {
                        self.cancel_binding();
                        self.config.active_profile_mut().groups.clear();
                        self.persist_and_sync();
                        self.show_toast(&ctx, "Semua pasangan tombol pada profil ini direset.");
                    }
                });

                // 1-Click Quick Add Preset Chips
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.label(
                        RichText::new("Preset:")
                            .size(11.5)
                            .strong()
                            .color(tokens.text_muted),
                    );
                    let presets: &[(&str, KeyId, KeyId)] = &[
                        ("A ↔ D", 0x41, 0x44),
                        ("W ↔ S", 0x57, 0x53),
                        ("Q ↔ E", 0x51, 0x45),
                        ("Kiri ↔ Kanan", 0x25, 0x27),
                        ("Atas ↔ Bawah", 0x26, 0x28),
                        ("LShift ↔ LCtrl", 0xA0, 0xA2),
                        ("Z ↔ C", 0x5A, 0x43),
                        ("Num4 ↔ Num6", 0x64, 0x66),
                        ("MB4 ↔ MB5", 0x05, 0x06),
                    ];
                    for &(label, k1, k2) in presets {
                        if ui
                            .small_button(format!("+ {}", label))
                            .on_hover_text(format!("Tambahkan pasangan {}", label))
                            .clicked()
                        {
                            self.cancel_binding();
                            self.add_pair_internal(&ctx, k1, k2);
                        }
                    }
                });

                ui.separator();

                let mut config_dirty = false;
                let mut delete_group_idx: Option<usize> = None;
                let mut remove_slot: Option<(usize, usize)> = None;
                let mut start_bind_req: Option<BindingTarget> = None;
                let mut cancel_bind_req = false;

                egui::ScrollArea::vertical()
                    .id_salt("groups_scroll_area")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let groups_len = self.config.active_profile().groups.len();
                        if groups_len == 0 {
                            ui.add_space(28.0);
                            ui.vertical_centered(|ui| {
                                self.icons.ui_icon(
                                    ui,
                                    BiIcon::Keyboard,
                                    28.0,
                                    tokens.text_muted,
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("Belum ada grup tombol aktif")
                                        .size(14.5)
                                        .strong()
                                        .color(tokens.text_secondary),
                                );
                                ui.label(
                                    RichText::new(
                                        "Klik 2 tombol apa saja langsung pada Gambar Keyboard di atas, atau gunakan tombol '+ Pasangan Baru' & Preset.",
                                    )
                                    .size(12.0)
                                    .color(tokens.text_muted),
                                );
                            });
                            return;
                        }

                        let current_binding = self.binding_target;
                        let selected_gi = self.selected_group_idx;

                        for (gi, g) in self
                            .config
                            .active_profile_mut()
                            .groups
                            .iter_mut()
                            .enumerate()
                        {
                            let gc = group_color(g.color_idx);
                            let is_selected = selected_gi == Some(gi);
                            let sel_t = smoothstep(ctx.animate_bool_with_time(
                                Id::new(("grp_sel", g.id)),
                                is_selected,
                                0.15,
                            ));
                            let card_border = Stroke::new(
                                1.0 + sel_t * 0.6,
                                blend(tokens.border_subtle, gc, 0.25 + sel_t * 0.75),
                            );

                            let card_resp = Frame::NONE
                                .fill(blend(
                                    tokens.bg_recessed,
                                    gc,
                                    if g.enabled { 0.06 } else { 0.015 },
                                ))
                                .stroke(card_border)
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin {
                                    left: 14,
                                    right: 10,
                                    top: 9,
                                    bottom: 9,
                                })
                                .show(ui, |ui| {
                                    // Top Row: Animated Enable Switch, Color Badge, Group Name, Mode, Trash Icon
                                    ui.horizontal_wrapped(|ui| {
                                        if animated_switch(
                                            ui,
                                            ("grp_sw", g.id),
                                            &mut g.enabled,
                                            gc,
                                            tokens,
                                        )
                                        .on_hover_text("Aktifkan atau nonaktifkan grup ini")
                                        .changed()
                                        {
                                            config_dirty = true;
                                        }

                                        let swatch_btn = egui::Button::new(
                                            RichText::new(format!("G{}", gi + 1))
                                                .size(11.0)
                                                .strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(gc)
                                        .corner_radius(CornerRadius::same(5));

                                        if ui
                                            .add(swatch_btn)
                                            .on_hover_text(
                                                "Klik untuk mengganti warna penanda grup di gambar keyboard",
                                            )
                                            .clicked()
                                        {
                                            g.color_idx = ((g.color_idx as usize + 1)
                                                % GROUP_PALETTE.len())
                                                as u8;
                                            self.selected_group_idx = Some(gi);
                                            config_dirty = true;
                                        }

                                        let name_resp = ui.add(
                                            egui::TextEdit::singleline(&mut g.name)
                                                .desired_width(150.0)
                                                .hint_text("Nama grup..."),
                                        );
                                        if name_resp.changed() {
                                            config_dirty = true;
                                        }
                                        if name_resp.gained_focus() {
                                            self.selected_group_idx = Some(gi);
                                        }

                                        egui::ComboBox::from_id_salt(("socd_mode", g.id, gi))
                                            .selected_text(
                                                RichText::new(g.mode.short_label()).size(12.0),
                                            )
                                            .width(172.0)
                                            .show_ui(ui, |ui| {
                                                for &m in SocdMode::ALL {
                                                    if ui
                                                        .selectable_label(
                                                            g.mode == m,
                                                            m.short_label(),
                                                        )
                                                        .on_hover_text(m.description())
                                                        .clicked()
                                                    {
                                                        g.mode = m;
                                                        config_dirty = true;
                                                    }
                                                }
                                            });

                                        if icon_square_button(
                                            ui,
                                            &self.icons,
                                            ("del_grp", g.id),
                                            BiIcon::Trash3,
                                            "Hapus grup ini",
                                            true,
                                            tokens,
                                        )
                                        .clicked()
                                        {
                                            delete_group_idx = Some(gi);
                                        }
                                    });

                                    ui.add_space(5.0);

                                    // Bottom Row: Tactile Keycap Slot Chips + Bootstrap `bi-arrow-left-right` + `+ Tombol`
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let key_len = g.keys.len();

                                        for (si, &k) in g.keys.iter().enumerate() {
                                            let is_listening = current_binding
                                                == BindingTarget::ReplaceSlot {
                                                    group_idx: gi,
                                                    slot_idx: si,
                                                };
                                            let is_virt = snap.is_virt_down(k);
                                            let is_supp = snap.is_suppressed(k);

                                            let slot_id = Id::new(("slot_chip", g.id, si));
                                            let v_anim = smoothstep(ctx.animate_bool_with_time(
                                                slot_id.with("v"),
                                                is_virt,
                                                0.11,
                                            ));
                                            let s_anim = smoothstep(ctx.animate_bool_with_time(
                                                slot_id.with("s"),
                                                is_supp,
                                                0.11,
                                            ));

                                            let btn_text = if is_listening {
                                                "Tekan / Klik...".to_string()
                                            } else if is_supp {
                                                format!("{} • HOLD", key_short_label(k))
                                            } else if is_virt {
                                                format!("{} • ON", key_short_label(k))
                                            } else {
                                                key_short_label(k)
                                            };

                                            let mut fill = blend(tokens.bg_elevated, gc, 0.14);
                                            let mut stroke_c = blend(tokens.border_strong, gc, 0.70);
                                            if v_anim > 0.01 {
                                                fill = blend(fill, gc, v_anim * 0.45);
                                                stroke_c = gc;
                                            }
                                            if s_anim > 0.01 {
                                                fill = blend(
                                                    fill,
                                                    tokens.accent_warning,
                                                    s_anim * 0.35,
                                                );
                                                stroke_c = tokens.accent_warning;
                                            }
                                            if is_listening {
                                                fill = blend(
                                                    tokens.bg_elevated,
                                                    tokens.accent_brand,
                                                    0.32,
                                                );
                                                stroke_c = tokens.accent_brand;
                                            }

                                            let key_btn = egui::Button::new(
                                                RichText::new(btn_text)
                                                    .size(13.0)
                                                    .strong()
                                                    .color(tokens.text_primary),
                                            )
                                            .min_size(Vec2::new(76.0, 31.0))
                                            .fill(fill)
                                            .stroke(Stroke::new(1.3f32, stroke_c))
                                            .corner_radius(CornerRadius::same(7));

                                            let resp = ui.add(key_btn).on_hover_text(format!(
                                                "{}\nKlik untuk mengganti tombol ini",
                                                key_full_name(k)
                                            ));

                                            if resp.clicked() {
                                                self.selected_group_idx = Some(gi);
                                                if is_listening {
                                                    cancel_bind_req = true;
                                                } else {
                                                    start_bind_req =
                                                        Some(BindingTarget::ReplaceSlot {
                                                            group_idx: gi,
                                                            slot_idx: si,
                                                        });
                                                }
                                            }

                                            if key_len > 2
                                                && icon_square_button(
                                                    ui,
                                                    &self.icons,
                                                    ("rm_slot", g.id, si),
                                                    BiIcon::XLg,
                                                    "Lepas tombol ini dari grup",
                                                    false,
                                                    tokens,
                                                )
                                                .clicked()
                                            {
                                                remove_slot = Some((gi, si));
                                            }

                                            if si + 1 < key_len {
                                                self.icons.ui_icon(
                                                    ui,
                                                    BiIcon::ArrowLeftRight,
                                                    13.0,
                                                    tokens.text_muted,
                                                );
                                            }
                                        }

                                        let is_appending = current_binding
                                            == BindingTarget::AppendToGroup { group_idx: gi };
                                        let append_txt = if is_appending {
                                            "Menunggu..."
                                        } else {
                                            "Tombol"
                                        };
                                        if icon_label_button(
                                            ui,
                                            &self.icons,
                                            ("append_k", g.id),
                                            BiIcon::PlusLg,
                                            append_txt,
                                            if is_appending {
                                                BtnVariant::Brand
                                            } else {
                                                BtnVariant::Subtle
                                            },
                                            tokens,
                                        )
                                        .on_hover_text(
                                            "Tambahkan tombol ke-3, ke-4, dst. ke dalam grup SOCD ini",
                                        )
                                        .clicked()
                                        {
                                            self.selected_group_idx = Some(gi);
                                            if is_appending {
                                                cancel_bind_req = true;
                                            } else {
                                                start_bind_req =
                                                    Some(BindingTarget::AppendToGroup {
                                                        group_idx: gi,
                                                    });
                                            }
                                        }
                                    });
                                });

                            // Signature 4px left vertical accent stripe inside the group card
                            let stripe_rect = Rect::from_min_max(
                                Pos2::new(
                                    card_resp.response.rect.min.x + 3.0,
                                    card_resp.response.rect.min.y + 7.0,
                                ),
                                Pos2::new(
                                    card_resp.response.rect.min.x + 6.5,
                                    card_resp.response.rect.max.y - 7.0,
                                ),
                            );
                            ui.painter().rect_filled(
                                stripe_rect,
                                CornerRadius::same(2),
                                if g.enabled { gc } else { tokens.border_strong },
                            );

                            ui.add_space(5.0);
                        }
                    });

                if cancel_bind_req {
                    self.cancel_binding();
                }
                if let Some(req) = start_bind_req {
                    self.start_binding(req);
                }
                if let Some((gi, si)) = remove_slot {
                    if let Some(g) = self.config.active_profile_mut().groups.get_mut(gi) {
                        if g.keys.len() > 2 && si < g.keys.len() {
                            g.keys.remove(si);
                            g.refresh_auto_name();
                            config_dirty = true;
                        }
                    }
                }
                if let Some(gi) = delete_group_idx {
                    self.cancel_binding();
                    let groups = &mut self.config.active_profile_mut().groups;
                    if gi < groups.len() {
                        groups.remove(gi);
                        config_dirty = true;
                    }
                }
                if config_dirty {
                    self.persist_and_sync();
                }
            });
    }

    fn render_right_panel(
        &mut self,
        ui: &mut egui::Ui,
        tokens: ThemeTokens,
        snap: &TelemetrySnapshot,
    ) {
        let ctx = ui.ctx().clone();

        Frame::NONE
            .fill(tokens.bg_card)
            .stroke(Stroke::new(1.0f32, tokens.border_subtle))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                // Segmented Inspector Tab Bar with Bootstrap Icons
                Frame::NONE
                    .fill(tokens.bg_recessed)
                    .stroke(Stroke::new(1.0f32, tokens.border_subtle))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(4, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let tabs = [
                                (
                                    RightPanelTab::LiveMonitor,
                                    BiIcon::Activity,
                                    "Monitor & Tes",
                                ),
                                (
                                    RightPanelTab::AllKeysCatalog,
                                    BiIcon::Grid3x3Gap,
                                    "Semua Tombol (250+)",
                                ),
                            ];
                            let each_w = ((ui.available_width() - 6.0) * 0.5).max(100.0);
                            for (tab, ic, title) in tabs {
                                let selected = self.right_tab == tab;
                                let tid = Id::new(("insp_tab", title));
                                let sel_t = smoothstep(ctx.animate_bool_with_time(
                                    tid,
                                    selected,
                                    0.16,
                                ));
                                let (r, resp) =
                                    ui.allocate_exact_size(Vec2::new(each_w, 26.0), Sense::click());
                                let hov_t = ctx.animate_bool_with_time(
                                    tid.with("h"),
                                    resp.hovered(),
                                    0.12,
                                );

                                let bg = if sel_t > 0.01 {
                                    blend(tokens.bg_recessed, tokens.accent_primary, sel_t)
                                } else {
                                    blend(tokens.bg_recessed, tokens.bg_elevated, hov_t * 0.85)
                                };
                                ui.painter().rect_filled(r, CornerRadius::same(6), bg);

                                let fg = if sel_t > 0.55 {
                                    Color32::WHITE
                                } else {
                                    blend(tokens.text_secondary, tokens.text_primary, hov_t)
                                };

                                let galley = ui.painter().layout_no_wrap(
                                    title.to_string(),
                                    FontId::proportional(12.0),
                                    fg,
                                );
                                let total_content_w = 13.0 + 5.5 + galley.size().x;
                                let start_x = r.center().x - total_content_w * 0.5;
                                let ir = Rect::from_center_size(
                                    Pos2::new(start_x + 6.5, r.center().y),
                                    Vec2::splat(13.0),
                                );
                                self.icons.paint(ui.painter(), ic, ir, fg);
                                ui.painter().text(
                                    Pos2::new(ir.max.x + 5.5, r.center().y),
                                    Align2::LEFT_CENTER,
                                    title,
                                    FontId::proportional(12.0),
                                    fg,
                                );

                                if resp.clicked() {
                                    self.right_tab = tab;
                                }
                            }
                        });
                    });

                ui.add_space(6.0);

                match self.right_tab {
                    RightPanelTab::LiveMonitor => {
                        self.render_live_monitor_tab(ui, tokens, snap);
                    }
                    RightPanelTab::AllKeysCatalog => {
                        self.render_all_keys_catalog_tab(ui, tokens, &ctx);
                    }
                }
            });
    }

    fn render_live_monitor_tab(
        &mut self,
        ui: &mut egui::Ui,
        tokens: ThemeTokens,
        snap: &TelemetrySnapshot,
    ) {
        ui.horizontal(|ui| {
            self.icons
                .ui_icon(ui, BiIcon::LightningCharge, 13.5, tokens.accent_brand);
            ui.label(
                RichText::new(format!("Intervensi SOCD: {}", snap.total_interventions))
                    .strong()
                    .color(tokens.text_primary),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if icon_square_button(
                    ui,
                    &self.icons,
                    "btn_reset_stats",
                    BiIcon::ArrowCounterclockwise,
                    "Reset penghitung & riwayat log SOCD",
                    false,
                    tokens,
                )
                .clicked()
                {
                    self.engine.clear_stats();
                }
            });
        });

        ui.add_space(4.0);

        let fmt_keys = |list: &[KeyId]| -> String {
            if list.is_empty() {
                "—".to_string()
            } else {
                list.iter()
                    .map(|&k| key_short_label(k))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        };

        Frame::NONE
            .fill(tokens.bg_recessed)
            .stroke(Stroke::new(1.0f32, tokens.border_subtle))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    RichText::new(format!(
                        "Fisik Ditahan :  {}",
                        fmt_keys(&snap.physically_down)
                    ))
                    .size(12.0)
                    .color(tokens.text_secondary),
                );
                ui.label(
                    RichText::new(format!(
                        "Output Aktif  :  {}",
                        fmt_keys(&snap.virtually_down)
                    ))
                    .size(12.0)
                    .strong()
                    .color(tokens.accent_success),
                );
                ui.label(
                    RichText::new(format!(
                        "SOCD Hold     :  {}",
                        fmt_keys(&snap.suppressed_keys)
                    ))
                    .size(12.0)
                    .color(tokens.accent_warning),
                );
            });

        ui.add_space(6.0);

        ui.label(
            RichText::new("Area Tes Counter-Strafe Langsung:")
                .size(12.0)
                .strong()
                .color(tokens.text_primary),
        );
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.test_typing_buffer)
                    .desired_width(ui.available_width() - 38.0)
                    .hint_text("Klik di sini, tahan A & tap D..."),
            );
            if icon_square_button(
                ui,
                &self.icons,
                "btn_clear_test",
                BiIcon::XLg,
                "Bersihkan kotak tes",
                false,
                tokens,
            )
            .clicked()
            {
                self.test_typing_buffer.clear();
            }
        });

        ui.add_space(6.0);
        ui.label(
            RichText::new("Log Transisi Real-Time:")
                .size(12.0)
                .strong()
                .color(tokens.text_secondary),
        );

        egui::ScrollArea::vertical()
            .id_salt("socd_logs_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if snap.recent_logs.is_empty() {
                    ui.label(
                        RichText::new(
                            "Tekan dua tombol berlawanan (misal tahan A lalu tekan D) untuk melihat transisi rsnap secara real-time.",
                        )
                        .size(11.5)
                        .color(tokens.text_muted),
                    );
                } else {
                    for entry in snap.recent_logs.iter().rev() {
                        Frame::NONE
                            .fill(tokens.bg_recessed)
                            .corner_radius(CornerRadius::same(5))
                            .inner_margin(Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new(entry)
                                        .monospace()
                                        .size(11.2)
                                        .color(tokens.text_primary),
                                );
                            });
                    }
                }
            });
    }

    fn render_all_keys_catalog_tab(
        &mut self,
        ui: &mut egui::Ui,
        tokens: ThemeTokens,
        ctx: &egui::Context,
    ) {
        // Search Input with Bootstrap `bi-search`
        ui.horizontal(|ui| {
            self.icons
                .ui_icon(ui, BiIcon::Search, 13.5, tokens.text_muted);
            let reserve = if self.catalog_search.is_empty() {
                8.0
            } else {
                40.0
            };
            ui.add(
                egui::TextEdit::singleline(&mut self.catalog_search)
                    .desired_width((ui.available_width() - reserve).max(80.0))
                    .hint_text("Cari tombol (F13, RShift, Vol, Num, 0xE2)..."),
            );
            if !self.catalog_search.is_empty()
                && icon_square_button(
                    ui,
                    &self.icons,
                    "clr_cat_search",
                    BiIcon::XLg,
                    "Bersihkan pencarian",
                    false,
                    tokens,
                )
                .clicked()
            {
                self.catalog_search.clear();
            }
        });

        // Category Filter Chips
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            if ui
                .selectable_label(self.catalog_category.is_none(), "Semua")
                .clicked()
            {
                self.catalog_category = None;
            }
            for &cat in KeyCategory::ALL {
                if ui
                    .selectable_label(self.catalog_category == Some(cat), cat.label())
                    .clicked()
                {
                    self.catalog_category = Some(cat);
                }
            }
        });

        // Custom Hex VK Binder
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("VK Hex:")
                    .size(11.5)
                    .color(tokens.text_secondary),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.custom_hex_input)
                    .desired_width(60.0)
                    .hint_text("0x7C"),
            );
            if icon_label_button(
                ui,
                &self.icons,
                "btn_bind_hex",
                BiIcon::CheckLg,
                "Pasang Hex",
                BtnVariant::Subtle,
                tokens,
            )
            .clicked()
            {
                let trimmed = self
                    .custom_hex_input
                    .trim()
                    .trim_start_matches("0x")
                    .trim_start_matches("0X");
                if let Ok(code) = u16::from_str_radix(trimmed, 16) {
                    if (0x03..=0xFE).contains(&code) && !matches!(code, 0x10..=0x12) {
                        self.apply_catalog_key_click(ctx, code);
                    } else {
                        self.show_toast(
                            ctx,
                            "Gunakan kode VK 0x03 s/d 0xFE (untuk Shift/Ctrl/Alt gunakan L/R 0xA0-0xA5).",
                        );
                    }
                } else {
                    self.show_toast(ctx, "Format Hex tidak valid (contoh: 0x7C).");
                }
            }
        });

        ui.separator();

        let query = self.catalog_search.trim().to_lowercase();
        let cat_filter = self.catalog_category;
        let mut picked_key: Option<KeyId> = None;

        egui::ScrollArea::vertical()
            .id_salt("all_keys_catalog_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                    for meta in all_keys() {
                        if let Some(cf) = cat_filter {
                            if meta.category != cf {
                                continue;
                            }
                        }
                        if !query.is_empty() {
                            let hex = format!("0x{:02x}", meta.id);
                            if !meta.short_label.to_lowercase().contains(&query)
                                && !meta.full_name.to_lowercase().contains(&query)
                                && !hex.contains(&query)
                            {
                                continue;
                            }
                        }

                        let mapped_owner = self.config.active_profile().find_key(meta.id);
                        let is_first_qp =
                            self.binding_target == BindingTarget::QuickPairFirstKey(meta.id);

                        let (fill, stroke) = if is_first_qp {
                            (
                                blend(tokens.bg_elevated, tokens.accent_warning, 0.34),
                                Stroke::new(1.5f32, tokens.accent_warning),
                            )
                        } else if let Some((gi, _)) = mapped_owner {
                            let gc =
                                group_color(self.config.active_profile().groups[gi].color_idx);
                            (
                                blend(tokens.bg_elevated, gc, 0.24),
                                Stroke::new(1.2f32, gc),
                            )
                        } else {
                            (tokens.bg_elevated, Stroke::new(1.0f32, tokens.border_subtle))
                        };

                        let btn = egui::Button::new(
                            RichText::new(&meta.short_label)
                                .size(11.8)
                                .color(tokens.text_primary),
                        )
                        .min_size(Vec2::new(54.0, 26.0))
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(6));

                        if ui
                            .add(btn)
                            .on_hover_text(format!(
                                "{} (VK 0x{:02X}{})\nKategori: {}\nKlik untuk memasang tombol ini",
                                meta.full_name,
                                meta.id,
                                if meta.default_extended {
                                    " • Extended"
                                } else {
                                    ""
                                },
                                meta.category.label()
                            ))
                            .clicked()
                        {
                            picked_key = Some(meta.id);
                        }
                    }
                });
            });

        if let Some(k) = picked_key {
            self.apply_catalog_key_click(ctx, k);
        }
    }

    fn apply_catalog_key_click(&mut self, ctx: &egui::Context, k: KeyId) {
        if self.binding_target != BindingTarget::None {
            self.commit_bound_key(ctx, k);
        } else {
            self.start_binding(BindingTarget::QuickPairFirstKey(k));
            self.show_toast(
                ctx,
                format!(
                    "Tombol #1 [{}] dipilih — pilih tombol ke-2 untuk membuat pasangan!",
                    key_short_label(k)
                ),
            );
        }
    }

    fn find_first_unused_pair(&self) -> (KeyId, KeyId) {
        let candidates: &[(KeyId, KeyId)] = &[
            (0x41, 0x44),
            (0x57, 0x53),
            (0x51, 0x45),
            (0x25, 0x27),
            (0x26, 0x28),
            (0x5A, 0x43),
            (0xA0, 0xA2),
            (0x31, 0x32),
            (0x33, 0x34),
        ];
        let prof = self.config.active_profile();
        for &(a, b) in candidates {
            if prof.find_key(a).is_none() && prof.find_key(b).is_none() {
                return (a, b);
            }
        }
        let mut free = Vec::with_capacity(2);
        for meta in all_keys() {
            if prof.find_key(meta.id).is_none() {
                free.push(meta.id);
                if free.len() == 2 {
                    return (free[0], free[1]);
                }
            }
        }
        (0x41, 0x44)
    }

    fn render_rename_modal(&mut self, ctx: &egui::Context) {
        if !self.rename_profile_modal {
            return;
        }
        let mut open = self.rename_profile_modal;
        let mut save_clicked = false;
        egui::Window::new("Ubah Nama Profil")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label("Masukkan nama profil:");
                let resp = ui.text_edit_singleline(&mut self.rename_profile_buf);
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    save_clicked = true;
                }
                ui.horizontal(|ui| {
                    if ui.button("Simpan").clicked() {
                        save_clicked = true;
                    }
                    if ui.button("Batal").clicked() {
                        self.rename_profile_modal = false;
                    }
                });
            });

        if !open {
            self.rename_profile_modal = false;
        }
        if save_clicked {
            let trimmed = self.rename_profile_buf.trim();
            if !trimmed.is_empty() {
                self.config.active_profile_mut().name = trimmed.to_string();
                let _ = self.config.save();
            }
            self.rename_profile_modal = false;
        }
    }
}

impl eframe::App for RsnapApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Intercept window close `[X]` and minimize smoothly to System Tray when enabled!
        if ctx.input(|i| i.viewport().close_requested()) && !self.tray.is_quit_requested() {
            if self.config.close_to_tray {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.tray.hide_to_tray();
                return;
            } else {
                self.tray.remove_tray_icon();
            }
        }

        // 2. Drain System Tray menu events
        for ev in self.tray.drain_events() {
            match ev {
                TrayEvent::RestoreWindow => {
                    self.tray.restore_from_tray(ctx);
                }
                TrayEvent::ToggleMaster => {
                    self.config.master_enabled = !self.config.master_enabled;
                    self.gear_spin_target += 0.8;
                    self.persist_and_sync();
                }
                TrayEvent::QuitApp => {
                    self.tray.request_quit(ctx);
                }
            }
        }

        // 3. Sync physical hotkey toggles
        if let Some(new_master) = self.engine.take_hotkey_toggle_event() {
            self.config.master_enabled = new_master;
            self.tray.sync_master_state(new_master);
            self.gear_spin_target += 0.8;
            let _ = self.config.save();
        }

        // 4. Commit captured physical key if listening
        if let Some(captured_key) = self.engine.take_captured_key() {
            if self.binding_target != BindingTarget::None {
                self.commit_bound_key(ctx, captured_key);
            }
        }

        let snap = self.engine.snapshot();
        if snap.total_interventions != self.last_interventions_seen {
            self.last_interventions_seen = snap.total_interventions;
            self.gear_spin_target += 0.25;
        }

        let tokens = ThemeTokens::for_mode(self.config.dark_mode);

        // Header Bar
        egui::TopBottomPanel::top("rsnap_top_header")
            .frame(
                Frame::NONE
                    .fill(tokens.bg_card)
                    .stroke(Stroke::new(1.0f32, tokens.border_subtle))
                    .inner_margin(Margin::symmetric(14, 9)),
            )
            .show(ctx, |ui| {
                self.render_top_bar(ui, tokens);
            });

        // Animated Toast / Status Footer Bar
        let now = ctx.input(|i| i.time);
        let mut active_toast: Option<(String, f32)> = None;
        if let Some((msg, start_t, end_t)) = &self.status_toast {
            if now > *end_t {
                self.status_toast = None;
            } else {
                let fade_in = ((now - *start_t) as f32 / 0.16).clamp(0.0, 1.0);
                let fade_out = ((*end_t - now) as f32 / 0.25).clamp(0.0, 1.0);
                active_toast = Some((msg.clone(), ease_out_cubic(fade_in.min(fade_out))));
                ctx.request_repaint_after(std::time::Duration::from_millis(32));
            }
        }

        egui::TopBottomPanel::bottom("rsnap_bottom_footer")
            .frame(
                Frame::NONE
                    .fill(tokens.bg_card)
                    .stroke(Stroke::new(1.0f32, tokens.border_subtle))
                    .inner_margin(Margin::symmetric(14, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some((msg, alpha_f)) = active_toast {
                        let c = blend(tokens.text_muted, tokens.accent_primary, alpha_f);
                        self.icons.ui_icon(ui, BiIcon::CheckLg, 12.5, c);
                        ui.label(RichText::new(msg).size(12.0).strong().color(c));
                    } else {
                        ui.label(
                            RichText::new(format!(
                                "Profil otomatis tersimpan • {}  |  System Tray: {}",
                                AppConfig::config_path().display(),
                                if self.config.close_to_tray {
                                    "Aktif saat tutup [X]"
                                } else {
                                    "Tutup langsung"
                                }
                            ))
                            .size(11.2)
                            .color(tokens.text_muted),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(
                                "rsnap MIT Open-Source • Universal VK 0x03-0xFE + ScanCode",
                            )
                            .size(11.2)
                            .color(tokens.text_muted),
                        );
                    });
                });
            });

        // Main Studio Canvas
        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(tokens.bg_app)
                    .inner_margin(Margin::same(12)),
            )
            .show(ctx, |ui| {
                self.render_keyboard_section(ui, tokens, &snap);

                ui.add_space(10.0);

                let avail_h = ui.available_height().max(200.0);
                let total_w = ui.available_width();
                let left_w = (total_w * 0.64 - 6.0).max(420.0);
                let right_w = (total_w - left_w - 10.0).max(270.0);

                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(left_w, avail_h),
                        egui::Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_min_height(avail_h);
                            self.render_groups_panel(ui, tokens, &snap);
                        },
                    );

                    ui.allocate_ui_with_layout(
                        Vec2::new(right_w, avail_h),
                        egui::Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_min_height(avail_h);
                            self.render_right_panel(ui, tokens, &snap);
                        },
                    );
                });
            });

        self.render_rename_modal(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.tray.remove_tray_icon();
        self.engine.shutdown_flush();
        let _ = self.config.save();
    }
}
