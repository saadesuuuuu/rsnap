use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread;

use parking_lot::Mutex;

use crate::config::{KeyGroup, SocdMode};
use crate::keys::{from_win32_vk, key_short_label, to_win32_vk, KeyId, KEY_NUMPAD_ENTER};

/// Magic signature tagging synthetic inputs injected by rsnap (`"RSNAP1"`),
/// preventing recursive interception in `WH_KEYBOARD_LL` / `WH_MOUSE_LL`.
pub const SNAPPY_MAGIC: usize = 0x5253_4E41_5031;

const MAX_KEY_ID: usize = 0x0110;

/// Fast atomic flag so `WH_MOUSE_LL` can skip lock acquisition immediately when no mouse buttons
/// are bound and key capture is inactive.
static MOUSE_HOOK_NEEDED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyHwInfo {
    pub scan_code: u16,
    pub is_extended: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntheticKeyAction {
    pub key: KeyId,
    pub down: bool,
    pub hw: KeyHwInfo,
}

/// Outcome of processing a physical key event through `SocdCore`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookDecision {
    /// Let the original OS event pass through `CallNextHookEx` untouched.
    PassThrough,
    /// Swallow the original OS event (`return 1`) and emit `0..=2` atomic `SendInput` events.
    Intercept(Vec<SyntheticKeyAction>),
}

#[derive(Debug, Clone)]
struct RuntimeGroup {
    mode: SocdMode,
    keys: Vec<KeyId>,
    /// Chronological stack of physically held keys in this group (oldest -> newest).
    held_order: Vec<KeyId>,
    /// Which key in this group is currently virtually DOWN as seen by the OS/game.
    active_virtual: Option<KeyId>,
}

impl RuntimeGroup {
    fn compute_desired_active(&self) -> Option<KeyId> {
        if self.held_order.is_empty() {
            return None;
        }
        match self.mode {
            SocdMode::LastInput => self.held_order.last().copied(),
            SocdMode::FirstInput => self.held_order.first().copied(),
            SocdMode::Neutral => {
                if self.held_order.len() == 1 {
                    Some(self.held_order[0])
                } else {
                    None
                }
            }
            SocdMode::FirstKeyPriority => self
                .keys
                .iter()
                .copied()
                .find(|k| self.held_order.contains(k)),
        }
    }
}

/// Pure, deterministic SOCD state machine supporting unlimited N-key groups and all 4 SOCD modes.
pub struct SocdCore {
    pub master_enabled: bool,
    pub toggle_hotkey: Option<KeyId>,
    toggle_hotkey_held: bool,
    groups: Vec<RuntimeGroup>,
    key_to_group: [Option<usize>; MAX_KEY_ID],
    physically_down: [bool; MAX_KEY_ID],
    virtually_down: [bool; MAX_KEY_ID],
    hw_info: [KeyHwInfo; MAX_KEY_ID],
    pub capture_requested: bool,
    pub last_captured_key: Option<KeyId>,
    pub total_interventions: u64,
    pub recent_logs: VecDeque<String>,
}

impl Default for SocdCore {
    fn default() -> Self {
        Self::new()
    }
}

impl SocdCore {
    pub fn new() -> Self {
        let mut hw_info = [KeyHwInfo::default(); MAX_KEY_ID];
        for id in 1..MAX_KEY_ID {
            let (_, ext) = to_win32_vk(id as KeyId);
            hw_info[id].is_extended = ext;
        }
        Self {
            master_enabled: true,
            toggle_hotkey: Some(0x91),
            toggle_hotkey_held: false,
            groups: Vec::new(),
            key_to_group: [None; MAX_KEY_ID],
            physically_down: [false; MAX_KEY_ID],
            virtually_down: [false; MAX_KEY_ID],
            hw_info,
            capture_requested: false,
            last_captured_key: None,
            total_interventions: 0,
            recent_logs: VecDeque::with_capacity(10),
        }
    }

    fn push_log(&mut self, msg: String) {
        if self.recent_logs.len() >= 8 {
            self.recent_logs.pop_front();
        }
        self.recent_logs.push_back(msg);
    }

