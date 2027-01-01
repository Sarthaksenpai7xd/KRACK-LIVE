//! Desktop layered-window manager (`DesktopWidgetsController`) hosting the curated KRACK widgets:
//! - Software Direct2D layered windows (`WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`)
//! - Strict `Lock in Place` (`WS_EX_TRANSPARENT` click-through on non-interactive widgets)
//! - Smooth drag-to-move when unlocked + monitor work-area clamping + coordinate persistence
//! - Desktop Z-order (`above Progman/SHELLDLL_DefView, below normal app windows`, visible on `Win+D`)
//! - Adaptive per-widget refresh deadlines (`0%` CPU on hidden/fullscreen/idle)

use crate::dpi::dpi_for_window;
use crate::imaging::save_png_from_bgra;
use crate::strings::to_wide;
use crate::taskbar::monitor_has_fullscreen;
use crate::telemetry::SystemTelemetry;
use crate::widget_providers::{
    scan_fixed_drives, system_uptime_secs, DriveUsage, HardwareSpecs, MediaAction,
    MediaSessionInfo, MediaSessionWorker, NetFeedWorker, PingWorker, SparklineHistory,
    WeatherData, WorkerConsumer,
};
use crate::widget_providers_v4::{
    CpuCoreGridProvider, ExtendedNetWorker, ProcessEntry, ProcessMonitor,
};
use crate::widget_render::{
    base_widget_dimensions, render_widget, HitZone, PremulWidgetCanvas, WidgetAction, WidgetDib,
    WidgetRenderData,
};
use krack_core::telemetry::TelemetrySample;
use krack_core::widgets::{
    compute_widget_auto_snap, find_catalog, step_widget_scale_pct, SnapGuideLine, SnapRect,
    WeatherGlyphKind, WidgetInstance, WidgetsSettings, WIDGET_CATALOG,
};
use krack_core::{Json, Result};
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, HMONITOR,
    MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
    VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, FindWindowExW, FindWindowW, GetClassNameW,
    GetCursorPos,
    GetTopWindow, GetWindow, GetWindowLongPtrW, GetWindowRect, IsWindow, IsWindowVisible,
    LoadCursorW, PostMessageW, RegisterClassExW, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, UpdateLayeredWindow, CS_DBLCLKS, GWLP_USERDATA, GWL_EXSTYLE,
    GW_HWNDNEXT, HWND_TOP, IDC_ARROW, MA_NOACTIVATE, SWP_NOACTIVATE, SWP_NOSIZE,
    SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, ULW_ALPHA, WM_CAPTURECHANGED,
    WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE,
    WM_MOUSEMOVE, WM_NCCREATE, WM_NCDESTROY, WM_SETCURSOR, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WIDGET_WINDOW_CLASS: &str = "KRACKDesktopWidget";
const SNAP_GUIDE_CLASS: &str = "KRACKWidgetSnapGuide";
const BASE_EX_STYLE: u32 = WS_EX_LAYERED.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0;

#[derive(Default)]
struct SnapGuideOverlay {
    hwnd: HWND,
    dib: Option<WidgetDib>,
    visible: bool,
    last_bounds: (i32, i32, i32, i32),
}

impl SnapGuideOverlay {
    fn ensure_window(&mut self) -> bool {
        if !self.hwnd.0.is_null() && unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            return true;
        }
        static REG: OnceLock<bool> = OnceLock::new();
        let hinst = unsafe { GetModuleHandleW(None) }
            .map(|h| HINSTANCE(h.0))
            .unwrap_or_default();
        let cls_w = to_wide(SNAP_GUIDE_CLASS);
        let registered = *REG.get_or_init(|| {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                hInstance: hinst,
                lpfnWndProc: Some(snap_guide_wnd_proc),
                lpszClassName: PCWSTR(cls_w.as_ptr()),
                ..Default::default()
            };
            unsafe { RegisterClassExW(&wc) != 0 }
        });
        if !registered {
            return false;
        }
        let ex = WS_EX_LAYERED.0
            | WS_EX_TRANSPARENT.0
            | WS_EX_TOOLWINDOW.0
            | WS_EX_NOACTIVATE.0
            | WS_EX_TOPMOST.0;
        let Ok(hwnd) = (unsafe {
            CreateWindowExW(
                windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(ex),
                PCWSTR(cls_w.as_ptr()),
                PCWSTR::null(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(hinst),
                None,
            )
        }) else {
            return false;
        };
        self.hwnd = hwnd;
        self.visible = false;
        true
    }

    fn show_guides(&mut self, guides: &[SnapGuideLine], work_area: SnapRect) {
        if guides.is_empty() || work_area.w <= 0 || work_area.h <= 0 {
            self.hide_and_release();
            return;
        }
        if !self.ensure_window() {
            return;
        }
        let bounds = (work_area.x, work_area.y, work_area.w, work_area.h);
        if self.last_bounds != bounds || self.dib.is_none() {
            self.dib = WidgetDib::new(work_area.w, work_area.h);
            self.last_bounds = bounds;
        }
        let Some(dib) = self.dib.as_mut() else {
            return;
        };
        dib.clear_transparent();
        let w = dib.width as usize;
        let h = dib.height as usize;
        let px = dib.bytes_mut();
        let put = |buf: &mut [u8], lx: i32, ly: i32, alpha: u8| {
            if lx >= 0 && ly >= 0 && (lx as usize) < w && (ly as usize) < h {
                let off = ((ly as usize) * w + (lx as usize)) * 4;
                if buf[off + 3] < alpha {
                    let v = alpha;
                    buf[off] = v;
                    buf[off + 1] = v;
                    buf[off + 2] = v;
                    buf[off + 3] = alpha;
                }
            }
        };
        let put_shadow = |buf: &mut [u8], lx: i32, ly: i32| {
            if lx >= 0 && ly >= 0 && (lx as usize) < w && (ly as usize) < h {
                let off = ((ly as usize) * w + (lx as usize)) * 4;
                if buf[off + 3] < 110 {
                    buf[off] = 0;
                    buf[off + 1] = 0;
                    buf[off + 2] = 0;
                    buf[off + 3] = 110;
                }
            }
        };
        for g in guides {
            if g.axis_x {
                let lx = g.pos - work_area.x;
                let y0 = (g.span_start - work_area.y).max(0);
                let y1 = (g.span_end - work_area.y).min(work_area.h - 1);
                for ly in y0..=y1 {
                    if ((ly - y0) % 11) < 6 {
                        put_shadow(px, lx - 1, ly);
                        put_shadow(px, lx + 1, ly);
                        put(px, lx, ly, 232);
                    }
                }
            } else {
                let ly = g.pos - work_area.y;
                let x0 = (g.span_start - work_area.x).max(0);
                let x1 = (g.span_end - work_area.x).min(work_area.w - 1);
                for lx in x0..=x1 {
                    if ((lx - x0) % 11) < 6 {
                        put_shadow(px, lx, ly - 1);
                        put_shadow(px, lx, ly + 1);
                        put(px, lx, ly, 232);
                    }
                }
            }
        }
        let src_pt = POINT { x: 0, y: 0 };
        let dst_pt = POINT {
            x: work_area.x,
            y: work_area.y,
        };
        let sz = SIZE {
            cx: work_area.w,
            cy: work_area.h,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = unsafe {
            UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&dst_pt),
                Some(&sz),
                Some(dib.dc),
                Some(&src_pt),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        };
        if !self.visible {
            unsafe {
                let _ = SetWindowPos(
                    self.hwnd,
                    Some(windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST),
                    work_area.x,
                    work_area.y,
                    work_area.w,
                    work_area.h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
            self.visible = true;
        }
    }

    fn hide_and_release(&mut self) {
        if self.visible && !self.hwnd.0.is_null() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.visible = false;
        }
        self.dib = None;
        self.last_bounds = (0, 0, 0, 0);
    }
}

impl Drop for SnapGuideOverlay {
    fn drop(&mut self) {
        self.hide_and_release();
        if !self.hwnd.0.is_null() {
            unsafe {
                let _ = DestroyWindow(self.hwnd);
            }
            self.hwnd = HWND::default();
        }
    }
}

unsafe extern "system" fn snap_guide_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

#[derive(Clone, Debug)]
enum WidgetWinInput {
    MouseMove { uid: String, x_px: i32, y_px: i32 },
    MouseLeave { uid: String },
    LeftDown { uid: String, x_px: i32, y_px: i32 },
    LeftUp { uid: String, x_px: i32, y_px: i32 },
    MouseWheel { uid: String, delta: i32, fine: bool },
    CaptureChanged { uid: String },
}

struct SharedEventSink {
    notify_hwnd: isize,
    notify_msg: u32,
    events: VecDeque<WidgetWinInput>,
}

struct WindowAtomPayload {
    uid: String,
    locked: AtomicBool,
    interactive: AtomicBool,
    hud_active: AtomicBool,
    dragging_now: AtomicBool,
    last_move_packed: AtomicU64,
    sink: Arc<Mutex<SharedEventSink>>,
}

struct WidgetWindow {
    hwnd: HWND,
    payload: *mut WindowAtomPayload,
    dib: Option<WidgetDib>,
    hits: Vec<HitZone>,
    last_sig: u64,
    last_render_at: Option<Instant>,
    visible: bool,
    last_px_rect: (i32, i32, i32, i32),
    last_dib_size: (i32, i32),
    current_dpi: u32,
    current_scale_pct: u16,
    saved_scale_seen: u16,
    preview_scale_pct: Option<u16>,
    scale_hud_active: bool,

    hover_pt: Option<(f32, f32)>,
    hovered: bool,
    drag_start: Option<DragState>,
}

#[derive(Clone, Copy)]
struct DragState {
    start_cursor_x: i32,
    start_cursor_y: i32,
    start_win_x: i32,
    start_win_y: i32,
    dragging: bool,
}

impl WidgetWindow {
    fn destroy_win(&mut self) {
        if !self.hwnd.0.is_null() {
            unsafe {
                let _ = DestroyWindow(self.hwnd);
            }
            self.hwnd = HWND::default();
        }
        if !self.payload.is_null() {
            unsafe {
                let _ = Box::from_raw(self.payload);
            }
            self.payload = std::ptr::null_mut();
        }
        self.dib = None;
        self.last_dib_size = (0, 0);
        self.visible = false;
    }
}

impl Drop for WidgetWindow {
    fn drop(&mut self) {
        self.destroy_win();
    }
}

pub struct DesktopWidgetsController {
    windows: HashMap<String, WidgetWindow>,
    snap_overlay: SnapGuideOverlay,
    sink: Arc<Mutex<SharedEventSink>>,
    canvas: PremulWidgetCanvas,

    sparkline: SparklineHistory,
    net_feed: NetFeedWorker,
    ping_worker: PingWorker,
    media_worker: MediaSessionWorker,

    hw_specs: Option<HardwareSpecs>,
    last_sample: TelemetrySample,
    last_sample_at: Option<Instant>,
    drives_cache: Vec<DriveUsage>,
    drives_at: Option<Instant>,

