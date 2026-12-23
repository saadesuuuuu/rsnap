use serde::{Deserialize, Serialize};

use crate::keys::{KeyId, KEY_NUMPAD_ENTER};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyboardLayoutKind {
    Ansi60,
    Ansi65,
    Ansi75,
    TklAnsi,
    TklIso,
    Compact96,
    FullAnsi100,
    ExtendedPro,
}

impl Default for KeyboardLayoutKind {
    fn default() -> Self {
        KeyboardLayoutKind::TklAnsi
    }
}

impl KeyboardLayoutKind {
    pub const ALL: &'static [KeyboardLayoutKind] = &[
        KeyboardLayoutKind::Ansi60,
        KeyboardLayoutKind::Ansi65,
        KeyboardLayoutKind::Ansi75,
        KeyboardLayoutKind::TklAnsi,
        KeyboardLayoutKind::TklIso,
        KeyboardLayoutKind::Compact96,
        KeyboardLayoutKind::FullAnsi100,
        KeyboardLayoutKind::ExtendedPro,
    ];

    pub fn short_name(self) -> &'static str {
        match self {
            KeyboardLayoutKind::Ansi60 => "60% Mini",
            KeyboardLayoutKind::Ansi65 => "65% Arrows",
            KeyboardLayoutKind::Ansi75 => "75% Compact",
            KeyboardLayoutKind::TklAnsi => "80% TKL (ANSI)",
            KeyboardLayoutKind::TklIso => "80% TKL (ISO)",
            KeyboardLayoutKind::Compact96 => "96% Compact",
            KeyboardLayoutKind::FullAnsi100 => "100% Full Size",
            KeyboardLayoutKind::ExtendedPro => "Extended Pro (F13-F24+)",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            KeyboardLayoutKind::Ansi60 => "61 tombol kompak favorit FPS kompetitif (tanpa F-row & panah)",
            KeyboardLayoutKind::Ansi65 => "68 tombol kompak dengan tombol panah & kolom navigasi",
            KeyboardLayoutKind::Ansi75 => "84 tombol dengan F1-F12 rapat, panah, dan kolom navigasi",
            KeyboardLayoutKind::TklAnsi => "87 tombol Tenkeyless standar esports (tanpa Numpad)",
            KeyboardLayoutKind::TklIso => "88 tombol Tenkeyless ISO Eropa (Enter tinggi + tombol ISO <>)",
            KeyboardLayoutKind::Compact96 => "100 tombol Full-Size rapat dengan Numpad terintegrasi",
            KeyboardLayoutKind::FullAnsi100 => "104 tombol Full-Size lengkap dengan Numpad standar",
            KeyboardLayoutKind::ExtendedPro => "128 tombol lengkap + F13-F24, Media, ISO <>, & Tombol Ekstra",
        }
    }
}

#[derive(Debug, Clone)]
pub struct VisualKey {
    pub id: KeyId,
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone)]
pub struct KeyboardGeometry {
    pub keys: Vec<VisualKey>,
    pub total_w: f32,
    pub total_h: f32,
}

struct RowBuilder<'a> {
    keys: &'a mut Vec<VisualKey>,
    x: f32,
    y: f32,
}

impl<'a> RowBuilder<'a> {
    fn new(keys: &'a mut Vec<VisualKey>, x: f32, y: f32) -> Self {
        Self { keys, x, y }
    }

    fn gap(&mut self, dx: f32) -> &mut Self {
        self.x += dx;
        self
    }

    fn key(&mut self, id: KeyId, label: &'static str, w: f32) -> &mut Self {
        self.key_wh(id, label, w, 1.0)
    }

    fn key_wh(&mut self, id: KeyId, label: &'static str, w: f32, h: f32) -> &mut Self {
        self.keys.push(VisualKey {
            id,
            label,
            x: self.x,
            y: self.y,
            w,
            h,
        });
        self.x += w;
        self
    }
}