    /// Reconfigure active groups & settings. Returns any synthetic key-UP actions needed
    /// to cleanly release virtually-held keys so no key can ever remain stuck.
    pub fn apply_config(
        &mut self,
        master_enabled: bool,
        toggle_hotkey: Option<KeyId>,
        groups: &[KeyGroup],
    ) -> Vec<SyntheticKeyAction> {
        let release_actions = self.flush_all_virtual_keys();

        self.master_enabled = master_enabled;
        self.toggle_hotkey = toggle_hotkey;
        self.groups.clear();
        self.key_to_group = [None; MAX_KEY_ID];

        let mut uses_mouse = false;
        if let Some(hk) = toggle_hotkey {
            if matches!(hk, 0x04..=0x06) {
                uses_mouse = true;
            }
        }

        for g in groups {
            if !g.enabled || g.keys.len() < 2 {
                continue;
            }
            let mut valid_keys = Vec::with_capacity(g.keys.len());
            for &k in &g.keys {
                if (k as usize) < MAX_KEY_ID
                    && !matches!(k, 0x00..=0x02)
                    && self.key_to_group[k as usize].is_none()
                {
                    valid_keys.push(k);
                    if matches!(k, 0x04..=0x06) {
                        uses_mouse = true;
                    }
                }
            }
            if valid_keys.len() >= 2 {
                let gi = self.groups.len();
                for &k in &valid_keys {
                    self.key_to_group[k as usize] = Some(gi);
                }
                self.groups.push(RuntimeGroup {
                    mode: g.mode,
                    keys: valid_keys,
                    held_order: Vec::with_capacity(4),
                    active_virtual: None,
                });
            }
        }

        MOUSE_HOOK_NEEDED.store(uses_mouse || self.capture_requested, Ordering::Relaxed);
        release_actions
    }

    pub fn set_capture_mode(&mut self, active: bool) -> Vec<SyntheticKeyAction> {
        self.capture_requested = active;
        if active {
            self.last_captured_key = None;
            MOUSE_HOOK_NEEDED.store(true, Ordering::Relaxed);
            self.flush_all_virtual_keys()
        } else {
            let has_mouse = self
                .groups
                .iter()
                .any(|g| g.keys.iter().any(|&k| matches!(k, 0x04..=0x06)))
                || matches!(self.toggle_hotkey, Some(0x04..=0x06));
            MOUSE_HOOK_NEEDED.store(has_mouse, Ordering::Relaxed);
            Vec::new()
        }
    }

    /// Release any managed keys that are currently virtually DOWN and reset group stacks.
    pub fn flush_all_virtual_keys(&mut self) -> Vec<SyntheticKeyAction> {
        let mut actions = Vec::new();
        for g in &mut self.groups {
            if let Some(active_k) = g.active_virtual.take() {
                let idx = active_k as usize;
                self.virtually_down[idx] = false;
                actions.push(SyntheticKeyAction {
                    key: active_k,
                    down: false,
                    hw: self.hw_info[idx],
                });
            }
            g.held_order.clear();
        }
        actions
    }