    pending_positions: HashMap<String, (i32, i32)>,
    pending_params: HashMap<String, String>,
    pending_scales: HashMap<String, u16>,
    pending_locks: HashMap<String, bool>,
    last_enabled: bool,
    wallpaper_is_light: bool,
    visible_count: u32,
    redraw_count: u64,
    last_fg_desktop: bool,
    last_insert_after: isize,
    force_z_refresh: bool,
    last_sync_at: Option<Instant>,
    last_sync_hm: Option<(u16, u16)>,
    retry_render_at: Option<Instant>,

    v4_ext_net: ExtendedNetWorker,
    v4_proc_mon: ProcessMonitor,
    v4_cpu_cores: CpuCoreGridProvider,
}

impl Default for DesktopWidgetsController {
    fn default() -> Self {
        Self::new()
    }
}

impl DesktopWidgetsController {
    pub fn new() -> Self {
        Self::with_shared_workers(MediaSessionWorker::new(), NetFeedWorker::new())
    }

    pub fn with_shared_workers(
        media_worker: MediaSessionWorker,
        net_feed: NetFeedWorker,
    ) -> Self {
        Self {
            windows: HashMap::new(),
            snap_overlay: SnapGuideOverlay::default(),
            sink: Arc::new(Mutex::new(SharedEventSink {
                notify_hwnd: 0,
                notify_msg: 0,
                events: VecDeque::with_capacity(64),
            })),
            canvas: PremulWidgetCanvas::new(),
            sparkline: SparklineHistory::default(),
            net_feed,
            ping_worker: PingWorker::new(),
            media_worker,
            hw_specs: None,
            last_sample: TelemetrySample::default(),
            last_sample_at: None,
            drives_cache: Vec::new(),
            drives_at: None,
            pending_positions: HashMap::new(),
            pending_params: HashMap::new(),
            pending_scales: HashMap::new(),
            pending_locks: HashMap::new(),
            last_enabled: false,
            wallpaper_is_light: false,
            visible_count: 0,
            redraw_count: 0,
            last_fg_desktop: false,
            last_insert_after: 0,
            force_z_refresh: false,
            last_sync_at: None,
            last_sync_hm: None,
            retry_render_at: None,
            v4_ext_net: ExtendedNetWorker::new(),
            v4_proc_mon: ProcessMonitor::default(),
            v4_cpu_cores: CpuCoreGridProvider::default(),
        }
    }

    pub fn set_notify_target(&self, hwnd: HWND, msg: u32) {
        let mut s = self.sink.lock().unwrap();
        s.notify_hwnd = hwnd.0 as isize;
        s.notify_msg = msg;
    }

    pub fn invalidate_hardware_caches(&mut self) {
        self.drives_at = None;
        self.hw_specs = None;
        self.last_sample_at = None;
    }

    pub fn on_system_brightness_changed(&mut self, _pct: u8) {
        self.last_sync_at = None;
    }

    pub fn take_updates(&mut self, settings: &mut WidgetsSettings) -> bool {
        if self.pending_positions.is_empty()
            && self.pending_params.is_empty()
            && self.pending_scales.is_empty()
            && self.pending_locks.is_empty()
        {
            return false;
        }
        let mut changed = false;
        for w in &mut settings.widgets {
            if let Some(&(nx, ny)) = self.pending_positions.get(&w.uid) {
                if w.x != nx || w.y != ny {
                    w.x = nx;
                    w.y = ny;
                    changed = true;
                }
            }
            if let Some(np) = self.pending_params.get(&w.uid) {
                if &w.param != np {
                    w.param = np.clone();
                    changed = true;
                }
            }
            if let Some(&ns) = self.pending_scales.get(&w.uid) {
                let clamped = ns.clamp(70, 180);
                if w.scale_pct != clamped {
                    w.scale_pct = clamped;
                    changed = true;
                }
            }
            if let Some(&locked) = self.pending_locks.get(&w.uid) {
                if w.locked != locked {
                    w.locked = locked;
                    changed = true;
                }
            }
        }
        self.pending_positions.clear();
        self.pending_params.clear();
        self.pending_scales.clear();
        self.pending_locks.clear();
        changed
    }

    pub fn release_surface_caches(&mut self) {
        self.canvas.release_surface_caches();
        for win in self.windows.values_mut() {
            if win.last_render_at.is_some()
                && !win.hovered
                && win.drag_start.is_none_or(|d| !d.dragging)
            {
                win.dib = None;
            }
        }
    }

    pub fn on_session_locked(&mut self) {}

    pub fn restore(&mut self) {
        self.snap_overlay.hide_and_release();
        self.windows.clear();
        self.canvas.release_surface_caches();
        self.drives_cache.clear();
        self.drives_cache.shrink_to_fit();
        self.hw_specs = None;
        self.media_worker
            .set_enabled_for(WorkerConsumer::Widgets, false);
        self.ping_worker.configure(false, "1.1.1.1");
        self.net_feed
            .configure_for(WorkerConsumer::Widgets, false, "auto", false, "BTC,NVDA");
        self.v4_ext_net.configure(None, None, None);
        self.visible_count = 0;
        self.last_enabled = false;
        self.last_sync_at = None;
        self.last_sync_hm = None;
        self.retry_render_at = None;
    }

    pub fn set_wallpaper_is_light(&mut self, is_light: bool) {
        self.wallpaper_is_light = is_light;
    }