pub fn build_layout(kind: KeyboardLayoutKind) -> KeyboardGeometry {
    let mut keys = Vec::with_capacity(132);
    match kind {
        KeyboardLayoutKind::Ansi60 => build_60(&mut keys),
        KeyboardLayoutKind::Ansi65 => build_65(&mut keys),
        KeyboardLayoutKind::Ansi75 => build_75(&mut keys),
        KeyboardLayoutKind::TklAnsi => build_tkl_ansi(&mut keys, 0.0),
        KeyboardLayoutKind::TklIso => build_tkl_iso(&mut keys, 0.0),
        KeyboardLayoutKind::Compact96 => build_96(&mut keys),
        KeyboardLayoutKind::FullAnsi100 => build_full_ansi(&mut keys, 0.0),
        KeyboardLayoutKind::ExtendedPro => build_extended_pro(&mut keys),
    }

    let mut total_w = 0.0f32;
    let mut total_h = 0.0f32;
    for k in &keys {
        total_w = total_w.max(k.x + k.w);
        total_h = total_h.max(k.y + k.h);
    }

    KeyboardGeometry {
        keys,
        total_w,
        total_h,
    }
}

fn push_number_row_core(r: &mut RowBuilder<'_>, first_id: KeyId, first_label: &'static str) {
    r.key(first_id, first_label, 1.0)
        .key(0x31, "1", 1.0)
        .key(0x32, "2", 1.0)
        .key(0x33, "3", 1.0)
        .key(0x34, "4", 1.0)
        .key(0x35, "5", 1.0)
        .key(0x36, "6", 1.0)
        .key(0x37, "7", 1.0)
        .key(0x38, "8", 1.0)
        .key(0x39, "9", 1.0)
        .key(0x30, "0", 1.0)
        .key(0xBD, "-", 1.0)
        .key(0xBB, "=", 1.0)
        .key(0x08, "Bksp", 2.0);
}

fn push_qwerty_row_ansi(r: &mut RowBuilder<'_>) {
    r.key(0x09, "Tab", 1.5)
        .key(0x51, "Q", 1.0)
        .key(0x57, "W", 1.0)
        .key(0x45, "E", 1.0)
        .key(0x52, "R", 1.0)
        .key(0x54, "T", 1.0)
        .key(0x59, "Y", 1.0)
        .key(0x55, "U", 1.0)
        .key(0x49, "I", 1.0)
        .key(0x4F, "O", 1.0)
        .key(0x50, "P", 1.0)
        .key(0xDB, "[", 1.0)
        .key(0xDD, "]", 1.0)
        .key(0xDC, "\\", 1.5);
}

fn push_home_row_ansi(r: &mut RowBuilder<'_>) {
    r.key(0x14, "Caps", 1.75)
        .key(0x41, "A", 1.0)
        .key(0x53, "S", 1.0)
        .key(0x44, "D", 1.0)
        .key(0x46, "F", 1.0)
        .key(0x47, "G", 1.0)
        .key(0x48, "H", 1.0)
        .key(0x4A, "J", 1.0)
        .key(0x4B, "K", 1.0)
        .key(0x4C, "L", 1.0)
        .key(0xBA, ";", 1.0)
        .key(0xDE, "'", 1.0)
        .key(0x0D, "Enter", 2.25);
}

fn push_shift_row_core(r: &mut RowBuilder<'_>, rshift_w: f32) {
    r.key(0xA0, "LShift", 2.25)
        .key(0x5A, "Z", 1.0)
        .key(0x58, "X", 1.0)
        .key(0x43, "C", 1.0)
        .key(0x56, "V", 1.0)
        .key(0x42, "B", 1.0)
        .key(0x4E, "N", 1.0)
        .key(0x4D, "M", 1.0)
        .key(0xBC, ",", 1.0)
        .key(0xBE, ".", 1.0)
        .key(0xBF, "/", 1.0)
        .key(0xA1, "RShift", rshift_w);
}

