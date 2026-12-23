use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, OnceLock};

use eframe::egui;
use parking_lot::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    RestoreWindow,
    ToggleMaster,
    QuitApp,
}

struct TrayShared {
    events: Vec<TrayEvent>,
    egui_ctx: Option<egui::Context>,
    master_enabled: bool,
    #[cfg(windows)]
    shown_first_balloon: bool,
    #[cfg(windows)]
    tray_msg_hwnd: isize,
    #[cfg(target_os = "linux")]
    linux_handle: Option<ksni::blocking::Handle<LinuxTray>>,
}

#[cfg_attr(not(windows), allow(dead_code))]
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);
static GLOBAL_TRAY: OnceLock<Arc<Mutex<TrayShared>>> = OnceLock::new();

#[cfg(windows)]
const WM_TRAY_CALLBACK: u32 = 0x8000 + 0x52;
#[cfg(windows)]
const WM_TRAY_SHOW_BALLOON: u32 = 0x8000 + 0x53;
#[cfg(windows)]
const WM_TRAY_UPDATE_TIP: u32 = 0x8000 + 0x54;
#[cfg(windows)]
const WM_TRAY_REMOVE: u32 = 0x8000 + 0x55;
#[cfg(windows)]
const TRAY_UID: u32 = 0x5253_4E50;

#[derive(Clone)]
pub struct TrayHandle {
    shared: Arc<Mutex<TrayShared>>,
}

impl TrayHandle {
    pub fn start(main_hwnd: Option<isize>, egui_ctx: egui::Context, master_enabled: bool) -> Self {
        if let Some(h) = main_hwnd {
            MAIN_HWND.store(h, Ordering::SeqCst);
            #[cfg(windows)]
            apply_win32_window_icons(h);
        }

        let shared = GLOBAL_TRAY
            .get_or_init(|| {
                let st = Arc::new(Mutex::new(TrayShared {
                    events: Vec::new(),
                    egui_ctx: Some(egui_ctx.clone()),
                    master_enabled,
                    #[cfg(windows)]
                    shown_first_balloon: false,
                    #[cfg(windows)]
                    tray_msg_hwnd: 0,
                    #[cfg(target_os = "linux")]
                    linux_handle: None,
                }));
                spawn_platform_tray(Arc::clone(&st));
                st
            })
            .clone();

        {
            let mut g = shared.lock();
            g.egui_ctx = Some(egui_ctx);
            g.master_enabled = master_enabled;
        }

        Self { shared }
    }

    pub fn is_quit_requested(&self) -> bool {
        QUIT_REQUESTED.load(Ordering::SeqCst)
    }

    pub fn request_quit(&self, ctx: &egui::Context) {
        QUIT_REQUESTED.store(true, Ordering::SeqCst);
        self.remove_tray_icon();
        restore_native_window();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    pub fn sync_master_state(&self, master_enabled: bool) {
        #[cfg(windows)]
        let msg_hwnd = {
            let mut g = self.shared.lock();
            if g.master_enabled == master_enabled {
                return;
            }
            g.master_enabled = master_enabled;
            g.tray_msg_hwnd
        };
        #[cfg(windows)]
        if msg_hwnd != 0 {
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                    msg_hwnd as _,
                    WM_TRAY_UPDATE_TIP,
                    0,
                    0,
                );
            }
        }

        #[cfg(target_os = "linux")]
        {
            let handle = {
                let mut g = self.shared.lock();
                if g.master_enabled == master_enabled {
                    return;
                }
                g.master_enabled = master_enabled;
                g.linux_handle.clone()
            };
            if let Some(h) = handle {
                h.update(move |t| {
                    t.master_enabled = master_enabled;
                });
            }
        }

        #[cfg(all(not(windows), not(target_os = "linux")))]
        {
            self.shared.lock().master_enabled = master_enabled;
        }
    }

    pub fn hide_to_tray(&self, ctx: &egui::Context) {
        #[cfg(windows)]
        {
            let _ = ctx;
            hide_native_window();
            let (should_balloon, msg_hwnd) = {
                let mut g = self.shared.lock();
                let first = !g.shown_first_balloon;
                g.shown_first_balloon = true;
                (first, g.tray_msg_hwnd)
            };
            if should_balloon && msg_hwnd != 0 {
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                        msg_hwnd as _,
                        WM_TRAY_SHOW_BALLOON,
                        0,
                        0,
                    );
                }
            }
        }
        #[cfg(not(windows))]
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
    }

    pub fn restore_from_tray(&self, ctx: &egui::Context) {
        restore_native_window();
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }

    pub fn drain_events(&self) -> Vec<TrayEvent> {
        let mut g = self.shared.lock();
        std::mem::take(&mut g.events)
    }

    pub fn remove_tray_icon(&self) {
        #[cfg(windows)]
        {
            let msg_hwnd = self.shared.lock().tray_msg_hwnd;
            if msg_hwnd != 0 {
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                        msg_hwnd as _,
                        WM_TRAY_REMOVE,
                        0,
                        0,
                    );
                }
            }
        }
        #[cfg(target_os = "linux")]
        {
            let handle = self.shared.lock().linux_handle.take();
            if let Some(h) = handle {
                let _ = h.shutdown();
            }
        }
    }
}