    pub fn status_json(&self) -> Json {
        let mut obj = Json::object();
        obj.set("enabled", self.last_enabled)
            .set("visible_count", f64::from(self.visible_count))
            .set("redraw_count", self.redraw_count as f64)
            .set("audio_reactive_active", false)
            .set("media_active", self.media_worker.info().active);
        obj
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sync(
        &mut self,
        settings: &WidgetsSettings,
        telemetry: &mut SystemTelemetry,
        session_blocked: bool,
        light_theme: bool,
        wallpaper_fps: f32,
        wallpaper_state: &str,
        fg_is_desktop: bool,
        active_poster: &str,
        force_redraw: bool,
    ) {
        let z_order_refresh = fg_is_desktop != self.last_fg_desktop;
        self.last_fg_desktop = fg_is_desktop;

        // First drain any user interactions queued by widget window procs
        self.drain_inputs(settings);

        if !settings.any_active() || session_blocked {
            self.restore();
            return;
        }
        self.last_enabled = true;
        let _ = (wallpaper_fps, wallpaper_state, active_poster);

        let active_kinds: HashSet<&str> = settings
            .widgets
            .iter()
            .filter(|w| w.enabled)
            .map(|w| w.kind.as_str())
            .collect();

        // Fullscreen gate check on primary monitor
        let own_pid = unsafe { GetCurrentProcessId() };
        let mon = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
        let is_fs = monitor_has_fullscreen(HWND::default(), mon, own_pid);
        if is_fs {
            for win in self.windows.values_mut() {
                if win.visible && !win.hwnd.0.is_null() {
                    unsafe {
                        let _ = ShowWindow(win.hwnd, SW_HIDE);
                    }
                    win.visible = false;
                    win.dib = None;
                    win.last_dib_size = (0, 0);
                }
            }
            self.visible_count = 0;
            self.canvas.release_surface_caches();
            self.last_sync_at = Some(Instant::now());
            return;
        }

        // Configure lazy background workers strictly for currently enabled widgets
        let need_ping = active_kinds.contains("net_speed_ping");
        let ping_host = settings
            .widgets
            .iter()
            .find(|w| w.enabled && w.kind == "net_speed_ping")
            .map(|w| w.param.as_str())
            .unwrap_or("1.1.1.1");
        self.ping_worker.configure(need_ping, ping_host);

        let need_media = settings
            .widgets
            .iter()
            .any(|w| w.enabled && (w.visibility == "music" || w.kind == "now_playing"));
        self.media_worker
            .set_enabled_for(WorkerConsumer::Widgets, need_media);

        let weather_cities: Vec<String> = settings
            .widgets
            .iter()
            .filter(|w| w.enabled && w.kind == "weather_card")
            .map(|w| {
                let c = w.param.trim();
                if c.is_empty() {
                    "auto".into()
                } else {
                    c.to_string()
                }
            })
            .collect();
        self.net_feed.configure_for_cities(
            WorkerConsumer::Widgets,
            &weather_cities,
            false,
            "",
        );

        if let Some(proc_w) = settings
            .widgets
            .iter()
            .find(|w| w.enabled && w.kind == "process_monitor")
        {
            let sort_ram = self
                .pending_params
                .get(&proc_w.uid)
                .map(String::as_str)
                .unwrap_or(&proc_w.param)
                .trim()
                .eq_ignore_ascii_case("ram");
            let _ = self.v4_proc_mon.sample(sort_ram);
        }
        if active_kinds.contains("cpu_core_grid") {
            let _ = self.v4_cpu_cores.sample();
        }
        let gh_user = settings
            .widgets
            .iter()
            .find(|w| w.enabled && w.kind == "github_heatmap")
            .map(|w| w.param.as_str());
        self.v4_ext_net.configure(None, gh_user, None);

        // Poll only the hardware sensors needed by active widgets (shared SystemTelemetry)
        let need_cpu = active_kinds
            .iter()
            .any(|k| matches!(*k, "sparkline_graph" | "stats_bars" | "cpu_core_grid"));
        let need_ghz = active_kinds
            .iter()
            .any(|k| matches!(*k, "stats_bars" | "hw_spec_card" | "cpu_core_grid"));
        let need_ram = active_kinds
            .iter()
            .any(|k| matches!(*k, "sparkline_graph" | "stats_bars"));
        let need_gpu = active_kinds
            .iter()
            .any(|k| matches!(*k, "sparkline_graph" | "stats_bars"));
        let need_net = active_kinds
            .iter()
            .any(|k| matches!(*k, "net_speed_ping" | "sparkline_graph" | "stats_bars"));
        let need_ssd = active_kinds.contains("stats_bars");

        if (need_cpu || need_ghz || need_ram || need_gpu || need_net || need_ssd)
            && self
                .last_sample_at
                .is_none_or(|t| t.elapsed() >= Duration::from_millis(450))
        {
            self.last_sample = telemetry.sample_mask(
                need_cpu, need_ghz, need_ram, need_gpu, false, need_net, need_ssd,
            );
            self.last_sample_at = Some(Instant::now());
            if active_kinds.contains("sparkline_graph") || active_kinds.contains("stats_bars") {
                self.sparkline.push(&self.last_sample);
            }
        }
        if (active_kinds.contains("stats_bars") || active_kinds.contains("storage_drives"))
            && self
                .drives_at
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(30))
        {
            self.drives_cache = scan_fixed_drives("");
            self.drives_at = Some(Instant::now());
        }

        // Remove disabled or deleted widget windows
        let keep_uids: HashSet<String> = settings
            .widgets
            .iter()
            .filter(|w| w.enabled)
            .map(|w| w.uid.clone())
            .collect();
        self.windows.retain(|uid, _| keep_uids.contains(uid));

        let lt = unsafe { GetLocalTime() };
        let st_utc = unsafe { GetSystemTime() };
        let uptime_secs = system_uptime_secs();
        let net_info = telemetry.net_adapter_info();
        let ping_ms = self.ping_worker.last_ms();
        let media_info = self.media_worker.info();
        let weather_sample = active_kinds
            .contains("weather_card")
            .then(|| self.net_feed.weather(
                settings
                    .widgets
                    .iter()
                    .find(|w| w.enabled && w.kind == "weather_card")
                    .map(|w| w.param.as_str())
                    .unwrap_or("auto"),
            ))
            .flatten();
        let need_battery_gate = settings
            .widgets
            .iter()
            .any(|w| w.enabled && w.visibility == "battery");
        let battery_discharging = if need_battery_gate {
            let pwr = crate::widget_providers::read_power_snapshot(false);
            pwr.has_battery && !pwr.ac_online
        } else {
            false
        };

        let github_cells = if active_kinds.contains("github_heatmap") {
            self.v4_ext_net.github_cells()
        } else {
            Vec::new()
        };

        let existing_hwnds: HashSet<isize> =
            self.windows.values().map(|w| w.hwnd.0 as isize).collect();
        let (insert_after, desktop_top) = desktop_insert_after(&existing_hwnds);
        let insert_after_raw = insert_after.0 as isize;
        let insert_after_changed = insert_after_raw != self.last_insert_after;
        self.last_insert_after = insert_after_raw;
        let force_z_refresh = std::mem::take(&mut self.force_z_refresh);
        let mut visible_now = 0u32;
        let mut any_render_failed = false;

        for inst in &settings.widgets {
            if !inst.enabled {
                continue;
            }
            let Some(entry) = find_catalog(&inst.kind) else {
                continue;
            };
            let cond_visible = match inst.visibility.as_str() {
                "music" => media_info.active && media_info.playing,
                "battery" => battery_discharging,
                _ => true,
            };
            if !cond_visible {
                if let Some(win) = self.windows.get_mut(&inst.uid) {
                    if win.visible && !win.hwnd.0.is_null() {
                        unsafe {
                            let _ = ShowWindow(win.hwnd, SW_HIDE);
                        }
                        win.visible = false;
                        win.dib = None;
                        win.last_dib_size = (0, 0);
                    }
                }
                continue;
            }
            let effective_locked = settings.global_locked || inst.locked;
            let eff_inst = if let Some(ov_param) = self.pending_params.get(&inst.uid) {
                let mut copy = inst.clone();
                copy.param = ov_param.clone();
                copy
            } else {
                inst.clone()
            };
            let (eff_x, eff_y) = self
                .pending_positions
                .get(&eff_inst.uid)
                .copied()
                .unwrap_or((eff_inst.x, eff_inst.y));

            if !self.windows.contains_key(&eff_inst.uid) {
                if desktop_owner_window().is_none() {
                    // Defer creating widget HWNDs until Progman exists so widgets are always
                    // owned by the desktop shell (preserves Win+D and prevents boot Z-order pops).
                    continue;
                }
                if let Some(win) = create_widget_window(
                    &eff_inst.uid,
                    effective_locked,
                    entry.interactive,
                    &self.sink,
                ) {
                    self.windows.insert(eff_inst.uid.clone(), win);
                } else {
                    continue;
                }
            }

            let Some(win) = self.windows.get_mut(&eff_inst.uid) else {
                continue;
            };

            if effective_locked {
                win.scale_hud_active = false;
                win.preview_scale_pct = None;
            } else if win.saved_scale_seen != eff_inst.scale_pct {
                win.saved_scale_seen = eff_inst.scale_pct;
                win.scale_hud_active = false;
                win.preview_scale_pct = None;
            }
            let effective_scale_pct = self
                .pending_scales
                .get(&eff_inst.uid)
                .copied()
                .or(win.preview_scale_pct)
                .unwrap_or(eff_inst.scale_pct)
                .clamp(70, 180);
            let mut eff_inst = eff_inst;
            eff_inst.scale_pct = effective_scale_pct;
            let hud_pct = if win.scale_hud_active && !effective_locked {
                Some(effective_scale_pct)
            } else {
                None
            };

            // Update atomic flags used inside wndproc
            if !win.payload.is_null() {
                unsafe {
                    (*win.payload).locked.store(effective_locked, Ordering::Release);
                    (*win.payload)
                        .interactive
                        .store(entry.interactive, Ordering::Release);
                    (*win.payload)
                        .hud_active
                        .store(hud_pct.is_some(), Ordering::Release);
                }
            }
            apply_window_ex_style(win.hwnd, effective_locked && !entry.interactive);

            let hw_ref = self.hw_specs.as_ref();
            let empty_hw = HardwareSpecs::default();
            let row_weather = if eff_inst.kind == "weather_card" {
                self.net_feed.weather(&eff_inst.param).or_else(|| weather_sample.clone())
            } else {
                None
            };

            let rdata = WidgetRenderData {
                year: i32::from(lt.wYear),
                month: u32::from(lt.wMonth),
                day: u32::from(lt.wDay),
                dow: u32::from(lt.wDayOfWeek),
                hour24: u32::from(lt.wHour),
                minute: u32::from(lt.wMinute),
                second: u32::from(lt.wSecond),
                utc_hour: u32::from(st_utc.wHour),
                utc_minute: u32::from(st_utc.wMinute),
                sample: &self.last_sample,
                sparkline: &self.sparkline,
                hw_specs: hw_ref.unwrap_or(&empty_hw),
                uptime_secs,
                net_info: &net_info,
                ping_ms,
                drives: &self.drives_cache,
                media: (eff_inst.kind == "now_playing").then_some(&media_info),
                weather: row_weather.as_ref(),
                light_theme,
                wallpaper_is_light: self.wallpaper_is_light,
                is_hovered: win.hovered,
                is_dragging: win.drag_start.is_some_and(|d| d.dragging),
                effective_locked,
                hover_pt: win.hover_pt,
                processes: &self.v4_proc_mon.entries,
                github_cells: &github_cells,
                cpu_cores: &self.v4_cpu_cores.cores_pct,
                scale_hud_pct: hud_pct,
            };

            let dpi = dpi_for_window(win.hwnd);
            win.current_dpi = dpi;
            win.current_scale_pct = eff_inst.scale_pct;
            let dpi_scale = dpi as f32 / 96.0;
            let user_scale = f32::from(eff_inst.scale_pct.clamp(70, 180)) / 100.0;
            let total_scale = dpi_scale * user_scale;
            let (base_w, base_h) = base_widget_dimensions(&eff_inst, &rdata);
            let w_px = (base_w * total_scale).round().max(32.0) as i32;
            let h_px = (base_h * total_scale).round().max(24.0) as i32;

            let (mut x_px, mut y_px) = if win.drag_start.is_some_and(|d| d.dragging) {
                let mut rc = RECT::default();
                let _ = unsafe { GetWindowRect(win.hwnd, &mut rc) };
                (rc.left, rc.top)
            } else {
                (
                    (eff_x as f32 * dpi_scale).round() as i32,
                    (eff_y as f32 * dpi_scale).round() as i32,
                )
            };
            let clamped = clamp_to_monitor_work_area(x_px, y_px, w_px, h_px);
            x_px = clamped.0;
            y_px = clamped.1;

            let sig = compute_widget_sig(
                &eff_inst,
                entry.interactive,
                &rdata,
                w_px,
                h_px,
                dpi,
                self.ping_worker.generation(),
            );

            let size_changed = win.last_dib_size != (w_px, h_px);
            let need_redraw = force_redraw || size_changed || !win.visible || sig != win.last_sig;

            if need_redraw {
                if size_changed || win.dib.is_none() {
                    win.dib = WidgetDib::new(w_px, h_px);
                    win.last_dib_size = if win.dib.is_some() {
                        (w_px, h_px)
                    } else {
                        (0, 0)
                    };
                }
                if let Some(dib) = &win.dib {
                    if self.canvas.begin(dib, total_scale) {
                        win.hits = render_widget(&mut self.canvas, &eff_inst, base_w, base_h, &rdata);
                        self.canvas.end();

                        let src_pt = POINT { x: 0, y: 0 };
                        let dst_pt = POINT { x: x_px, y: y_px };
                        let sz = SIZE {
                            cx: w_px,
                            cy: h_px,
                        };
                        let blend = BLENDFUNCTION {
                            BlendOp: AC_SRC_OVER as u8,
                            BlendFlags: 0,
                            SourceConstantAlpha: 255,
                            AlphaFormat: AC_SRC_ALPHA as u8,
                        };
                        let ok = unsafe {
                            UpdateLayeredWindow(
                                win.hwnd,
                                None,
                                Some(&dst_pt),
                                Some(&sz),
                                Some(dib.dc),
                                Some(&src_pt),
                                COLORREF(0),
                                Some(&blend),
                                ULW_ALPHA,
                            )
                        }
                        .is_ok();
                        if ok {
                            win.last_sig = sig;
                            win.last_render_at = Some(Instant::now());
                            self.redraw_count = self.redraw_count.wrapping_add(1);
                        } else {
                            any_render_failed = true;
                        }
                    } else {
                        any_render_failed = true;
                    }
                } else {
                    any_render_failed = true;
                }
            }

            let px_rect = (x_px, y_px, w_px, h_px);
            let behind_desktop = desktop_top.is_some_and(|dt| is_window_behind_target(win.hwnd, dt));
            let need_z_or_pos = !win.visible
                || z_order_refresh
                || force_z_refresh
                || insert_after_changed
                || behind_desktop
                || win.last_px_rect != px_rect;
            if need_z_or_pos {
                unsafe {
                    let _ = SetWindowPos(
                        win.hwnd,
                        Some(insert_after),
                        x_px,
                        y_px,
                        w_px,
                        h_px,
                        SWP_NOACTIVATE | if !win.visible { SWP_SHOWWINDOW } else { Default::default() },
                    );
                }
                win.visible = true;
                win.last_px_rect = px_rect;
            }
            visible_now += 1;
        }

        // Release large backing DIB RAM on settled widgets (keep small <256 KB DIBs for
        // minute-aligned clocks so they don't fault a fresh CreateDIBSection every 60 seconds).
        for win in self.windows.values_mut() {
            let (dw, dh) = win.last_dib_size;
            let dib_bytes = (dw.max(0) as u64) * (dh.max(0) as u64) * 4;
            if dib_bytes >= 256 * 1024
                && win.visible
                && !win.hovered
                && win.drag_start.is_none_or(|d| !d.dragging)
                && win
                    .last_render_at
                    .is_some_and(|t| t.elapsed() >= Duration::from_secs(15))
            {
                win.dib = None;
            }
        }

        self.visible_count = visible_now;
        self.last_sync_at = Some(Instant::now());
        if any_render_failed {
            self.retry_render_at = Some(Instant::now() + Duration::from_millis(250));
        } else {
            self.retry_render_at = None;
            self.last_sync_hm = Some((lt.wHour, lt.wMinute));
        }
    }