    /// Process a physical key/button event.
    pub fn handle_physical_event(
        &mut self,
        key: KeyId,
        is_down: bool,
        hw: Option<KeyHwInfo>,
    ) -> (HookDecision, Option<bool>) {
        let idx = key as usize;
        if idx == 0 || idx >= MAX_KEY_ID {
            return (HookDecision::PassThrough, None);
        }

        if let Some(info) = hw {
            if info.scan_code != 0 || key == KEY_NUMPAD_ENTER {
                self.hw_info[idx] = info;
            }
        }

        self.physically_down[idx] = is_down;

        // 1. Live Key Capture Mode for UI binding ("Press any key...")
        if self.capture_requested {
            if is_down && !matches!(key, 0x01..=0x02) {
                self.last_captured_key = Some(key);
                self.capture_requested = false;
                let has_mouse = self
                    .groups
                    .iter()
                    .any(|g| g.keys.iter().any(|&k| matches!(k, 0x04..=0x06)))
                    || matches!(self.toggle_hotkey, Some(0x04..=0x06));
                MOUSE_HOOK_NEEDED.store(has_mouse, Ordering::Relaxed);
                // Swallow Escape or exotic keys during capture so capturing doesn't trigger side effects
                self.virtually_down[idx] = false;
                return (HookDecision::Intercept(Vec::new()), None);
            }
            return (HookDecision::PassThrough, None);
        }

        // 2. Global Master Toggle Hotkey
        if self.toggle_hotkey == Some(key) {
            let mut toggled_state = None;
            if is_down && !self.toggle_hotkey_held {
                self.toggle_hotkey_held = true;
                self.master_enabled = !self.master_enabled;
                toggled_state = Some(self.master_enabled);
                let state_str = if self.master_enabled { "ON" } else { "OFF" };
                self.push_log(format!(
                    "Hotkey [{}] -> rsnap {}",
                    key_short_label(key),
                    state_str
                ));
                if !self.master_enabled {
                    let releases = self.flush_all_virtual_keys();
                    if !releases.is_empty() {
                        return (HookDecision::Intercept(releases), toggled_state);
                    }
                }
            } else if !is_down {
                self.toggle_hotkey_held = false;
            }
            self.virtually_down[idx] = is_down;
            return (HookDecision::PassThrough, toggled_state);
        }

        // 3. When Master is OFF or key is not part of any enabled SOCD group -> PassThrough!
        let Some(group_idx) = self.key_to_group[idx] else {
            self.virtually_down[idx] = is_down;
            return (HookDecision::PassThrough, None);
        };

        if !self.master_enabled {
            self.virtually_down[idx] = is_down;
            return (HookDecision::PassThrough, None);
        }

        // 4. Active SOCD Group Resolution
        let prev_active = self.groups[group_idx].active_virtual;
        let already_held = self.groups[group_idx].held_order.contains(&key);

        if is_down {
            if already_held {
                // OS Key Repeat while physically held: allow repeat ONLY if this key is currently active
                if prev_active == Some(key) {
                    return (HookDecision::PassThrough, None);
                } else {
                    return (HookDecision::Intercept(Vec::new()), None);
                }
            }
            self.groups[group_idx].held_order.push(key);
        } else {
            self.groups[group_idx].held_order.retain(|&k| k != key);
        }

        let desired_active = self.groups[group_idx].compute_desired_active();
        self.groups[group_idx].active_virtual = desired_active;

        // Fast natural single-key paths (zero synthetic injection needed when no conflict occurred!)
        if is_down && prev_active.is_none() && desired_active == Some(key) {
            self.virtually_down[idx] = true;
            return (HookDecision::PassThrough, None);
        }
        if !is_down && prev_active == Some(key) && desired_active.is_none() {
            self.virtually_down[idx] = false;
            return (HookDecision::PassThrough, None);
        }

        // SOCD conflict / counter-strafe transition!
        let mut actions = Vec::with_capacity(2);
        if let Some(old_k) = prev_active {
            if Some(old_k) != desired_active {
                self.virtually_down[old_k as usize] = false;
                actions.push(SyntheticKeyAction {
                    key: old_k,
                    down: false,
                    hw: self.hw_info[old_k as usize],
                });
            }
        }
        if let Some(new_k) = desired_active {
            if Some(new_k) != prev_active {
                self.virtually_down[new_k as usize] = true;
                actions.push(SyntheticKeyAction {
                    key: new_k,
                    down: true,
                    hw: self.hw_info[new_k as usize],
                });
            }
        }

        if prev_active != desired_active {
            self.total_interventions += 1;
            let log = match (prev_active, desired_active) {
                (Some(old_k), Some(new_k)) => format!(
                    "rsnap: [{} UP] -> [{} DOWN]",
                    key_short_label(old_k),
                    key_short_label(new_k)
                ),
                (Some(old_k), None) => {
                    format!("Neutral: [{} UP] (2+ tombol ditahan)", key_short_label(old_k))
                }
                (None, Some(new_k)) => {
                    format!("Restore: [{} DOWN] aktif kembali", key_short_label(new_k))
                }
                (None, None) => String::new(),
            };
            if !log.is_empty() {
                self.push_log(log);
            }
        }

        (HookDecision::Intercept(actions), None)
    }