fn push_standard_bottom_row(r: &mut RowBuilder<'_>) {
    r.key(0xA2, "LCtrl", 1.25)
        .key(0x5B, "LWin", 1.25)
        .key(0xA4, "LAlt", 1.25)
        .key(0x20, "Space", 6.25)
        .key(0xA5, "RAlt", 1.25)
        .key(0x5C, "RWin", 1.25)
        .key(0x5D, "Menu", 1.25)
        .key(0xA3, "RCtrl", 1.25);
}

fn build_60(keys: &mut Vec<VisualKey>) {
    push_number_row_core(&mut RowBuilder::new(keys, 0.0, 0.0), 0x1B, "Esc");
    push_qwerty_row_ansi(&mut RowBuilder::new(keys, 0.0, 1.0));
    push_home_row_ansi(&mut RowBuilder::new(keys, 0.0, 2.0));
    push_shift_row_core(&mut RowBuilder::new(keys, 0.0, 3.0), 2.75);
    push_standard_bottom_row(&mut RowBuilder::new(keys, 0.0, 4.0));
}

fn build_65(keys: &mut Vec<VisualKey>) {
    {
        let mut r = RowBuilder::new(keys, 0.0, 0.0);
        push_number_row_core(&mut r, 0x1B, "Esc");
        r.key(0xC0, "` ~", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, 1.0);
        push_qwerty_row_ansi(&mut r);
        r.key(0x2E, "Del", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, 2.0);
        push_home_row_ansi(&mut r);
        r.key(0x21, "PgUp", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, 3.0);
        push_shift_row_core(&mut r, 1.75);
        r.key(0x26, "Up", 1.0).key(0x22, "PgDn", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, 4.0);
        r.key(0xA2, "LCtrl", 1.25)
            .key(0x5B, "LWin", 1.25)
            .key(0xA4, "LAlt", 1.25)
            .key(0x20, "Space", 6.25)
            .key(0xA5, "RAlt", 1.0)
            .key(0x5D, "Menu", 1.0)
            .key(0xA3, "RCtrl", 1.0)
            .key(0x25, "Left", 1.0)
            .key(0x28, "Down", 1.0)
            .key(0x27, "Right", 1.0);
    }
}

fn build_75(keys: &mut Vec<VisualKey>) {
    {
        let mut r = RowBuilder::new(keys, 0.0, 0.0);
        r.key(0x1B, "Esc", 1.0)
            .key(0x70, "F1", 1.0)
            .key(0x71, "F2", 1.0)
            .key(0x72, "F3", 1.0)
            .key(0x73, "F4", 1.0)
            .key(0x74, "F5", 1.0)
            .key(0x75, "F6", 1.0)
            .key(0x76, "F7", 1.0)
            .key(0x77, "F8", 1.0)
            .key(0x78, "F9", 1.0)
            .key(0x79, "F10", 1.0)
            .key(0x7A, "F11", 1.0)
            .key(0x7B, "F12", 1.0)
            .key(0x2C, "PrtSc", 1.0)
            .key(0x24, "Home", 1.0)
            .key(0x23, "End", 1.0);
    }
    let y0 = 1.2;
    {
        let mut r = RowBuilder::new(keys, 0.0, y0);
        push_number_row_core(&mut r, 0xC0, "` ~");
        r.key(0x2E, "Del", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, y0 + 1.0);
        push_qwerty_row_ansi(&mut r);
        r.key(0x21, "PgUp", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, y0 + 2.0);
        push_home_row_ansi(&mut r);
        r.key(0x22, "PgDn", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, y0 + 3.0);
        push_shift_row_core(&mut r, 1.75);
        r.key(0x26, "Up", 1.0).key(0x2D, "Ins", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, y0 + 4.0);
        r.key(0xA2, "LCtrl", 1.25)
            .key(0x5B, "LWin", 1.25)
            .key(0xA4, "LAlt", 1.25)
            .key(0x20, "Space", 6.25)
            .key(0xA5, "RAlt", 1.0)
            .key(0x5D, "Menu", 1.0)
            .key(0xA3, "RCtrl", 1.0)
            .key(0x25, "Left", 1.0)
            .key(0x28, "Down", 1.0)
            .key(0x27, "Right", 1.0);
    }
}