    pub fn next_deadline(&self, settings: &WidgetsSettings, session_blocked: bool) -> Option<Instant> {
        if !settings.any_active() || session_blocked {
            return None;
        }
        let Some(base) = self.last_sync_at else {
            return Some(Instant::now());
        };
        if self.visible_count == 0 {
            return Some(base + Duration::from_millis(3000));
        }

        let mut min_periodic_ms: Option<u64> = None;
        let mut push_ms = |ms: u64| {
            min_periodic_ms = Some(min_periodic_ms.map_or(ms, |cur| cur.min(ms)));
        };
        let mut has_minute_aligned = false;

        for w in &settings.widgets {
            if !w.enabled {
                continue;
            }
            match w.kind.as_str() {
                "sparkline_graph" | "net_speed_ping" | "stats_bars" | "cpu_core_grid" => {
                    push_ms(1000);
                }
                "now_playing" if self.media_worker.info().playing => {
                    push_ms(1000);
                }
                "process_monitor" => {
                    push_ms(2000);
                }
                "weather_card" | "storage_drives" => {
                    push_ms(30_000);
                }
                _ => {
                    has_minute_aligned = true;
                }
            }
        }

        let mut out = min_periodic_ms.map(|ms| base + Duration::from_millis(ms));
        if let Some(retry_at) = self.retry_render_at {
            out = Some(out.map_or(retry_at, |cur| cur.min(retry_at)));
        }
        if has_minute_aligned {
            let lt = unsafe { GetLocalTime() };
            if self.last_sync_hm != Some((lt.wHour, lt.wMinute)) {
                return Some(Instant::now());
            }
            let secs_left = (60u64).saturating_sub(u64::from(lt.wSecond)).max(1);
            let minute_due = Instant::now() + Duration::from_millis(secs_left * 1000 + 50);
            out = Some(out.map_or(minute_due, |cur| cur.min(minute_due)));
        }
        out
    }

    fn drain_inputs(&mut self, settings: &WidgetsSettings) {
        let events: Vec<WidgetWinInput> = {
            let mut s = self.sink.lock().unwrap();
            s.events.drain(..).collect()
        };
        for ev in events {
            match ev {
                WidgetWinInput::MouseMove { uid, x_px, y_px } => {
                    self.handle_mouse_move(settings, &uid, x_px, y_px);
                }
                WidgetWinInput::MouseLeave { uid } => {
                    if let Some(win) = self.windows.get_mut(&uid) {
                        win.hovered = false;
                        win.hover_pt = None;
                    }
                }
                WidgetWinInput::LeftDown { uid, x_px, y_px } => {
                    let inst = settings.widgets.iter().find(|w| w.uid == uid);
                    let eff_locked = settings.global_locked || inst.is_some_and(|w| w.locked);
                    self.handle_left_down(&uid, x_px, y_px, eff_locked);
                }
                WidgetWinInput::LeftUp { uid, x_px, y_px } => {
                    self.handle_left_up(settings, &uid, x_px, y_px);
                }
                WidgetWinInput::MouseWheel { uid, delta, fine } => {
                    self.handle_mouse_wheel(settings, &uid, delta, fine);
                }
                WidgetWinInput::CaptureChanged { uid } => {
                    if let Some(win) = self.windows.get_mut(&uid) {
                        win.drag_start = None;
                    }
                    self.snap_overlay.hide_and_release();
                }
            }
        }
    }

    fn client_px_to_dip(win: &WidgetWindow, x_px: i32, y_px: i32) -> (f32, f32) {
        let scale = (win.current_dpi.max(96) as f32 / 96.0)
            * (f32::from(win.current_scale_pct.clamp(70, 180)) / 100.0);
        (x_px as f32 / scale, y_px as f32 / scale)
    }

    fn hit_test(win: &WidgetWindow, lx: f32, ly: f32) -> Option<(usize, &HitZone)> {
        win.hits
            .iter()
            .enumerate()
            .rev()
            .find(|(_, hz)| {
                lx >= hz.rect.left
                    && ly >= hz.rect.top
                    && lx < hz.rect.right
                    && ly < hz.rect.bottom
            })
    }

