use std::sync::LazyLock;

/// KeyId encodes all standard & OEM Windows Virtual-Key codes (`0x0001..=0x00FE`),
/// plus `0x010D` (`VK_NUMPAD_ENTER`) to distinguish extended Numpad Enter from Main Enter.
pub type KeyId = u16;

pub const KEY_NUMPAD_ENTER: KeyId = 0x010D;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCategory {
    AlphaNum,
    Modifiers,
    Function,
    Navigation,
    Numpad,
    Symbols,
    MediaSystem,
    MouseExtra,
}

impl KeyCategory {
    pub const ALL: &'static [KeyCategory] = &[
        KeyCategory::AlphaNum,
        KeyCategory::Modifiers,
        KeyCategory::Function,
        KeyCategory::Navigation,
        KeyCategory::Numpad,
        KeyCategory::Symbols,
        KeyCategory::MediaSystem,
        KeyCategory::MouseExtra,
    ];

    pub fn label(self) -> &'static str {
        match self {
            KeyCategory::AlphaNum => "Huruf & Angka",
            KeyCategory::Modifiers => "Modifier & Sistem",
            KeyCategory::Function => "F1 – F24",
            KeyCategory::Navigation => "Navigasi & Panah",
            KeyCategory::Numpad => "Numpad",
            KeyCategory::Symbols => "Simbol & OEM",
            KeyCategory::MediaSystem => "Media & Ekstra",
            KeyCategory::MouseExtra => "Mouse & Lainnya",
        }
    }
}

#[derive(Debug, Clone)]
pub struct KeyMeta {
    pub id: KeyId,
    pub short_label: String,
    pub full_name: String,
    pub category: KeyCategory,
    pub default_extended: bool,
}

/// Convert raw Win32 `(vk_code, is_extended)` from `KBDLLHOOKSTRUCT` into our universal `KeyId`.
#[inline]
pub fn from_win32_vk(vk: u32, is_extended: bool) -> Option<KeyId> {
    if vk == 0 || vk > 0xFE {
        return None;
    }
    // Normalize generic Shift/Ctrl/Alt if any synthetic caller sends them
    let normalized = match vk as u16 {
        0x0D if is_extended => KEY_NUMPAD_ENTER,
        0x10 => 0xA0, // VK_SHIFT -> VK_LSHIFT fallback
        0x11 => 0xA2, // VK_CONTROL -> VK_LCONTROL fallback
        0x12 => 0xA4, // VK_MENU -> VK_LMENU fallback
        other => other,
    };
    Some(normalized)
}

/// Extract `(vk_code, default_is_extended)` for Win32 `SendInput`.
#[inline]
pub fn to_win32_vk(id: KeyId) -> (u16, bool) {
    if id == KEY_NUMPAD_ENTER {
        return (0x0D, true);
    }
    let vk = id & 0x00FF;
    let ext = matches!(
        vk,
        0x21..=0x28 // PgUp, PgDn, End, Home, Left, Up, Right, Down
        | 0x2C      // PrintScreen
        | 0x2D      // Insert
        | 0x2E      // Delete
        | 0x5B..=0x5D // LWin, RWin, Apps/Menu
        | 0x6F      // Numpad Divide (/)
        | 0x90      // NumLock
        | 0xA3      // RCtrl
        | 0xA5      // RAlt
    );
    (vk, ext)
}

static KEY_CATALOG: LazyLock<Vec<KeyMeta>> = LazyLock::new(build_catalog);

pub fn all_keys() -> &'static [KeyMeta] {
    &KEY_CATALOG
}

pub fn key_short_label(id: KeyId) -> String {
    if let Some(meta) = KEY_CATALOG.iter().find(|k| k.id == id) {
        return meta.short_label.clone();
    }
    format!("0x{:02X}", id)
}

pub fn key_full_name(id: KeyId) -> String {
    if let Some(meta) = KEY_CATALOG.iter().find(|k| k.id == id) {
        return format!("{} (0x{:02X})", meta.full_name, id);
    }
    if let Some(os_name) = query_os_key_name(id) {
        return format!("{} (VK 0x{:02X})", os_name, id);
    }
    format!("Custom Key (VK 0x{:02X})", id)
}