    pub fn snapshot(&self) -> TelemetrySnapshot {
        let mut physically_down = Vec::new();
        let mut virtually_down = Vec::new();
        let mut suppressed_keys = Vec::new();

        for id in 1..MAX_KEY_ID {
            let p = self.physically_down[id];
            let v = self.virtually_down[id];
            let k = id as KeyId;
            if p {
                physically_down.push(k);
            }
            if v {
                virtually_down.push(k);
            }
            if p && !v && self.key_to_group[id].is_some() && self.master_enabled {
                suppressed_keys.push(k);
            }
        }

        TelemetrySnapshot {
            physically_down,
            virtually_down,
            suppressed_keys,
            total_interventions: self.total_interventions,
            recent_logs: self.recent_logs.iter().cloned().collect(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TelemetrySnapshot {
    pub physically_down: Vec<KeyId>,
    pub virtually_down: Vec<KeyId>,
    pub suppressed_keys: Vec<KeyId>,
    pub total_interventions: u64,
    pub recent_logs: Vec<String>,
}

impl TelemetrySnapshot {
    #[inline]
    pub fn is_phys_down(&self, id: KeyId) -> bool {
        self.physically_down.contains(&id)
    }

    #[inline]
    pub fn is_virt_down(&self, id: KeyId) -> bool {
        self.virtually_down.contains(&id)
    }

    #[inline]
    pub fn is_suppressed(&self, id: KeyId) -> bool {
        self.suppressed_keys.contains(&id)
    }
}

struct SharedState {
    core: SocdCore,
    egui_ctx: Option<egui::Context>,
    hook_active: bool,
    hook_error: Option<String>,
    pending_hotkey_toggle: Option<bool>,
}

static GLOBAL_ENGINE: OnceLock<Arc<Mutex<SharedState>>> = OnceLock::new();

#[derive(Clone)]
pub struct EngineHandle {
    shared: Arc<Mutex<SharedState>>,
}

impl EngineHandle {
    pub fn start() -> Self {
        let shared = GLOBAL_ENGINE
            .get_or_init(|| {
                let state = Arc::new(Mutex::new(SharedState {
                    core: SocdCore::new(),
                    egui_ctx: None,
                    hook_active: false,
                    hook_error: None,
                    pending_hotkey_toggle: None,
                }));
                spawn_win32_hook_thread(Arc::clone(&state));
                state
            })
            .clone();

        Self { shared }
    }

    pub fn bind_egui_context(&self, ctx: egui::Context) {
        self.shared.lock().egui_ctx = Some(ctx);
    }

    pub fn sync_config(
        &self,
        master_enabled: bool,
        toggle_hotkey: Option<KeyId>,
        groups: &[KeyGroup],
    ) {
        let releases = {
            let mut guard = self.shared.lock();
            guard
                .core
                .apply_config(master_enabled, toggle_hotkey, groups)
        };
        if !releases.is_empty() {
            dispatch_synthetic_actions(&releases);
        }
    }

    pub fn set_capture_mode(&self, active: bool) {
        let releases = {
            let mut guard = self.shared.lock();
            guard.core.set_capture_mode(active)
        };
        if !releases.is_empty() {
            dispatch_synthetic_actions(&releases);
        }
    }

    pub fn take_captured_key(&self) -> Option<KeyId> {
        let mut guard = self.shared.lock();
        guard.core.last_captured_key.take()
    }

    pub fn take_hotkey_toggle_event(&self) -> Option<bool> {
        self.shared.lock().pending_hotkey_toggle.take()
    }

    pub fn hook_status(&self) -> (bool, Option<String>) {
        let guard = self.shared.lock();
        (guard.hook_active, guard.hook_error.clone())
    }

    pub fn snapshot(&self) -> TelemetrySnapshot {
        self.shared.lock().core.snapshot()
    }

    pub fn clear_stats(&self) {
        let mut guard = self.shared.lock();
        guard.core.total_interventions = 0;
        guard.core.recent_logs.clear();
    }

    pub fn shutdown_flush(&self) {
        let releases = {
            let mut guard = self.shared.lock();
            guard.core.flush_all_virtual_keys()
        };
        if !releases.is_empty() {
            dispatch_synthetic_actions(&releases);
        }
    }
}

#[cfg(windows)]
fn spawn_win32_hook_thread(shared: Arc<Mutex<SharedState>>) {
    thread::Builder::new()
        .name("rsnap-ll-hook".to_string())
        .spawn(move || unsafe {
            use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows_sys::Win32::System::Threading::{
                GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
            };
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
                UnhookWindowsHookEx, MSG, WH_KEYBOARD_LL, WH_MOUSE_LL,
            };

            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
            let hmod = GetModuleHandleW(std::ptr::null());

            let kb_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), hmod, 0);
            let mouse_hook = SetWindowsHookExW(WH_MOUSE_LL, Some(ll_mouse_proc), hmod, 0);

            {
                let mut guard = shared.lock();
                if kb_hook.is_null() {
                    guard.hook_active = false;
                    guard.hook_error =
                        Some("Gagal memasang WH_KEYBOARD_LL hook Windows.".to_string());
                    return;
                }
                guard.hook_active = true;
                guard.hook_error = None;
            }

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            if !kb_hook.is_null() {
                UnhookWindowsHookEx(kb_hook);
            }
            if !mouse_hook.is_null() {
                UnhookWindowsHookEx(mouse_hook);
            }
        })
        .expect("failed to spawn Win32 low-level keyboard hook thread");
}

#[cfg(not(windows))]
fn spawn_win32_hook_thread(_shared: Arc<Mutex<SharedState>>) {}

#[cfg(windows)]
unsafe extern "system" fn ll_keyboard_proc(
    code: i32,
    wparam: usize,
    lparam: isize,
) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_UP, WM_KEYDOWN,
        WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    if code == HC_ACTION as i32 && lparam != 0 {
        let kb = &*(lparam as *const KBDLLHOOKSTRUCT);

        // Pass through our own synthetic SendInput packets immediately!
        if kb.dwExtraInfo == SNAPPY_MAGIC {
            return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
        }

        let msg = wparam as u32;
        let is_up = (kb.flags & LLKHF_UP) != 0 || msg == WM_KEYUP || msg == WM_SYSKEYUP;
        let is_down = !is_up && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN);