    fn handle_mouse_move(&mut self, settings: &WidgetsSettings, uid: &str, x_px: i32, y_px: i32) {
        let Some(win) = self.windows.get_mut(uid) else {
            return;
        };
        win.hovered = true;
        let (lx, ly) = Self::client_px_to_dip(win, x_px, y_px);
        win.hover_pt = Some((lx, ly));

        if let Some(mut drag) = win.drag_start {
            let mut cur = POINT::default();
            let _ = unsafe { GetCursorPos(&mut cur) };
            let dx = cur.x - drag.start_cursor_x;
            let dy = cur.y - drag.start_cursor_y;
            if !drag.dragging && (dx.abs() >= 5 || dy.abs() >= 5) {
                drag.dragging = true;
            }
            let drag_now = drag.dragging;
            let hwnd = win.hwnd;
            win.drag_start = Some(drag);
            if drag_now {
                let mut rc = RECT::default();
                let _ = unsafe { GetWindowRect(hwnd, &mut rc) };
                let ww = rc.right - rc.left;
                let wh = rc.bottom - rc.top;
                let raw_x = drag.start_win_x + dx;
                let raw_y = drag.start_win_y + dy;
                let auto_snap_on = settings
                    .widgets
                    .iter()
                    .find(|w| w.uid == uid)
                    .is_none_or(|w| w.auto_snap);
                let alt_held = unsafe { GetAsyncKeyState(i32::from(VK_MENU.0)) < 0 };
                let (cx, cy) = if auto_snap_on && !alt_held {
                    let pt = POINT {
                        x: raw_x + ww / 2,
                        y: raw_y + wh / 2,
                    };
                    let mon: HMONITOR = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
                    let mut mi = MONITORINFO {
                        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    if unsafe { GetMonitorInfoW(mon, &mut mi) }.as_bool() {
                        let work = mi.rcWork;
                        let work_rect = SnapRect {
                            x: work.left,
                            y: work.top,
                            w: work.right - work.left,
                            h: work.bottom - work.top,
                        };
                        let others: Vec<SnapRect> = self
                            .windows
                            .iter()
                            .filter(|(other_uid, ow)| other_uid.as_str() != uid && ow.visible)
                            .map(|(_, ow)| {
                                let (ox, oy, ow_w, ow_h) = ow.last_px_rect;
                                SnapRect {
                                    x: ox,
                                    y: oy,
                                    w: ow_w,
                                    h: ow_h,
                                }
                            })
                            .filter(|r| {
                                let ocx = r.x + r.w / 2;
                                let ocy = r.y + r.h / 2;
                                ocx >= work.left
                                    && ocx <= work.right
                                    && ocy >= work.top
                                    && ocy <= work.bottom
                            })
                            .collect();
                        let dpi_scale = dpi_for_window(hwnd).max(96) as f32 / 96.0;
                        let threshold = (10.0 * dpi_scale).round().max(8.0) as i32;
                        let snap = compute_widget_auto_snap(
                            SnapRect {
                                x: raw_x,
                                y: raw_y,
                                w: ww,
                                h: wh,
                            },
                            &others,
                            work_rect,
                            threshold,
                        );
                        self.snap_overlay.show_guides(&snap.guides, work_rect);
                        (snap.x, snap.y)
                    } else {
                        self.snap_overlay.hide_and_release();
                        clamp_to_monitor_work_area(raw_x, raw_y, ww, wh)
                    }
                } else {
                    self.snap_overlay.hide_and_release();
                    clamp_to_monitor_work_area(raw_x, raw_y, ww, wh)
                };
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        cx,
                        cy,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                if let Some(win) = self.windows.get_mut(uid) {
                    win.last_px_rect = (cx, cy, ww, wh);
                }
            }
        }
    }

    fn handle_left_down(&mut self, _uid: &str, _x_px: i32, _y_px: i32, eff_locked: bool) {
        let Some(win) = self.windows.get_mut(_uid) else {
            return;
        };
        if !eff_locked {
            let mut cur = POINT::default();
            let mut rc = RECT::default();
            let _ = unsafe { GetCursorPos(&mut cur) };
            let _ = unsafe { GetWindowRect(win.hwnd, &mut rc) };
            win.drag_start = Some(DragState {
                start_cursor_x: cur.x,
                start_cursor_y: cur.y,
                start_win_x: rc.left,
                start_win_y: rc.top,
                dragging: false,
            });
            unsafe {
                let _ = SetCapture(win.hwnd);
            }
        }
    }

    fn handle_left_up(&mut self, settings: &WidgetsSettings, uid: &str, x_px: i32, y_px: i32) {
        let (was_dragging, hwnd, action) = {
            let Some(win) = self.windows.get_mut(uid) else {
                return;
            };
            unsafe {
                let _ = ReleaseCapture();
            }
            let drag = win.drag_start.take();
            let was_dragging = drag.is_some_and(|d| d.dragging);
            let (lx, ly) = Self::client_px_to_dip(win, x_px, y_px);
            let act = if !was_dragging {
                Self::hit_test(win, lx, ly).map(|(_, hz)| hz.action.clone())
            } else {
                None
            };
            (was_dragging, win.hwnd, act)
        };

        if was_dragging {
            self.snap_overlay.hide_and_release();
            let mut rc = RECT::default();
            if unsafe { GetWindowRect(hwnd, &mut rc) }.is_ok() {
                let dpi_scale = dpi_for_window(hwnd).max(96) as f32 / 96.0;
                let nx = (rc.left as f32 / dpi_scale).round() as i32;
                let ny = (rc.top as f32 / dpi_scale).round() as i32;
                self.pending_positions.insert(uid.to_string(), (nx, ny));
            }
            return;
        }
        if let Some(act) = action {
            self.execute_action(settings, uid, act);
        }
    }

    fn handle_mouse_wheel(&mut self, settings: &WidgetsSettings, uid: &str, delta: i32, fine: bool) {
        let Some(inst) = settings.widgets.iter().find(|w| w.uid == uid) else {
            return;
        };
        if settings.global_locked || inst.locked {
            return;
        }
        let Some(win) = self.windows.get_mut(uid) else {
            return;
        };
        let cur = win.preview_scale_pct.unwrap_or(inst.scale_pct);
        let next = step_widget_scale_pct(cur, delta, fine);
        win.preview_scale_pct = Some(next);
        win.scale_hud_active = true;
        win.hovered = true;
        if !win.payload.is_null() {
            unsafe {
                (*win.payload).hud_active.store(true, Ordering::Release);
            }
        }
    }

    fn execute_action(&mut self, settings: &WidgetsSettings, uid: &str, act: WidgetAction) {
        match act {
            WidgetAction::SparklineCycle => {
                if let Some(inst) = settings.widgets.iter().find(|w| w.uid == uid) {
                    let cur = self
                        .pending_params
                        .get(uid)
                        .map(String::as_str)
                        .unwrap_or(&inst.param);
                    let next = match cur.to_ascii_lowercase().as_str() {
                        "cpu" => "gpu",
                        "gpu" => "ram",
                        "ram" => "net",
                        _ => "cpu",
                    };
                    self.pending_params.insert(uid.to_string(), next.into());
                }
            }
            WidgetAction::PingRefresh => {
                self.ping_worker.trigger_now();
            }
            WidgetAction::ProcToggleSort => {
                if let Some(inst) = settings.widgets.iter().find(|w| w.uid == uid) {
                    let cur = self
                        .pending_params
                        .get(uid)
                        .map(String::as_str)
                        .unwrap_or(&inst.param);
                    let next = if cur.trim().eq_ignore_ascii_case("ram") {
                        "cpu"
                    } else {
                        "ram"
                    };
                    self.pending_params.insert(uid.to_string(), next.into());
                }
            }
            WidgetAction::GithubRefresh => {
                self.v4_ext_net.force_refresh_github();
            }
            WidgetAction::MediaPrev => {
                self.media_worker.send_action(MediaAction::Prev);
            }
            WidgetAction::MediaPlayPause => {
                self.media_worker.send_action(MediaAction::PlayPause);
            }
            WidgetAction::MediaNext => {
                self.media_worker.send_action(MediaAction::Next);
            }
            WidgetAction::ScaleSave => {
                if let Some(win) = self.windows.get_mut(uid) {
                    if let Some(pct) = win.preview_scale_pct.take() {
                        self.pending_scales.insert(uid.to_string(), pct);
                    }
                    win.scale_hud_active = false;
                    win.hover_pt = None;
                    if !win.payload.is_null() {
                        unsafe {
                            (*win.payload).hud_active.store(false, Ordering::Release);
                        }
                    }
                }
            }
            WidgetAction::ScaleLock => {
                if let Some(win) = self.windows.get_mut(uid) {
                    if let Some(pct) = win.preview_scale_pct.take() {
                        self.pending_scales.insert(uid.to_string(), pct);
                    }
                    self.pending_locks.insert(uid.to_string(), true);
                    win.scale_hud_active = false;
                    win.hovered = false;
                    win.hover_pt = None;
                    if !win.payload.is_null() {
                        unsafe {
                            (*win.payload).hud_active.store(false, Ordering::Release);
                        }
                    }
                }
            }
            WidgetAction::ScaleCancel => {
                if let Some(win) = self.windows.get_mut(uid) {
                    win.preview_scale_pct = None;
                    win.scale_hud_active = false;
                    win.hover_pt = None;
                    if !win.payload.is_null() {
                        unsafe {
                            (*win.payload).hud_active.store(false, Ordering::Release);
                        }
                    }
                }
            }
        }
    }

    /// Renders all catalog widgets offscreen using live hardware/system data and exports
    /// individual PNGs + a combined `widgets_contact_sheet.png` for verification.
    pub fn capture_all_widgets(
        &mut self,
        dir: &Path,
        telemetry: &mut SystemTelemetry,
        _wallpaper_fps: f32,
        _wallpaper_state: &str,
        _active_poster: &str,
    ) -> Result<Json> {
        std::fs::create_dir_all(dir)
            .map_err(|e| krack_core::Error::new(format!("create capture dir: {e}")))?;

        self.ping_worker.configure(true, "1.1.1.1");

        // Two quick samples (150ms apart) so CPU/GPU/Net/SSD rates are non-zero real numbers
        let _ = telemetry.sample_mask(true, true, true, true, false, true, true);
        std::thread::sleep(Duration::from_millis(150));
        let sample = telemetry.sample_mask(true, true, true, true, false, true, true);
        for _ in 0..3 {
            self.sparkline.cpu.push_back(sample.cpu_pct.max(8.0));
        }
        let mut spark = self.sparkline.clone();
        if spark.cpu.len() < 8 {
            for v in [12.0, 18.0, 15.0, 26.0, 21.0, 32.0, 24.0, sample.cpu_pct.max(14.0)] {
                spark.cpu.push_back(v);
            }
        }
        spark.push(&sample);

        let wait_start = Instant::now();
        while wait_start.elapsed() < Duration::from_millis(800) {
            if self.ping_worker.last_ms().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }

        let hw_specs = HardwareSpecs::default();
        let drives = scan_fixed_drives("");
        let net_info = telemetry.net_adapter_info();
        let ping_ms = self.ping_worker.last_ms();
        let lt = unsafe { GetLocalTime() };
        let uptime_secs = system_uptime_secs();

        let scale = 1.25f32;
        let cols = 4usize;
        let cell_w = 450i32;
        let cell_h = 280i32;
        let rows = WIDGET_CATALOG.len().div_ceil(cols);
        let sheet_w = (cols as i32) * cell_w;
        let sheet_h = (rows as i32) * cell_h;
        let mut sheet = vec![0u8; (sheet_w as usize) * (sheet_h as usize) * 4];
        for px in sheet.chunks_exact_mut(4) {
            px[0] = 0x0A;
            px[1] = 0x0A;
            px[2] = 0x0A;
            px[3] = 0xFF;
        }

        let mut exported = Json::array();
        let sample_procs = [
            ProcessEntry { pid: 100, name: "chrome".into(), cpu_pct: 8.2, ram_mb: 642 },
            ProcessEntry { pid: 101, name: "rustc".into(), cpu_pct: 24.5, ram_mb: 488 },
            ProcessEntry { pid: 102, name: "explorer".into(), cpu_pct: 0.4, ram_mb: 142 },
        ];
        let sample_gh: Vec<u8> = (0..182).map(|i| ((i * 7 + (i / 7) * 3) % 5) as u8).collect();
        let sample_cores = [22.0f32, 18.0, 46.0, 12.0, 64.0, 28.0, 10.0, 35.0];
        let sample_media = MediaSessionInfo {
            active: true,
            playing: true,
            title: "Midnight City".into(),
            artist: "M83".into(),
            progress: 0.45,
            elapsed_sec: 108,
            duration_sec: 243,
            ..Default::default()
        };
        let sample_weather = WeatherData {
            city: "Tokyo".into(),
            temp_c: 21.0,
            condition: "PARTLY".into(),
            glyph: WeatherGlyphKind::PartlyCloudy,
            uv_index: 3.0,
            wind_kmh: 11.0,
            ..Default::default()
        };

        for (idx, entry) in WIDGET_CATALOG.iter().enumerate() {
            let inst = WidgetInstance::from_catalog(entry, format!("cap_{}", entry.number), 0, 0);
            let rdata = WidgetRenderData {
                year: i32::from(lt.wYear),
                month: u32::from(lt.wMonth),
                day: u32::from(lt.wDay),
                dow: u32::from(lt.wDayOfWeek),
                hour24: u32::from(lt.wHour),
                minute: u32::from(lt.wMinute),
                second: u32::from(lt.wSecond),
                utc_hour: 4,
                utc_minute: 39,
                sample: &sample,
                sparkline: &spark,
                hw_specs: &hw_specs,
                uptime_secs,
                net_info: &net_info,
                ping_ms,
                drives: &drives,
                media: Some(&sample_media),
                weather: Some(&sample_weather),
                light_theme: false,
                wallpaper_is_light: false,
                is_hovered: false,
                is_dragging: false,
                effective_locked: true,
                hover_pt: None,
                processes: &sample_procs,
                github_cells: &sample_gh,
                cpu_cores: &sample_cores,
                scale_hud_pct: None,
            };
            let (bw, bh) = base_widget_dimensions(&inst, &rdata);
            let pw = (bw * scale).round() as i32;
            let ph = (bh * scale).round() as i32;
            let Some(dib) = WidgetDib::new(pw, ph) else {
                continue;
            };
            if self.canvas.begin(&dib, scale) {
                let _ = render_widget(&mut self.canvas, &inst, bw, bh, &rdata);
                self.canvas.end();
                let pbgra = dib.copy_bgra();
                let mut straight = pbgra.clone();
                unpremultiply_bgra(&mut straight);
                let out_file = dir.join(format!("widget_{:02}_{}.png", entry.number, entry.slug));
                let _ = save_png_from_bgra(
                    &straight,
                    pw as u32,
                    ph as u32,
                    &out_file,
                    pw as u32,
                    ph as u32,
                );
                exported.push(out_file.to_string_lossy().to_string());

                let col = (idx % cols) as i32;
                let row = (idx / cols) as i32;
                let ox = col * cell_w + (cell_w - pw).max(0) / 2;
                let oy = row * cell_h + (cell_h - ph).max(0) / 2;
                blit_premul_onto(&mut sheet, sheet_w, sheet_h, &pbgra, pw, ph, ox, oy);
            }
        }

        let sheet_path = dir.join("widgets_contact_sheet.png");
        save_png_from_bgra(
            &sheet,
            sheet_w as u32,
            sheet_h as u32,
            &sheet_path,
            sheet_w as u32,
            sheet_h as u32,
        )?;

        let mut res = Json::object();
        res.set("ok", true)
            .set("count", f64::from(WIDGET_CATALOG.len() as u32))
            .set("contact_sheet", sheet_path.to_string_lossy().to_string())
            .set("files", exported)
            .set("ping_ms", ping_ms.map(f64::from).unwrap_or(-1.0))
            .set("drives_count", f64::from(drives.len() as u32));
        Ok(res)
    }
}

/// Renders an instant, zero-network, zero-telemetry studio preview Still for any widget
/// catalog entry or active widget customization state.
pub fn render_widget_preview_still(
    entry: &krack_core::widgets::WidgetCatalogEntry,
    override_instance: Option<&WidgetInstance>,
) -> Option<crate::imaging::Still> {
    use crate::telemetry::NetAdapterInfo;
    use crate::widget_providers::{DriveUsage, HardwareSpecs, SparklineHistory};

    let inst = match override_instance {
        Some(o) => o.clone(),
        None => WidgetInstance::from_catalog(entry, format!("prev_{}", entry.slug), 0, 0),
    };

    let sample = TelemetrySample {
        cpu_pct: 18.0,
        cpu_ghz: 4.2,
        ram_pct: 46.0,
        ram_used_bytes: 14_700_000_000,
        ram_total_bytes: 32_000_000_000,
        ram_avail_bytes: 17_300_000_000,
        gpu_available: true,
        gpu_pct: 12.0,
        gpu_vram_used_bytes: 1_800_000_000,
        gpu_vram_total_bytes: 8_000_000_000,
        net_down_bps: 5_325_000.0,
        net_up_bps: 1_425_000.0,
        ssd_available: true,
        ssd_read_bps: 185_000_000.0,
        ssd_write_bps: 42_000_000.0,
        ssd_active_pct: 9.0,
        ssd_drives: Vec::new(),
    };
    let mut spark = SparklineHistory::default();
    for (c, g, r, n) in [
        (14.0, 9.0, 44.0, 12.0),
        (22.0, 14.0, 45.0, 18.0),
        (17.0, 11.0, 45.0, 24.0),
        (28.0, 16.0, 46.0, 42.0),
        (24.0, 13.0, 46.0, 35.0),
        (31.0, 18.0, 47.0, 48.0),
        (21.0, 12.0, 46.0, 28.0),
        (18.0, 12.0, 46.0, 42.6),
    ] {
        spark.cpu.push_back(c);
        spark.gpu.push_back(g);
        spark.ram.push_back(r);
        spark.net_mbps.push_back(n);
    }
    let hw_specs = HardwareSpecs {
        cpu_name: "Ryzen 9 7950X".into(),
        cores: 16,
        threads: 32,
        gpu_name: "RTX 4070 Studio".into(),
        gpu_vram_gb: 8.0,
        ram_total_gb: 32.0,
        os_label: "Windows 11".into(),
    };
    let drives = [DriveUsage {
        letter: "C:".into(),
        label: "System".into(),
        root: "C:\\".into(),
        used_gb: 482,
        total_gb: 953,
        used_pct: 51,
    }];
    let net_info = NetAdapterInfo {
        kind: "Wi-Fi".into(),
        link_mbps: 1200,
    };
    let sample_procs = [
        ProcessEntry { pid: 100, name: "chrome".into(), cpu_pct: 8.2, ram_mb: 642 },
        ProcessEntry { pid: 101, name: "rustc".into(), cpu_pct: 24.5, ram_mb: 488 },
        ProcessEntry { pid: 102, name: "explorer".into(), cpu_pct: 0.4, ram_mb: 142 },
    ];
    let sample_gh: Vec<u8> = (0..182).map(|i| ((i * 7 + (i / 7) * 3) % 5) as u8).collect();
    let sample_cores = [22.0f32, 18.0, 46.0, 12.0, 64.0, 28.0, 10.0, 35.0];
    let sample_media = MediaSessionInfo {
        active: true,
        playing: true,
        title: "Midnight City".into(),
        artist: "M83".into(),
        progress: 0.45,
        elapsed_sec: 108,
        duration_sec: 243,
        ..Default::default()
    };
    let sample_weather = WeatherData {
        city: "Tokyo".into(),
        temp_c: 21.0,
        condition: "PARTLY".into(),
        glyph: WeatherGlyphKind::PartlyCloudy,
        uv_index: 3.0,
        wind_kmh: 11.0,
        ..Default::default()
    };

    let gh_cells: &[u8] = if override_instance.is_some()
        && inst.kind == "github_heatmap"
        && krack_core::widgets::normalize_github_username(&inst.param).is_empty()
    {
        &[]
    } else {
        &sample_gh
    };

    let rdata = WidgetRenderData {
        year: 2026,
        month: 12,
        day: 14,
        dow: 1,
        hour24: 10,
        minute: 9,
        second: 24,
        utc_hour: 4,
        utc_minute: 39,
        sample: &sample,
        sparkline: &spark,
        hw_specs: &hw_specs,
        uptime_secs: 18_420,
        net_info: &net_info,
        ping_ms: Some(12),
        drives: &drives,
        media: Some(&sample_media),
        weather: Some(&sample_weather),
        light_theme: false,
        wallpaper_is_light: false,
        is_hovered: false,
        is_dragging: false,
        effective_locked: true,
        hover_pt: None,
        processes: &sample_procs,
        github_cells: gh_cells,
        cpu_cores: &sample_cores,
        scale_hud_pct: None,
    };

    let (bw, bh) = base_widget_dimensions(&inst, &rdata);
    let pw = (bw.round() as i32).max(16);
    let ph = (bh.round() as i32).max(16);
    let dib = WidgetDib::new(pw * 2, ph * 2)?;

    let ok = PREVIEW_CANVAS.with(|cell| {
        let mut slot = cell.borrow_mut();
        let canvas = slot.get_or_insert_with(PremulWidgetCanvas::new);
        if canvas.begin(&dib, 2.0) {
            let _ = render_widget(canvas, &inst, bw, bh, &rdata);
            canvas.end();
            true
        } else {
            false
        }
    });
    if !ok {
        return None;
    }

    let pbgra = dib.copy_bgra();
    let _ = blit_premul_onto;
    Some(crate::imaging::Still::new_premultiplied(
        (pw * 2) as u32,
        (ph * 2) as u32,
        pbgra,
    ))
}

thread_local! {
    static PREVIEW_CANVAS: std::cell::RefCell<Option<PremulWidgetCanvas>> =
        const { std::cell::RefCell::new(None) };
}

/// Releases the thread-local widget preview D2D canvas caches and drops the
/// shared D2D software render target on the current thread.
pub fn release_widget_preview_canvas() {
    PREVIEW_CANVAS.with(|cell| {
        *cell.borrow_mut() = None;
    });
    crate::d2d_shared::release_target();
}

fn unpremultiply_bgra(buf: &mut [u8]) {
    for px in buf.chunks_exact_mut(4) {
        let a = px[3];
        if a > 0 && a < 255 {
            let af = f32::from(a) / 255.0;
            px[0] = (f32::from(px[0]) / af).round().clamp(0.0, 255.0) as u8;
            px[1] = (f32::from(px[1]) / af).round().clamp(0.0, 255.0) as u8;
            px[2] = (f32::from(px[2]) / af).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_premul_onto(
    dst: &mut [u8],
    dw: i32,
    dh: i32,
    src: &[u8],
    sw: i32,
    sh: i32,
    ox: i32,
    oy: i32,
) {
    for sy in 0..sh {
        let dy = oy + sy;
        if dy < 0 || dy >= dh {
            continue;
        }
        for sx in 0..sw {
            let dx = ox + sx;
            if dx < 0 || dx >= dw {
                continue;
            }
            let si = ((sy * sw + sx) as usize) * 4;
            let di = ((dy * dw + dx) as usize) * 4;
            let a = u16::from(src[si + 3]);
            if a == 0 {
                continue;
            }
            let inv = 255 - a;
            dst[di] = (u16::from(src[si]) + (u16::from(dst[di]) * inv + 127) / 255).min(255) as u8;
            dst[di + 1] =
                (u16::from(src[si + 1]) + (u16::from(dst[di + 1]) * inv + 127) / 255).min(255) as u8;
            dst[di + 2] =
                (u16::from(src[si + 2]) + (u16::from(dst[di + 2]) * inv + 127) / 255).min(255) as u8;
            dst[di + 3] = 0xFF;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_widget_sig(
    inst: &WidgetInstance,
    interactive: bool,
    data: &WidgetRenderData<'_>,
    w_px: i32,
    h_px: i32,
    dpi: u32,
    ping_gen: u64,
) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    inst.uid.hash(&mut h);
    inst.kind.hash(&mut h);
    inst.surface.hash(&mut h);
    inst.opacity_pct.hash(&mut h);
    inst.accent_rgb.hash(&mut h);
    inst.color_rgb.hash(&mut h);
    inst.day_rgb.hash(&mut h);
    inst.date_rgb.hash(&mut h);
    inst.time_rgb.hash(&mut h);
    inst.scale_pct.hash(&mut h);
    inst.text_mode.hash(&mut h);
    inst.param.hash(&mut h);
    w_px.hash(&mut h);
    h_px.hash(&mut h);
    dpi.hash(&mut h);
    data.light_theme.hash(&mut h);
    data.wallpaper_is_light.hash(&mut h);
    data.effective_locked.hash(&mut h);
    data.is_dragging.hash(&mut h);
    data.scale_hud_pct.hash(&mut h);
    if interactive || data.scale_hud_pct.is_some() {
        data.is_hovered.hash(&mut h);
        if data.is_hovered {
            if let Some((hx, hy)) = data.hover_pt {
                ((hx / 4.0).round() as i32).hash(&mut h);
                ((hy / 4.0).round() as i32).hash(&mut h);
            }
        }
    }
    data.year.hash(&mut h);
    data.month.hash(&mut h);
    data.day.hash(&mut h);
    data.dow.hash(&mut h);
    data.hour24.hash(&mut h);
    data.minute.hash(&mut h);

    match inst.kind.as_str() {
        "sparkline_graph" => {
            data.sparkline.cpu.len().hash(&mut h);
            (data.sample.cpu_pct.round() as i32).hash(&mut h);
            (data.sample.gpu_pct.round() as i32).hash(&mut h);
            (data.sample.ram_pct.round() as i32).hash(&mut h);
            (data.sample.net_down_bps.round() as u64).hash(&mut h);
        }
        "net_speed_ping" => {
            ping_gen.hash(&mut h);
            (data.sample.net_down_bps.round() as u64).hash(&mut h);
            (data.sample.net_up_bps.round() as u64).hash(&mut h);
            data.net_info.kind.hash(&mut h);
            data.net_info.link_mbps.hash(&mut h);
        }
        "now_playing" => {
            if let Some(m) = data.media {
                m.active.hash(&mut h);
                m.playing.hash(&mut h);
                m.title.hash(&mut h);
                m.artist.hash(&mut h);
                (m.progress * 100.0).round().to_bits().hash(&mut h);
            }
        }
        "weather_card" => {
            if let Some(wd) = data.weather {
                wd.city.hash(&mut h);
                wd.condition.hash(&mut h);
                (wd.temp_c * 10.0).round().to_bits().hash(&mut h);
            }
        }
        "storage_drives" => {
            for d in data.drives {
                d.letter.hash(&mut h);
                d.used_gb.hash(&mut h);
                d.total_gb.hash(&mut h);
            }
        }
        "stats_bars" => {
            data.sparkline.cpu.len().hash(&mut h);
            (data.sample.cpu_pct.round() as i32).hash(&mut h);
            (data.sample.cpu_ghz * 100.0).round().to_bits().hash(&mut h);
            (data.sample.ram_pct.round() as i32).hash(&mut h);
            (data.sample.gpu_pct.round() as i32).hash(&mut h);
            (data.sample.ssd_active_pct.round() as i32).hash(&mut h);
            ((data.sample.ssd_read_bps + data.sample.ssd_write_bps).round() as u64).hash(&mut h);
            ((data.sample.net_down_bps + data.sample.net_up_bps).round() as u64).hash(&mut h);
            for d in data.drives {
                d.letter.hash(&mut h);
                d.used_pct.hash(&mut h);
            }
        }
        "process_monitor" => {
            for p in data.processes {
                p.pid.hash(&mut h);
                (p.cpu_pct * 10.0).round().to_bits().hash(&mut h);
                p.ram_mb.hash(&mut h);
            }
        }
        "github_heatmap" => data.github_cells.hash(&mut h),
        "cpu_core_grid" => {
            (data.sample.cpu_ghz * 100.0).round().to_bits().hash(&mut h);
            for &v in data.cpu_cores {
                (v.round() as i32).hash(&mut h);
            }
        }
        _ => {}
    }
    h.finish()
}

fn clamp_to_monitor_work_area(x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let pt = POINT {
        x: x + w / 2,
        y: y + h / 2,
    };
    let mon: HMONITOR = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetMonitorInfoW(mon, &mut mi) }.as_bool() {
        let rc = mi.rcWork;
        let cx = x.clamp(rc.left, (rc.right - w).max(rc.left));
        let cy = y.clamp(rc.top, (rc.bottom - h).max(rc.top));
        (cx, cy)
    } else {
        (x, y)
    }
}

fn window_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

#[derive(Clone, Debug)]
struct DesktopLayerCandidate {
    hwnd: isize,
    class_name: String,
    visible: bool,
    is_own: bool,
    is_topmost: bool,
    is_cloaked: bool,
    has_area: bool,
    has_defview: bool,
    has_wallpaper_host: bool,
}

fn is_shell_or_desktop_class(cls: &str) -> bool {
    matches!(
        cls,
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "MSTaskSwWClass"
    )
}

/// Pure Z-order resolver returning `(insert_after_hwnd, desktop_top_hwnd)`.
/// Recognizes Windows 10 `ClassicWorkerW` wallpaper hosts (`KRACKProductionHost`)
/// even when `SHELLDLL_DefView` desktop icons are hidden.
fn resolve_desktop_z_order(layers: &[DesktopLayerCandidate]) -> (Option<isize>, Option<isize>) {
    let Some(desktop_idx) = layers.iter().position(|c| {
        c.visible
            && (c.class_name == "Progman"
                || (c.class_name == "WorkerW" && (c.has_defview || c.has_wallpaper_host)))
    }) else {
        return (None, None);
    };
    let desktop_top = layers[desktop_idx].hwnd;
    let insert_after = layers[..desktop_idx]
        .iter()
        .rev()
        .find(|c| {
            c.visible
                && !c.is_own
                && !c.is_topmost
                && !c.is_cloaked
                && c.has_area
                && !is_shell_or_desktop_class(&c.class_name)
        })
        .map(|c| c.hwnd);
    (insert_after, Some(desktop_top))
}

fn is_window_behind_target(widget: HWND, desktop_top: HWND) -> bool {
    let mut scan = unsafe { GetWindow(desktop_top, GW_HWNDNEXT) }.ok();
    for _ in 0..128 {
        let Some(next) = scan.filter(|h| !h.0.is_null()) else {
            return false;
        };
        if next == widget {
            return true;
        }
        scan = unsafe { GetWindow(next, GW_HWNDNEXT) }.ok();
    }
    false
}

/// Returns `(insert_after, desktop_top)` so desktop widgets always render directly above
/// Explorer's desktop / live wallpaper host and below normal application windows, staying
/// visible on `Win+D` and across desktop-icon toggles on both Windows 10 and Windows 11.
fn desktop_insert_after(own_hwnds: &HashSet<isize>) -> (HWND, Option<HWND>) {
    let mut layers = Vec::with_capacity(64);
    let mut cur = unsafe { GetTopWindow(None) }.ok();
    for _ in 0..512 {
        let Some(hwnd) = cur.filter(|h| !h.0.is_null()) else {
            break;
        };
        let visible = unsafe { IsWindowVisible(hwnd) }.as_bool();
        if visible {
            let class_name = window_class_name(hwnd);
            let ex = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
            let is_topmost = (ex & WS_EX_TOPMOST.0) != 0;
            let mut cloaked = 0u32;
            let is_cloaked = unsafe {
                DwmGetWindowAttribute(
                    hwnd,
                    DWMWA_CLOAKED,
                    (&mut cloaked as *mut u32).cast(),
                    std::mem::size_of::<u32>() as u32,
                )
            }
            .is_ok()
                && cloaked != 0;
            let mut rc = RECT::default();
            let has_area = unsafe { GetWindowRect(hwnd, &mut rc) }.is_ok()
                && rc.right > rc.left
                && rc.bottom > rc.top;
            let is_worker = class_name == "WorkerW";
            let has_defview = is_worker
                && unsafe {
                    FindWindowExW(
                        Some(hwnd),
                        None,
                        windows::core::w!("SHELLDLL_DefView"),
                        None,
                    )
                }
                .is_ok();
            let has_wallpaper_host = is_worker
                && unsafe {
                    FindWindowExW(
                        Some(hwnd),
                        None,
                        windows::core::w!("KRACKProductionHost"),
                        None,
                    )
                }
                .is_ok();
            let is_desktop_top =
                class_name == "Progman" || (is_worker && (has_defview || has_wallpaper_host));
            layers.push(DesktopLayerCandidate {
                hwnd: hwnd.0 as isize,
                class_name,
                visible,
                is_own: own_hwnds.contains(&(hwnd.0 as isize)),
                is_topmost,
                is_cloaked,
                has_area,
                has_defview,
                has_wallpaper_host,
            });
            if is_desktop_top {
                break;
            }
        }
        cur = unsafe { GetWindow(hwnd, GW_HWNDNEXT) }.ok();
    }
    let (insert_after, desktop_top) = resolve_desktop_z_order(&layers);
    (
        insert_after.map_or(HWND_TOP, |raw| HWND(raw as *mut _)),
        desktop_top.map(|raw| HWND(raw as *mut _)),
    )
}

fn apply_window_ex_style(hwnd: HWND, click_through: bool) {
    if hwnd.0.is_null() || !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
        return;
    }
    let current = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    let mut next = BASE_EX_STYLE;
    if click_through {
        next |= WS_EX_TRANSPARENT.0;
    }
    if current != next {
        unsafe {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next as isize);
        }
    }
}

fn ensure_widget_class_registered() -> bool {
    static REGISTERED: OnceLock<bool> = OnceLock::new();
    *REGISTERED.get_or_init(|| {
        let class_w = to_wide(WIDGET_WINDOW_CLASS);
        let hinst = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
        let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(widget_wndproc),
            hInstance: HINSTANCE(hinst.0),
            hCursor: cursor,
            lpszClassName: PCWSTR(class_w.as_ptr()),
            ..Default::default()
        };
        unsafe { RegisterClassExW(&wc) != 0 }
    })
}

/// Explorer's `Progman` window. Widget popups are created owned by it, so they stay above the
/// desktop layer and are hidden or minimized only together with the desktop, not with app windows
/// on Win+D / Show Desktop. Widgets remain top-level so `UpdateLayeredWindow` keeps working.
fn desktop_owner_window() -> Option<HWND> {
    let cls = to_wide("Progman");
    unsafe { FindWindowW(PCWSTR(cls.as_ptr()), None) }
        .ok()
        .filter(|hwnd| !hwnd.0.is_null())
}

fn create_widget_window(
    uid: &str,
    locked: bool,
    interactive: bool,
    sink: &Arc<Mutex<SharedEventSink>>,
) -> Option<WidgetWindow> {
    if !ensure_widget_class_registered() {
        return None;
    }
    let class_w = to_wide(WIDGET_WINDOW_CLASS);
    let title_w = to_wide("");
    let hinst = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
    let ex_style = if locked && !interactive {
        BASE_EX_STYLE | WS_EX_TRANSPARENT.0
    } else {
        BASE_EX_STYLE
    };
    let payload = Box::into_raw(Box::new(WindowAtomPayload {
        uid: uid.to_string(),
        locked: AtomicBool::new(locked),
        interactive: AtomicBool::new(interactive),
        hud_active: AtomicBool::new(false),
        dragging_now: AtomicBool::new(false),
        last_move_packed: AtomicU64::new(u64::MAX),
        sink: sink.clone(),
    }));
    let Ok(hwnd) = (unsafe {
        CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(ex_style),
            PCWSTR(class_w.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            WS_POPUP,
            0,
            0,
            64,
            64,
            desktop_owner_window(),
            None,
            Some(HINSTANCE(hinst.0)),
            Some(payload.cast()),
        )
    }) else {
        unsafe {
            let _ = Box::from_raw(payload);
        }
        return None;
    };
    if hwnd.0.is_null() {
        unsafe {
            let _ = Box::from_raw(payload);
        }
        return None;
    }
    Some(WidgetWindow {
        hwnd,
        payload,
        dib: None,
        hits: Vec::new(),
        last_sig: 0,
        last_render_at: None,
        visible: false,
        last_px_rect: (0, 0, 0, 0),
        last_dib_size: (0, 0),
        current_dpi: dpi_for_window(hwnd),
        current_scale_pct: 100,
        saved_scale_seen: 100,
        preview_scale_pct: None,
        scale_hud_active: false,
        hover_pt: None,
        hovered: false,
        drag_start: None,
    })
}

fn push_widget_event(payload: &WindowAtomPayload, ev: WidgetWinInput) {
    let (target, should_post) = {
        let mut s = payload.sink.lock().unwrap();
        let coalesced = if let WidgetWinInput::MouseMove { uid, x_px, y_px } = &ev {
            if let Some(WidgetWinInput::MouseMove {
                uid: prev_uid,
                x_px: px,
                y_px: py,
            }) = s.events.back_mut()
            {
                if prev_uid == uid {
                    *px = *x_px;
                    *py = *y_px;
                    true
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        };
        if coalesced {
            return;
        }
        let was_empty = s.events.is_empty();
        if s.events.len() < 256 {
            s.events.push_back(ev);
        }
        ((s.notify_hwnd, s.notify_msg), was_empty)
    };
    if should_post && target.0 != 0 && target.1 != 0 {
        let _ = unsafe {
            PostMessageW(Some(HWND(target.0 as *mut _)), target.1, WPARAM(0), LPARAM(0))
        };
    }
}

unsafe extern "system" fn widget_wndproc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(l.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const WindowAtomPayload;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let payload = &*ptr;

    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
            windows::Win32::UI::WindowsAndMessaging::SetCursor(Some(cursor));
            LRESULT(1)
        }
        WM_MOUSEMOVE => {
            let x_px = (l.0 & 0xFFFF) as i16 as i32;
            let y_px = ((l.0 >> 16) & 0xFFFF) as i16 as i32;
            let is_down = payload.dragging_now.load(Ordering::Acquire);
            let packed = ((u64::from(x_px as i16 as u16)) << 16) | u64::from(y_px as i16 as u16);
            if !is_down && payload.last_move_packed.swap(packed, Ordering::AcqRel) == packed {
                return LRESULT(0);
            }
            if !is_down
                && !payload.interactive.load(Ordering::Acquire)
                && !payload.hud_active.load(Ordering::Acquire)
            {
                return LRESULT(0);
            }
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut tme);
            push_widget_event(
                payload,
                WidgetWinInput::MouseMove {
                    uid: payload.uid.clone(),
                    x_px,
                    y_px,
                },
            );
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            payload.last_move_packed.store(u64::MAX, Ordering::Release);
            if !payload.interactive.load(Ordering::Acquire)
                && !payload.hud_active.load(Ordering::Acquire)
            {
                return LRESULT(0);
            }
            push_widget_event(
                payload,
                WidgetWinInput::MouseLeave {
                    uid: payload.uid.clone(),
                },
            );
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if !payload.locked.load(Ordering::Acquire) || payload.interactive.load(Ordering::Acquire)
            {
                payload.dragging_now.store(true, Ordering::Release);
            }
            let x_px = (l.0 & 0xFFFF) as i16 as i32;
            let y_px = ((l.0 >> 16) & 0xFFFF) as i16 as i32;
            push_widget_event(
                payload,
                WidgetWinInput::LeftDown {
                    uid: payload.uid.clone(),
                    x_px,
                    y_px,
                },
            );
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            payload.dragging_now.store(false, Ordering::Release);
            let x_px = (l.0 & 0xFFFF) as i16 as i32;
            let y_px = ((l.0 >> 16) & 0xFFFF) as i16 as i32;
            push_widget_event(
                payload,
                WidgetWinInput::LeftUp {
                    uid: payload.uid.clone(),
                    x_px,
                    y_px,
                },
            );
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if payload.locked.load(Ordering::Acquire) {
                return DefWindowProcW(hwnd, msg, w, l);
            }
            let wheel_delta = ((w.0 >> 16) as u16) as i16;
            let mod_keys = (w.0 & 0xFFFF) as u16;
            let fine = (mod_keys & 0x0004) != 0;
            if wheel_delta != 0 {
                push_widget_event(
                    payload,
                    WidgetWinInput::MouseWheel {
                        uid: payload.uid.clone(),
                        delta: i32::from(wheel_delta),
                        fine,
                    },
                );
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            payload.dragging_now.store(false, Ordering::Release);
            push_widget_event(
                payload,
                WidgetWinInput::CaptureChanged {
                    uid: payload.uid.clone(),
                },
            );
            LRESULT(0)
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, msg, w, l)
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_all_widgets_offscreen_without_panics() {
        let _ = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            )
        };
        let mut ctrl = DesktopWidgetsController::new();
        let mut tel = SystemTelemetry::new();
        let temp_dir = std::env::temp_dir().join("krack_widgets_unit_cap");
        let _ = std::fs::remove_dir_all(&temp_dir);
        let res = ctrl
            .capture_all_widgets(&temp_dir, &mut tel, 60.0, "video", "")
            .expect("capture_all_widgets should succeed");
        assert_eq!(res.num_field("count"), Some(17.0));
        let sheet = Path::new(res.str_field("contact_sheet").unwrap());
        assert!(sheet.is_file());
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn renders_preview_still_for_all_17_widgets() {
        let _ = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            )
        };
        assert_eq!(WIDGET_CATALOG.len(), 17);
        for entry in WIDGET_CATALOG {
            let still = render_widget_preview_still(entry, None)
                .unwrap_or_else(|| panic!("preview still missing for {}", entry.slug));
            assert!(still.width > 20 && still.height > 20);
            assert_eq!(
                still.pixels.len(),
                (still.width as usize) * (still.height as usize) * 4
            );
            let first = &still.pixels[..4];
            let has_detail = still.pixels.chunks_exact(4).any(|px| {
                px[0].abs_diff(first[0]) > 20
                    || px[1].abs_diff(first[1]) > 20
                    || px[2].abs_diff(first[2]) > 20
            });
            assert!(has_detail, "preview looks uniform for {}", entry.slug);
        }
    }

