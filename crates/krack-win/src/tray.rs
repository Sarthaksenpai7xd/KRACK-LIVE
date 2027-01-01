//! Runtime-owned notification-area icon and context menu.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, FillRect,
    GetTextExtentPoint32W, RoundRect, SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_LEFT, DT_NOPREFIX, DT_RIGHT,
    DT_SINGLELINE, DT_VCENTER, FF_SWISS, FW_NORMAL, HBRUSH, HDC, HFONT, HGDIOBJ,
    OUT_DEFAULT_PRECIS, PS_SOLID, TRANSPARENT,
};
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_DISABLED, ODS_SELECTED, ODT_MENU,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{
    DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass, Shell_NotifyIconW, NIF_ICON,
    NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NIM_SETVERSION, NIN_SELECT, NOTIFYICONDATAW, NOTIFYICONDATAW_0, NOTIFYICON_VERSION_4,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SetForegroundWindow,
    SetMenuInfo, TrackPopupMenuEx, MENUINFO, MF_GRAYED, MF_OWNERDRAW, MF_SEPARATOR, MF_STRING,
    MIM_BACKGROUND, MIM_STYLE, MNS_NOCHECK, WM_DRAWITEM, WM_MEASUREITEM, WM_NULL,
};

pub const TRAY_CALLBACK: u32 = 0x8000 + 61;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Action {
    Open = 41001,
    PauseResume = 41002,
    Next = 41003,
    Previous = 41004,
    Restore = 41005,
    Exit = 41006,
    MuteToggle = 41007,
    OpenUpdate = 41008,
    ToggleTaskbar = 41010,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayMenuAppearance {
    pub styled: bool,
    pub dark: bool,
    pub obsidian: bool,
    pub clear: bool,
}

impl Default for TrayMenuAppearance {
    fn default() -> Self {
        Self {
            styled: true,
            dark: true,
            obsidian: false,
            clear: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TrayMenuPalette {
    pub(crate) bg: u32,
    pub(crate) hover_bg: u32,
    pub(crate) hover_border: u32,
    pub(crate) separator: u32,
    pub(crate) text: u32,
    pub(crate) text_muted: u32,
    pub(crate) text_disabled: u32,
}

const fn rgb_to_colorref(rgb: u32) -> u32 {
    let r = (rgb >> 16) & 0xFF;
    let g = (rgb >> 8) & 0xFF;
    let b = rgb & 0xFF;
    (b << 16) | (g << 8) | r
}

pub(crate) const fn tray_menu_palette(appearance: TrayMenuAppearance) -> TrayMenuPalette {
    if appearance.dark {
        TrayMenuPalette {
            bg: rgb_to_colorref(if appearance.obsidian {
                0x0D0E10
            } else if appearance.clear {
                0x191A1D
            } else {
                0x161719
            }),
            hover_bg: rgb_to_colorref(0x26282B),
            hover_border: rgb_to_colorref(0x3F4146),
            separator: rgb_to_colorref(0x2A2C2E),
            text: rgb_to_colorref(0xF2F2F2),
            text_muted: rgb_to_colorref(0x8A8A8E),
            text_disabled: rgb_to_colorref(0x59595C),
        }
    } else {
        TrayMenuPalette {
            bg: rgb_to_colorref(if appearance.obsidian { 0xEAECEC } else { 0xF4F5F6 }),
            hover_bg: rgb_to_colorref(0xE1E3E6),
            hover_border: rgb_to_colorref(0xC5C7CC),
            separator: rgb_to_colorref(0xDADCE0),
            text: rgb_to_colorref(0x101112),
            text_muted: rgb_to_colorref(0x66686C),
            text_disabled: rgb_to_colorref(0x9FA1A6),
        }
    }
}

struct OwnerDrawMenuItem {
    label: String,
    shortcut: String,
    separator: bool,
    enabled: bool,
}

struct ActiveOwnerDrawMenu {
    items: Vec<OwnerDrawMenuItem>,
    palette: TrayMenuPalette,
    dpi: i32,
    font: isize,
}

thread_local! {
    static ACTIVE_TRAY_MENU: RefCell<Option<ActiveOwnerDrawMenu>> = const { RefCell::new(None) };
}

fn scale_px(base: i32, dpi: i32) -> i32 {
    ((base * dpi.max(96)) + 48) / 96
}

unsafe fn create_menu_font(dpi: i32) -> HFONT {
    let height = -scale_px(12, dpi);
    let face = crate::strings::to_wide("Segoe UI");
    CreateFontW(
        height,
        0,
        0,
        0,
        FW_NORMAL.0 as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY,
        (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
        windows::core::PCWSTR(face.as_ptr()),
    )
}

unsafe fn measure_wide_width(hdc: HDC, text: &str) -> i32 {
    if text.is_empty() {
        return 0;
    }
    let wide = crate::strings::to_wide(text);
    let len = wide.len().saturating_sub(1);
    let mut size = SIZE::default();
    let _ = GetTextExtentPoint32W(hdc, &wide[..len], &mut size);
    size.cx
}

unsafe extern "system" fn tray_menu_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _uid: usize,
    _ref_data: usize,
) -> LRESULT {
    match msg {
        WM_MEASUREITEM if lparam.0 != 0 => {
            let mis = &mut *(lparam.0 as *mut MEASUREITEMSTRUCT);
            if mis.CtlType == ODT_MENU && mis.itemData > 0 {
                let idx = mis.itemData.saturating_sub(1);
                let measured = ACTIVE_TRAY_MENU.with(|cell| {
                    let borrow = cell.borrow();
                    let active = borrow.as_ref()?;
                    let item = active.items.get(idx)?;
                    let dpi = active.dpi;
                    if item.separator {
                        return Some((scale_px(180, dpi) as u32, scale_px(9, dpi) as u32));
                    }
                    let hdc = windows::Win32::Graphics::Gdi::GetDC(Some(hwnd));
                    if hdc.0.is_null() {
                        return Some((scale_px(210, dpi) as u32, scale_px(30, dpi) as u32));
                    }
                    let font_obj = HFONT(active.font as *mut std::ffi::c_void);
                    let old = if !font_obj.0.is_null() {
                        SelectObject(hdc, HGDIOBJ(font_obj.0))
                    } else {
                        HGDIOBJ::default()
                    };
                    let label_w = measure_wide_width(hdc, &item.label);
                    let shortcut_w = if item.shortcut.is_empty() {
                        0
                    } else {
                        measure_wide_width(hdc, &item.shortcut) + scale_px(22, dpi)
                    };
                    if !old.0.is_null() {
                        let _ = SelectObject(hdc, old);
                    }
                    let _ = windows::Win32::Graphics::Gdi::ReleaseDC(Some(hwnd), hdc);
                    let total_w = (label_w + shortcut_w + scale_px(34, dpi))
                        .max(scale_px(196, dpi)) as u32;
                    let total_h = scale_px(30, dpi) as u32;
                    Some((total_w, total_h))
                });
                if let Some((w, h)) = measured {
                    mis.itemWidth = w;
                    mis.itemHeight = h;
                    return LRESULT(1);
                }
            }
        }
        WM_DRAWITEM if lparam.0 != 0 => {
            let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
            if dis.CtlType == ODT_MENU && dis.itemData > 0 {
                let idx = dis.itemData.saturating_sub(1);
                let drew = ACTIVE_TRAY_MENU.with(|cell| {
                    let borrow = cell.borrow();
                    let active = borrow.as_ref()?;
                    let item = active.items.get(idx)?;
                    let pal = active.palette;
                    let dpi = active.dpi;
                    let hdc = dis.hDC;
                    let rc = dis.rcItem;
                    let bg_brush = CreateSolidBrush(COLORREF(pal.bg));
                    if !bg_brush.0.is_null() {
                        let _ = FillRect(hdc, &rc, bg_brush);
                        let _ = DeleteObject(HGDIOBJ(bg_brush.0));
                    }
                    if item.separator {
                        let pad_x = scale_px(10, dpi);
                        let cy = (rc.top + rc.bottom) / 2;
                        let sep_rect = RECT {
                            left: rc.left + pad_x,
                            top: cy,
                            right: (rc.right - pad_x).max(rc.left + pad_x + 1),
                            bottom: cy + scale_px(1, dpi).max(1),
                        };
                        let sep_brush = CreateSolidBrush(COLORREF(pal.separator));
                        if !sep_brush.0.is_null() {
                            let _ = FillRect(hdc, &sep_rect, sep_brush);
                            let _ = DeleteObject(HGDIOBJ(sep_brush.0));
                        }
                        return Some(());
                    }
                    let selected = (dis.itemState.0 & ODS_SELECTED.0) != 0;
                    let disabled = (dis.itemState.0 & ODS_DISABLED.0) != 0 || !item.enabled;
                    if selected && !disabled {
                        let pad_x = scale_px(4, dpi);
                        let pad_y = scale_px(2, dpi);
                        let rad = scale_px(6, dpi);
                        let pill_br = CreateSolidBrush(COLORREF(pal.hover_bg));
                        let pill_pen = CreatePen(PS_SOLID, 1, COLORREF(pal.hover_border));
                        if !pill_br.0.is_null() && !pill_pen.0.is_null() {
                            let old_br = SelectObject(hdc, HGDIOBJ(pill_br.0));
                            let old_pen = SelectObject(hdc, HGDIOBJ(pill_pen.0));
                            let _ = RoundRect(
                                hdc,
                                rc.left + pad_x,
                                rc.top + pad_y,
                                (rc.right - pad_x).max(rc.left + pad_x + 2),
                                (rc.bottom - pad_y).max(rc.top + pad_y + 2),
                                rad,
                                rad,
                            );
                            let _ = SelectObject(hdc, old_pen);
                            let _ = SelectObject(hdc, old_br);
                        }
                        if !pill_br.0.is_null() {
                            let _ = DeleteObject(HGDIOBJ(pill_br.0));
                        }
                        if !pill_pen.0.is_null() {
                            let _ = DeleteObject(HGDIOBJ(pill_pen.0));
                        }
                    }
                    let _ = SetBkMode(hdc, TRANSPARENT);
                    let font_obj = HFONT(active.font as *mut std::ffi::c_void);
                    let old_font = if !font_obj.0.is_null() {
                        SelectObject(hdc, HGDIOBJ(font_obj.0))
                    } else {
                        HGDIOBJ::default()
                    };
                    let text_color = if disabled { pal.text_disabled } else { pal.text };
                    let _ = SetTextColor(hdc, COLORREF(text_color));
                    let mut left_rc = RECT {
                        left: rc.left + scale_px(12, dpi),
                        top: rc.top,
                        right: (rc.right - scale_px(12, dpi)).max(rc.left + scale_px(12, dpi)),
                        bottom: rc.bottom,
                    };
                    let mut label_w = crate::strings::to_wide(&item.label);
                    let _ = DrawTextW(
                        hdc,
                        &mut label_w,
                        &mut left_rc,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    if !item.shortcut.is_empty() {
                        let _ = SetTextColor(
                            hdc,
                            COLORREF(if disabled { pal.text_disabled } else { pal.text_muted }),
                        );
                        let mut sc_rc = RECT {
                            left: rc.left + scale_px(12, dpi),
                            top: rc.top,
                            right: (rc.right - scale_px(12, dpi)).max(rc.left + scale_px(12, dpi)),
                            bottom: rc.bottom,
                        };
                        let mut sc_w = crate::strings::to_wide(&item.shortcut);
                        let _ = DrawTextW(
                            hdc,
                            &mut sc_w,
                            &mut sc_rc,
                            DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                        );
                    }
                    if !old_font.0.is_null() {
                        let _ = SelectObject(hdc, old_font);
                    }
                    Some(())
                });
                if drew.is_some() {
                    return LRESULT(1);
                }
            }
        }
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

pub struct RuntimeTray {
    icon: NOTIFYICONDATAW,
    instance: Option<HINSTANCE>,
    registered: bool,
    registrations: u32,
    attach_in_flight: Arc<AtomicBool>,
    attach_ok: Arc<AtomicBool>,
    attach_done: Arc<AtomicBool>,
    menu_appearance: TrayMenuAppearance,
}

impl Default for RuntimeTray {
    fn default() -> Self {
        Self::new()
    }
}

fn set_wide_buf<const N: usize>(buf: &mut [u16; N], text: &str) {
    *buf = [0; N];
    for (index, unit) in text.encode_utf16().take(N - 1).enumerate() {
        buf[index] = unit;
    }
}

fn set_tip(icon: &mut NOTIFYICONDATAW, text: &str) {
    set_wide_buf(&mut icon.szTip, text);
}

impl RuntimeTray {
    pub fn new() -> Self {
        Self {
            icon: NOTIFYICONDATAW::default(),
            instance: None,
            registered: false,
            registrations: 0,
            attach_in_flight: Arc::new(AtomicBool::new(false)),
            attach_ok: Arc::new(AtomicBool::new(false)),
            attach_done: Arc::new(AtomicBool::new(false)),
            menu_appearance: TrayMenuAppearance::default(),
        }
    }

    pub fn set_menu_appearance(&mut self, appearance: TrayMenuAppearance) {
        self.menu_appearance = appearance;
    }

    pub fn attach(&mut self, window: HWND, instance: HINSTANCE) {
        if self.registered && self.icon.hWnd != window && !self.icon.hWnd.0.is_null() {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.icon);
            }
            self.registered = false;
        }
        self.instance = Some(instance);
        self.icon.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        self.icon.hWnd = window;
        self.icon.uID = 1;
        self.icon.uFlags = windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS(
            NIF_MESSAGE.0 | NIF_ICON.0 | NIF_TIP.0 | NIF_SHOWTIP.0,
        );
        self.icon.uCallbackMessage = TRAY_CALLBACK;
        self.icon.hIcon = crate::icon::load_app_icons(instance).1;
        set_tip(&mut self.icon, "KRACK \u{00b7} Open controls");
        self.recreate();
    }

    pub fn recreate(&mut self) {
        if self.icon.hWnd.0.is_null() {
            return;
        }
        if self.registered {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.icon);
            }
        }
        self.registered = unsafe { Shell_NotifyIconW(NIM_ADD, &self.icon) }.as_bool();
        if self.registered {
            self.registrations += 1;
            self.icon.Anonymous = NOTIFYICONDATAW_0 {
                uVersion: NOTIFYICON_VERSION_4,
            };
            unsafe {
                let _ = Shell_NotifyIconW(NIM_SETVERSION, &self.icon);
            }
        }
    }

    pub fn attach_async(&mut self, window: HWND, instance: HINSTANCE) {
        if self.registered
            || self.attach_ok.load(Ordering::Acquire)
            || self.attach_in_flight.load(Ordering::Acquire)
        {
            return;
        }
        self.instance = Some(instance);
        self.icon.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        self.icon.hWnd = window;
        self.icon.uID = 1;
        self.icon.uFlags = windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS(
            NIF_MESSAGE.0 | NIF_ICON.0 | NIF_TIP.0 | NIF_SHOWTIP.0,
        );
        self.icon.uCallbackMessage = TRAY_CALLBACK;
        self.icon.hIcon = crate::icon::load_app_icons(instance).1;
        set_tip(&mut self.icon, "KRACK \u{00b7} Open controls");

        let hwnd_raw = window.0 as isize;
        let icon_raw = self.icon.hIcon.0 as isize;
        let in_flight = Arc::clone(&self.attach_in_flight);
        let ok_flag = Arc::clone(&self.attach_ok);
        let done_flag = Arc::clone(&self.attach_done);
        in_flight.store(true, Ordering::Release);
        done_flag.store(false, Ordering::Release);

        let spawned = std::thread::Builder::new()
            .name("krack-tray-attach".into())
            .spawn(move || {
                struct ClearInFlight(Arc<AtomicBool>);
                impl Drop for ClearInFlight {
                    fn drop(&mut self) {
                        self.0.store(false, Ordering::Release);
                    }
                }
                let _guard = ClearInFlight(in_flight);
                let mut data = NOTIFYICONDATAW {
                    cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: HWND(hwnd_raw as *mut _),
                    uID: 1,
                    uFlags: windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS(
                        NIF_MESSAGE.0 | NIF_ICON.0 | NIF_TIP.0 | NIF_SHOWTIP.0,
                    ),
                    uCallbackMessage: TRAY_CALLBACK,
                    hIcon: windows::Win32::UI::WindowsAndMessaging::HICON(icon_raw as *mut _),
                    ..Default::default()
                };
                set_tip(&mut data, "KRACK \u{00b7} Open controls");
                let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &data) }.as_bool();
                if ok {
                    data.Anonymous = NOTIFYICONDATAW_0 {
                        uVersion: NOTIFYICON_VERSION_4,
                    };
                    unsafe {
                        let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
                    }
                }
                ok_flag.store(ok, Ordering::Release);
                done_flag.store(true, Ordering::Release);
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(hwnd_raw as *mut _)),
                        WM_NULL,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            });
        if spawned.is_err() {
            self.attach_in_flight.store(false, Ordering::Release);
            self.recreate();
        }
    }

    pub fn poll_async_attach(&mut self) -> bool {
        if self.attach_done.swap(false, Ordering::AcqRel)
            && self.attach_ok.load(Ordering::Acquire)
            && !self.registered
        {
            self.registered = true;
            self.registrations += 1;
            return true;
        }
        false
    }

    pub fn remove(&mut self) {
        if !self.icon.hWnd.0.is_null() {
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.icon);
            }
        }
        self.registered = false;
        self.attach_ok.store(false, Ordering::Release);
        self.attach_done.store(false, Ordering::Release);
        self.icon.hWnd = HWND::default();
    }

    pub fn tooltip(&mut self, paused: bool) {
        if !self.registered {
            return;
        }
        set_tip(
            &mut self.icon,
            if paused {
                "KRACK \u{00b7} Paused"
            } else {
                "KRACK \u{00b7} Open controls"
            },
        );
        self.icon.uFlags =
            windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS(NIF_TIP.0 | NIF_SHOWTIP.0);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &self.icon);
        }
        self.icon.uFlags = windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS(
            NIF_MESSAGE.0 | NIF_ICON.0 | NIF_TIP.0 | NIF_SHOWTIP.0,
        );
    }

    pub fn notify_update(&mut self, version_short: &str, notes: &str, details: &[String]) {
        if !self.registered || self.icon.hWnd.0.is_null() {
            return;
        }
        let title = format!("KRACK {version_short} is available");
        let body = format_update_balloon(notes, details);
        self.notify_notice(&title, &body);
    }

    pub fn notify_notice(&mut self, title: &str, body: &str) {
        if !self.registered || self.icon.hWnd.0.is_null() {
            return;
        }
        set_wide_buf(&mut self.icon.szInfoTitle, title);
        set_wide_buf(&mut self.icon.szInfo, body);
        self.icon.dwInfoFlags = NIIF_INFO;
        self.icon.uFlags =
            windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS(NIF_INFO.0 | NIF_SHOWTIP.0);
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &self.icon);
        }
        self.icon.szInfoTitle = [0; 64];
        self.icon.szInfo = [0; 256];
        self.icon.uFlags = windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS(
            NIF_MESSAGE.0 | NIF_ICON.0 | NIF_TIP.0 | NIF_SHOWTIP.0,
        );
    }

    pub fn menu(&mut self, paused: bool, muted: bool, playlist: bool) -> u32 {
        self.menu_with_hotkeys(paused, muted, playlist, false)
    }

    pub fn menu_with_hotkeys(
        &mut self,
        paused: bool,
        muted: bool,
        playlist: bool,
        hotkeys: bool,
    ) -> u32 {
        self.menu_with_options(paused, muted, playlist, hotkeys, None)
    }

    pub fn menu_with_options(
        &mut self,
        paused: bool,
        muted: bool,
        playlist: bool,
        hotkeys: bool,
        update_version: Option<&str>,
    ) -> u32 {
        let Ok(menu) = (unsafe { CreatePopupMenu() }) else {
            return 0;
        };
        let styled = self.menu_appearance.styled && !self.icon.hWnd.0.is_null();
        let mut items: Vec<OwnerDrawMenuItem> = Vec::with_capacity(12);
        let add = |items: &mut Vec<OwnerDrawMenuItem>, text: &str, id: Action, enabled: bool| {
            if styled {
                let display = text.replace("&&", "&");
                let (label, shortcut) = match display.split_once('\t') {
                    Some((l, r)) => (l.to_string(), r.to_string()),
                    None => (display, String::new()),
                };
                items.push(OwnerDrawMenuItem {
                    label,
                    shortcut,
                    separator: false,
                    enabled,
                });
                let flags = MF_OWNERDRAW
                    | if enabled {
                        windows::Win32::UI::WindowsAndMessaging::MENU_ITEM_FLAGS(0)
                    } else {
                        MF_GRAYED
                    };
                let data_idx = items.len();
                let _ = unsafe {
                    AppendMenuW(menu, flags, id as usize, windows::core::PCWSTR(data_idx as *const u16))
                };
            } else {
                let wide = crate::strings::to_wide(text);
                let flags = if enabled {
                    MF_STRING
                } else {
                    MF_STRING | MF_GRAYED
                };
                let _ = unsafe {
                    AppendMenuW(
                        menu,
                        flags,
                        id as usize,
                        windows::core::PCWSTR(wide.as_ptr()),
                    )
                };
            }
        };
        let sep = |items: &mut Vec<OwnerDrawMenuItem>| {
            if styled {
                items.push(OwnerDrawMenuItem {
                    label: String::new(),
                    shortcut: String::new(),
                    separator: true,
                    enabled: false,
                });
                let data_idx = items.len();
                let _ = unsafe {
                    AppendMenuW(
                        menu,
                        MF_OWNERDRAW | MF_SEPARATOR,
                        0,
                        windows::core::PCWSTR(data_idx as *const u16),
                    )
                };
            } else {
                let _ = unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, windows::core::PCWSTR::null()) };
            }
        };

        add(&mut items, "Open KRACK", Action::Open, true);
        if let Some(version) = update_version {
            add(
                &mut items,
                &format!("Update available (v{version}) — What's new..."),
                Action::OpenUpdate,
                true,
            );
        }
        sep(&mut items);
        add(
            &mut items,
            if paused {
                if hotkeys { "Resume\tCtrl+Alt+P" } else { "Resume" }
            } else if hotkeys {
                "Pause\tCtrl+Alt+P"
            } else {
                "Pause"
            },
            Action::PauseResume,
            true,
        );
        add(
            &mut items,
            if muted {
                if hotkeys { "Unmute audio\tCtrl+Alt+M" } else { "Unmute audio" }
            } else if hotkeys {
                "Mute audio\tCtrl+Alt+M"
            } else {
                "Mute audio"
            },
            Action::MuteToggle,
            true,
        );
        add(
            &mut items,
            if hotkeys {
                "Next wallpaper\tCtrl+Alt+Right"
            } else {
                "Next wallpaper"
            },
            Action::Next,
            playlist,
        );
        add(
            &mut items,
            if hotkeys {
                "Previous wallpaper\tCtrl+Alt+Left"
            } else {
                "Previous wallpaper"
            },
            Action::Previous,
            playlist,
        );
        sep(&mut items);
        add(&mut items, "Stop && restore", Action::Restore, true);
        add(&mut items, "Exit KRACK", Action::Exit, true);

        let mut bg_brush = HBRUSH::default();
        let mut menu_font = HFONT::default();
        let mut subclassed = false;
        const MENU_SUBCLASS_ID: usize = 0x4B52_4D4E;
        if styled {
            let pal = tray_menu_palette(self.menu_appearance);
            let dpi = unsafe { GetDpiForWindow(self.icon.hWnd) } as i32;
            let dpi = if dpi >= 96 { dpi } else { 96 };
            bg_brush = unsafe { CreateSolidBrush(COLORREF(pal.bg)) };
            if !bg_brush.0.is_null() {
                let mi = MENUINFO {
                    cbSize: std::mem::size_of::<MENUINFO>() as u32,
                    fMask: MIM_BACKGROUND | MIM_STYLE,
                    dwStyle: MNS_NOCHECK,
                    cyMax: 0,
                    hbrBack: bg_brush,
                    dwContextHelpID: 0,
                    dwMenuData: 0,
                };
                let _ = unsafe { SetMenuInfo(menu, &mi) };
            }
            menu_font = unsafe { create_menu_font(dpi) };
            ACTIVE_TRAY_MENU.with(|cell| {
                *cell.borrow_mut() = Some(ActiveOwnerDrawMenu {
                    items,
                    palette: pal,
                    dpi,
                    font: menu_font.0 as isize,
                });
            });
            subclassed = unsafe {
                SetWindowSubclass(self.icon.hWnd, Some(tray_menu_subclass_proc), MENU_SUBCLASS_ID, 0)
            }
            .as_bool();
        }

        let mut point = windows::Win32::Foundation::POINT::default();
        let _ = unsafe { GetCursorPos(&mut point) };
        unsafe {
            let _ = SetForegroundWindow(self.icon.hWnd);
        }
        let command = unsafe {
            TrackPopupMenuEx(
                menu,
                0x0100 | 0x0080 | 0x0002, // TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON
                point.x,
                point.y,
                self.icon.hWnd,
                None,
            )
        };
        unsafe {
            let _ = PostMessageW(Some(self.icon.hWnd), WM_NULL, WPARAM(0), LPARAM(0));
            if subclassed {
                let _ = RemoveWindowSubclass(
                    self.icon.hWnd,
                    Some(tray_menu_subclass_proc),
                    MENU_SUBCLASS_ID,
                );
            }
            if styled {
                ACTIVE_TRAY_MENU.with(|cell| {
                    *cell.borrow_mut() = None;
                });
            }
            if !menu_font.0.is_null() {
                let _ = DeleteObject(HGDIOBJ(menu_font.0));
            }
            let _ = DestroyMenu(menu);
            if !bg_brush.0.is_null() {
                let _ = DeleteObject(HGDIOBJ(bg_brush.0));
            }
        }
        command.0 as u32
    }

    pub fn registered(&self) -> bool {
        self.registered || self.attach_ok.load(Ordering::Acquire)
    }

    pub fn registrations(&self) -> u32 {
        self.registrations
    }

    pub fn window(&self) -> HWND {
        self.icon.hWnd
    }

    pub fn instance(&self) -> Option<HINSTANCE> {
        self.instance
    }
}