        if is_down || is_up {
            let is_extended = (kb.flags & LLKHF_EXTENDED) != 0;
            if let Some(key_id) = from_win32_vk(kb.vkCode, is_extended) {
                if let Some(shared) = GLOBAL_ENGINE.get() {
                    let hw = KeyHwInfo {
                        scan_code: kb.scanCode as u16,
                        is_extended,
                    };
                    let (decision, ctx_to_wake) = {
                        let mut guard = shared.lock();
                        let (dec, toggled) =
                            guard.core.handle_physical_event(key_id, is_down, Some(hw));
                        if let Some(new_master) = toggled {
                            guard.pending_hotkey_toggle = Some(new_master);
                        }
                        (dec, guard.egui_ctx.clone())
                    };

                    if let Some(ctx) = ctx_to_wake {
                        ctx.request_repaint();
                    }

                    if let HookDecision::Intercept(actions) = decision {
                        if !actions.is_empty() {
                            dispatch_synthetic_actions(&actions);
                        }
                        return 1;
                    }
                }
            }
        }
    }

    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

#[cfg(windows)]
unsafe extern "system" fn ll_mouse_proc(code: i32, wparam: usize, lparam: isize) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, HC_ACTION, MSLLHOOKSTRUCT, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_XBUTTONDOWN,
        WM_XBUTTONUP,
    };

    if code == HC_ACTION as i32 && lparam != 0 {
        let msg = wparam as u32;
        // Fast-exit immediately for WM_MOUSEMOVE / wheel / LMB / RMB without touching any lock!
        if (msg == WM_MBUTTONDOWN
            || msg == WM_MBUTTONUP
            || msg == WM_XBUTTONDOWN
            || msg == WM_XBUTTONUP)
            && MOUSE_HOOK_NEEDED.load(Ordering::Relaxed)
        {
            let ms = &*(lparam as *const MSLLHOOKSTRUCT);
            if ms.dwExtraInfo == SNAPPY_MAGIC {
                return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
            }

            let (key_opt, is_down) = match msg {
                WM_MBUTTONDOWN => (Some(0x04u16), true),
                WM_MBUTTONUP => (Some(0x04u16), false),
                WM_XBUTTONDOWN | WM_XBUTTONUP => {
                    let xbtn = (ms.mouseData >> 16) & 0xFFFF;
                    let down = msg == WM_XBUTTONDOWN;
                    if xbtn == 1 {
                        (Some(0x05u16), down)
                    } else if xbtn == 2 {
                        (Some(0x06u16), down)
                    } else {
                        (None, down)
                    }
                }
                _ => (None, false),
            };

            if let Some(key_id) = key_opt {
                if let Some(shared) = GLOBAL_ENGINE.get() {
                    let (decision, ctx_to_wake) = {
                        let mut guard = shared.lock();
                        let (dec, toggled) =
                            guard.core.handle_physical_event(key_id, is_down, None);
                        if let Some(new_master) = toggled {
                            guard.pending_hotkey_toggle = Some(new_master);
                        }
                        (dec, guard.egui_ctx.clone())
                    };

                    if let Some(ctx) = ctx_to_wake {
                        ctx.request_repaint();
                    }

                    if let HookDecision::Intercept(actions) = decision {
                        if !actions.is_empty() {
                            dispatch_synthetic_actions(&actions);
                        }
                        return 1;
                    }
                }
            }
        }
    }

    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