    #[test]
    fn mond_clocks_render_cleanly() {
        let _ = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            )
        };
        let mut canvas = PremulWidgetCanvas::new();
        let sample = TelemetrySample::default();
        let spark = SparklineHistory::default();
        let hw = HardwareSpecs::default();
        let net = crate::telemetry::NetAdapterInfo::default();
        for slug in ["mond_clock", "mond_vertical_clock"] {
            let entry = find_catalog(slug).expect("mond catalog entry");
            for dow in 0..7u32 {
                for param in ["24h", "12h"] {
                    let mut inst = WidgetInstance::from_catalog(entry, "mc_test".into(), 0, 0);
                    inst.surface = "glass".into();
                    inst.color_rgb = Some(0xD8D8DC);
                    inst.day_rgb = Some(0xFFFFFF);
                    inst.time_rgb = Some(0xA4A4AC);
                    inst.param = param.into();
                    let (bw, bh) = (f32::from(entry.default_w), f32::from(entry.default_h));
                    let mut dib = WidgetDib::new(bw as i32, bh as i32).expect("dib");
                    dib.clear_transparent();
                    let rdata = WidgetRenderData {
                        year: 2026,
                        month: 12,
                        day: 30,
                        dow,
                        hour24: 15,
                        minute: 26,
                        second: 0,
                        utc_hour: 9,
                        utc_minute: 56,
                        sample: &sample,
                        sparkline: &spark,
                        hw_specs: &hw,
                        uptime_secs: 600,
                        net_info: &net,
                        ping_ms: None,
                        drives: &[],
                        media: None,
                        weather: None,
                        light_theme: false,
                        wallpaper_is_light: false,
                        is_hovered: false,
                        is_dragging: false,
                        effective_locked: false,
                        hover_pt: None,
                        processes: &[],
                        github_cells: &[],
                        cpu_cores: &[],
                        scale_hud_pct: None,
                    };
                    assert!(canvas.begin(&dib, 1.0));
                    let _ = render_widget(&mut canvas, &inst, bw, bh, &rdata);
                    canvas.end();
                    let bgra = dib.copy_bgra();
                    let corner_idx = ((2usize * (bw as usize)) + 2usize) * 4 + 3;
                    assert!(
                        bgra[corner_idx] <= 4,
                        "mond clock must stay borderless even when surface=glass"
                    );
                    let lit = bgra.chunks_exact(4).filter(|p| p[3] > 80).count();
                    assert!(lit > 300, "slug={slug} dow={dow} param={param} rendered too few pixels: {lit}");
                }
            }
        }
    }

    #[test]
    fn desktop_z_order_keeps_widgets_above_win10_workerw_when_icons_hidden() {
        let mk = |hwnd: isize, cls: &str| DesktopLayerCandidate {
            hwnd,
            class_name: cls.into(),
            visible: true,
            is_own: false,
            is_topmost: false,
            is_cloaked: false,
            has_area: true,
            has_defview: false,
            has_wallpaper_host: false,
        };
        let mut wall_worker = mk(30, "WorkerW");
        wall_worker.has_wallpaper_host = true;
        let mut cloaked_app = mk(20, "ApplicationFrameWindow");
        cloaked_app.is_cloaked = true;
        let mut tray = mk(10, "Shell_TrayWnd");
        tray.is_topmost = true;
        let mut own_widget = mk(25, WIDGET_WINDOW_CLASS);
        own_widget.is_own = true;
        let normal_app = mk(15, "Chrome_WidgetWin_1");
        let progman = mk(40, "Progman");

        let (after, top) =
            resolve_desktop_z_order(&[tray, normal_app, cloaked_app, own_widget, wall_worker.clone(), progman]);
        assert_eq!(after, Some(15));
        assert_eq!(top, Some(30));

        // When Studio UI closes and no normal app remains above the Win10 wallpaper WorkerW:
        let (after_empty, top_empty) = resolve_desktop_z_order(&[wall_worker]);
        assert_eq!(after_empty, None);
        assert_eq!(top_empty, Some(30));
    }

    #[test]
    fn desktop_mouse_wheel_scales_widget_and_saves_or_locks_on_the_spot() {
        let _ = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            )
        };
        let mut settings = WidgetsSettings::default_centered(1920);
        let uid = settings.widgets[0].uid.clone();
        settings.widgets[0].scale_pct = 120;
        let mut ctrl = DesktopWidgetsController::new();
        let entry = find_catalog(&settings.widgets[0].kind).unwrap();
        let dummy = WidgetWindow {
            hwnd: HWND::default(),
            payload: std::ptr::null_mut(),
            dib: None,
            hits: Vec::new(),
            last_sig: 0,
            last_render_at: None,
            visible: true,
            last_px_rect: (0, 0, 100, 100),
            last_dib_size: (0, 0),
            current_dpi: 96,
            current_scale_pct: 120,
            saved_scale_seen: 120,
            preview_scale_pct: None,
            scale_hud_active: false,
            hover_pt: None,
            hovered: false,
            drag_start: None,
        };
        ctrl.windows.insert(uid.clone(), dummy);

        ctrl.handle_mouse_wheel(&settings, &uid, 120, false);
        ctrl.handle_mouse_wheel(&settings, &uid, 120, false);
        let preview = ctrl.windows.get(&uid).unwrap();
        assert_eq!(preview.preview_scale_pct, Some(130));
        assert!(preview.scale_hud_active);
        assert_eq!(settings.widgets[0].scale_pct, 120);

        let mut canvas = PremulWidgetCanvas::new();
        let sample = TelemetrySample::default();
        let spark = SparklineHistory::default();
        let hw = HardwareSpecs::default();
        let net = crate::telemetry::NetAdapterInfo::default();
        let rdata = WidgetRenderData {
            year: 2026,
            month: 12,
            day: 30,
            dow: 3,
            hour24: 15,
            minute: 26,
            second: 0,
            utc_hour: 9,
            utc_minute: 56,
            sample: &sample,
            sparkline: &spark,
            hw_specs: &hw,
            uptime_secs: 600,
            net_info: &net,
            ping_ms: None,
            drives: &[],
            media: None,
            weather: None,
            light_theme: false,
            wallpaper_is_light: false,
            is_hovered: true,
            is_dragging: false,
            effective_locked: false,
            hover_pt: None,
            processes: &[],
            github_cells: &[],
            cpu_cores: &[],
            scale_hud_pct: Some(130),
        };
        let (bw, bh) = (f32::from(entry.default_w), f32::from(entry.default_h));
        let dib = WidgetDib::new(bw as i32, bh as i32).unwrap();
        assert!(canvas.begin(&dib, 1.0));
        let hits = render_widget(&mut canvas, &settings.widgets[0], bw, bh, &rdata);
        canvas.end();
        assert!(hits.iter().any(|h| h.action == WidgetAction::ScaleSave));
        assert!(hits.iter().any(|h| h.action == WidgetAction::ScaleLock));
        assert!(hits.iter().any(|h| h.action == WidgetAction::ScaleCancel));

        ctrl.execute_action(&settings, &uid, WidgetAction::ScaleCancel);
        assert_eq!(ctrl.windows.get(&uid).unwrap().preview_scale_pct, None);
        assert!(!ctrl.take_updates(&mut settings));

        ctrl.handle_mouse_wheel(&settings, &uid, 120, false);
        ctrl.execute_action(&settings, &uid, WidgetAction::ScaleSave);
        assert!(ctrl.take_updates(&mut settings));
        assert_eq!(settings.widgets[0].scale_pct, 125);
        assert!(!settings.widgets[0].locked);

        ctrl.handle_mouse_wheel(&settings, &uid, 120, false);
        ctrl.execute_action(&settings, &uid, WidgetAction::ScaleLock);
        assert!(ctrl.take_updates(&mut settings));
        assert_eq!(settings.widgets[0].scale_pct, 130);
        assert!(settings.widgets[0].locked);
        let _ = ctrl.windows.remove(&uid);
    }
}