impl Drop for RuntimeTray {
    fn drop(&mut self) {
        self.remove();
    }
}

pub fn is_open_event(lparam: LPARAM) -> bool {
    let event = (lparam.0 as u32) & 0xFFFF;
    // Under NOTIFYICON_VERSION_4, Windows sends NIN_SELECT alongside WM_LBUTTONUP;
    // handling both would double-open the control window.
    event == NIN_SELECT
        || event == 1025 // NIN_KEYSELECT
        || event == windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDBLCLK
}

pub fn is_menu_event(lparam: LPARAM) -> bool {
    let event = (lparam.0 as u32) & 0xFFFF;
    // Under NOTIFYICON_VERSION_4, Windows sends WM_CONTEXTMENU after WM_RBUTTONUP.
    event == windows::Win32::UI::WindowsAndMessaging::WM_CONTEXTMENU
}

pub fn is_balloon_click_event(lparam: LPARAM) -> bool {
    let event = (lparam.0 as u32) & 0xFFFF;
    event == 1029 // NIN_BALLOONUSERCLICK
}

pub(crate) fn format_update_balloon(notes: &str, details: &[String]) -> String {
    const MAX_LEN: usize = 248;
    const FOOTER: &str = "\nClick to see changes & update.";
    let lead = notes.trim();
    if lead.is_empty() && details.is_empty() {
        return "Click to see what's new & update.".to_string();
    }
    let mut body = String::new();
    if !lead.is_empty() {
        body.push_str(lead);
    }
    for item in details.iter().take(2) {
        let item = item.trim();
        if item.is_empty() || item.eq_ignore_ascii_case(lead) {
            continue;
        }
        let line = if body.is_empty() {
            format!("• {item}")
        } else {
            format!("\n• {item}")
        };
        if body.encode_utf16().count() + line.encode_utf16().count() + FOOTER.len() <= MAX_LEN {
            body.push_str(&line);
        }
    }
    if body.encode_utf16().count() + FOOTER.len() <= MAX_LEN {
        body.push_str(FOOTER);
        return body;
    }
    let max_lead = MAX_LEN.saturating_sub(FOOTER.len() + 3);
    let mut clipped: String = lead.chars().take(max_lead).collect();
    if let Some(sp) = clipped.rfind(' ') {
        if sp >= max_lead / 2 {
            clipped.truncate(sp);
        }
    }
    format!(
        "{}...{FOOTER}",
        clipped.trim_end_matches([' ', '.', ',', ';', ':'])
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_update_balloon_stays_bounded_and_includes_highlights() {
        let msg = format_update_balloon(
            "Major performance & visual upgrade!",
            &[
                "Adaptive Engine reduces CPU on older devices".into(),
                "Smooth GPU Crossfade & 31 Widgets".into(),
            ],
        );
        assert!(msg.encode_utf16().count() <= 255);
        assert!(msg.contains("Adaptive Engine"));
        assert!(msg.contains("Click to see changes & update."));
    }

    #[test]
    fn format_update_balloon_v302_fits_budget_and_mentions_both_fixes() {
        let msg = format_update_balloon(
            "Bug-Fix Update: Live Video Playback & Windows 10 Taskbar Fixes",
            &[
                "Fixed live video & image startup when static wallpaper fails (#16).".into(),
                "Fixed black Windows 10 taskbar; all glass styles now work (#19).".into(),
                "Stored posters locally in AppData to avoid OneDrive & Spotlight blocks.".into(),
            ],
        );
        assert!(
            msg.encode_utf16().count() <= 248,
            "balloon too long: {} units\n{msg}",
            msg.encode_utf16().count()
        );
        assert!(msg.contains("#16"));
        assert!(msg.contains("#19"));
        assert!(msg.contains("Click to see changes & update."));
    }

    #[test]
    fn format_update_balloon_v303_fits_budget_and_mentions_update_link_fix() {
        let msg = format_update_balloon(
            "Bug-Fix Update: Update Link Fix, Live Video & Windows 10 Taskbar",
            &[
                "Fixed Update button opening raw GitHub API JSON instead of release page.".into(),
                "Auto-heals cached update links so tray and Studio open GitHub Releases.".into(),
            ],
        );
        assert!(
            msg.encode_utf16().count() <= 248,
            "balloon too long: {} units\n{msg}",
            msg.encode_utf16().count()
        );
        assert!(msg.contains("raw GitHub API JSON"));
        assert!(msg.contains("Click to see changes & update."));
    }

    #[test]
    fn format_update_balloon_v304_fits_budget_and_mentions_key_fixes() {
        let msg = format_update_balloon(
            "Bug-Fix Update: GPU Crash Guard, Start Menu, Taskbar & Update Fixes",
            &[
                "Added GPU driver crash guard with persisted Safe GPU Mode (#31).".into(),
                "Fixed white rectangle artifact on Windows 11 transparent taskbar (#20).".into(),
                "Fixed Start Menu shrinking after closing Phone Link companion (#28).".into(),
                "Fixed Update button & seamless in-place upgrades without uninstall (#27).".into(),
            ],
        );
        assert!(
            msg.encode_utf16().count() <= 248,
            "balloon too long: {} units\n{msg}",
            msg.encode_utf16().count()
        );
        assert!(msg.contains("#31"));
        assert!(msg.contains("#20"));
        assert!(msg.contains("Click to see changes & update."));
    }

    #[test]
    fn format_update_balloon_v403_fits_budget_and_mentions_key_fixes() {
        let msg = format_update_balloon(
            "Fast Boot, Dynamic Island Brightness Sync, Taskbar Attach & Start Menu Fixes!",
            &[
                "Win11 Taskbar Attach Fix (#45): Removed false Windhawk pause; scans all XAML slots & falls back.".into(),
                "Faster Boot & Instant Island: Non-blocking tray + ACL fix cut boot to ~0.6s; Island starts right away.".into(),
                "Dynamic Island Brightness Sync: Real-time Windows/Fn-key sync, live OSD & 0-100% slider control.".into(),
                "Unified Taskbar & Start (v34/v29): Fixed pill anchoring, missing power buttons & height clipping.".into(),
                "Lock Screen Live Standby: Fixed HUD bleed over live lock screen & clarified Win+L vs Ctrl+Alt+L.".into(),
                "Script-Free Packaging: Zero .cmd/.ps1 scripts with verified Setup & native --uninstall.".into(),
            ],
        );
        assert!(
            msg.encode_utf16().count() <= 248,
            "balloon too long: {} units\n{msg}",
            msg.encode_utf16().count()
        );
        assert!(msg.contains("#45"));
        assert!(msg.contains("Brightness Sync"));
        assert!(msg.contains("Click to see changes & update."));
    }

    #[test]
    fn format_update_balloon_v410_fits_budget_and_mentions_key_features() {
        let msg = format_update_balloon(
            "Liquid Glass File Explorer & Panels, 70x Lower Idle CPU, Reworked Taskbar & Instant Boot!",
            &[
                "Liquid Glass File Explorer: Seamless frosted titlebar, adjustable blur, segmented drives & icon pills.".into(),
                "Liquid Glass Panels: Pure Liquid Glass Notification Center & Quick Settings with real 0-40px blur.".into(),
                "70x Lower Idle CPU & 21 MB RAM: Tightened Island redraws, PLM standby & 8.6x faster shell startup.".into(),
                "Reworked Taskbar Glass (v43): True concave Notch, frosted Tiles, zero-jitter SmoothIslands & dark ink.".into(),
                "Instant Boot & Low-End Ready: Locked curated defaults, hidden lock-svc launch & legacy PC support.".into(),
                "Studio Polish: Real vector social icons, Explorer & Panels tabs, overflow fix & deduped library.".into(),
            ],
        );
        assert!(
            msg.encode_utf16().count() <= 248,
            "balloon too long: {} units\n{msg}",
            msg.encode_utf16().count()
        );
        assert!(msg.contains("Liquid Glass"));
        assert!(msg.contains("70x") || msg.contains("File Explorer"));
        assert!(msg.contains("Click to see changes & update."));
    }

    #[test]
    fn format_update_balloon_v411_fits_budget_and_mentions_key_fixes() {
        let msg = format_update_balloon(
            "Startup Fix, Redesigned Island Hub, Auto-Snap Widgets, Mond Clock & CI Builds!",
            &[
                "Startup Fix (#80): Priority-7 retry, HKCU Run fallback & graceful Setup on access denied.".into(),
                "Redesigned Island Hub (#81): Labeled full-width pill tab bar & Focus timer tab toggle.".into(),
                "Widget Auto-Snap (#79): Per-widget X/Y start, center & end snap with live guide lines.".into(),
                "Mond Rainmeter Clock (#77): #73 Anurati-style geometric vector clock with 12h/24h mode.".into(),
                "CI-Built Releases (#78): Packages built by public GitHub Actions with SHA-256 CI logs.".into(),
                "Clean Repo & Polish: Removed Telegram links, fixed main CI & idempotent Setup ACLs.".into(),
            ],
        );
        assert!(
            msg.encode_utf16().count() <= 248,
            "balloon too long: {} units\n{msg}",
            msg.encode_utf16().count()
        );
        assert!(msg.contains("#80") || msg.contains("Island Hub"));
        assert!(msg.contains("Click to see changes & update."));
    }

    #[test]
    fn version4_tray_events_do_not_double_fire() {
        assert!(!is_open_event(LPARAM(
            windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP as isize
        )));
        assert!(is_open_event(LPARAM(NIN_SELECT as isize)));
        assert!(!is_menu_event(LPARAM(
            windows::Win32::UI::WindowsAndMessaging::WM_RBUTTONUP as isize
        )));
        assert!(is_menu_event(LPARAM(
            windows::Win32::UI::WindowsAndMessaging::WM_CONTEXTMENU as isize
        )));
    }

    #[test]
    fn poll_async_attach_promotes_registered_and_count() {
        let mut tray = RuntimeTray::new();
        assert!(!tray.registered());
        assert_eq!(tray.registrations(), 0);
        assert!(!tray.poll_async_attach());

        tray.attach_ok.store(true, Ordering::Release);
        tray.attach_done.store(true, Ordering::Release);
        assert!(tray.registered());
        assert!(tray.poll_async_attach());
        assert_eq!(tray.registrations(), 1);
        assert!(!tray.poll_async_attach());
        assert_eq!(tray.registrations(), 1);

        tray.remove();
        assert!(!tray.registered());
        assert!(!tray.attach_ok.load(Ordering::Acquire));
        assert!(!tray.attach_done.load(Ordering::Acquire));
    }

    #[test]
    fn tray_menu_palette_tracks_dark_white_and_obsidian() {
        let dark_glass = tray_menu_palette(TrayMenuAppearance {
            styled: true,
            dark: true,
            obsidian: false,
            clear: false,
        });
        let dark_obs = tray_menu_palette(TrayMenuAppearance {
            styled: true,
            dark: true,
            obsidian: true,
            clear: false,
        });
        let dark_clear = tray_menu_palette(TrayMenuAppearance {
            styled: true,
            dark: true,
            obsidian: false,
            clear: true,
        });
        let light = tray_menu_palette(TrayMenuAppearance {
            styled: true,
            dark: false,
            obsidian: false,
            clear: false,
        });
        assert_ne!(dark_glass.bg, dark_obs.bg);
        assert_ne!(dark_glass.bg, dark_clear.bg);
        assert_ne!(dark_glass.bg, light.bg);
        assert_ne!(dark_glass.text, light.text);
        assert_ne!(dark_glass.hover_bg, dark_glass.bg);
    }
}