#[cfg(windows)]
fn query_os_key_name(id: KeyId) -> Option<String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyNameTextW, MapVirtualKeyW, MAPVK_VK_TO_VSC,
    };
    let (vk, ext) = to_win32_vk(id);
    unsafe {
        let sc = MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC);
        if sc == 0 {
            return None;
        }
        let mut lparam = (sc << 16) as i32;
        if ext {
            lparam |= 1 << 24;
        }
        let mut buf = [0u16; 64];
        let len = GetKeyNameTextW(lparam, buf.as_mut_ptr(), buf.len() as i32);
        if len > 0 {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
fn query_os_key_name(_id: KeyId) -> Option<String> {
    None
}

fn build_catalog() -> Vec<KeyMeta> {
    let mut list = Vec::with_capacity(270);
    let mut existing = [false; 256];
    let mut push = |id: KeyId, short: &str, full: &str, cat: KeyCategory| {
        if id <= 0xFF {
            existing[id as usize] = true;
        }
        let (_, ext) = to_win32_vk(id);
        list.push(KeyMeta {
            id,
            short_label: short.to_string(),
            full_name: full.to_string(),
            category: cat,
            default_extended: ext,
        });
    };

    // Letters A-Z (0x41..=0x5A)
    for c in b'A'..=b'Z' {
        let s = (c as char).to_string();
        push(c as u16, &s, &format!("Key {}", s), KeyCategory::AlphaNum);
    }

    // Top-row numbers 0-9 (0x30..=0x39)
    for d in b'0'..=b'9' {
        let s = (d as char).to_string();
        push(d as u16, &s, &format!("Digit {}", s), KeyCategory::AlphaNum);
    }

    // Space, Enter, Tab, Backspace, Esc
    push(0x20, "Space", "Spacebar", KeyCategory::AlphaNum);
    push(0x0D, "Enter", "Enter / Return", KeyCategory::AlphaNum);
    push(0x09, "Tab", "Tab", KeyCategory::AlphaNum);
    push(0x08, "Bksp", "Backspace", KeyCategory::AlphaNum);
    push(0x1B, "Esc", "Escape", KeyCategory::Modifiers);

    // Modifiers & Lock keys
    push(0xA0, "LShift", "Left Shift", KeyCategory::Modifiers);
    push(0xA1, "RShift", "Right Shift", KeyCategory::Modifiers);
    push(0xA2, "LCtrl", "Left Control", KeyCategory::Modifiers);
    push(0xA3, "RCtrl", "Right Control", KeyCategory::Modifiers);
    push(0xA4, "LAlt", "Left Alt", KeyCategory::Modifiers);
    push(0xA5, "RAlt", "Right Alt / AltGr", KeyCategory::Modifiers);
    push(0x5B, "LWin", "Left Windows / Super", KeyCategory::Modifiers);
    push(0x5C, "RWin", "Right Windows / Super", KeyCategory::Modifiers);
    push(0x5D, "Menu", "Context Menu / Apps", KeyCategory::Modifiers);
    push(0x14, "Caps", "Caps Lock", KeyCategory::Modifiers);

    // Function keys F1..=F24 (0x70..=0x87)
    for f in 1..=24u16 {
        let vk = 0x70 + (f - 1);
        let label = format!("F{}", f);
        push(vk, &label, &format!("Function {}", label), KeyCategory::Function);
    }

    // Navigation & Arrow keys
    push(0x26, "Up", "Arrow Up", KeyCategory::Navigation);
    push(0x28, "Down", "Arrow Down", KeyCategory::Navigation);
    push(0x25, "Left", "Arrow Left", KeyCategory::Navigation);
    push(0x27, "Right", "Arrow Right", KeyCategory::Navigation);
    push(0x2D, "Ins", "Insert", KeyCategory::Navigation);
    push(0x2E, "Del", "Delete", KeyCategory::Navigation);
    push(0x24, "Home", "Home", KeyCategory::Navigation);
    push(0x23, "End", "End", KeyCategory::Navigation);
    push(0x21, "PgUp", "Page Up", KeyCategory::Navigation);
    push(0x22, "PgDn", "Page Down", KeyCategory::Navigation);
    push(0x2C, "PrtSc", "Print Screen", KeyCategory::Navigation);
    push(0x91, "ScrLk", "Scroll Lock", KeyCategory::Navigation);
    push(0x13, "Pause", "Pause / Break", KeyCategory::Navigation);

    // Numpad
    push(0x90, "NumLk", "Num Lock", KeyCategory::Numpad);
    for n in 0..=9u16 {
        let vk = 0x60 + n;
        push(
            vk,
            &format!("Num{}", n),
            &format!("Numpad {}", n),
            KeyCategory::Numpad,
        );
    }
    push(0x6F, "Num/", "Numpad Divide (/)", KeyCategory::Numpad);
    push(0x6A, "Num*", "Numpad Multiply (*)", KeyCategory::Numpad);
    push(0x6D, "Num-", "Numpad Subtract (-)", KeyCategory::Numpad);
    push(0x6B, "Num+", "Numpad Add (+)", KeyCategory::Numpad);
    push(0x6E, "Num.", "Numpad Decimal (.)", KeyCategory::Numpad);
    push(KEY_NUMPAD_ENTER, "NumEnt", "Numpad Enter", KeyCategory::Numpad);
    push(0x0C, "Clear", "Numpad Clear (5 No-NumLock)", KeyCategory::Numpad);
    push(0x6C, "NumSep", "Numpad Separator", KeyCategory::Numpad);

    // Symbols & OEM Keys (ANSI, ISO, JIS, ABNT2)
    push(0xC0, "` ~", "Grave / Tilde (` ~)", KeyCategory::Symbols);
    push(0xBD, "- _", "Minus / Underscore (- _)", KeyCategory::Symbols);
    push(0xBB, "= +", "Equals / Plus (= +)", KeyCategory::Symbols);
    push(0xDB, "[ {", "Left Bracket ([ {)", KeyCategory::Symbols);
    push(0xDD, "] }", "Right Bracket (] })", KeyCategory::Symbols);
    push(0xDC, "\\ |", "Backslash / Pipe (\\ |)", KeyCategory::Symbols);
    push(0xBA, "; :", "Semicolon (; :)", KeyCategory::Symbols);
    push(0xDE, "' \"", "Apostrophe / Quote (' \")", KeyCategory::Symbols);
    push(0xBC, ", <", "Comma (, <)", KeyCategory::Symbols);
    push(0xBE, ". >", "Period (. >)", KeyCategory::Symbols);
    push(0xBF, "/ ?", "Slash (/ ?)", KeyCategory::Symbols);
    push(0xE2, "ISO <>", "ISO Extra Key (< > | / OEM 102)", KeyCategory::Symbols);
    push(0xDF, "OEM8", "OEM 8 (UK/ISO Extra)", KeyCategory::Symbols);
    push(0xC1, "ABNT/", "ABNT C1 (/ ? Brazilian/JIS Ro)", KeyCategory::Symbols);
    push(0xC2, "ABNT.", "ABNT C2 (Numpad .)", KeyCategory::Symbols);

    // Media, Browser, App Launch & IME/International Keys
    push(0xAD, "Mute", "Volume Mute", KeyCategory::MediaSystem);
    push(0xAE, "Vol-", "Volume Down", KeyCategory::MediaSystem);
    push(0xAF, "Vol+", "Volume Up", KeyCategory::MediaSystem);
    push(0xB0, "Next", "Media Next Track", KeyCategory::MediaSystem);
    push(0xB1, "Prev", "Media Previous Track", KeyCategory::MediaSystem);
    push(0xB2, "Stop", "Media Stop", KeyCategory::MediaSystem);
    push(0xB3, "Play", "Media Play / Pause", KeyCategory::MediaSystem);
    push(0xA6, "BrBack", "Browser Back", KeyCategory::MediaSystem);
    push(0xA7, "BrFwd", "Browser Forward", KeyCategory::MediaSystem);
    push(0xA8, "BrRef", "Browser Refresh", KeyCategory::MediaSystem);
    push(0xA9, "BrStop", "Browser Stop", KeyCategory::MediaSystem);
    push(0xAA, "BrSrch", "Browser Search", KeyCategory::MediaSystem);
    push(0xAB, "BrFav", "Browser Favorites", KeyCategory::MediaSystem);
    push(0xAC, "BrHome", "Browser Home", KeyCategory::MediaSystem);
    push(0xB4, "Mail", "Launch Mail", KeyCategory::MediaSystem);
    push(0xB5, "Media", "Launch Media Select", KeyCategory::MediaSystem);
    push(0xB6, "App1", "Launch App 1 (Calculator/My PC)", KeyCategory::MediaSystem);
    push(0xB7, "App2", "Launch App 2", KeyCategory::MediaSystem);
    push(0x5F, "Sleep", "System Sleep", KeyCategory::MediaSystem);

    // IME / International keys
    push(0x15, "Kana", "IME Kana / Hangul", KeyCategory::MediaSystem);
    push(0x17, "Junja", "IME Junja", KeyCategory::MediaSystem);
    push(0x18, "Final", "IME Final", KeyCategory::MediaSystem);
    push(0x19, "Kanji", "IME Hanja / Kanji", KeyCategory::MediaSystem);
    push(0x1C, "Conv", "IME Convert (Henkan)", KeyCategory::MediaSystem);
    push(0x1D, "NoConv", "IME NonConvert (Muhenkan)", KeyCategory::MediaSystem);

    // Mouse / Extra Virtual Keys (LMB 0x01 & RMB 0x02 excluded so primary mouse clicks are never blocked)
    push(0x04, "MMB", "Mouse Middle Button (VK 0x04)", KeyCategory::MouseExtra);
    push(0x05, "MB4", "Mouse XButton 1 / Side Back (VK 0x05)", KeyCategory::MouseExtra);
    push(0x06, "MB5", "Mouse XButton 2 / Side Forward (VK 0x06)", KeyCategory::MouseExtra);
    push(0x03, "Break", "Control-Break Processing (VK 0x03)", KeyCategory::MouseExtra);

    // Fill every remaining unassigned VK code 0x03..=0xFE so 100% of possible keyboard/extra VKs exist in the catalog!
    // Skip 0x01..=0x02 (LMB/RMB) and generic aliases 0x10..=0x12 (use L/R Shift/Ctrl/Alt)
    drop(push);
    for vk in 0x03u16..=0xFEu16 {
        if existing[vk as usize] || matches!(vk, 0x10..=0x12) {
            continue;
        }
        let short = format!("0x{:02X}", vk);
        let full = if let Some(os) = query_os_key_name(vk) {
            format!("{} (VK 0x{:02X})", os, vk)
        } else {
            format!("Virtual Key 0x{:02X}", vk)
        };
        let (_, ext) = to_win32_vk(vk);
        list.push(KeyMeta {
            id: vk,
            short_label: short,
            full_name: full,
            category: KeyCategory::MouseExtra,
            default_extended: ext,
        });
    }

    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_catalog_covers_all_vks_without_duplicates() {
        let catalog = all_keys();
        let mut seen = HashSet::new();
        for item in catalog {
            assert!(
                seen.insert(item.id),
                "Duplicate KeyId 0x{:04X} in catalog",
                item.id
            );
        }
        for vk in 0x03u16..=0xFEu16 {
            if matches!(vk, 0x10..=0x12) {
                continue;
            }
            assert!(
                seen.contains(&vk),
                "Missing VK 0x{:02X} in universal catalog",
                vk
            );
        }
        assert!(seen.contains(&KEY_NUMPAD_ENTER));
    }
}