fn push_tkl_frow_and_nav(keys: &mut Vec<VisualKey>, y_offset: f32) {
    // Function row
    {
        let mut r = RowBuilder::new(keys, 0.0, y_offset);
        r.key(0x1B, "Esc", 1.0)
            .gap(1.0)
            .key(0x70, "F1", 1.0)
            .key(0x71, "F2", 1.0)
            .key(0x72, "F3", 1.0)
            .key(0x73, "F4", 1.0)
            .gap(0.5)
            .key(0x74, "F5", 1.0)
            .key(0x75, "F6", 1.0)
            .key(0x76, "F7", 1.0)
            .key(0x77, "F8", 1.0)
            .gap(0.5)
            .key(0x78, "F9", 1.0)
            .key(0x79, "F10", 1.0)
            .key(0x7A, "F11", 1.0)
            .key(0x7B, "F12", 1.0)
            .gap(0.5)
            .key(0x2C, "PrtSc", 1.0)
            .key(0x91, "ScrLk", 1.0)
            .key(0x13, "Pause", 1.0);
    }

    let ym = y_offset + 1.3;
    // Nav & Arrows cluster at x = 15.5
    {
        let mut r = RowBuilder::new(keys, 15.5, ym);
        r.key(0x2D, "Ins", 1.0)
            .key(0x24, "Home", 1.0)
            .key(0x21, "PgUp", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 15.5, ym + 1.0);
        r.key(0x2E, "Del", 1.0)
            .key(0x23, "End", 1.0)
            .key(0x22, "PgDn", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 16.5, ym + 3.0);
        r.key(0x26, "Up", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 15.5, ym + 4.0);
        r.key(0x25, "Left", 1.0)
            .key(0x28, "Down", 1.0)
            .key(0x27, "Right", 1.0);
    }
}

fn build_tkl_ansi(keys: &mut Vec<VisualKey>, y_offset: f32) {
    push_tkl_frow_and_nav(keys, y_offset);
    let ym = y_offset + 1.3;
    push_number_row_core(&mut RowBuilder::new(keys, 0.0, ym), 0xC0, "` ~");
    push_qwerty_row_ansi(&mut RowBuilder::new(keys, 0.0, ym + 1.0));
    push_home_row_ansi(&mut RowBuilder::new(keys, 0.0, ym + 2.0));
    push_shift_row_core(&mut RowBuilder::new(keys, 0.0, ym + 3.0), 2.75);
    push_standard_bottom_row(&mut RowBuilder::new(keys, 0.0, ym + 4.0));
}

fn build_tkl_iso(keys: &mut Vec<VisualKey>, y_offset: f32) {
    push_tkl_frow_and_nav(keys, y_offset);
    let ym = y_offset + 1.3;
    push_number_row_core(&mut RowBuilder::new(keys, 0.0, ym), 0xC0, "` ~");

    // ISO Top Alpha Row + 2-row tall ISO Enter
    {
        let mut r = RowBuilder::new(keys, 0.0, ym + 1.0);
        r.key(0x09, "Tab", 1.5)
            .key(0x51, "Q", 1.0)
            .key(0x57, "W", 1.0)
            .key(0x45, "E", 1.0)
            .key(0x52, "R", 1.0)
            .key(0x54, "T", 1.0)
            .key(0x59, "Y", 1.0)
            .key(0x55, "U", 1.0)
            .key(0x49, "I", 1.0)
            .key(0x4F, "O", 1.0)
            .key(0x50, "P", 1.0)
            .key(0xDB, "[", 1.0)
            .key(0xDD, "]", 1.25)
            .key_wh(0x0D, "Enter", 1.25, 2.0);
    }

    // ISO Home Row with # ~ (VK 0xDC) next to '
    {
        let mut r = RowBuilder::new(keys, 0.0, ym + 2.0);
        r.key(0x14, "Caps", 1.75)
            .key(0x41, "A", 1.0)
            .key(0x53, "S", 1.0)
            .key(0x44, "D", 1.0)
            .key(0x46, "F", 1.0)
            .key(0x47, "G", 1.0)
            .key(0x48, "H", 1.0)
            .key(0x4A, "J", 1.0)
            .key(0x4B, "K", 1.0)
            .key(0x4C, "L", 1.0)
            .key(0xBA, ";", 1.0)
            .key(0xDE, "'", 1.0)
            .key(0xDC, "# ~", 1.0);
    }

    // ISO Shift Row with short LShift + ISO <> (VK_OEM_102 = 0xE2)
    {
        let mut r = RowBuilder::new(keys, 0.0, ym + 3.0);
        r.key(0xA0, "LShift", 1.25)
            .key(0xE2, "< > |", 1.0)
            .key(0x5A, "Z", 1.0)
            .key(0x58, "X", 1.0)
            .key(0x43, "C", 1.0)
            .key(0x56, "V", 1.0)
            .key(0x42, "B", 1.0)
            .key(0x4E, "N", 1.0)
            .key(0x4D, "M", 1.0)
            .key(0xBC, ",", 1.0)
            .key(0xBE, ".", 1.0)
            .key(0xBF, "/", 1.0)
            .key(0xA1, "RShift", 2.75);
    }

    push_standard_bottom_row(&mut RowBuilder::new(keys, 0.0, ym + 4.0));
}