#[cfg(windows)]
fn dispatch_synthetic_actions(actions: &[SyntheticKeyAction]) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE,
        KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, MOUSEEVENTF_MIDDLEDOWN,
        MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT,
    };

    if actions.is_empty() {
        return;
    }

    let mut inputs: Vec<INPUT> = Vec::with_capacity(actions.len());

    for act in actions {
        match act.key {
            0x04 => {
                // Middle Mouse Button
                let flags = if act.down {
                    MOUSEEVENTF_MIDDLEDOWN
                } else {
                    MOUSEEVENTF_MIDDLEUP
                };
                inputs.push(INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 {
                        mi: MOUSEINPUT {
                            dx: 0,
                            dy: 0,
                            mouseData: 0,
                            dwFlags: flags,
                            time: 0,
                            dwExtraInfo: SNAPPY_MAGIC,
                        },
                    },
                });
            }
            0x05 | 0x06 => {
                // Mouse XButton1 (1) / XButton2 (2)
                let xdata = if act.key == 0x05 { 1u32 } else { 2u32 };
                let flags = if act.down {
                    MOUSEEVENTF_XDOWN
                } else {
                    MOUSEEVENTF_XUP
                };
                inputs.push(INPUT {
                    r#type: INPUT_MOUSE,
                    Anonymous: INPUT_0 {
                        mi: MOUSEINPUT {
                            dx: 0,
                            dy: 0,
                            mouseData: xdata,
                            dwFlags: flags,
                            time: 0,
                            dwExtraInfo: SNAPPY_MAGIC,
                        },
                    },
                });
            }
            _ => {
                let (vk, default_ext) = to_win32_vk(act.key);
                let is_ext = act.hw.is_extended || default_ext;
                let scan = if act.hw.scan_code != 0 {
                    act.hw.scan_code
                } else {
                    unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) as u16 }
                };

                let mut flags = 0u32;
                if !act.down {
                    flags |= KEYEVENTF_KEYUP;
                }
                if is_ext {
                    flags |= KEYEVENTF_EXTENDEDKEY;
                }

                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: vk,
                            wScan: scan,
                            dwFlags: flags,
                            time: 0,
                            dwExtraInfo: SNAPPY_MAGIC,
                        },
                    },
                });
            }
        }
    }

    unsafe {
        let _ = SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

#[cfg(not(windows))]
fn dispatch_synthetic_actions(_actions: &[SyntheticKeyAction]) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_group(id: u64, keys: Vec<KeyId>, mode: SocdMode) -> KeyGroup {
        KeyGroup {
            id,
            name: "Test".to_string(),
            enabled: true,
            mode,
            color_idx: 0,
            keys,
        }
    }

    #[test]
    fn test_last_input_snappy_tappy_pair() {
        let mut core = SocdCore::new();
        core.apply_config(true, None, &[make_group(1, vec![0x41, 0x44], SocdMode::LastInput)]);

        // 1. Hold A alone -> natural PassThrough
        let (dec, _) = core.handle_physical_event(0x41, true, None);
        assert_eq!(dec, HookDecision::PassThrough);
        assert!(core.snapshot().is_virt_down(0x41));

        // 2. Press D while holding A -> atomic [A UP, D DOWN]
        let (dec, _) = core.handle_physical_event(0x44, true, None);
        match dec {
            HookDecision::Intercept(acts) => {
                assert_eq!(acts.len(), 2);
                assert_eq!((acts[0].key, acts[0].down), (0x41, false));
                assert_eq!((acts[1].key, acts[1].down), (0x44, true));
            }
            _ => panic!("expected Intercept"),
        }
        assert!(!core.snapshot().is_virt_down(0x41));
        assert!(core.snapshot().is_suppressed(0x41));
        assert!(core.snapshot().is_virt_down(0x44));

        // 3. Release D while still holding A -> atomic [D UP, A DOWN] reactivation!
        let (dec, _) = core.handle_physical_event(0x44, false, None);
        match dec {
            HookDecision::Intercept(acts) => {
                assert_eq!(acts.len(), 2);
                assert_eq!((acts[0].key, acts[0].down), (0x44, false));
                assert_eq!((acts[1].key, acts[1].down), (0x41, true));
            }
            _ => panic!("expected Intercept"),
        }
        assert!(core.snapshot().is_virt_down(0x41));
        assert!(!core.snapshot().is_virt_down(0x44));

        // 4. Release A -> natural PassThrough
        let (dec, _) = core.handle_physical_event(0x41, false, None);
        assert_eq!(dec, HookDecision::PassThrough);
        assert!(!core.snapshot().is_virt_down(0x41));
    }

    #[test]
    fn test_multi_key_3way_group_and_out_of_order_release() {
        let mut core = SocdCore::new();
        // 3-key group: A (0x41), S (0x53), D (0x44)
        core.apply_config(
            true,
            None,
            &[make_group(1, vec![0x41, 0x53, 0x44], SocdMode::LastInput)],
        );

        let _ = core.handle_physical_event(0x41, true, None); // Hold A
        let _ = core.handle_physical_event(0x53, true, None); // Hold S -> S active
        let _ = core.handle_physical_event(0x44, true, None); // Hold D -> D active
        assert!(core.snapshot().is_virt_down(0x44));
        assert!(core.snapshot().is_suppressed(0x41));
        assert!(core.snapshot().is_suppressed(0x53));

        // Release S (middle key) while D is still active -> swallowed silently, D remains uninterrupted
        let (dec, _) = core.handle_physical_event(0x53, false, None);
        assert_eq!(dec, HookDecision::Intercept(vec![]));
        assert!(core.snapshot().is_virt_down(0x44));

        // Now release D -> A immediately reactivates!
        let (dec, _) = core.handle_physical_event(0x44, false, None);
        match dec {
            HookDecision::Intercept(acts) => {
                assert_eq!(acts.len(), 2);
                assert_eq!((acts[0].key, acts[0].down), (0x44, false));
                assert_eq!((acts[1].key, acts[1].down), (0x41, true));
            }
            _ => panic!("expected Intercept"),
        }
    }

    #[test]
    fn test_neutral_socd_mode() {
        let mut core = SocdCore::new();
        core.apply_config(true, None, &[make_group(1, vec![0x41, 0x44], SocdMode::Neutral)]);

        let _ = core.handle_physical_event(0x41, true, None);
        assert!(core.snapshot().is_virt_down(0x41));

        // Press D while A held -> A released, neither active (Neutral!)
        let (dec, _) = core.handle_physical_event(0x44, true, None);
        match dec {
            HookDecision::Intercept(acts) => {
                assert_eq!(acts.len(), 1);
                assert_eq!((acts[0].key, acts[0].down), (0x41, false));
            }
            _ => panic!("expected single A UP"),
        }
        assert!(!core.snapshot().is_virt_down(0x41));
        assert!(!core.snapshot().is_virt_down(0x44));

        // Release A while D still held -> D activates!
        let (dec, _) = core.handle_physical_event(0x41, false, None);
        match dec {
            HookDecision::Intercept(acts) => {
                assert_eq!(acts.len(), 1);
                assert_eq!((acts[0].key, acts[0].down), (0x44, true));
            }
            _ => panic!("expected single D DOWN"),
        }
        assert!(core.snapshot().is_virt_down(0x44));
    }
}