#[cfg(windows)]
fn resolve_main_hwnd() -> isize {
    MAIN_HWND.load(Ordering::SeqCst)
}

#[cfg(windows)]
fn hide_native_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
    let h = resolve_main_hwnd();
    if h != 0 {
        unsafe {
            ShowWindow(h as _, SW_HIDE);
        }
    }
}

#[cfg(windows)]
fn restore_native_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    let h = resolve_main_hwnd();
    if h != 0 {
        unsafe {
            ShowWindow(h as _, SW_SHOW);
            if IsIconic(h as _) != 0 {
                ShowWindow(h as _, SW_RESTORE);
            }
            SetForegroundWindow(h as _);
        }
    }
}

#[cfg(not(windows))]
fn restore_native_window() {}

#[cfg(windows)]
fn apply_win32_window_icons(hwnd: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageW, ICON_BIG, ICON_SMALL, WM_SETICON,
    };
    if hwnd == 0 {
        return;
    }
    unsafe {
        let big = create_hicon_sized(64);
        let small = create_hicon_sized(32);
        if !big.is_null() {
            SendMessageW(hwnd as _, WM_SETICON, ICON_BIG as usize, big as isize);
        }
        if !small.is_null() {
            SendMessageW(hwnd as _, WM_SETICON, ICON_SMALL as usize, small as isize);
        }
    }
}

#[cfg(windows)]
fn write_wide_fixed<const N: usize>(dst: &mut [u16; N], text: &str) {
    dst.fill(0);
    for (i, ch) in text.encode_utf16().take(N.saturating_sub(1)).enumerate() {
        dst[i] = ch;
    }
}

#[cfg(windows)]
unsafe fn create_hicon_sized(size: usize) -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
    use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, ICONINFO};

    let rgba = crate::logo::rasterize_logo_rgba(size, 0.0);

    let mut bgra = vec![0u8; size * size * 4];
    for i in 0..(size * size) {
        let r = rgba[i * 4] as u32;
        let g = rgba[i * 4 + 1] as u32;
        let b = rgba[i * 4 + 2] as u32;
        let a = rgba[i * 4 + 3] as u32;
        bgra[i * 4] = ((b * a) / 255) as u8;
        bgra[i * 4 + 1] = ((g * a) / 255) as u8;
        bgra[i * 4 + 2] = ((r * a) / 255) as u8;
        bgra[i * 4 + 3] = a as u8;
    }

    let mask_bytes = vec![0u8; (size * size) / 8];
    let hbm_color = CreateBitmap(
        size as i32,
        size as i32,
        1,
        32,
        bgra.as_ptr() as *const core::ffi::c_void,
    );
    let hbm_mask = CreateBitmap(
        size as i32,
        size as i32,
        1,
        1,
        mask_bytes.as_ptr() as *const core::ffi::c_void,
    );

    let info = ICONINFO {
        fIcon: 1,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hbm_mask,
        hbmColor: hbm_color,
    };
    let hicon = CreateIconIndirect(&info);
    if !hbm_color.is_null() {
        DeleteObject(hbm_color);
    }
    if !hbm_mask.is_null() {
        DeleteObject(hbm_mask);
    }
    hicon
}

#[cfg(windows)]
fn spawn_platform_tray(shared: Arc<Mutex<TrayShared>>) {
    std::thread::Builder::new()
        .name("rsnap-system-tray".to_string())
        .spawn(move || unsafe {
            use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows_sys::Win32::UI::Shell::{
                Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
                NOTIFYICONDATAW,
            };
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, DestroyIcon, DispatchMessageW, GetMessageW, RegisterClassW,
                TranslateMessage, HWND_MESSAGE, MSG, WNDCLASSW,
            };

            let hinstance = GetModuleHandleW(std::ptr::null());
            let class_name: Vec<u16> = "rsnap_tray_hidden_wnd\0".encode_utf16().collect();

            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(tray_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            let _ = RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                class_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return;
            }

            let master_on = {
                let mut g = shared.lock();
                g.tray_msg_hwnd = hwnd as isize;
                g.master_enabled
            };

            let hicon = create_hicon_sized(32);
            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: TRAY_UID,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: WM_TRAY_CALLBACK,
                hIcon: hicon,
                ..Default::default()
            };
            let tip = if master_on { "rsnap on" } else { "rsnap off" };
            write_wide_fixed(&mut nid.szTip, tip);
            let _ = Shell_NotifyIconW(NIM_ADD, &nid);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            if !hicon.is_null() {
                let _ = DestroyIcon(hicon);
            }
        })
        .expect("failed to spawn system tray thread");
}