fn push_numpad_block(keys: &mut Vec<VisualKey>, x0: f32, ym: f32, compact_zero: bool) {
    {
        let mut r = RowBuilder::new(keys, x0, ym);
        r.key(0x90, "NumLk", 1.0)
            .key(0x6F, "Num/", 1.0)
            .key(0x6A, "Num*", 1.0)
            .key(0x6D, "Num-", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, x0, ym + 1.0);
        r.key(0x67, "Num7", 1.0)
            .key(0x68, "Num8", 1.0)
            .key(0x69, "Num9", 1.0)
            .key_wh(0x6B, "Num+", 1.0, 2.0);
    }
    {
        let mut r = RowBuilder::new(keys, x0, ym + 2.0);
        r.key(0x64, "Num4", 1.0)
            .key(0x65, "Num5", 1.0)
            .key(0x66, "Num6", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, x0, ym + 3.0);
        r.key(0x61, "Num1", 1.0)
            .key(0x62, "Num2", 1.0)
            .key(0x63, "Num3", 1.0)
            .key_wh(KEY_NUMPAD_ENTER, "NumEnt", 1.0, 2.0);
    }
    if compact_zero {
        let mut r = RowBuilder::new(keys, x0 + 1.0, ym + 4.0);
        r.key(0x60, "Num0", 1.0).key(0x6E, "Num.", 1.0);
    } else {
        let mut r = RowBuilder::new(keys, x0, ym + 4.0);
        r.key(0x60, "Num0", 2.0).key(0x6E, "Num.", 1.0);
    }
}

fn build_96(keys: &mut Vec<VisualKey>) {
    // 96% F-row (19.25u wide)
    {
        let mut r = RowBuilder::new(keys, 0.0, 0.0);
        r.key(0x1B, "Esc", 1.0)
            .gap(0.25)
            .key(0x70, "F1", 1.0)
            .key(0x71, "F2", 1.0)
            .key(0x72, "F3", 1.0)
            .key(0x73, "F4", 1.0)
            .key(0x74, "F5", 1.0)
            .key(0x75, "F6", 1.0)
            .key(0x76, "F7", 1.0)
            .key(0x77, "F8", 1.0)
            .key(0x78, "F9", 1.0)
            .key(0x79, "F10", 1.0)
            .key(0x7A, "F11", 1.0)
            .key(0x7B, "F12", 1.0)
            .key(0x2C, "PrtSc", 1.0)
            .key(0x2E, "Del", 1.0)
            .key(0x24, "Home", 1.0)
            .key(0x23, "End", 1.0)
            .key(0x21, "PgUp", 1.0)
            .key(0x22, "PgDn", 1.0);
    }
    let ym = 1.2;
    push_number_row_core(&mut RowBuilder::new(keys, 0.0, ym), 0xC0, "` ~");
    push_qwerty_row_ansi(&mut RowBuilder::new(keys, 0.0, ym + 1.0));
    push_home_row_ansi(&mut RowBuilder::new(keys, 0.0, ym + 2.0));
    {
        let mut r = RowBuilder::new(keys, 0.0, ym + 3.0);
        push_shift_row_core(&mut r, 1.75);
        r.key(0x26, "Up", 1.0);
    }
    {
        let mut r = RowBuilder::new(keys, 0.0, ym + 4.0);
        r.key(0xA2, "LCtrl", 1.25)
            .key(0x5B, "LWin", 1.25)
            .key(0xA4, "LAlt", 1.25)
            .key(0x20, "Space", 6.25)
            .key(0xA5, "RAlt", 1.0)
            .key(0xA3, "RCtrl", 1.0)
            .key(0x25, "Left", 1.0)
            .key(0x28, "Down", 1.0)
            .key(0x27, "Right", 1.0);
    }
    // Numpad attached with 0.25u divider at x = 15.25
    push_numpad_block(keys, 15.25, ym, true);
}

