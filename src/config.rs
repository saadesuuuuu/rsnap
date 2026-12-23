use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::keys::{key_short_label, KeyId};
use crate::layouts::KeyboardLayoutKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocdMode {
    /// Last pressed key wins; releasing it immediately reactivates any still-held previous key.
    LastInput,
    /// Holding 2+ keys in the group releases all of them (neutral / null movement).
    Neutral,
    /// First held key locks out other keys in the group until released.
    FirstInput,
    /// First key in the configured order always has absolute priority over subsequent keys.
    FirstKeyPriority,
}

impl Default for SocdMode {
    fn default() -> Self {
        SocdMode::LastInput
    }
}

impl SocdMode {
    pub const ALL: &'static [SocdMode] = &[
        SocdMode::LastInput,
        SocdMode::Neutral,
        SocdMode::FirstInput,
        SocdMode::FirstKeyPriority,
    ];

    pub fn short_label(self) -> &'static str {
        match self {
            SocdMode::LastInput => "Last Input",
            SocdMode::Neutral => "Neutral",
            SocdMode::FirstInput => "First Input",
            SocdMode::FirstKeyPriority => "Key 1 Priority",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            SocdMode::LastInput => {
                "Last pressed key wins. Releasing it restores the previous held key."
            }
            SocdMode::Neutral => {
                "Holding two or more keys releases all of them."
            }
            SocdMode::FirstInput => {
                "First held key stays active until released."
            }
            SocdMode::FirstKeyPriority => {
                "First key in the group always wins."
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyGroup {
    pub id: u64,
    pub name: String,
    pub enabled: bool,
    pub mode: SocdMode,
    pub color_idx: u8,
    pub keys: Vec<KeyId>,
}

impl KeyGroup {
    pub fn new_pair(id: u64, k1: KeyId, k2: KeyId, color_idx: u8) -> Self {
        let name = format!("{} / {}", key_short_label(k1), key_short_label(k2));
        Self {
            id,
            name,
            enabled: true,
            mode: SocdMode::LastInput,
            color_idx,
            keys: vec![k1, k2],
        }
    }

    pub fn refresh_auto_name(&mut self) {
        if self.keys.is_empty() {
            self.name = "Empty Group".to_string();
        } else {
            let parts: Vec<String> = self.keys.iter().map(|&k| key_short_label(k)).collect();
            self.name = parts.join(" / ");
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub layout: KeyboardLayoutKind,
    pub groups: Vec<KeyGroup>,
}

impl Profile {
    /// Ensure a `KeyId` appears in at most one slot across all groups in this profile.
    /// Removes the key from any other group/slot if already bound.
    pub fn remove_key_everywhere(&mut self, key: KeyId, except: Option<(usize, usize)>) {
        for (gi, g) in self.groups.iter_mut().enumerate() {
            let mut idx = 0;
            g.keys.retain(|&k| {
                let keep = k != key || except == Some((gi, idx));
                idx += 1;
                keep
            });
        }
    }

    /// Find `(group_index, slot_index)` for a `KeyId`.
    pub fn find_key(&self, key: KeyId) -> Option<(usize, usize)> {
        for (gi, g) in self.groups.iter().enumerate() {
            if let Some(si) = g.keys.iter().position(|&k| k == key) {
                return Some((gi, si));
            }
        }
        None
    }

    pub fn next_group_id(&self) -> u64 {
        self.groups.iter().map(|g| g.id).max().unwrap_or(0) + 1
    }

    pub fn next_color_idx(&self) -> u8 {
        (self.groups.len() % 12) as u8
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub master_enabled: bool,
    pub toggle_hotkey: Option<KeyId>,
    pub dark_mode: bool,
    pub quick_pair_mode: bool,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    pub active_profile_idx: usize,
    pub profiles: Vec<Profile>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let fps_wasd = Profile {
            name: "FPS WASD".to_string(),
            layout: KeyboardLayoutKind::TklAnsi,
            groups: vec![
                KeyGroup {
                    id: 1,
                    name: "Strafe A / D".to_string(),
                    enabled: true,
                    mode: SocdMode::LastInput,
                    color_idx: 0,
                    keys: vec![0x41, 0x44], // A, D
                },
                KeyGroup {
                    id: 2,
                    name: "Move W / S".to_string(),
                    enabled: true,
                    mode: SocdMode::LastInput,
                    color_idx: 1,
                    keys: vec![0x57, 0x53], // W, S
                },
            ],
        };

        let strafe_only = Profile {
            name: "Strafe A / D".to_string(),
            layout: KeyboardLayoutKind::Ansi60,
            groups: vec![KeyGroup {
                id: 1,
                name: "Strafe A / D".to_string(),
                enabled: true,
                mode: SocdMode::LastInput,
                color_idx: 0,
                keys: vec![0x41, 0x44],
            }],
        };

        let arrows_profile = Profile {
            name: "Arrows and Lean".to_string(),
            layout: KeyboardLayoutKind::FullAnsi100,
            groups: vec![
                KeyGroup {
                    id: 1,
                    name: "Left / Right".to_string(),
                    enabled: true,
                    mode: SocdMode::LastInput,
                    color_idx: 2,
                    keys: vec![0x25, 0x27], // Left, Right
                },
                KeyGroup {
                    id: 2,
                    name: "Up / Down".to_string(),
                    enabled: true,
                    mode: SocdMode::LastInput,
                    color_idx: 3,
                    keys: vec![0x26, 0x28], // Up, Down
                },
                KeyGroup {
                    id: 3,
                    name: "Lean Q / E".to_string(),
                    enabled: true,
                    mode: SocdMode::LastInput,
                    color_idx: 4,
                    keys: vec![0x51, 0x45], // Q, E
                },
            ],
        };

        Self {
            master_enabled: true,
            toggle_hotkey: Some(0x91), // Scroll Lock
            dark_mode: true,
            quick_pair_mode: true,
            close_to_tray: true,
            active_profile_idx: 0,
            profiles: vec![fps_wasd, strafe_only, arrows_profile],
        }
    }
}

impl AppConfig {
    pub fn active_profile(&self) -> &Profile {
        let idx = self.active_profile_idx.min(self.profiles.len().saturating_sub(1));
        &self.profiles[idx]
    }

    pub fn active_profile_mut(&mut self) -> &mut Profile {
        if self.profiles.is_empty() {
            self.profiles = AppConfig::default().profiles;
            self.active_profile_idx = 0;
        }
        let len = self.profiles.len();
        if self.active_profile_idx >= len {
            self.active_profile_idx = len - 1;
        }
        &mut self.profiles[self.active_profile_idx]
    }

    pub fn config_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = PathBuf::from(appdata).join("rsnap");
            let _ = fs::create_dir_all(&dir);
            return dir.join("config.json");
        }
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            let dir = PathBuf::from(xdg).join("rsnap");
            let _ = fs::create_dir_all(&dir);
            return dir.join("config.json");
        }
        if let Ok(home) = std::env::var("HOME") {
            let dir = PathBuf::from(home).join(".config").join("rsnap");
            let _ = fs::create_dir_all(&dir);
            return dir.join("config.json");
        }
        PathBuf::from("rsnap_config.json")
    }

    fn legacy_config_path() -> Option<PathBuf> {
        std::env::var("APPDATA")
            .ok()
            .map(|a| PathBuf::from(a).join("SnappyTappy").join("config.json"))
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let raw_opt = fs::read_to_string(&path).ok().or_else(|| {
            Self::legacy_config_path().and_then(|legacy| fs::read_to_string(legacy).ok())
        });
        if let Some(raw) = raw_opt {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                if cfg.profiles.is_empty() {
                    cfg.profiles = AppConfig::default().profiles;
                }
                if cfg.active_profile_idx >= cfg.profiles.len() {
                    cfg.active_profile_idx = 0;
                }
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, json).map_err(|e| e.to_string())
    }
}