#[cfg(target_os = "linux")]
struct LinuxTray {
    shared: Arc<Mutex<TrayShared>>,
    master_enabled: bool,
    icon_argb: Vec<u8>,
}

#[cfg(target_os = "linux")]
impl ksni::Tray for LinuxTray {
    fn id(&self) -> String {
        "rsnap".to_string()
    }

    fn title(&self) -> String {
        "rsnap".to_string()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![ksni::Icon {
            width: 32,
            height: 32,
            data: self.icon_argb.clone(),
        }]
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let title = if self.master_enabled {
            "rsnap on".to_string()
        } else {
            "rsnap off".to_string()
        };
        ksni::ToolTip {
            title,
            description: String::new(),
            icon_name: String::new(),
            icon_pixmap: Vec::new(),
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let ctx = {
            let mut g = self.shared.lock();
            g.events.push(TrayEvent::RestoreWindow);
            g.egui_ctx.clone()
        };
        if let Some(c) = ctx {
            c.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            c.send_viewport_cmd(egui::ViewportCommand::Focus);
            c.request_repaint();
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        let toggle_label = if self.master_enabled {
            "Turn SOCD off"
        } else {
            "Turn SOCD on"
        };
        vec![
            StandardItem {
                label: "Open rsnap".into(),
                activate: Box::new(|this: &mut Self| {
                    this.activate(0, 0);
                }),
                ..Default::default()
            }
            .into(),
            CheckmarkItem {
                label: toggle_label.into(),
                checked: self.master_enabled,
                activate: Box::new(|this: &mut Self| {
                    let ctx = {
                        let mut g = this.shared.lock();
                        g.events.push(TrayEvent::ToggleMaster);
                        g.egui_ctx.clone()
                    };
                    if let Some(c) = ctx {
                        c.request_repaint();
                    }
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|this: &mut Self| {
                    QUIT_REQUESTED.store(true, Ordering::SeqCst);
                    let ctx = {
                        let mut g = this.shared.lock();
                        g.events.push(TrayEvent::QuitApp);
                        g.egui_ctx.clone()
                    };
                    if let Some(c) = ctx {
                        c.send_viewport_cmd(egui::ViewportCommand::Close);
                        c.request_repaint();
                    }
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

#[cfg(target_os = "linux")]
fn spawn_platform_tray(shared: Arc<Mutex<TrayShared>>) {
    use ksni::blocking::TrayMethods;

    let size = 32usize;
    let rgba = crate::logo::rasterize_logo_rgba(size, 0.0);
    // Convert straight RGBA -> network-order ARGB32
    let mut argb = Vec::with_capacity(size * size * 4);
    for px in rgba.chunks_exact(4) {
        argb.push(px[3]); // A
        argb.push(px[0]); // R
        argb.push(px[1]); // G
        argb.push(px[2]); // B
    }

    let master_enabled = shared.lock().master_enabled;
    let tray = LinuxTray {
        shared: Arc::clone(&shared),
        master_enabled,
        icon_argb: argb,
    };
    if let Ok(handle) = tray.spawn() {
        shared.lock().linux_handle = Some(handle);
    }
}

#[cfg(all(not(windows), not(target_os = "linux")))]
fn spawn_platform_tray(_shared: Arc<Mutex<TrayShared>>) {}

#[cfg(windows)]
unsafe extern "system" fn tray_wnd_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_INFO, NIF_TIP, NIIF_INFO, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DefWindowProcW, DestroyMenu, GetCursorPos, PostMessageW,
        PostQuitMessage, SetForegroundWindow, TrackPopupMenu, MF_CHECKED, MF_SEPARATOR, MF_STRING,
        MF_UNCHECKED, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_CLOSE,
        WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP,
    };

    match msg {
        WM_TRAY_SHOW_BALLOON => {
            let mut nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: TRAY_UID,
                uFlags: NIF_INFO,
                dwInfoFlags: NIIF_INFO,
                ..Default::default()
            };
            write_wide_fixed(&mut nid.szInfoTitle, "rsnap is still running");
            write_wide_fixed(
                &mut nid.szInfo,
                "Click the tray icon to open rsnap again.",
            );
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
            return 0;
        }
        WM_TRAY_UPDATE_TIP => {
            if let Some(shared) = GLOBAL_TRAY.get() {
                let master_on = shared.lock().master_enabled;
                let mut nid = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: hwnd,
                    uID: TRAY_UID,
                    uFlags: NIF_TIP,
                    ..Default::default()
                };
                let tip = if master_on { "rsnap on" } else { "rsnap off" };
                write_wide_fixed(&mut nid.szTip, tip);
                let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
            }
            return 0;
        }
        WM_TRAY_REMOVE => {
            let nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: TRAY_UID,
                ..Default::default()
            };
            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            PostQuitMessage(0);
            return 0;
        }
        WM_TRAY_CALLBACK => {
            let ev = (lparam as u32) & 0xFFFF;
            if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                restore_native_window();
                if let Some(shared) = GLOBAL_TRAY.get() {
                    let ctx = {
                        let mut g = shared.lock();
                        g.events.push(TrayEvent::RestoreWindow);
                        g.egui_ctx.clone()
                    };
                    if let Some(c) = ctx {
                        c.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        c.send_viewport_cmd(egui::ViewportCommand::Focus);
                        c.request_repaint();
                    }
                }
                return 0;
            } else if ev == WM_RBUTTONUP {
                let master_on = GLOBAL_TRAY
                    .get()
                    .map(|s| s.lock().master_enabled)
                    .unwrap_or(true);

                let hmenu = CreatePopupMenu();
                if !hmenu.is_null() {
                    let open_txt: Vec<u16> = "Open rsnap\0".encode_utf16().collect();
                    let toggle_txt: Vec<u16> = if master_on {
                        "SOCD on\0".encode_utf16().collect()
                    } else {
                        "SOCD off\0".encode_utf16().collect()
                    };
                    let quit_txt: Vec<u16> = "Quit\0".encode_utf16().collect();

                    let _ = AppendMenuW(hmenu, MF_STRING, 1001, open_txt.as_ptr());
                    let chk = if master_on { MF_CHECKED } else { MF_UNCHECKED };
                    let _ = AppendMenuW(hmenu, MF_STRING | chk, 1002, toggle_txt.as_ptr());
                    let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
                    let _ = AppendMenuW(hmenu, MF_STRING, 1003, quit_txt.as_ptr());

                    let mut pt = POINT { x: 0, y: 0 };
                    let _ = GetCursorPos(&mut pt);
                    let _ = SetForegroundWindow(hwnd);
                    let cmd = TrackPopupMenu(
                        hmenu,
                        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_LEFTALIGN | TPM_BOTTOMALIGN,
                        pt.x,
                        pt.y,
                        0,
                        hwnd,
                        std::ptr::null(),
                    );
                    let _ = PostMessageW(hwnd, WM_NULL, 0, 0);
                    let _ = DestroyMenu(hmenu);

                    match cmd {
                        1001 => {
                            restore_native_window();
                            if let Some(shared) = GLOBAL_TRAY.get() {
                                let ctx = {
                                    let mut g = shared.lock();
                                    g.events.push(TrayEvent::RestoreWindow);
                                    g.egui_ctx.clone()
                                };
                                if let Some(c) = ctx {
                                    c.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                                    c.send_viewport_cmd(egui::ViewportCommand::Focus);
                                    c.request_repaint();
                                }
                            }
                        }
                        1002 => {
                            if let Some(shared) = GLOBAL_TRAY.get() {
                                let ctx = {
                                    let mut g = shared.lock();
                                    g.events.push(TrayEvent::ToggleMaster);
                                    g.egui_ctx.clone()
                                };
                                if let Some(c) = ctx {
                                    c.request_repaint();
                                }
                            }
                        }
                        1003 => {
                            QUIT_REQUESTED.store(true, Ordering::SeqCst);
                            let nid = NOTIFYICONDATAW {
                                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                                hWnd: hwnd,
                                uID: TRAY_UID,
                                ..Default::default()
                            };
                            let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                            restore_native_window();
                            if let Some(shared) = GLOBAL_TRAY.get() {
                                let ctx = {
                                    let mut g = shared.lock();
                                    g.events.push(TrayEvent::QuitApp);
                                    g.egui_ctx.clone()
                                };
                                if let Some(c) = ctx {
                                    c.send_viewport_cmd(egui::ViewportCommand::Close);
                                    c.request_repaint();
                                }
                            }
                            let main_h = resolve_main_hwnd();
                            if main_h != 0 {
                                let _ = PostMessageW(main_h as _, WM_CLOSE, 0, 0);
                            }
                        }
                        _ => {}
                    }
                }
                return 0;
            }
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}