fn build_full_ansi(keys: &mut Vec<VisualKey>, y_offset: f32) {
    build_tkl_ansi(keys, y_offset);
    let ym = y_offset + 1.3;
    push_numpad_block(keys, 19.0, ym, false);
}

fn build_extended_pro(keys: &mut Vec<VisualKey>) {
    // Extra top row: F13..F24 + Media & Mouse buttons + ISO <>
    {
        let mut r = RowBuilder::new(keys, 0.0, 0.0);
        r.key(0x7C, "F13", 1.0)
            .key(0x7D, "F14", 1.0)
            .key(0x7E, "F15", 1.0)
            .key(0x7F, "F16", 1.0)
            .gap(0.5)
            .key(0x80, "F17", 1.0)
            .key(0x81, "F18", 1.0)
            .key(0x82, "F19", 1.0)
            .key(0x83, "F20", 1.0)
            .gap(0.5)
            .key(0x84, "F21", 1.0)
            .key(0x85, "F22", 1.0)
            .key(0x86, "F23", 1.0)
            .key(0x87, "F24", 1.0)
            .gap(0.5)
            .key(0xE2, "ISO<>", 1.0)
            .key(0x04, "MMB", 1.0)
            .gap(0.5)
            .key(0x05, "MB4", 1.0)
            .key(0x06, "MB5", 1.0)
            .key(0xB3, "Play", 1.0)
            .gap(0.5)
            .key(0xB1, "Prev", 1.0)
            .key(0xB0, "Next", 1.0)
            .key(0xAE, "Vol-", 1.0)
            .key(0xAF, "Vol+", 1.0);
    }

    build_full_ansi(keys, 1.3);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_all_8_layouts_have_no_overlapping_keys_or_duplicates() {
        let eps = 0.001f32;
        for &kind in KeyboardLayoutKind::ALL {
            let geom = build_layout(kind);
            assert!(
                geom.keys.len() >= 60,
                "Layout {:?} has too few keys: {}",
                kind,
                geom.keys.len()
            );

            let mut seen_ids = HashSet::new();
            for (i, a) in geom.keys.iter().enumerate() {
                assert!(a.w > 0.5 && a.h > 0.5);
                assert!(
                    seen_ids.insert(a.id),
                    "Duplicate KeyId 0x{:04X} ({}) in layout {:?}",
                    a.id,
                    a.label,
                    kind
                );

                for (j, b) in geom.keys.iter().enumerate() {
                    if i >= j {
                        continue;
                    }
                    let overlap_x = (a.x + eps) < (b.x + b.w - eps) && (b.x + eps) < (a.x + a.w - eps);
                    let overlap_y = (a.y + eps) < (b.y + b.h - eps) && (b.y + eps) < (a.y + a.h - eps);
                    assert!(
                        !(overlap_x && overlap_y),
                        "Keys '{}' and '{}' overlap in layout {:?}",
                        a.label,
                        b.label,
                        kind
                    );
                }
            }
        }
    }
}
