use crate::canvas::Canvas;
use crate::layout::{
    self, Pane, Rect, Scene, BTN_DESKTOP_TAB_EXPLORER, BTN_DESKTOP_TAB_PANELS,
    BTN_DESKTOP_THEME_BASE, BTN_EXP_DRIVE_BASE, BTN_EXP_ICON_BASE, BTN_EXP_RESTORE, BTN_FOOTER_AUTO_OPT,
    BTN_LIB_NEXT, BTN_LIB_SHUFFLE, BTN_PNL_RESTORE, BTN_PNL_STYLE_BASE, BTN_PNL_TILE_BASE,
    BTN_PREFS_TAB_AUTOMATION, BTN_PREFS_TAB_GENERAL, BTN_PREF_PROF_ADAPTIVE,
    BTN_PREF_PROF_CINEMA, BTN_PREF_PROF_ECO,
    BTN_REMOVE_DUPLICATES, BTN_TB_STYLE_ACRYLIC, BTN_TB_STYLE_BLUR, BTN_TB_STYLE_OPAQUE,
    BTN_TOPBAR_GLOW_CUSTOM,
    BTN_TOPBAR_HOTKEY, BTN_TOPBAR_HOTKEY_CLEAR, BTN_TOPBAR_MOVEPOS_BASE, BTN_TOPBAR_POS_BASE,
    BTN_TOPBAR_PREVIEW_MODE, BTN_TOPBAR_SUBTAB_BEHAVIOR, BTN_TOPBAR_SUBTAB_STYLE,
    BTN_TOPBAR_TRIGGER_BASE, BTN_WGT_COLOR_ALL, BTN_WGT_COLOR_DATE, BTN_WGT_COLOR_DAY,
    BTN_WGT_COLOR_RESET, BTN_WGT_COLOR_TIME, BTN_WGT_CONFIGURE, CHK_EXP_COMPACT_TABS, CHK_EXP_DIVIDERS, CHK_EXP_ENABLED,
    CHK_EXP_SCROLL, CHK_PNL_CC, CHK_PNL_ENABLED, CHK_PNL_HIDE_FOCUS, CHK_PNL_HIDE_PIPS,
    CHK_PNL_HIDE_SCROLL, CHK_PNL_NOTIFS, CHK_PNL_TOASTS, CHK_REPLACE_UNCOMPRESSED,
    CHK_SM_HIDE_HEADERS, CHK_SM_PINNED_CARDS, CHK_TB_TRAY_MENUS, CHK_TOPBAR_FOCUS,
    CHK_WGT_AUTO_SNAP, CMB_LIB_AUTOROTATE, DESKTOP_TAB_EXPLORER,
    DESKTOP_TAB_SHELL_PANELS, DESKTOP_TAB_START_MENU, DESKTOP_TAB_TASKBAR, DESKTOP_TAB_TOP_BAR,
    DESKTOP_TAB_TOP_BAR_BEHAVIOR, EDT_TOPBAR_HIDE_APPS, EDT_TOPBAR_MOVE_APPS,
    INSPECTOR_TAB_PLAYBACK, LBL_EXP_BLUR, LBL_EXP_OPACITY, LBL_EXP_RADIUS, LBL_EXP_STATUS,
    LBL_PNL_BLUR, LBL_PNL_OPACITY, LBL_PNL_RADIUS, LBL_PNL_STATUS, LBL_SM_BLUR,
    LBL_TOPBAR_APPS_TIP, LBL_TOPBAR_DELAY, LBL_TOPBAR_POS_HINT, LIBRARY_ROW_HEIGHT, PAGE_DESKTOP,
    PAGE_PREFERENCES, PREFS_TAB_AUTOMATION, PREFS_TAB_GENERAL, SLD_EXP_BLUR, SLD_EXP_OPACITY,
    SLD_EXP_RADIUS, SLD_PNL_BLUR, SLD_PNL_OPACITY, SLD_PNL_RADIUS, SLD_SM_BLUR,
    SLD_TOPBAR_DELAY, UPDATE_BUTTON, WGT_ACTIVE_ROW_HEIGHT, WGT_CATALOG_ROW_HEIGHT,
    WGT_VIEW_CONFIG, WGT_VIEW_CONFIG_BORDERLESS, WGT_VIEW_PREVIEW,
};
use crate::library::{Library, LIMIT};
use crate::media_jobs;
use crate::render::{self, Component, View};
use krack_core::build;
use krack_core::config::{Command, Config, OutputAssignment};
use krack_core::json::Json;
use krack_core::optimizer::{
    auto_optimizes_on_apply_with_pref, deduplicate_optimized_entries,
    optimizer_actions as compute_optimizer_actions, original_of_automatic_copy,
    unlink_prepared_copy, OptimizerActions, KEEP_ORIGINAL,
};
use krack_core::setup::{should_show_setup_recommendations, SetupRecommendations};
use krack_core::output_selection::{resolve_target, PRIMARY_TARGET};
use krack_core::output_topology::OutputMapping;
use krack_core::playlist::Playlist;
use krack_core::settings::{
    format_pause_apps_csv, hotkey_from_vk, parse_hotkey_binding, parse_pause_apps_csv,
    performance_preset, sync_global_behavior, PlaybackSettings,
};
use krack_core::desktop_theme::{active_desktop_theme, apply_desktop_theme, DESKTOP_THEMES};
use krack_core::explorer::{ExplorerSettings, EXPLORER_DRIVE_SHAPES, EXPLORER_ICON_STYLES};
use krack_core::shell_panels::{ShellPanelsSettings, SHELL_PANEL_THEMES, SHELL_PANEL_TILE_SHAPES};
use krack_core::start_menu::{StartMenuSettings, START_MENU_SIZES, START_MENU_THEMES};
use krack_core::status::{format_control_error, output_status};
use krack_core::taskbar::{TaskbarSettings, UI_TASKBAR_STYLES};
use krack_core::top_bar::{
    format_top_bar_apps, parse_top_bar_apps, resolve_top_bar_glow_rgb, TopBarSettings,
    TOP_BAR_MODES, TOP_BAR_POSITIONS, TOP_BAR_SCALES, TOP_BAR_SURFACES, TOP_BAR_TRIGGERS,
};
use krack_core::web_wallpaper::parse_web_source;
use krack_core::widgets::{
    find_catalog, is_borderless_clock_widget, snap_position, WidgetInstance, WidgetPresetStore,
    WidgetsSettings, MAX_WIDGETS, WIDGET_CATALOG, WIDGET_SNAP_PRESETS, WIDGET_TEXT_MODES,
    WIDGET_VISIBILITY_RULES,
};
use krack_core::updates::UpdateInfo;
use krack_core::{Error, Result};
use krack_win::fileio;
use krack_win::imaging::Still;
use krack_win::ipc::{local_identity, send_command, status};
use krack_win::startup_task;
use krack_win::strings::to_wide;
use krack_win::widgets::render_widget_preview_still;
use krack_win::{imaging, paths, updates};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EndPaint, FillRect,
    GetMonitorInfoW, InvalidateRect, MonitorFromWindow, ScreenToClient, SelectObject, UpdateWindow,
    BITMAPINFO, BI_RGB, DIB_RGB_COLORS, HBRUSH, HDC, HGDIOBJ, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    PAINTSTRUCT,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Accessibility::{IAccessible, LresultFromObject, NotifyWinEvent};
use windows::Win32::UI::Controls::Dialogs::{
    ChooseColorW, GetOpenFileNameW, CC_ANYCOLOR, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW,
    OFN_ALLOWMULTISELECT, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use krack_win::dpi::{adjust_window_rect_ex_for_dpi, dpi_for_window};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
    VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LCONTROL, VK_LEFT, VK_LMENU,
    VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RETURN, VK_RIGHT, VK_RMENU, VK_RSHIFT, VK_RWIN,
    VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, ShellExecuteW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::{core::BOOL, Win32::Foundation::COLORREF};

#[path = "app_accessibility.rs"]
mod accessibility;

const COMPLETED_MESSAGE: u32 = WM_APP + 40;
const PROGRESS_MESSAGE: u32 = WM_APP + 41;
const STILL_MESSAGE: u32 = WM_APP + 42;
const UI_REFRESH_MESSAGE: u32 = WM_APP + 43;
const WM_MOUSELEAVE: u32 = 0x02A3;
const LAYOUT_MESSAGE: u32 = WM_APP + 44;
const UPDATE_MESSAGE: u32 = WM_APP + 45;
const WEB_MODAL_PREVIEW_MSG: u32 = WM_APP + 46;
const UPDATE_DL_PROGRESS_MSG: u32 = WM_APP + 47;
const UPDATE_DL_DONE_MSG: u32 = WM_APP + 48;

type WebModalPreviewResult = (u64, String, String, String, Option<Arc<Still>>);
const TIMER_UPDATE_GLOW: usize = 4;
const TIMER_DESKTOP_DEBOUNCE: usize = 5;
const TIMER_ANIM: usize = 6;

fn page_to_rail_slot(page: i32) -> f32 {
    match page {
        PAGE_DESKTOP => 1.0,
        layout::PAGE_WIDGETS => 2.0,
        PAGE_PREFERENCES => 3.0,
        _ => 0.0,
    }
}

fn desktop_tab_to_slot(tab: i32) -> f32 {
    match tab {
        DESKTOP_TAB_START_MENU => 1.0,
        DESKTOP_TAB_SHELL_PANELS => 2.0,
        DESKTOP_TAB_EXPLORER => 3.0,
        DESKTOP_TAB_TOP_BAR | DESKTOP_TAB_TOP_BAR_BEHAVIOR => 4.0,
        _ => 0.0,
    }
}

fn prefs_tab_to_slot(tab: i32) -> f32 {
    if tab == PREFS_TAB_AUTOMATION { 1.0 } else { 0.0 }
}

fn step_slide_slot(current: f32, target: f32, dt_secs: f32) -> f32 {
    let diff = target - current;
    if diff.abs() <= 0.004 {
        target
    } else {
        let alpha = 1.0 - (-30.0 * dt_secs.clamp(0.001, 0.033)).exp();
        current + diff * alpha
    }
}

const LIB_ROTATE_ID: &str = "library-auto-rotate";
const LIB_ROTATE_INTERVALS: &[(u32, &str)] = &[
    (0, "Rotate: Off"),
    (60, "Rotate: 1m"),
    (300, "Rotate: 5m"),
    (900, "Rotate: 15m"),
    (1800, "Rotate: 30m"),
    (3600, "Rotate: 1h"),
    (21600, "Rotate: 6h"),
    (43200, "Rotate: 12h"),
];

const BROWSE: i32 = 100;
const APPLY: i32 = 101;
const PAUSE_BUTTON: i32 = 102;
const STOP_BUTTON: i32 = 103;
const OUTPUT_COMBO: i32 = 104;
const STATUS_TITLE: i32 = 108;
const STATUS_DETAIL: i32 = 109;
const LIBRARY_LIST: i32 = 110;
const REMOVE_ITEM: i32 = 111;
const FULLSCREEN_COMBO: i32 = 114;
const FOCUS_COMBO: i32 = 115;
const COVERED_COMBO: i32 = 116;
const POWER_COMBO: i32 = 117;
const SEARCH_BOX: i32 = 140;
const SORT_COMBO: i32 = 141;
const FAVORITE_BUTTON: i32 = 142;
const PIN_BUTTON: i32 = 143;
const LIBRARY_UP: i32 = 144;
const LIBRARY_DOWN: i32 = 145;
const PRESET_COMBO: i32 = 146;
const STARTUP_BUTTON: i32 = 147;
const OPTIMIZE_BUTTON: i32 = 165;
const CONVERT_BUTTON: i32 = 166;
const OPTIMIZATION_INFO: i32 = 168;
const CANCEL_CONVERSION: i32 = 170;
const PLAY_ORIGINAL: i32 = 171;
const PLAY_PREPARED: i32 = 172;
const REMOVE_PREPARED: i32 = 173;
const RELINK_SOURCE: i32 = 174;
const REFRESH_STATUS: i32 = 175;
const TAB_WALLPAPER: i32 = 180;
const TAB_TOOLS: i32 = 182;
const TAB_DESKTOP: i32 = 183;
const TAB_WIDGETS: i32 = 184;
const OPTIMIZER_PRESET: i32 = 190;
const AUTO_OPTIMIZE_TOGGLE: i32 = 191;
const FILTER_ALL: i32 = 196;
const FILTER_FAVORITES: i32 = 197;
const FILTER_PINNED: i32 = 198;
const FIT_FILL: i32 = 245;
const FIT_FIT: i32 = 246;
const FIT_STRETCH: i32 = 247;
const SPEED_SLIDER: i32 = 248;
const SPEED_VALUE: i32 = 249;
const FIT_CENTER: i32 = 254;
const MONITOR_MODE_COMBO: i32 = 255;
const FPS_CAP_NATIVE: i32 = 256;
const FPS_CAP_30: i32 = 257;
const FPS_CAP_60: i32 = 258;
const FPS_CAP_120: i32 = 259;
const AUDIO_MUTE: i32 = 260;
const AUDIO_VOLUME: i32 = 261;
const AUDIO_VOLUME_VAL: i32 = 262;
const AUDIO_AUTO_OTHER: i32 = 263;
const AUDIO_AUTO_FS: i32 = 264;
const INSPECTOR_PLAYBACK: i32 = 270;
const INSPECTOR_ADJUST: i32 = 271;
const SPEED_RESET: i32 = 272;
const TRANSITION_OFF: i32 = 273;
const TRANSITION_300: i32 = 274;
const TRANSITION_500: i32 = 275;
const TRANSITION_1000: i32 = 276;
const HOTKEYS_TOGGLE: i32 = 280;
const PAUSE_APPS_CYCLE: i32 = 281;
const AUTO_SWITCH_MODE: i32 = 282;
const SET_DAY_WALLPAPER: i32 = 283;
const SET_NIGHT_WALLPAPER: i32 = 284;
const AUTO_SWITCH_HOURS: i32 = 285;
const HOTKEY_SCHEME_COMBO: i32 = 286;
const PAUSE_APPS_EDIT: i32 = 287;
const PAUSE_APPS_SAVE: i32 = 288;
const AUTO_SWITCH_NIGHT_HOUR: i32 = 289;
const CLEAR_DAY_WALLPAPER: i32 = 290;
const CLEAR_NIGHT_WALLPAPER: i32 = 291;

const BTN_TB_STYLE_ISLANDS: i32 = 620;
const BTN_TB_STYLE_SHELF: i32 = 621;
const BTN_TB_STYLE_NOTCH: i32 = 622;
const LBL_TB_RIM: i32 = 624;
const SLD_TB_RIM: i32 = 625;
const CHK_TB_ADAPTIVE_FROST: i32 = 626;
const CHK_TB_COMPACT: i32 = 627;
const BTN_SM_STYLE_FLOATING: i32 = 628;
const BTN_SM_STYLE_FRAME: i32 = 629;
const BTN_SM_STYLE_OBSIDIAN: i32 = 630;
const LBL_SM_FLOAT_GAP: i32 = 631;
const SLD_SM_FLOAT_GAP: i32 = 632;
const BTN_SM_MINIMAL_PRESET: i32 = 633;

const BTN_DESKTOP_TAB_TOP_BAR: i32 = 640;
const CHK_TOPBAR_ENABLED: i32 = 641;
const BTN_TOPBAR_RESTORE: i32 = 642;
const LBL_TOPBAR_STATUS: i32 = 643;
const BTN_TOPBAR_MODE_BASE: i32 = 644;
const BTN_TOPBAR_SURFACE_BASE: i32 = 647;
const LBL_TOPBAR_OPACITY: i32 = 651;
const SLD_TOPBAR_OPACITY: i32 = 652;
const CHK_TOPBAR_MEDIA: i32 = 653;
const CHK_TOPBAR_MEDIA_PLAYING: i32 = 654;
const CHK_TOPBAR_BRIGHTNESS: i32 = 655;
const CHK_TOPBAR_VOLUME: i32 = 656;
const CHK_TOPBAR_CLOCK: i32 = 657;
const CHK_TOPBAR_CLOCK_24H: i32 = 815;
const CHK_TOPBAR_BATTERY: i32 = 658;
const CHK_TOPBAR_NOTIFS: i32 = 659;
const CHK_TOPBAR_QUICK: i32 = 660;
const CHK_TOPBAR_ALL_MONS: i32 = 661;
const LBL_TOPBAR_HEIGHT: i32 = 662;
const SLD_TOPBAR_HEIGHT: i32 = 663;
const CHK_TOPBAR_HIDE_FS: i32 = 664;

const BTN_ADD_WEB_URL: i32 = 671;

const BTN_TOPBAR_SURFACE_FRAME: i32 = 734;
const BTN_TOPBAR_SCALE_BASE: i32 = 739;
const BTN_TOPBAR_GLOW_BASE: i32 = 743;
const CHK_TOPBAR_SHELF: i32 = 751;
const CHK_TOPBAR_MINIMAL: i32 = 752;
const BTN_TOPBAR_MODE_SPLIT: i32 = 780;
const BTN_TOPBAR_MODE_ORB: i32 = 781;
const TOPBAR_MODE_IDS: [i32; 5] = [
    BTN_TOPBAR_MODE_BASE,
    BTN_TOPBAR_MODE_BASE + 1,
    BTN_TOPBAR_MODE_SPLIT,
    BTN_TOPBAR_MODE_ORB,
    BTN_TOPBAR_MODE_BASE + 2,
];
const TOPBAR_SURFACE_IDS: [i32; 5] = [
    BTN_TOPBAR_SURFACE_BASE,
    BTN_TOPBAR_SURFACE_BASE + 1,
    BTN_TOPBAR_SURFACE_BASE + 2,
    BTN_TOPBAR_SURFACE_BASE + 3,
    BTN_TOPBAR_SURFACE_FRAME,
];

const TB_STYLE_IDS: [i32; 9] = [
    BTN_TB_STYLE_BASE,
    BTN_TB_STYLE_BLUR,
    BTN_TB_STYLE_ACRYLIC,
    BTN_TB_STYLE_OPAQUE,
    BTN_TB_STYLE_BASE + 1,
    BTN_TB_STYLE_BASE + 2,
    BTN_TB_STYLE_ISLANDS,
    BTN_TB_STYLE_SHELF,
    BTN_TB_STYLE_NOTCH,
];

fn tb_style_btn_id(idx: usize) -> i32 {
    TB_STYLE_IDS.get(idx).copied().unwrap_or(BTN_TB_STYLE_BASE)
}

fn tb_style_index(id: i32) -> Option<usize> {
    TB_STYLE_IDS.iter().position(|&cand| cand == id)
}

fn sm_style_btn_id(idx: usize) -> i32 {
    if idx < 3 {
        BTN_SM_STYLE_BASE + idx as i32
    } else {
        BTN_SM_STYLE_FLOATING + (idx - 3) as i32
    }
}

fn sm_style_index(id: i32) -> Option<usize> {
    if (BTN_SM_STYLE_BASE..BTN_SM_STYLE_BASE + 3).contains(&id) {
        Some((id - BTN_SM_STYLE_BASE) as usize)
    } else if (BTN_SM_STYLE_FLOATING..=BTN_SM_STYLE_OBSIDIAN).contains(&id) {
        Some(3 + (id - BTN_SM_STYLE_FLOATING) as usize)
    } else {
        None
    }
}

const CHK_TB_ENABLED: i32 = 400;
const BTN_TB_RESTORE: i32 = 401;
const BTN_TB_STYLE_BASE: i32 = 402;
const LBL_TB_OPACITY: i32 = 407;
const SLD_TB_OPACITY: i32 = 408;
const CHK_TB_FLOATING: i32 = 416;
const CHK_TB_HIDE_BORDER: i32 = 417;
const LBL_TB_STATUS: i32 = 419;
const CHK_TB_MAXIMIZED: i32 = 420;
const LBL_TB_RADIUS: i32 = 422;
const SLD_TB_RADIUS: i32 = 423;

const BTN_DESKTOP_TAB_TB: i32 = 460;
const BTN_DESKTOP_TAB_SM: i32 = 461;
const CHK_SM_ENABLED: i32 = 462;
const BTN_SM_RESTORE: i32 = 463;
const LBL_SM_STATUS: i32 = 464;
const BTN_SM_STYLE_BASE: i32 = 465;
const LBL_SM_OPACITY: i32 = 468;
const SLD_SM_OPACITY: i32 = 469;
const BTN_SM_SIZE_BASE: i32 = 470;
const CHK_SM_HIDE_REC: i32 = 473;
const CHK_SM_HIDE_ALL: i32 = 474;
const CHK_SM_HIDE_SEARCH: i32 = 475;
const CHK_SM_HIDE_FOOTER: i32 = 476;
const LBL_SM_RADIUS: i32 = 477;
const SLD_SM_RADIUS: i32 = 478;
const CHK_WGT_ENABLED: i32 = 500;
const BTN_WGT_LOCK_ALL: i32 = 501;
const LBL_WGT_STATUS: i32 = 502;
const BTN_WGT_CAT_BASE: i32 = 503; // 503..=505

fn wgt_cat_btn_id(idx: usize) -> i32 {
    BTN_WGT_CAT_BASE + idx as i32
}

fn wgt_cat_index(id: i32) -> Option<i32> {
    if (BTN_WGT_CAT_BASE..BTN_WGT_CAT_BASE + 3).contains(&id) {
        Some(id - BTN_WGT_CAT_BASE)
    } else {
        None
    }
}
const LST_WGT_CATALOG: i32 = 508;
const BTN_WGT_ADD: i32 = 509;
const LST_WGT_ACTIVE: i32 = 511;
const BTN_WGT_TOGGLE_VIS: i32 = 512;
const BTN_WGT_REMOVE: i32 = 513;
const BTN_WGT_CLEAR_ALL: i32 = 514;
const LBL_WGT_SELECTED: i32 = 515;
const CHK_WGT_LOCK_ONE: i32 = 516;
const BTN_WGT_SNAP_CENTER: i32 = 517;
const BTN_WGT_SURF_BASE: i32 = 518; // 518..=521
const CMB_WGT_TEXT_MODE: i32 = 528;
const CMB_WGT_SNAP: i32 = 529;
const LBL_WGT_SCALE: i32 = 530;
const SLD_WGT_SCALE: i32 = 531;
const LBL_WGT_OPACITY: i32 = 532;
const SLD_WGT_OPACITY: i32 = 533;
const LBL_WGT_PARAM: i32 = 534;
const EDT_WGT_PARAM: i32 = 535;
const BTN_WGT_PARAM_SAVE: i32 = 536;
const BTN_WGT_PARAM_BROWSE: i32 = 537;
const BTN_WGT_PARAM_RESET: i32 = 538;
const BTN_WGT_CAT_ALL: i32 = 539;
const CMB_WGT_VISIBILITY: i32 = 540;
const BTN_WGT_SAVE_PRESET: i32 = 541;
const BTN_WGT_LINK_PRESET: i32 = 542;

/// Returns the fixed pixel row height for each list control.
fn list_row_height(id: i32) -> f32 {
    match id {
        LIBRARY_LIST => LIBRARY_ROW_HEIGHT,
        LST_WGT_CATALOG => WGT_CATALOG_ROW_HEIGHT,
        _ => WGT_ACTIVE_ROW_HEIGHT,
    }
}

const WGT_CATEGORIES: &[(&str, &str)] = &[
    ("clocks", "Clocks"),
    ("system", "Stats"),
    ("github", "Feeds"),
];

fn fmt_color_btn(prefix: &str, opt_rgb: Option<u32>) -> String {
    match opt_rgb {
        Some(rgb) => format!("{prefix} · #{:06X}", rgb & 0x00FF_FFFF),
        None => format!("{prefix} · Auto"),
    }
}

const WGT_UI_SURFACES: &[(&str, &str)] = &[
    ("auto", "Auto"),
    ("glass", "Glass"),
    ("nothing", "Nothing"),
    ("clear", "Clear"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Label,
    Button,
    Edit,
    Combo,
    Slider,
    List,
}

#[derive(Clone)]
struct Widget {
    id: i32,
    kind: Kind,
    text: String,
    hint: String,
    name: String,
    items: Vec<String>,
    selected: i32,
    top: i32,
    value: i32,
    low: i32,
    high: i32,
    limit: usize,
    enabled: bool,
    visible: bool,
    select_all: bool,
    rect: Rect,
    pane: Pane,
}

impl Widget {
    fn new(id: i32, kind: Kind, text: &str) -> Self {
        Self {
            id,
            kind,
            text: text.into(),
            hint: String::new(),
            name: text.into(),
            items: Vec::new(),
            selected: -1,
            top: 0,
            value: 0,
            low: 0,
            high: 100,
            limit: 512,
            enabled: true,
            visible: false,
            select_all: false,
            rect: Rect::default(),
            pane: Pane::Shell,
        }
    }
}

struct JobResult {
    action: String,
    error: String,
    preview: Json,
    repair_preview: Json,
    prepared_preview: Json,
    applied_path: String,
    applied_source_path: String,
    reply: Json,
    plan: Json,
    outputs: Vec<OutputMapping>,
    mapped: bool,
    startup_enabled: Option<bool>,
    stills: Vec<(String, Arc<Still>)>,
}

struct JobContext {
    path: String,
    repair_path: String,
    poster: String,
    output: String,
    identity: String,
    fit: String,
    rotation: u16,
    monitor_mode: String,
    settings: PlaybackSettings,
    metadata: Json,
    plan: Json,
    playlist_id: String,
    map: bool,
    preset: String,
    choice: String,
    fix_fit: bool,
    auto_optimize: bool,
    existing_prepared_path: String,
    existing_prepared_poster: String,
    display: Option<OutputMapping>,
    stills: Vec<(String, bool)>,
    taskbar: TaskbarSettings,
    top_bar: TopBarSettings,
    start_menu: StartMenuSettings,
    shell_panels: ShellPanelsSettings,
    explorer: ExplorerSettings,
    widgets: WidgetsSettings,
    startup_target: Option<bool>,
    cancellation: Arc<AtomicBool>,
}

struct JobApartment {
    uninitialize: bool,
}

impl JobApartment {
    fn new() -> Result<Self> {
        let result = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_MULTITHREADED,
            )
        };
        let changed_mode = windows::core::HRESULT(0x8001_0106u32 as i32);
        if result.is_err() && result != changed_mode {
            return Err(Error::new("Background COM apartment"));
        }
        Ok(Self {
            uninitialize: result.is_ok(),
        })
    }
}

impl Drop for JobApartment {
    fn drop(&mut self) {
        if self.uninitialize {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

const WIN10_START_MENU_NOTE: &str = "Windows 11 required · Native Windows 10 Start Menu is kept";

fn start_menu_supported() -> bool {
    krack_win::session::windows_build() >= 22000
}

fn default_start_menu_status() -> String {
    if start_menu_supported() {
        "Default Windows Start Menu".into()
    } else {
        WIN10_START_MENU_NOTE.into()
    }
}

type UpdateDownloadResult = std::result::Result<(PathBuf, String), String>;

struct App {
    window: HWND,
    dpi: u32,
    directory: PathBuf,
    identity: krack_win::ipc::Identity,
    library: Library,
    path: String,
    relinking: String,
    relink_selection: String,
    selected_output: String,
    fit: String,
    rotation: u16,
    dark_theme: bool,
    anim_nav_slot: f32,
    anim_desktop_slot: f32,
    anim_prefs_slot: f32,
    anim_inspector_slot: f32,
    anim_last_step: Option<Instant>,
    monitor_mode: String,
    startup_enabled: bool,
    selection_error: String,
    current_asset: String,
    preview: Json,
    optimization: Json,
    optimizer_choice: String,
    outputs: Vec<OutputMapping>,
    library_view: Vec<usize>,
    playlists: Vec<Playlist>,
    lib_rotate_seconds: u32,
    lib_rotate_shuffle: bool,
    drafts: BTreeMap<String, OutputAssignment>,
    settings: PlaybackSettings,
    running: bool,
    paused_now: bool,
    playback_active: bool,
    busy: bool,
    active_job: String,
    pending_action: String,
    closing: bool,
    close_requested: bool,
    initialized: bool,
    mapping_dirty: bool,
    still_dirty: bool,
    live_pending: bool,
    tb_pending: bool,
    top_bar_pending: bool,
    sm_pending: bool,
    panels_pending: bool,
    explorer_pending: bool,
    widgets_pending: bool,
    queued_taskbar_action: Option<&'static str>,
    queued_top_bar_action: Option<&'static str>,
    queued_start_menu_action: Option<&'static str>,
    queued_shell_panels_action: Option<&'static str>,
    queued_explorer_action: Option<&'static str>,
    queued_widgets_action: Option<&'static str>,
    queued_startup_target: Option<bool>,
    queued_status: bool,
    pending_startup_target: Option<bool>,
    last_ui_refresh_poll: Option<Instant>,
    conversion_serial: u32,
    cancel: Arc<AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
    result: Arc<Mutex<Option<JobResult>>>,
    canvas: Canvas,
    scene: Scene,
    controls: BTreeMap<i32, Widget>,
    center_scroll: [i32; 5],
    right_scroll: [i32; 5],
    taskbar: TaskbarSettings,
    top_bar: TopBarSettings,
    start_menu: StartMenuSettings,
    shell_panels: ShellPanelsSettings,
    explorer: ExplorerSettings,
    widgets: WidgetsSettings,
    taskbar_status_text: String,
    top_bar_status_text: String,
    start_menu_status_text: String,
    shell_panels_status_text: String,
    explorer_status_text: String,
    widgets_status_text: String,
    recording_top_bar_hotkey: bool,
    wgt_category_filter: i32,
    wgt_catalog_view: Vec<usize>,
    wgt_loaded_uid: String,
    wgt_inspect_catalog: bool,
    wgt_configuring: bool,
    wgt_thumbs: BTreeMap<String, Arc<Still>>,
    wgt_preview_key: String,
    wgt_preview_still: Option<Arc<Still>>,
    wgt_preview_summary: String,
    page: i32,
    inspector_tab: i32,
    desktop_tab: i32,
    prefs_tab: i32,
    top_bar_preview_expanded: bool,
    shell_preview_icons: Vec<(String, Option<Arc<Still>>)>,
    shell_preview_loaded: bool,
    library_filter: i32,
    focused: i32,
    hovered: i32,
    hovered_item: i32,
    pressed: i32,
    popup: i32,
    popup_top: i32,
    popup_selected: i32,
    popup_rect: Rect,
    drag_pane: i32,
    drag_start: f32,
    drag_offset: f32,
    last_status: Json,
    top_bar_custom_palette: [COLORREF; 16],
    thumbnail: Option<Arc<Still>>,
    preview_bitmap: Option<Arc<Still>>,
    preview_path: String,
    library_bitmaps: BTreeMap<String, Arc<Still>>,
    import_queue: Vec<String>,
    repair_queue: Vec<String>,
    repair_target: String,
    pending_selection: String,
    pending_selection_apply: bool,
    fix_fit_pending: bool,
    pending_high_surrogate: Option<u16>,
    accessible: Option<IAccessible>,
    accessibility_state: Arc<accessibility::AccessibilityState>,
    available_update: Option<UpdateInfo>,
    update_pending: Arc<Mutex<Option<Option<UpdateInfo>>>>,
    update_anim_epoch: Instant,
    update_modal_open: bool,
    update_modal_hover: i32,
    update_modal_pressed: i32,
    update_install_state: render::UpdateInstallState,
    update_dl_progress: Arc<Mutex<(u64, u64)>>,
    update_dl_result: Arc<Mutex<Option<UpdateDownloadResult>>>,
    auto_optimize_wallpapers: bool,
    replace_uncompressed_on_optimize: bool,
    setup_modal_open: bool,
    setup_draft: SetupRecommendations,
    setup_modal_hover: i32,
    setup_modal_pressed: i32,
    web_url_modal_open: bool,
    web_url_input: String,
    web_url_hover: i32,
    web_url_pressed: i32,
    web_modal_preview_key: String,
    web_modal_preview_gen: u64,
    web_modal_preview_loading: bool,
    web_modal_preview_still: Option<Arc<Still>>,
    web_modal_preview_title: String,
    web_modal_preview_poster: String,
    web_modal_preview_rx: Arc<Mutex<Option<WebModalPreviewResult>>>,
    capture_mode: bool,
    static_capture_glow: bool,
    minimized: bool,
    window_active: bool,
    paint_retries: u8,
    anim_epoch: Instant,
    cursor_pos: (f32, f32),
    cursor_inside: bool,
    _com: UiCom,
}

static OBSERVED: AtomicPtr<App> = AtomicPtr::new(std::ptr::null_mut());
static LAYOUT_PENDING: AtomicBool = AtomicBool::new(false);
static CLOSE_PENDING: AtomicBool = AtomicBool::new(false);
static PAINT_DEFERRED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static UI_ACTIVE: Cell<bool> = const { Cell::new(false) };
    static DEFERRED_MESSAGES: RefCell<Vec<(u32, WPARAM, LPARAM)>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn ui_active() -> bool {
    UI_ACTIVE.with(|active| active.get())
}

fn original_source_candidate(
    entries: &[Json],
    path: &str,
    preview: &Json,
) -> Option<(Option<usize>, String)> {
    if let Some(orig_idx) = original_of_automatic_copy(entries, path) {
        let orig = text(&entries[orig_idx], "path", "");
        if !orig.is_empty() {
            return Some((Some(orig_idx), orig));
        }
    }
    let orig = text(preview, "original_path", "");
    if !orig.is_empty() {
        let idx = entries.iter().position(|entry| text(entry, "path", "") == orig);
        return Some((idx, orig));
    }
    None
}

fn clamp_list_scroll(top: i32, selected: i32, item_count: usize, visible_rows: i32) -> i32 {
    let rows = visible_rows.max(1);
    let max_top = (item_count as i32 - rows).max(0);
    let mut next = top.clamp(0, max_top);
    if selected >= 0 && (selected as usize) < item_count {
        if selected < next {
            next = selected;
        } else if selected >= next + rows {
            next = (selected - rows + 1).clamp(0, max_top);
        }
    }
    next
}

struct UiCom {
    uninitialize: bool,
}

impl UiCom {
    fn new() -> Result<Self> {
        let result = unsafe {
            windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            )
        };
        let changed_mode = windows::core::HRESULT(0x8001_0106u32 as i32);
        if result.is_err() && result != changed_mode {
            return Err(Error::new("Control COM apartment"));
        }
        Ok(Self {
            uninitialize: result.is_ok(),
        })
    }
}

impl Drop for UiCom {
    fn drop(&mut self) {
        if self.uninitialize {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

struct UiGuard;

impl UiGuard {
    fn enter() -> Self {
        UI_ACTIVE.with(|active| active.set(true));
        Self
    }
}

impl Drop for UiGuard {
    fn drop(&mut self) {
        UI_ACTIVE.with(|active| active.set(false));
    }
}

fn lo_word(value: LPARAM) -> i32 {
    (value.0 as u32 & 0xFFFF) as u16 as i16 as i32
}

fn hi_word(value: LPARAM) -> i32 {
    ((value.0 as u32 >> 16) & 0xFFFF) as u16 as i16 as i32
}

fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

fn decode_char(unit: u16, pending_high: &mut Option<u16>) -> Option<char> {
    if (0xD800..=0xDBFF).contains(&unit) {
        *pending_high = Some(unit);
        return None;
    }
    if (0xDC00..=0xDFFF).contains(&unit) {
        let high = pending_high.take()?;
        let scalar = 0x10000 + ((u32::from(high) - 0xD800) << 10) + (u32::from(unit) - 0xDC00);
        return char::from_u32(scalar);
    }
    *pending_high = None;
    char::from_u32(u32::from(unit))
}

fn clean_pasted_text(raw: &str, limit: usize) -> String {
    let mut result = String::new();
    for ch in raw.chars() {
        if ch.is_control() {
            if (ch == '\r' || ch == '\n' || ch == '\t')
                && !result.is_empty()
                && !result.ends_with(' ')
            {
                result.push(' ');
            }
            continue;
        }
        if utf16_len(&result) + ch.len_utf16() > limit {
            break;
        }
        result.push(ch);
    }
    result
}

fn clipboard_text(window: HWND) -> Option<String> {
    unsafe {
        if OpenClipboard(Some(window)).is_err() {
            return None;
        }
        let value = (|| {
            let handle = GetClipboardData(u32::from(CF_UNICODETEXT.0)).ok()?;
            let pointer = GlobalLock(HGLOBAL(handle.0)) as *const u16;
            if pointer.is_null() {
                return None;
            }
            let mut length = 0usize;
            while length < 1_048_576 && *pointer.add(length) != 0 {
                length += 1;
            }
            let slice = std::slice::from_raw_parts(pointer, length);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(HGLOBAL(handle.0));
            Some(text)
        })();
        let _ = CloseClipboard();
        value
    }
}

fn set_clipboard_text(window: HWND, text: &str) {
    unsafe {
        if OpenClipboard(Some(window)).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        let mut wide: Vec<u16> = text.encode_utf16().collect();
        wide.push(0);
        if let Ok(handle) = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) {
            let pointer = GlobalLock(handle) as *mut u16;
            if !pointer.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), pointer, wide.len());
                let _ = GlobalUnlock(handle);
                if SetClipboardData(u32::from(CF_UNICODETEXT.0), Some(HANDLE(handle.0))).is_err() {
                    let _ = windows::Win32::Foundation::GlobalFree(Some(handle));
                }
            } else {
                let _ = windows::Win32::Foundation::GlobalFree(Some(handle));
            }
        }
        let _ = CloseClipboard();
    }
}

fn text(value: &Json, key: &str, fallback: &str) -> String {
    value
        .str_field(key)
        .map(str::to_string)
        .unwrap_or_else(|| fallback.to_string())
}

fn number(value: &Json, key: &str) -> f64 {
    value.num_field(key).unwrap_or(0.0)
}

#[cfg(test)]
fn selected_output_row(row: &Json, selected: &str) -> bool {
    selected_output_row_in(row, selected, 0)
}

fn selected_output_row_in(row: &Json, selected: &str, total_outputs: usize) -> bool {
    selected.is_empty()
        || (selected == PRIMARY_TARGET && (flag(row, "primary") || total_outputs == 1))
        || text(row, "monitor", "") == selected
        || text(row, "target", "") == selected
}

fn flag(value: &Json, key: &str) -> bool {
    value.bool_field(key).unwrap_or(false)
}

fn executable() -> Result<PathBuf> {
    paths::executable()
}

fn guid_string() -> String {
    let guid = unsafe { windows::Win32::System::Com::CoCreateGuid() }.unwrap_or_default();
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        guid.data1,
        guid.data2,
        guid.data3,
        guid.data4[0],
        guid.data4[1],
        guid.data4[2],
        guid.data4[3],
        guid.data4[4],
        guid.data4[5],
        guid.data4[6],
        guid.data4[7]
    )
}

impl App {
    fn create(capture_mode: bool) -> Result<Box<Self>> {
        let com = UiCom::new()?;
        let accessibility_state = Arc::new(accessibility::AccessibilityState::default());
        let directory = paths::data_directory()?;
        let identity = local_identity()?;
        let library = Library::open()?;
        let mut app = Box::new(Self {
            window: HWND::default(),
            dpi: 96,
            directory,
            identity,
            library,
            path: String::new(),
            relinking: String::new(),
            relink_selection: String::new(),
            selected_output: String::new(),
            fit: "fill".into(),
            rotation: 0,
            dark_theme: true,
            anim_nav_slot: 0.0,
            anim_desktop_slot: 0.0,
            anim_prefs_slot: 0.0,
            anim_inspector_slot: 0.0,
            anim_last_step: None,
            monitor_mode: "per-monitor".into(),
            startup_enabled: false,
            selection_error: String::new(),
            current_asset: String::new(),
            preview: Json::Null,
            optimization: Json::Null,
            optimizer_choice: "efficient".into(),
            outputs: Vec::new(),
            library_view: Vec::new(),
            playlists: Vec::new(),
            lib_rotate_seconds: 0,
            lib_rotate_shuffle: false,
            drafts: BTreeMap::new(),
            settings: PlaybackSettings::default(),
            running: false,
            paused_now: false,
            playback_active: false,
            busy: false,
            active_job: String::new(),
            pending_action: String::new(),
            closing: false,
            close_requested: false,
            initialized: false,
            mapping_dirty: false,
            still_dirty: true,
            live_pending: false,
            tb_pending: false,
            top_bar_pending: false,
            sm_pending: false,
            panels_pending: false,
            explorer_pending: false,
            widgets_pending: false,
            queued_taskbar_action: None,
            queued_top_bar_action: None,
            queued_start_menu_action: None,
            queued_shell_panels_action: None,
            queued_explorer_action: None,
            queued_widgets_action: None,
            queued_startup_target: None,
            queued_status: false,
            pending_startup_target: None,
            last_ui_refresh_poll: None,
            conversion_serial: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            worker: None,
            result: Arc::new(Mutex::new(None)),
            canvas: Canvas::new(),
            scene: Scene::default(),
            controls: BTreeMap::new(),
            center_scroll: [0; 5],
            right_scroll: [0; 5],
            taskbar: TaskbarSettings::default(),
            top_bar: TopBarSettings::default(),
            start_menu: StartMenuSettings::default(),
            shell_panels: ShellPanelsSettings::default(),
            explorer: ExplorerSettings::default(),
            widgets: WidgetsSettings::default(),
            taskbar_status_text: "Taskbar Glass · Ready".into(),
            top_bar_status_text: "Dynamic Island · Ready".into(),
            start_menu_status_text: default_start_menu_status(),
            shell_panels_status_text: "Ready · Notification & Control Center".into(),
            explorer_status_text: "Ready · Open File Explorer to attach".into(),
            widgets_status_text: "Desktop Widgets · Ready".into(),
            recording_top_bar_hotkey: false,
            wgt_category_filter: -1,
            wgt_catalog_view: Vec::new(),
            wgt_loaded_uid: String::new(),
            wgt_inspect_catalog: false,
            wgt_configuring: false,
            wgt_thumbs: BTreeMap::new(),
            wgt_preview_key: String::new(),
            wgt_preview_still: None,
            wgt_preview_summary: String::new(),
            page: 0,
            inspector_tab: INSPECTOR_TAB_PLAYBACK,
            desktop_tab: DESKTOP_TAB_TASKBAR,
            prefs_tab: PREFS_TAB_GENERAL,
            top_bar_preview_expanded: true,
            shell_preview_icons: Vec::new(),
            shell_preview_loaded: false,
            library_filter: 0,
            focused: 0,
            hovered: 0,
            hovered_item: -1,
            pressed: 0,
            popup: 0,
            popup_top: 0,
            popup_selected: 0,
            popup_rect: Rect::default(),
            drag_pane: 0,
            drag_start: 0.0,
            drag_offset: 0.0,
            last_status: Json::Object(Default::default()),
            top_bar_custom_palette: [COLORREF(0x00EAE6E6); 16],
            thumbnail: None,
            preview_bitmap: None,
            preview_path: String::new(),
            library_bitmaps: BTreeMap::new(),
            import_queue: Vec::new(),
            repair_queue: Vec::new(),
            repair_target: String::new(),
            pending_selection: String::new(),
            pending_selection_apply: false,
            fix_fit_pending: false,
            pending_high_surrogate: None,
            accessible: None,
            accessibility_state: accessibility_state.clone(),
            available_update: updates::load_state().available,
            update_pending: Arc::new(Mutex::new(None)),
            update_anim_epoch: Instant::now(),
            update_modal_open: false,
            update_modal_hover: 0,
            update_modal_pressed: 0,
            update_install_state: render::UpdateInstallState::Idle,
            update_dl_progress: Arc::new(Mutex::new((0, 0))),
            update_dl_result: Arc::new(Mutex::new(None)),
            auto_optimize_wallpapers: true,
            replace_uncompressed_on_optimize: false,
            setup_modal_open: false,
            setup_draft: SetupRecommendations::defaults_for_platform(
                krack_win::session::windows_build(),
            ),
            setup_modal_hover: 0,
            setup_modal_pressed: 0,
            web_url_modal_open: false,
            web_url_input: String::new(),
            web_url_hover: 0,
            web_url_pressed: 0,
            web_modal_preview_key: String::new(),
            web_modal_preview_gen: 0,
            web_modal_preview_loading: false,
            web_modal_preview_still: None,
            web_modal_preview_title: String::new(),
            web_modal_preview_poster: String::new(),
            web_modal_preview_rx: Arc::new(Mutex::new(None)),
            capture_mode,
            static_capture_glow: false,
            minimized: false,
            window_active: true,
            paint_retries: 0,
            anim_epoch: Instant::now(),
            cursor_pos: (0.0, 0.0),
            cursor_inside: false,
            _com: com,
        });
        app.read_selection()?;
        OBSERVED.store(&mut *app as *mut App, Ordering::SeqCst);
        let app_pointer = &mut *app as *mut App;
        app.accessibility_state
            .app
            .store(app_pointer, Ordering::Release);
        if let Err(error) = app.initialize() {
            OBSERVED.store(std::ptr::null_mut(), Ordering::SeqCst);
            return Err(error);
        }
        Ok(app)
    }

    fn initialize(&mut self) -> Result<()> {
        let _active = UiGuard::enter();
        let class_name = to_wide("KRACKControl");
        let module = unsafe { GetModuleHandleW(None) }.map_err(|_| Error::new("App location"))?;
        let instance = windows::Win32::Foundation::HINSTANCE(module.0);
        let (big_icon, small_icon) = krack_win::icon::load_app_icons(instance);
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            hInstance: instance,
            lpfnWndProc: Some(window_proc),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default(),
            hIcon: big_icon,
            hIconSm: small_icon,
            style: CS_DBLCLKS,
            ..Default::default()
        };
        let atom = unsafe { RegisterClassExW(&class) };
        if atom == 0 && krack_win::error::last_error() != 1410 {
            return Err(krack_win::error::win32_error(
                "Register control app",
                krack_win::error::last_error(),
            ));
        }
        let title = to_wide("KRACK");
        self.window = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                PCWSTR(class_name.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                1080,
                790,
                None,
                None,
                Some(instance),
                None,
            )
        }
        .map_err(|_| {
            krack_win::error::win32_error(
                "Open KRACK",
                krack_win::error::last_error(),
            )
        })?;
        krack_win::icon::apply_window_icons(self.window, big_icon, small_icon);
        self.dpi = dpi_for_window(self.window);
        unsafe {
            DragAcceptFiles(self.window, true);
        }
        self.create_controls();
        self.place();
        self.size_window(None);
        self.place();
        let mut wr = RECT::default();
        let mut cr = RECT::default();
        unsafe {
            let _ = GetWindowRect(self.window, &mut wr);
            let _ = GetClientRect(self.window, &mut cr);
        }
        self.apply_dark_chrome();
        self.set_controls();
        self.refresh_library();
        self.queue_library_repairs();
        self.sync_library_autorotate_playlist();
        if let Some(index) = self.library.find(&self.path) {
            self.select_library(index, false);
        }
        self.enabled();
        self.initialized = true;
        self.sync_update_badge();
        self.spawn_update_check();
        self.maybe_open_setup_modal();
        unsafe {
            let _ = ShowWindow(self.window, SW_SHOW);
        }
        self.sync_anim_timer();
        self.repaint();
        LAYOUT_PENDING.store(false, Ordering::Release);
        self.job("status", true);
        Ok(())
    }

    fn apply_dark_chrome(&self) {
        let dark: BOOL = BOOL(i32::from(self.dark_theme));
        let pal = render::ui_palette(self.dark_theme);
        if unsafe {
            DwmSetWindowAttribute(
                self.window,
                DWMWINDOWATTRIBUTE(20),
                &dark as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<BOOL>() as u32,
            )
        }
        .is_err()
        {
            let _ = unsafe {
                DwmSetWindowAttribute(
                    self.window,
                    DWMWINDOWATTRIBUTE(19),
                    &dark as *const _ as *const core::ffi::c_void,
                    std::mem::size_of::<BOOL>() as u32,
                )
            };
        }
        let caption = COLORREF(pal.bg);
        let caption_text = COLORREF(pal.text);
        let border = COLORREF(pal.border);
        let corner: u32 = 2;
        let _ = unsafe {
            DwmSetWindowAttribute(
                self.window,
                DWMWINDOWATTRIBUTE(33),
                &corner as *const _ as *const core::ffi::c_void,
                4,
            )
        };
        let _ = unsafe {
            DwmSetWindowAttribute(
                self.window,
                DWMWINDOWATTRIBUTE(35),
                &caption as *const _ as *const core::ffi::c_void,
                4,
            )
        };
        let _ = unsafe {
            DwmSetWindowAttribute(
                self.window,
                DWMWINDOWATTRIBUTE(36),
                &caption_text as *const _ as *const core::ffi::c_void,
                4,
            )
        };
        let _ = unsafe {
            DwmSetWindowAttribute(
                self.window,
                DWMWINDOWATTRIBUTE(34),
                &border as *const _ as *const core::ffi::c_void,
                4,
            )
        };
    }

    fn add(&mut self, kind: Kind, title: &str, id: i32) -> &mut Widget {
        let widget = Widget::new(id, kind, title);
        self.controls.insert(id, widget);
        self.controls.get_mut(&id).unwrap()
    }

    fn control(&self, id: i32) -> Option<&Widget> {
        self.controls.get(&id)
    }

    fn control_mut(&mut self, id: i32) -> Option<&mut Widget> {
        self.controls.get_mut(&id)
    }
}

fn control_specs() -> Vec<(Kind, &'static str, i32)> {
    vec![
        (Kind::Button, "Add wallpaper", BROWSE),
        (Kind::Button, "Remove", REMOVE_ITEM),
        (Kind::List, "", LIBRARY_LIST),
        (Kind::Combo, "", OUTPUT_COMBO),
        (Kind::Button, "Apply", APPLY),
        (Kind::Label, "Checking status…", STATUS_TITLE),
        (Kind::Label, "", STATUS_DETAIL),
        (Kind::Button, "Pause", PAUSE_BUTTON),
        (Kind::Button, "Restore", STOP_BUTTON),
        (Kind::Button, "Refresh status", REFRESH_STATUS),
        (Kind::Combo, "", FULLSCREEN_COMBO),
        (Kind::Combo, "", FOCUS_COMBO),
        (Kind::Combo, "", COVERED_COMBO),
        (Kind::Combo, "", POWER_COMBO),
        (Kind::Edit, "", SEARCH_BOX),
        (Kind::Combo, "", SORT_COMBO),
        (Kind::Button, "Favorite", FAVORITE_BUTTON),
        (Kind::Button, "Pin", PIN_BUTTON),
        (Kind::Button, "Up", LIBRARY_UP),
        (Kind::Button, "Down", LIBRARY_DOWN),
        (Kind::Combo, "", PRESET_COMBO),
        (Kind::Button, "Start with Windows", STARTUP_BUTTON),
        (Kind::Combo, "", OPTIMIZER_PRESET),
        (Kind::Button, "[x] Auto-optimize", AUTO_OPTIMIZE_TOGGLE),
        (Kind::Button, "Cancel", CANCEL_CONVERSION),
        (Kind::Button, "Use original", PLAY_ORIGINAL),
        (Kind::Button, "Use copy", PLAY_PREPARED),
        (Kind::Button, "Remove copy", REMOVE_PREPARED),
        (Kind::Button, "Relink", RELINK_SOURCE),
        (Kind::Button, "Analyze", OPTIMIZE_BUTTON),
        (Kind::Button, "Create copy", CONVERT_BUTTON),
        (
            Kind::Label,
            "Creates an optional lightweight copy for lower GPU use. Original stays untouched.",
            OPTIMIZATION_INFO,
        ),
        (Kind::Button, "Fill", FIT_FILL),
        (Kind::Button, "Fit", FIT_FIT),
        (Kind::Button, "Stretch", FIT_STRETCH),
        (Kind::Button, "Center", FIT_CENTER),
        (Kind::Combo, "", MONITOR_MODE_COMBO),
        (Kind::Button, "Native", FPS_CAP_NATIVE),
        (Kind::Button, "30", FPS_CAP_30),
        (Kind::Button, "60", FPS_CAP_60),
        (Kind::Button, "120", FPS_CAP_120),
        (Kind::Button, "Off", TRANSITION_OFF),
        (Kind::Button, "300ms", TRANSITION_300),
        (Kind::Button, "500ms", TRANSITION_500),
        (Kind::Button, "1s", TRANSITION_1000),
        (Kind::Button, "[x] Mute audio", AUDIO_MUTE),
        (Kind::Slider, "", AUDIO_VOLUME),
        (Kind::Label, "50%", AUDIO_VOLUME_VAL),
        (Kind::Button, "[x] Auto-mute on other audio", AUDIO_AUTO_OTHER),
        (Kind::Button, "[x] Auto-mute in fullscreen", AUDIO_AUTO_FS),
        (Kind::Slider, "", SPEED_SLIDER),
        (Kind::Button, "All", FILTER_ALL),
        (Kind::Button, "Favorites", FILTER_FAVORITES),
        (Kind::Button, "Pinned", FILTER_PINNED),
        (Kind::Button, "Studio", TAB_WALLPAPER),
        (Kind::Button, "Prefs", TAB_TOOLS),
        (Kind::Button, "Desktop", TAB_DESKTOP),
        (Kind::Button, "Widgets", TAB_WIDGETS),
        (Kind::Edit, "1.00", SPEED_VALUE),
        (Kind::Button, "Playback", INSPECTOR_PLAYBACK),
        (Kind::Button, "Adjust", INSPECTOR_ADJUST),
        (Kind::Button, "1×", SPEED_RESET),
        (Kind::Button, "[x] Global hotkeys", HOTKEYS_TOGGLE),
        (Kind::Combo, "", HOTKEY_SCHEME_COMBO),
        (Kind::Edit, "", PAUSE_APPS_EDIT),
        (Kind::Button, "Apply", PAUSE_APPS_SAVE),
        (Kind::Button, "Presets", PAUSE_APPS_CYCLE),
        (Kind::Combo, "", AUTO_SWITCH_MODE),
        (Kind::Combo, "", AUTO_SWITCH_HOURS),
        (Kind::Combo, "", AUTO_SWITCH_NIGHT_HOUR),
        (Kind::Button, "Set Day", SET_DAY_WALLPAPER),
        (Kind::Button, "×", CLEAR_DAY_WALLPAPER),
        (Kind::Button, "Set Night", SET_NIGHT_WALLPAPER),
        (Kind::Button, "×", CLEAR_NIGHT_WALLPAPER),
        (Kind::Button, "", UPDATE_BUTTON),
        (Kind::Button, "Auto-Optimize", BTN_FOOTER_AUTO_OPT),
        (Kind::Button, "[x] Enable taskbar", CHK_TB_ENABLED),
        (Kind::Button, "Reset", BTN_TB_RESTORE),
        (Kind::Button, "Clear", BTN_TB_STYLE_BASE),
        (Kind::Button, "Blur", BTN_TB_STYLE_BLUR),
        (Kind::Button, "Acrylic", BTN_TB_STYLE_ACRYLIC),
        (Kind::Button, "Obsidian", BTN_TB_STYLE_OPAQUE),
        (Kind::Button, "Unified", BTN_TB_STYLE_BASE + 1),
        (Kind::Button, "Tiles", BTN_TB_STYLE_BASE + 2),
        (Kind::Button, "Smooth", BTN_TB_STYLE_ISLANDS),
        (Kind::Button, "Shelf", BTN_TB_STYLE_SHELF),
        (Kind::Button, "Notch", BTN_TB_STYLE_NOTCH),
        (Kind::Label, "Tint / Opacity · 0% (Crystal)", LBL_TB_OPACITY),
        (Kind::Slider, "", SLD_TB_OPACITY),
        (Kind::Label, "Rim Glow · 50%", LBL_TB_RIM),
        (Kind::Slider, "", SLD_TB_RIM),
        (Kind::Button, "[ ] Floating bar", CHK_TB_FLOATING),
        (Kind::Button, "[x] Hide top line", CHK_TB_HIDE_BORDER),
        (Kind::Label, "Default Windows taskbar", LBL_TB_STATUS),
        (Kind::Button, "[ ] Solid when maximized", CHK_TB_MAXIMIZED),
        (Kind::Button, "[x] Adaptive frost", CHK_TB_ADAPTIVE_FROST),
        (Kind::Button, "[ ] Compact height", CHK_TB_COMPACT),
        (Kind::Button, "[x] Tray & right-click menus", CHK_TB_TRAY_MENUS),
        (Kind::Label, "Corner roundness · Auto", LBL_TB_RADIUS),
        (Kind::Slider, "", SLD_TB_RADIUS),
        (Kind::Button, "Taskbar", BTN_DESKTOP_TAB_TB),
        (Kind::Button, "Island", BTN_DESKTOP_TAB_TOP_BAR),
        (Kind::Button, "[ ] Remove original entry after optimize", CHK_REPLACE_UNCOMPRESSED),
        (Kind::Button, "Remove Uncompressed Duplicates", BTN_REMOVE_DUPLICATES),
        (Kind::Button, "URL", BTN_ADD_WEB_URL),
        (Kind::Combo, "", CMB_LIB_AUTOROTATE),
        (Kind::Button, "Shuf", BTN_LIB_SHUFFLE),
        (Kind::Button, "Next ›", BTN_LIB_NEXT),
        (Kind::Button, "General", BTN_PREFS_TAB_GENERAL),
        (Kind::Button, "Automation", BTN_PREFS_TAB_AUTOMATION),
        (Kind::Button, "Adaptive", BTN_PREF_PROF_ADAPTIVE),
        (Kind::Button, "Eco", BTN_PREF_PROF_ECO),
        (Kind::Button, "Cinema", BTN_PREF_PROF_CINEMA),
        (Kind::Button, "Preview: Expanded", BTN_TOPBAR_PREVIEW_MODE),
        (Kind::Button, "Start", BTN_DESKTOP_TAB_SM),
        (Kind::Button, "Panels", BTN_DESKTOP_TAB_PANELS),
        (Kind::Button, "Explorer", BTN_DESKTOP_TAB_EXPLORER),
        (Kind::Button, "Clear", BTN_DESKTOP_THEME_BASE),
        (Kind::Button, "Glass", BTN_DESKTOP_THEME_BASE + 1),
        (Kind::Button, "Frosted", BTN_DESKTOP_THEME_BASE + 2),
        (Kind::Button, "Obsidian", BTN_DESKTOP_THEME_BASE + 3),
        (Kind::Button, "Frame", BTN_DESKTOP_THEME_BASE + 4),
        (Kind::Button, "[ ] Enable Dynamic Island", CHK_TOPBAR_ENABLED),
        (Kind::Button, "Reset", BTN_TOPBAR_RESTORE),
        (Kind::Label, "Dynamic Island off", LBL_TOPBAR_STATUS),
        (Kind::Button, "Notch", BTN_TOPBAR_MODE_BASE),
        (Kind::Button, "Dynamic", BTN_TOPBAR_MODE_BASE + 1),
        (Kind::Button, "Twin", BTN_TOPBAR_MODE_SPLIT),
        (Kind::Button, "Orb", BTN_TOPBAR_MODE_ORB),
        (Kind::Button, "Edge", BTN_TOPBAR_MODE_BASE + 2),
        (Kind::Button, "Glass", BTN_TOPBAR_SURFACE_BASE),
        (Kind::Button, "Adaptive", BTN_TOPBAR_SURFACE_BASE + 1),
        (Kind::Button, "Obsidian", BTN_TOPBAR_SURFACE_BASE + 2),
        (Kind::Button, "Clear", BTN_TOPBAR_SURFACE_BASE + 3),
        (Kind::Button, "Frame", BTN_TOPBAR_SURFACE_FRAME),
        (Kind::Button, "85%", BTN_TOPBAR_SCALE_BASE),
        (Kind::Button, "100%", BTN_TOPBAR_SCALE_BASE + 1),
        (Kind::Button, "115%", BTN_TOPBAR_SCALE_BASE + 2),
        (Kind::Button, "130%", BTN_TOPBAR_SCALE_BASE + 3),
        (Kind::Button, "Auto", BTN_TOPBAR_GLOW_BASE),
        (Kind::Button, "Pick Color · #E6E6EA", BTN_TOPBAR_GLOW_CUSTOM),
        (Kind::Button, "[x] File Drop Shelf", CHK_TOPBAR_SHELF),
        (Kind::Button, "[ ] Minimal idle", CHK_TOPBAR_MINIMAL),
        (Kind::Label, "Opacity · 76%", LBL_TOPBAR_OPACITY),
        (Kind::Slider, "", SLD_TOPBAR_OPACITY),
        (Kind::Button, "[x] Media controls", CHK_TOPBAR_MEDIA),
        (Kind::Button, "[x] Only while playing", CHK_TOPBAR_MEDIA_PLAYING),
        (Kind::Button, "[x] Brightness slider", CHK_TOPBAR_BRIGHTNESS),
        (Kind::Button, "[x] Volume slider", CHK_TOPBAR_VOLUME),
        (Kind::Button, "[x] Clock", CHK_TOPBAR_CLOCK),
        (Kind::Button, "24h", CHK_TOPBAR_CLOCK_24H),
        (Kind::Button, "[x] Focus timer tab", CHK_TOPBAR_FOCUS),
        (Kind::Button, "[x] Battery", CHK_TOPBAR_BATTERY),
        (Kind::Button, "[x] Notifications", CHK_TOPBAR_NOTIFS),
        (Kind::Button, "[x] Quick actions", CHK_TOPBAR_QUICK),
        (Kind::Button, "Style & Modules", BTN_TOPBAR_SUBTAB_STYLE),
        (Kind::Button, "Trigger & Placement", BTN_TOPBAR_SUBTAB_BEHAVIOR),
        (Kind::Button, "Hover", BTN_TOPBAR_TRIGGER_BASE),
        (Kind::Button, "Ctrl+Hover", BTN_TOPBAR_TRIGGER_BASE + 1),
        (Kind::Button, "Alt+Hover", BTN_TOPBAR_TRIGGER_BASE + 2),
        (Kind::Button, "Click Only", BTN_TOPBAR_TRIGGER_BASE + 3),
        (Kind::Label, "Hover delay · 180 ms", LBL_TOPBAR_DELAY),
        (Kind::Slider, "", SLD_TOPBAR_DELAY),
        (Kind::Button, "None · Click to set hotkey", BTN_TOPBAR_HOTKEY),
        (Kind::Button, "Clear", BTN_TOPBAR_HOTKEY_CLEAR),
        (Kind::Button, "Top L", BTN_TOPBAR_POS_BASE),
        (Kind::Button, "Top C", BTN_TOPBAR_POS_BASE + 1),
        (Kind::Button, "Top R", BTN_TOPBAR_POS_BASE + 2),
        (Kind::Button, "Bot L", BTN_TOPBAR_POS_BASE + 3),
        (Kind::Button, "Bot C", BTN_TOPBAR_POS_BASE + 4),
        (Kind::Button, "Bot R", BTN_TOPBAR_POS_BASE + 5),
        (Kind::Label, "Tip: Hold Alt and drag the pill to place anywhere", LBL_TOPBAR_POS_HINT),
        (Kind::Edit, "", EDT_TOPBAR_HIDE_APPS),
        (Kind::Edit, "", EDT_TOPBAR_MOVE_APPS),
        (Kind::Button, "Top L", BTN_TOPBAR_MOVEPOS_BASE),
        (Kind::Button, "Top C", BTN_TOPBAR_MOVEPOS_BASE + 1),
        (Kind::Button, "Top R", BTN_TOPBAR_MOVEPOS_BASE + 2),
        (Kind::Button, "Bot L", BTN_TOPBAR_MOVEPOS_BASE + 3),
        (Kind::Button, "Bot C", BTN_TOPBAR_MOVEPOS_BASE + 4),
        (Kind::Button, "Bot R", BTN_TOPBAR_MOVEPOS_BASE + 5),
        (Kind::Label, "Examples: chrome, brave, code (press Enter to save)", LBL_TOPBAR_APPS_TIP),
        (Kind::Button, "[ ] All monitors", CHK_TOPBAR_ALL_MONS),
        (Kind::Button, "[x] Hide in fullscreen", CHK_TOPBAR_HIDE_FS),
        (Kind::Label, "Bar height · 32 px", LBL_TOPBAR_HEIGHT),
        (Kind::Slider, "", SLD_TOPBAR_HEIGHT),
        (Kind::Button, "[x] Enable Start Menu", CHK_SM_ENABLED),
        (Kind::Button, "Reset", BTN_SM_RESTORE),
        (Kind::Label, "Default Windows Start Menu", LBL_SM_STATUS),
        (Kind::Button, "Bento", BTN_SM_STYLE_BASE),
        (Kind::Button, "Frosted", BTN_SM_STYLE_BASE + 1),
        (Kind::Button, "Crystal", BTN_SM_STYLE_BASE + 2),
        (Kind::Button, "Docked", BTN_SM_STYLE_FLOATING),
        (Kind::Button, "Wireframe", BTN_SM_STYLE_FRAME),
        (Kind::Button, "Obsidian", BTN_SM_STYLE_OBSIDIAN),
        (Kind::Label, "Surface tint · 0% (Crystal)", LBL_SM_OPACITY),
        (Kind::Slider, "", SLD_SM_OPACITY),
        (Kind::Label, "Blur intensity · 16 px", LBL_SM_BLUR),
        (Kind::Slider, "", SLD_SM_BLUR),
        (Kind::Button, "Compact", BTN_SM_SIZE_BASE),
        (Kind::Button, "Standard", BTN_SM_SIZE_BASE + 1),
        (Kind::Button, "Wide", BTN_SM_SIZE_BASE + 2),
        (Kind::Button, "Minimal", BTN_SM_MINIMAL_PRESET),
        (Kind::Button, "[x] Pinned only", CHK_SM_HIDE_REC),
        (Kind::Button, "[x] Hide All Apps", CHK_SM_HIDE_ALL),
        (Kind::Button, "[ ] Hide search bar", CHK_SM_HIDE_SEARCH),
        (Kind::Button, "[ ] Hide power & account", CHK_SM_HIDE_FOOTER),
        (Kind::Button, "[ ] Pinned tile cards", CHK_SM_PINNED_CARDS),
        (Kind::Button, "[ ] Hide section headers", CHK_SM_HIDE_HEADERS),
        (Kind::Label, "Corner roundness · 28 px", LBL_SM_RADIUS),
        (Kind::Slider, "", SLD_SM_RADIUS),
        (Kind::Label, "Float gap · 0 px", LBL_SM_FLOAT_GAP),
        (Kind::Slider, "", SLD_SM_FLOAT_GAP),
        (Kind::Button, "[x] Enable Panels", CHK_PNL_ENABLED),
        (Kind::Button, "Reset", BTN_PNL_RESTORE),
        (Kind::Label, "Ready · Notification & Control Center", LBL_PNL_STATUS),
        (Kind::Label, "Tint · 24%", LBL_PNL_OPACITY),
        (Kind::Slider, "", SLD_PNL_OPACITY),
        (Kind::Label, "Blur · 18 px", LBL_PNL_BLUR),
        (Kind::Slider, "", SLD_PNL_BLUR),
        (Kind::Label, "Corners · 18 px", LBL_PNL_RADIUS),
        (Kind::Slider, "", SLD_PNL_RADIUS),
        (Kind::Button, "Rounded", BTN_PNL_TILE_BASE),
        (Kind::Button, "Pill", BTN_PNL_TILE_BASE + 1),
        (Kind::Button, "Sharp", BTN_PNL_TILE_BASE + 2),
        (Kind::Button, "Frosted", BTN_PNL_STYLE_BASE),
        (Kind::Button, "Glass", BTN_PNL_STYLE_BASE + 1),
        (Kind::Button, "Obsidian", BTN_PNL_STYLE_BASE + 2),
        (Kind::Button, "[x] Notifications & Cal.", CHK_PNL_NOTIFS),
        (Kind::Button, "[x] Control Center", CHK_PNL_CC),
        (Kind::Button, "[x] Toasts", CHK_PNL_TOASTS),
        (Kind::Button, "[ ] Hide Focus bar", CHK_PNL_HIDE_FOCUS),
        (Kind::Button, "[x] Clean scrollbars", CHK_PNL_HIDE_SCROLL),
        (Kind::Button, "[ ] Hide pager dots", CHK_PNL_HIDE_PIPS),
        (Kind::Button, "[x] Enable Explorer", CHK_EXP_ENABLED),
        (Kind::Button, "Reset", BTN_EXP_RESTORE),
        (Kind::Label, "Ready · Open File Explorer to attach", LBL_EXP_STATUS),
        (Kind::Label, "Blur · 16 px", LBL_EXP_BLUR),
        (Kind::Slider, "", SLD_EXP_BLUR),
        (Kind::Label, "Tint · 14%", LBL_EXP_OPACITY),
        (Kind::Slider, "", SLD_EXP_OPACITY),
        (Kind::Label, "Corners · 10 px", LBL_EXP_RADIUS),
        (Kind::Slider, "", SLD_EXP_RADIUS),
        (Kind::Button, "Capsule", BTN_EXP_DRIVE_BASE),
        (Kind::Button, "Segs", BTN_EXP_DRIVE_BASE + 1),
        (Kind::Button, "Line", BTN_EXP_DRIVE_BASE + 2),
        (Kind::Button, "Angled", BTN_EXP_DRIVE_BASE + 3),
        (Kind::Button, "Classic", BTN_EXP_DRIVE_BASE + 4),
        (Kind::Button, "Default", BTN_EXP_ICON_BASE),
        (Kind::Button, "Pill", BTN_EXP_ICON_BASE + 1),
        (Kind::Button, "[x] Clean scrollbars", CHK_EXP_SCROLL),
        (Kind::Button, "[ ] Hide cmd dividers", CHK_EXP_DIVIDERS),
        (Kind::Button, "[ ] Compact tabs", CHK_EXP_COMPACT_TABS),
        (Kind::Button, "[ ] Enable Desktop Widgets", CHK_WGT_ENABLED),
        (Kind::Button, "Lock All", BTN_WGT_LOCK_ALL),
        (Kind::Label, "Desktop Widgets off · Pick a widget below", LBL_WGT_STATUS),
        (Kind::Button, "All", BTN_WGT_CAT_ALL),
        (Kind::Button, WGT_CATEGORIES[0].1, BTN_WGT_CAT_BASE),
        (Kind::Button, WGT_CATEGORIES[1].1, BTN_WGT_CAT_BASE + 1),
        (Kind::Button, WGT_CATEGORIES[2].1, BTN_WGT_CAT_BASE + 2),
        (Kind::List, "", LST_WGT_CATALOG),
        (Kind::Button, "+ Add to Desktop", BTN_WGT_ADD),
        (Kind::List, "", LST_WGT_ACTIVE),
        (Kind::Button, "Configure", BTN_WGT_CONFIGURE),
        (Kind::Button, "Hide", BTN_WGT_TOGGLE_VIS),
        (Kind::Button, "Remove", BTN_WGT_REMOVE),
        (Kind::Button, "Clear All", BTN_WGT_CLEAR_ALL),
        (Kind::Button, "Save Set", BTN_WGT_SAVE_PRESET),
        (Kind::Button, "Link Set", BTN_WGT_LINK_PRESET),
        (Kind::Combo, "", CMB_WGT_VISIBILITY),
        (Kind::Label, "Select an active widget", LBL_WGT_SELECTED),
        (Kind::Button, "[ ] Lock widget", CHK_WGT_LOCK_ONE),
        (Kind::Button, "[x] Auto-snap", CHK_WGT_AUTO_SNAP),
        (Kind::Button, "Center", BTN_WGT_SNAP_CENTER),
        (Kind::Button, WGT_UI_SURFACES[0].1, BTN_WGT_SURF_BASE),
        (Kind::Button, WGT_UI_SURFACES[1].1, BTN_WGT_SURF_BASE + 1),
        (Kind::Button, WGT_UI_SURFACES[2].1, BTN_WGT_SURF_BASE + 2),
        (Kind::Button, WGT_UI_SURFACES[3].1, BTN_WGT_SURF_BASE + 3),
        (Kind::Button, "Whole · Auto", BTN_WGT_COLOR_ALL),
        (Kind::Button, "Day · Auto", BTN_WGT_COLOR_DAY),
        (Kind::Button, "Date · Auto", BTN_WGT_COLOR_DATE),
        (Kind::Button, "Time · Auto", BTN_WGT_COLOR_TIME),
        (Kind::Button, "Auto", BTN_WGT_COLOR_RESET),
        (Kind::Combo, "", CMB_WGT_TEXT_MODE),
        (Kind::Combo, "", CMB_WGT_SNAP),
        (Kind::Label, "Scale · 100%", LBL_WGT_SCALE),
        (Kind::Slider, "", SLD_WGT_SCALE),
        (Kind::Label, "Surface Opacity · 85%", LBL_WGT_OPACITY),
        (Kind::Slider, "", SLD_WGT_OPACITY),
        (Kind::Label, "Widget Option", LBL_WGT_PARAM),
        (Kind::Edit, "", EDT_WGT_PARAM),
        (Kind::Button, "Save", BTN_WGT_PARAM_SAVE),
        (Kind::Button, "Browse…", BTN_WGT_PARAM_BROWSE),
        (Kind::Button, "Reset", BTN_WGT_PARAM_RESET),
    ]
}

impl App {
    fn create_controls(&mut self) {
        let specs = control_specs();
        self.init_controls_from(specs);
    }

    fn init_controls_from(&mut self, specs: Vec<(Kind, &'static str, i32)>) {
        for (kind, title, id) in specs {
            self.add(kind, title, id);
        }
        if let Some(widget) = self.control_mut(FULLSCREEN_COMBO) {
            widget.items = vec![
                "Pause wallpaper".into(),
                "Keep running".into(),
                "Release resources".into(),
            ];
        }
        if let Some(widget) = self.control_mut(FOCUS_COMBO) {
            widget.items = vec!["Keep running".into(), "Pause wallpaper".into()];
        }
        if let Some(widget) = self.control_mut(COVERED_COMBO) {
            widget.items = vec!["Pause automatically".into(), "Keep running".into()];
        }
        if let Some(widget) = self.control_mut(POWER_COMBO) {
            widget.items = vec![
                "Normal".into(),
                "Reduce (half speed)".into(),
                "Pause wallpaper".into(),
            ];
        }
        if let Some(widget) = self.control_mut(SORT_COMBO) {
            widget.items = vec!["Manual".into(), "Name".into(), "Recent".into()];
            widget.selected = 0;
        }
        if let Some(widget) = self.control_mut(PRESET_COMBO) {
            widget.items = vec![
                "Auto (Adaptive)".into(),
                "Eco (Ultra-Light)".into(),
                "Quality (No Scaling)".into(),
                "Always running".into(),
                "Custom".into(),
            ];
            widget.selected = 4;
        }
        let optimizer_index = if self.optimizer_choice == "balanced" {
            1
        } else {
            0
        };
        if let Some(widget) = self.control_mut(OPTIMIZER_PRESET) {
            widget.items = vec![
                "Efficiency · up to 30 FPS".into(),
                "Balanced · monitor size".into(),
            ];
            widget.selected = optimizer_index;
        }
        let mode_index = match self.monitor_mode.as_str() {
            "duplicate" => 1,
            "span" => 2,
            _ => 0,
        };
        if let Some(widget) = self.control_mut(MONITOR_MODE_COMBO) {
            widget.items = vec![
                "Per-Monitor (Independent)".into(),
                "Duplicate (All Displays)".into(),
                "Span (Ultra-Wide)".into(),
            ];
            widget.selected = mode_index;
        }
        if let Some(widget) = self.control_mut(SEARCH_BOX) {
            widget.hint = "Search…".into();
            widget.name = "Search wallpapers".into();
        }
        if let Some(widget) = self.control_mut(SPEED_SLIDER) {
            widget.low = 100;
            widget.high = 4000;
            widget.value = 1000;
        }
        let audio_volume = self.settings.audio.volume.clamp(0, 100);
        if let Some(widget) = self.control_mut(AUDIO_VOLUME) {
            widget.low = 0;
            widget.high = 100;
            widget.value = audio_volume;
        }
        if let Some(widget) = self.control_mut(SPEED_VALUE) {
            widget.limit = 5;
        }
        if let Some(widget) = self.control_mut(HOTKEY_SCHEME_COMBO) {
            widget.items = vec![
                "Ctrl + Alt".into(),
                "Ctrl + Shift".into(),
                "Alt + Shift".into(),
                "Win + Alt".into(),
            ];
            widget.selected = 0;
        }
        if let Some(widget) = self.control_mut(PAUSE_APPS_EDIT) {
            widget.limit = 512;
            widget.hint = "e.g. obs64.exe, blender.exe, game.exe".into();
        }
        if let Some(widget) = self.control_mut(AUTO_SWITCH_MODE) {
            widget.items = vec![
                "Off".into(),
                "Windows Theme".into(),
                "Day/Night Schedule".into(),
            ];
            widget.selected = 0;
        }
        let hour_labels: Vec<String> = (0..24).map(|h| format!("{h:02}:00")).collect();
        if let Some(widget) = self.control_mut(AUTO_SWITCH_HOURS) {
            widget.items = hour_labels.clone();
            widget.selected = 6;
        }
        if let Some(widget) = self.control_mut(AUTO_SWITCH_NIGHT_HOUR) {
            widget.items = hour_labels;
            widget.selected = 18;
        }
        let tb_radius = i32::from(self.taskbar.corner_radius);
        let sm_opacity = i32::from(self.start_menu.opacity);
        let sm_radius = i32::from(self.start_menu.corner_radius);
        let sm_float_gap = i32::from(self.start_menu.float_gap);
        let pnl_opacity = i32::from(self.shell_panels.opacity);
        let pnl_blur = i32::from(self.shell_panels.blur_amount);
        let pnl_radius = i32::from(self.shell_panels.corner_radius);
        let exp_blur = i32::from(self.explorer.blur_amount);
        let exp_opacity = i32::from(self.explorer.opacity);
        let exp_radius = i32::from(self.explorer.corner_radius);
        for (id, low, high, value) in [
            (SLD_PNL_OPACITY, 0, 100, pnl_opacity),
            (SLD_PNL_BLUR, 0, 40, pnl_blur),
            (SLD_PNL_RADIUS, 0, 28, pnl_radius),
            (SLD_EXP_BLUR, 0, 40, exp_blur),
            (SLD_EXP_OPACITY, 0, 100, exp_opacity),
            (SLD_EXP_RADIUS, 0, 20, exp_radius),
        ] {
            if let Some(widget) = self.control_mut(id) {
                widget.low = low;
                widget.high = high;
                widget.value = value;
            }
        }
        if let Some(widget) = self.control_mut(SLD_TB_RADIUS) {
            widget.low = 0;
            widget.high = 24;
            widget.value = tb_radius;
        }
        let bar_opacity = i32::from(self.top_bar.opacity);
        let bar_height = i32::from(self.top_bar.height_px);
        if let Some(widget) = self.control_mut(SLD_TOPBAR_OPACITY) {
            widget.low = 0;
            widget.high = 100;
            widget.value = bar_opacity;
        }
        if let Some(widget) = self.control_mut(SLD_TOPBAR_HEIGHT) {
            widget.low = 28;
            widget.high = 44;
            widget.value = bar_height;
        }
        let sm_blur = i32::from(self.start_menu.blur_amount.min(40));
        if let Some(widget) = self.control_mut(SLD_SM_OPACITY) {
            widget.low = 0;
            widget.high = 100;
            widget.value = sm_opacity;
        }
        if let Some(widget) = self.control_mut(SLD_SM_BLUR) {
            widget.low = 0;
            widget.high = 40;
            widget.value = sm_blur;
        }
        if let Some(widget) = self.control_mut(SLD_SM_RADIUS) {
            widget.low = 0;
            widget.high = 28;
            widget.value = sm_radius;
        }
        if let Some(widget) = self.control_mut(SLD_SM_FLOAT_GAP) {
            widget.low = 0;
            widget.high = 24;
            widget.value = sm_float_gap;
        }
        if let Some(widget) = self.control_mut(CMB_LIB_AUTOROTATE) {
            widget.items = LIB_ROTATE_INTERVALS
                .iter()
                .map(|&(_, label)| label.into())
                .collect();
            widget.selected = 0;
        }
        if let Some(widget) = self.control_mut(CMB_WGT_TEXT_MODE) {
            widget.items = WIDGET_TEXT_MODES.iter().map(|&(_, l)| l.into()).collect();
            widget.selected = 0;
        }
        if let Some(widget) = self.control_mut(CMB_WGT_SNAP) {
            widget.items = WIDGET_SNAP_PRESETS.iter().map(|&(_, l)| l.into()).collect();
            widget.selected = 0;
        }
        if let Some(widget) = self.control_mut(CMB_WGT_VISIBILITY) {
            widget.items = WIDGET_VISIBILITY_RULES
                .iter()
                .map(|&(_, l)| l.into())
                .collect();
            widget.selected = 0;
        }
        if let Some(widget) = self.control_mut(SLD_WGT_SCALE) {
            widget.low = 70;
            widget.high = 180;
            widget.value = 100;
        }
        if let Some(widget) = self.control_mut(SLD_WGT_OPACITY) {
            widget.low = 0;
            widget.high = 100;
            widget.value = 85;
        }
        if let Some(widget) = self.control_mut(EDT_WGT_PARAM) {
            widget.limit = 320;
            widget.hint = "Widget option…".into();
        }
        if let Some(widget) = self.control_mut(SLD_TOPBAR_DELAY) {
            widget.low = 0;
            widget.high = 1000;
            widget.value = 180;
        }
        if let Some(widget) = self.control_mut(EDT_TOPBAR_HIDE_APPS) {
            widget.limit = 320;
            widget.hint = "e.g. chrome, brave".into();
        }
        if let Some(widget) = self.control_mut(EDT_TOPBAR_MOVE_APPS) {
            widget.limit = 320;
            widget.hint = "e.g. chrome, brave, code".into();
        }
        for (id, name) in [
            (OUTPUT_COMBO, "Display"),
            (MONITOR_MODE_COMBO, "Multi-monitor mode"),
            (FIT_CENTER, "Center"),
            (FPS_CAP_NATIVE, "Native FPS"),
            (FPS_CAP_30, "30 FPS cap"),
            (FPS_CAP_60, "60 FPS cap"),
            (FPS_CAP_120, "120 FPS cap"),
            (TRANSITION_OFF, "Instant switch (no crossfade)"),
            (TRANSITION_300, "300 ms crossfade transition"),
            (TRANSITION_500, "500 ms crossfade transition"),
            (TRANSITION_1000, "1 second crossfade transition"),
            (AUDIO_MUTE, "Mute wallpaper audio"),
            (AUDIO_VOLUME, "Audio volume"),
            (AUDIO_AUTO_OTHER, "Auto-mute on other app audio"),
            (AUDIO_AUTO_FS, "Auto-mute in fullscreen"),
            (FULLSCREEN_COMBO, "Fullscreen or maximized app policy"),
            (FOCUS_COMBO, "Focused app policy"),
            (COVERED_COMBO, "Covered desktop policy"),
            (POWER_COMBO, "Battery and Energy Saver policy"),
            (SORT_COMBO, "Library sort"),
            (PRESET_COMBO, "Performance preset"),
            (SEARCH_BOX, "Search wallpapers"),
            (CMB_LIB_AUTOROTATE, "Auto-rotate wallpapers from your Library"),
            (BTN_LIB_SHUFFLE, "Shuffle Library auto-rotate order"),
            (BTN_LIB_NEXT, "Switch to next wallpaper"),
            (OPTIMIZER_PRESET, "Optimizer preset"),
            (AUTO_OPTIMIZE_TOGGLE, "Automatic wallpaper optimization on Apply"),
            (REFRESH_STATUS, "Refresh status"),
            (INSPECTOR_PLAYBACK, "Playback controls"),
            (INSPECTOR_ADJUST, "Visual and audio adjustments"),
            (SPEED_RESET, "Reset playback speed to 1×"),
            (FAVORITE_BUTTON, "Favorite wallpaper"),
            (PIN_BUTTON, "Pin wallpaper"),
            (LIBRARY_UP, "Move wallpaper up"),
            (LIBRARY_DOWN, "Move wallpaper down"),
            (REMOVE_ITEM, "Remove wallpaper"),
            (HOTKEYS_TOGGLE, "Toggle global hotkeys"),
            (HOTKEY_SCHEME_COMBO, "Hotkey modifier scheme"),
            (PAUSE_APPS_EDIT, "Processes that pause wallpaper"),
            (PAUSE_APPS_SAVE, "Apply pause app rules"),
            (PAUSE_APPS_CYCLE, "Cycle pause app presets"),
            (AUTO_SWITCH_MODE, "Auto-switch mode"),
            (AUTO_SWITCH_HOURS, "Day auto-switch start hour"),
            (AUTO_SWITCH_NIGHT_HOUR, "Night auto-switch start hour"),
            (SET_DAY_WALLPAPER, "Assign current wallpaper to Day or Light slot"),
            (CLEAR_DAY_WALLPAPER, "Clear Day or Light wallpaper slot"),
            (SET_NIGHT_WALLPAPER, "Assign current wallpaper to Night or Dark slot"),
            (CLEAR_NIGHT_WALLPAPER, "Clear Night or Dark wallpaper slot"),
            (TAB_DESKTOP, "Desktop: Taskbar, Start, Panels & Island"),
            (CHK_TB_ENABLED, "Enable custom taskbar"),
            (BTN_TB_RESTORE, "Reset taskbar to default"),
            (BTN_TB_STYLE_BASE, "Clear transparent taskbar over your wallpaper"),
            (BTN_TB_STYLE_BLUR, "Translucent full-bar backdrop blur over wallpaper"),
            (BTN_TB_STYLE_ACRYLIC, "Frosted Fluent Acrylic full-bar glass backdrop"),
            (BTN_TB_STYLE_OPAQUE, "Solid dark or light monochrome Obsidian taskbar"),
            (BTN_TB_STYLE_BASE + 1, "Unified center dock merging apps and system tray into one frosted pill"),
            (BTN_TB_STYLE_BASE + 2, "Individual floating frosted glass tiles for apps and system tray modules"),
            (BTN_TB_STYLE_ISLANDS, "Smooth centered floating glass islands with 3D shadows and live telemetry pills"),
            (BTN_TB_STYLE_SHELF, "Bottom-anchored curved frosted glass shelf"),
            (BTN_TB_STYLE_NOTCH, "Bottom-anchored matte black OLED center notch"),
            (SLD_TB_OPACITY, "Taskbar tint strength"),
            (SLD_TB_RIM, "Taskbar border and hairline glow intensity"),
            (CHK_TB_FLOATING, "Floating rounded taskbar shape"),
            (CHK_TB_HIDE_BORDER, "Hide top taskbar hairline"),
            (CHK_TB_MAXIMIZED, "Make taskbar solid when a window is maximized"),
            (CHK_TB_ADAPTIVE_FROST, "Enable adaptive backdrop blur frost on glass taskbar styles"),
            (CHK_TB_COMPACT, "Tighten vertical padding on floating taskbar styles"),
            (CHK_TB_TRAY_MENUS, "Style system tray overflow and taskbar/tray right-click menus to match"),
            (SLD_TB_RADIUS, "Floating taskbar corner roundness"),
            (BTN_DESKTOP_TAB_TB, "Taskbar customization settings"),
            (BTN_DESKTOP_TAB_TOP_BAR, "Dynamic Island and top control bar"),
            (CHK_REPLACE_UNCOMPRESSED, "Remove duplicate original library entry after optimization (source files on disk stay untouched)"),
            (BTN_REMOVE_DUPLICATES, "Remove uncompressed duplicate entries from Library when an optimized copy exists (files on disk stay untouched)"),
            (BTN_ADD_WEB_URL, "Add YouTube/web URL from clipboard (or pick local .html file)"),
            (BTN_PREFS_TAB_GENERAL, "Smart performance profiles, startup, hotkeys, and GPU optimizer"),
            (BTN_PREFS_TAB_AUTOMATION, "Per-app pause rules and Day/Night wallpaper scheduling"),
            (BTN_PREF_PROF_ADAPTIVE, "Recommended balanced adaptive performance profile"),
            (BTN_PREF_PROF_ECO, "Ultra-light efficiency profile for low GPU and battery use"),
            (BTN_PREF_PROF_CINEMA, "Maximum quality playback profile"),
            (BTN_TOPBAR_PREVIEW_MODE, "Toggle Dynamic Island preview between idle notch and expanded hub"),
            (BTN_DESKTOP_TAB_SM, "Start Menu transparency and layout settings"),
            (BTN_DESKTOP_TAB_PANELS, "Notification Center, Calendar, Toasts & Quick Settings (Control Center) Liquid Glass"),
            (BTN_DESKTOP_TAB_EXPLORER, "Deep File Explorer glass, drive storage shapes, typography & icon framing"),
            (BTN_DESKTOP_THEME_BASE, "One-click theme: Clear glass across Taskbar, Start, Panels, Island, Tray & menus"),
            (BTN_DESKTOP_THEME_BASE + 1, "One-click theme: Liquid Glass across Taskbar, Start, Panels, Island, Tray & menus"),
            (BTN_DESKTOP_THEME_BASE + 2, "One-click theme: Frosted matte across Taskbar, Start, Panels, Island, Tray & menus"),
            (BTN_DESKTOP_THEME_BASE + 3, "One-click theme: Pitch Obsidian across Taskbar, Start, Panels, Island, Tray & menus"),
            (BTN_DESKTOP_THEME_BASE + 4, "One-click theme: Crisp Frame across Taskbar, Start, Panels, Island, Tray & menus"),
            (BTN_TOPBAR_GLOW_BASE, "Match Ambient Glow automatically to wallpaper and media artwork"),
            (BTN_TOPBAR_GLOW_CUSTOM, "Pick any custom Ambient Glow color (#RRGGBB)"),
            (CHK_TOPBAR_FOCUS, "Show or hide the Focus timer & goals tab in the Dynamic Island Hub"),
            (CHK_PNL_ENABLED, "Enable glass styling for Notification Center, Toasts & Quick Settings"),
            (BTN_PNL_RESTORE, "Restore default Windows Notification & Control Center"),
            (CHK_EXP_ENABLED, "Enable deep glass, drive bar, font & icon customization for File Explorer"),
            (BTN_EXP_RESTORE, "Restore default Windows File Explorer"),
            (BTN_FOOTER_AUTO_OPT, "Auto-Optimize on Apply (ON = tune heavy videos to 1080p 30 FPS for lower GPU & RAM; OFF = apply untouched original)"),
            (CHK_TOPBAR_ENABLED, "Enable Dynamic Island / Top Control Bar"),
            (BTN_TOPBAR_RESTORE, "Disable and reset Dynamic Island settings"),
            (BTN_TOPBAR_MODE_BASE, "Concave living notch flush at top edge with ears and aura glow"),
            (BTN_TOPBAR_MODE_BASE + 1, "Floating Apple-style morphing Dynamic Island"),
            (BTN_TOPBAR_MODE_SPLIT, "Dual floating twin pills that merge smoothly on hover"),
            (BTN_TOPBAR_MODE_ORB, "Minimal floating companion jewel"),
            (BTN_TOPBAR_MODE_BASE + 2, "Whisper top-edge hairline revealed on top center hover"),
            (BTN_TOPBAR_SURFACE_BASE, "Tinted frosted liquid glass surface"),
            (BTN_TOPBAR_SURFACE_BASE + 1, "Auto light/dark glass adapting to your wallpaper"),
            (BTN_TOPBAR_SURFACE_BASE + 2, "Deep matte obsidian surface"),
            (BTN_TOPBAR_SURFACE_BASE + 3, "Floating typography with minimal tint"),
            (BTN_TOPBAR_SURFACE_FRAME, "Sharp transparent frame with crisp hairline"),
            (CHK_TOPBAR_SHELF, "Enable drag-and-drop File Shelf page inside Notch"),
            (CHK_TOPBAR_MINIMAL, "Shrink idle Notch to a compact pill when nothing is playing"),
            (SLD_TOPBAR_OPACITY, "Top Bar background opacity"),
            (SLD_TOPBAR_HEIGHT, "Top Bar height in pixels (28–44)"),
            (CHK_SM_ENABLED, "Enable custom Windows 11 Start Menu"),
            (BTN_SM_RESTORE, "Reset Start Menu to default"),
            (BTN_SM_STYLE_BASE, "Liquid Bento Start Menu with frosted card sections, pill headers, and matching Search"),
            (BTN_SM_STYLE_BASE + 1, "Seamless creamy bokeh frosted glass Start Menu and matching Search"),
            (BTN_SM_STYLE_BASE + 2, "Crystal ultra-translucent glass Start Menu and matching Search"),
            (BTN_SM_STYLE_FLOATING, "Bottom-docked flat-base Start Menu with bright top crown edge"),
            (BTN_SM_STYLE_FRAME, "Sharp wireframe Start Menu with crisp white border and matching Search"),
            (BTN_SM_STYLE_OBSIDIAN, "Matte pitch-black OLED monolith Start Menu and matching Search"),
            (SLD_SM_OPACITY, "Start Menu surface tint or opacity strength"),
            (SLD_SM_BLUR, "Start Menu live backdrop Gaussian blur intensity in pixels"),
            (BTN_SM_SIZE_BASE, "Compact Start Menu panel width"),
            (BTN_SM_SIZE_BASE + 1, "Standard Start Menu panel width"),
            (BTN_SM_SIZE_BASE + 2, "Wide Start Menu panel width"),
            (BTN_SM_MINIMAL_PRESET, "Apply clean minimal layout (Compact, Pinned only, keeps Power & Account)"),
            (CHK_SM_HIDE_REC, "Hide Recommended / Recent files section in Start Menu"),
            (CHK_SM_HIDE_ALL, "Hide All Apps navigation button"),
            (CHK_SM_HIDE_SEARCH, "Hide Start Menu top search box"),
            (CHK_SM_HIDE_FOOTER, "Hide Start Menu bottom bar (Account, Places, and Power button)"),
            (CHK_SM_PINNED_CARDS, "Wrap Pinned & Recommended sections in frosted card plates across any Start style"),
            (CHK_SM_HIDE_HEADERS, "Hide Pinned and Recommended section titles for a cleaner layout"),
            (SLD_SM_RADIUS, "Start Menu frame corner roundness in pixels"),
            (SLD_SM_FLOAT_GAP, "Vertical lift gap above taskbar in pixels"),
            (TAB_WIDGETS, "Desktop Widgets catalog and live widget customization"),
            (CHK_WGT_ENABLED, "Enable native interactive Desktop Widgets"),
            (BTN_WGT_LOCK_ALL, "Toggle global lock across all widgets"),
            (BTN_WGT_CAT_ALL, "Show all Desktop Widgets"),
            (BTN_WGT_CAT_BASE, "Filter catalog to Clocks widgets"),
            (BTN_WGT_CAT_BASE + 1, "Filter catalog to System Stats widgets"),
            (BTN_WGT_CAT_BASE + 2, "Filter catalog to Weather and GitHub feeds"),
            (LST_WGT_CATALOG, "Available Desktop Widgets"),
            (BTN_WGT_ADD, "Add selected widget to desktop"),
            (LST_WGT_ACTIVE, "Active desktop widgets"),
            (BTN_WGT_CONFIGURE, "Show or hide per-widget customization controls"),
            (BTN_WGT_TOGGLE_VIS, "Show or hide selected active widget"),
            (BTN_WGT_REMOVE, "Remove selected active widget"),
            (BTN_WGT_CLEAR_ALL, "Remove all active widgets"),
            (BTN_WGT_SAVE_PRESET, "Save current widget layout preset for this wallpaper"),
            (BTN_WGT_LINK_PRESET, "Link saved widget preset to current wallpaper"),
            (CMB_WGT_VISIBILITY, "Conditional widget visibility rule"),
            (CHK_WGT_LOCK_ONE, "Lock selected widget position on desktop"),
            (CHK_WGT_AUTO_SNAP, "Auto-snap this widget to other widgets' start, center, or end on X/Y axes while dragging (hold Alt to bypass)"),
            (BTN_WGT_SNAP_CENTER, "Snap selected widget to monitor center"),
            (BTN_WGT_SURF_BASE, "Use widget default surface style"),
            (BTN_WGT_SURF_BASE + 1, "Liquid glass surface style"),
            (BTN_WGT_SURF_BASE + 2, "Nothing monochrome dot-matrix surface style"),
            (BTN_WGT_SURF_BASE + 3, "Clear borderless surface style"),
            (BTN_WGT_COLOR_ALL, "Pick whole-widget foreground color"),
            (BTN_WGT_COLOR_DAY, "Pick weekday element color"),
            (BTN_WGT_COLOR_DATE, "Pick date element color"),
            (BTN_WGT_COLOR_TIME, "Pick time element color"),
            (BTN_WGT_COLOR_RESET, "Reset custom colors to automatic monochrome"),
            (CMB_WGT_TEXT_MODE, "Widget foreground text ink mode"),
            (CMB_WGT_SNAP, "Snap selected widget to preset screen position"),
            (SLD_WGT_SCALE, "Selected widget scale from 70% to 180%"),
            (SLD_WGT_OPACITY, "Selected widget surface opacity from 0% to 100%"),
            (EDT_WGT_PARAM, "Widget-specific option (note/quote text, cities, ticker, image path, or apps)"),
            (BTN_WGT_PARAM_SAVE, "Save widget option"),
            (BTN_WGT_PARAM_BROWSE, "Toggle 12h / 24h clock format"),
            (BTN_WGT_PARAM_RESET, "Reset widget option to default"),
        ] {
            if let Some(widget) = self.control_mut(id) {
                widget.name = name.into();
            }
        }
    }

    fn px(&self, value: i32) -> i32 {
        (value * self.dpi as i32 + 48) / 96
    }

    fn repaint(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.window), None, false);
        }
    }

    fn repaint_now(&self) {
        if self.window.0.is_null() {
            return;
        }
        unsafe {
            let _ = InvalidateRect(Some(self.window), None, false);
            let _ = UpdateWindow(self.window);
        }
    }

    fn anim_active(&self) -> bool {
        (self.anim_nav_slot - page_to_rail_slot(self.page)).abs() > 0.004
            || (self.anim_desktop_slot - desktop_tab_to_slot(self.desktop_tab)).abs() > 0.004
            || (self.anim_prefs_slot - prefs_tab_to_slot(self.prefs_tab)).abs() > 0.004
            || (self.anim_inspector_slot - self.inspector_tab as f32).abs() > 0.004
    }

    fn step_animations(&mut self) -> bool {
        let now = Instant::now();
        let dt = self
            .anim_last_step
            .map(|prev| now.saturating_duration_since(prev).as_secs_f32())
            .unwrap_or(1.0 / 60.0);
        self.anim_last_step = Some(now);
        self.anim_nav_slot = step_slide_slot(self.anim_nav_slot, page_to_rail_slot(self.page), dt);
        self.anim_desktop_slot = step_slide_slot(
            self.anim_desktop_slot,
            desktop_tab_to_slot(self.desktop_tab),
            dt,
        );
        self.anim_prefs_slot =
            step_slide_slot(self.anim_prefs_slot, prefs_tab_to_slot(self.prefs_tab), dt);
        self.anim_inspector_slot =
            step_slide_slot(self.anim_inspector_slot, self.inspector_tab as f32, dt);
        if !self.anim_active() {
            self.anim_last_step = None;
            false
        } else {
            true
        }
    }

    fn place(&mut self) {
        if unsafe { IsIconic(self.window).as_bool() } {
            return;
        }
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(self.window, &mut rect);
        }
        if rect.right <= 0 || rect.bottom <= 0 {
            return;
        }
        self.scene = layout::layout(
            rect.right as f32 * 96.0 / self.dpi as f32,
            rect.bottom as f32 * 96.0 / self.dpi as f32,
            self.page,
            if self.page == PAGE_DESKTOP {
                self.desktop_tab
            } else if self.page == PAGE_PREFERENCES {
                self.prefs_tab
            } else if self.page == layout::PAGE_WIDGETS {
                if !self.wgt_configuring {
                    WGT_VIEW_PREVIEW
                } else if self
                    .selected_widget_index()
                    .and_then(|i| self.widgets.widgets.get(i))
                    .is_some_and(|w| is_borderless_clock_widget(&w.kind))
                {
                    WGT_VIEW_CONFIG_BORDERLESS
                } else if self.selected_widget_index().is_some() {
                    WGT_VIEW_CONFIG
                } else {
                    WGT_VIEW_PREVIEW
                }
            } else {
                self.inspector_tab
            },
        );
        for widget in self.controls.values_mut() {
            widget.visible = false;
        }
        for placement in &self.scene.controls {
            if let Some(widget) = self.controls.get_mut(&placement.id) {
                widget.rect = placement.rect;
                widget.pane = placement.pane;
                widget.visible = placement.visible;
            }
        }
        for id in [LIBRARY_LIST, LST_WGT_CATALOG, LST_WGT_ACTIVE] {
            let row_h = list_row_height(id);
            if let Some(widget) = self.controls.get_mut(&id) {
                if widget.rect.h > 0.0 && row_h > 0.0 {
                    let rows = ((widget.rect.h / row_h) as i32).max(1);
                    widget.top =
                        clamp_list_scroll(widget.top, widget.selected, widget.items.len(), rows);
                }
            }
        }
        // Defer heavy D2D preview generation while a tab/nav slide transition is active so frames stay silky.
        if !self.anim_active() {
            if self.page == layout::PAGE_WIDGETS {
                self.ensure_wgt_previews();
            } else if self.page == PAGE_DESKTOP
                && matches!(self.desktop_tab, DESKTOP_TAB_TASKBAR | DESKTOP_TAB_START_MENU)
            {
                self.ensure_shell_preview_icons();
            }
        }
        self.popup = 0;
        self.sync_update_badge();
        self.scroll_panes();
    }

    fn current_update_glow(&self) -> f32 {
        if self.static_capture_glow {
            return 0.85;
        }
        let secs = self.update_anim_epoch.elapsed().as_secs_f32();
        0.5 + 0.5 * (secs * 3.0).sin()
    }

    fn sync_update_badge(&mut self) {
        let header_right = self.scene.right.right();
        let telemetry = self.telemetry_text();
        let update_opt = self.available_update.clone();
        let update_short = update_opt
            .as_ref()
            .map(|info| krack_core::updates::short_version(&info.version))
            .unwrap_or_default();
        let pill_w = render::telemetry_pill_w(&telemetry, &update_short, &self.scene, header_right);

        let (visible, rect, short, name) = if let Some(info) = update_opt {
            let short = update_short;
            let uw = render::update_pill_w(&short);
            let ux = if pill_w > 0.0 {
                header_right - pill_w - 10.0 - uw
            } else {
                header_right - uw
            };
            let tip = if info.notes.trim().is_empty() {
                format!("KRACK {short} is available · Click to see what's new & update")
            } else {
                format!(
                    "KRACK {short}: {} · Click to see changes & update",
                    info.notes.trim()
                )
            };
            (
                true,
                Rect::new(ux, 17.0, uw, 26.0),
                short,
                tip,
            )
        } else {
            (false, Rect::default(), String::new(), "Update".to_string())
        };

        let rect = if visible {
            Rect::new(rect.x, 15.0, rect.w, 28.0)
        } else {
            Rect::default()
        };

        for placement in &mut self.scene.controls {
            if placement.id == UPDATE_BUTTON {
                placement.visible = visible;
                if visible {
                    placement.rect = rect;
                }
            }
        }
        if let Some(widget) = self.controls.get_mut(&UPDATE_BUTTON) {
            widget.visible = visible;
            if visible {
                widget.rect = rect;
                widget.text = short;
                widget.name = name;
            }
        }
        if !self.window.0.is_null() {
            unsafe {
                if visible && !self.static_capture_glow && self.window_active {
                    let _ = SetTimer(Some(self.window), TIMER_UPDATE_GLOW, 180, None);
                } else {
                    let _ = KillTimer(Some(self.window), TIMER_UPDATE_GLOW);
                }
            }
        }
    }

    fn start_update_download(&mut self) {
        let Some(info) = self.available_update.clone() else {
            return;
        };
        if info.installer_url.is_empty() {
            return;
        }
        self.update_install_state = render::UpdateInstallState::Downloading {
            downloaded: 0,
            total: 0,
        };
        if let Ok(mut g) = self.update_dl_progress.lock() {
            *g = (0, 0);
        }
        if let Ok(mut g) = self.update_dl_result.lock() {
            *g = None;
        }
        let hwnd_raw = self.window.0 as isize;
        let prog_arc = self.update_dl_progress.clone();
        let res_arc = self.update_dl_result.clone();
        std::thread::spawn(move || {
            let last_post = std::cell::Cell::new(Instant::now() - Duration::from_secs(1));
            let res = krack_win::updates::download_verified_installer(
                &info,
                false,
                |downloaded, total| {
                    if let Ok(mut g) = prog_arc.lock() {
                        *g = (downloaded, total);
                    }
                    let finished = total > 0 && downloaded >= total;
                    if finished || last_post.get().elapsed() >= Duration::from_millis(80) {
                        last_post.set(Instant::now());
                        unsafe {
                            let _ = PostMessageW(
                                Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                                UPDATE_DL_PROGRESS_MSG,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    }
                },
            )
            .map_err(|e| e.to_string());
            if let Ok(mut g) = res_arc.lock() {
                *g = Some(res);
            }
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                    UPDATE_DL_DONE_MSG,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
    }

    fn maybe_open_setup_modal(&mut self) {
        if self.capture_mode {
            return;
        }
        let setup_path = self.directory.join("setup-recommendations.json");
        let parsed = fileio::read_json(&setup_path, fileio::MESSAGE_LIMIT)
            .ok()
            .and_then(|v| SetupRecommendations::parse(&v).ok());
        let completed = parsed.as_ref().is_some_and(|s| s.completed);
        let is_fresh = !self.directory.join("config.json").is_file()
            && self.library.entries.is_empty();
        if should_show_setup_recommendations(completed, is_fresh && !completed) {
            let is_win11 = krack_win::session::windows_build() >= 22000;
            let mut draft = parsed.unwrap_or_else(|| {
                let mut d = SetupRecommendations::defaults_for_platform(
                    krack_win::session::windows_build(),
                );
                if !is_fresh {
                    d.apply_taskbar = self.taskbar.enabled;
                    d.apply_start_menu = is_win11 && self.start_menu.enabled;
                    d.auto_optimize_wallpapers = self.auto_optimize_wallpapers;
                }
                d
            });
            if !is_win11 {
                draft.apply_start_menu = false;
            }
            self.setup_draft = draft;
            self.setup_modal_open = true;
            self.setup_modal_hover = 0;
            self.setup_modal_pressed = 0;
        }
    }

    fn sync_anim_timer(&mut self) {
        if self.window.0.is_null() {
            return;
        }
        unsafe {
            if self.anim_active() && self.window_active && !self.minimized {
                if self.anim_last_step.is_none() {
                    self.anim_last_step = Some(Instant::now());
                }
                let _ = SetTimer(Some(self.window), TIMER_ANIM, 10, None);
            } else {
                let _ = KillTimer(Some(self.window), TIMER_ANIM);
                if !self.anim_active() {
                    self.anim_last_step = None;
                }
            }
        }
    }

    fn resolve_original_if_prepared(&mut self) -> bool {
        let Some((orig_idx_opt, orig_path)) =
            original_source_candidate(&self.library.entries, &self.path, &self.preview)
        else {
            return false;
        };
        if !Path::new(&orig_path).is_file() {
            return false;
        }
        self.path = orig_path.clone();
        if let Some(orig_idx) = orig_idx_opt {
            let entry = self.library.entries[orig_idx].clone();
            let poster = text(&entry, "poster", "");
            self.preview = entry;
            if let Some(view_index) = self
                .library_view
                .iter()
                .position(|&entry_idx| entry_idx == orig_idx)
            {
                let row_h = list_row_height(LIBRARY_LIST);
                if let Some(widget) = self.controls.get_mut(&LIBRARY_LIST) {
                    widget.selected = view_index as i32;
                    if widget.rect.h > 0.0 && row_h > 0.0 {
                        let rows = ((widget.rect.h / row_h) as i32).max(1);
                        widget.top = clamp_list_scroll(
                            widget.top,
                            widget.selected,
                            widget.items.len(),
                            rows,
                        );
                    }
                }
            }
            if !poster.is_empty() {
                if let Some(still) = self.library_bitmaps.get(&poster) {
                    self.preview_bitmap = Some(still.clone());
                    self.thumbnail = Some(still.clone());
                    self.preview_path = poster;
                } else {
                    self.still_dirty = true;
                }
            }
        } else {
            self.preview.set("path", orig_path.clone());
            self.preview.set("original_path", "");
            if let Ok(facts) = fileio::file_facts(Path::new(&orig_path)) {
                self.preview.set("bytes", facts.size as f64);
                self.preview.set("revision", facts.modified.to_string());
            } else {
                self.preview = Json::Null;
            }
            self.still_dirty = true;
        }
        true
    }

    fn toggle_auto_optimize(&mut self) {
        self.auto_optimize_wallpapers = !self.auto_optimize_wallpapers;
        self.setup_draft.auto_optimize_wallpapers = self.auto_optimize_wallpapers;
        if !self.auto_optimize_wallpapers {
            self.resolve_original_if_prepared();
        } else if let Some(idx) = self.selected_library() {
            if flag(&self.library.entries[idx], KEEP_ORIGINAL) {
                self.library.entries[idx].set(KEEP_ORIGINAL, false);
                let _ = self.library.save();
            }
        }
        self.set_controls();
        self.enabled();
        self.save();
        self.repaint();
    }

    fn apply_setup_recommendations(&mut self) {
        let is_win11 = krack_win::session::windows_build() >= 22000;
        self.setup_draft.completed = true;
        if !is_win11 {
            self.setup_draft.apply_start_menu = false;
        }
        let _ = fileio::write_json(
            &self.directory.join("setup-recommendations.json"),
            &self.setup_draft.json(),
        );
        self.taskbar.enabled = self.setup_draft.apply_taskbar;
        self.save_taskbar();
        self.start_menu.enabled = is_win11 && self.setup_draft.apply_start_menu;
        self.save_start_menu();
        self.auto_optimize_wallpapers = self.setup_draft.auto_optimize_wallpapers;
        self.save();
        self.set_controls();
        self.setup_modal_open = false;
        self.setup_modal_hover = 0;
        self.setup_modal_pressed = 0;
        if self.taskbar.enabled {
            self.job("taskbar-config", false);
        } else {
            self.job("taskbar-restore", false);
        }
        if is_win11 {
            if self.start_menu.enabled {
                self.job("start-menu-config", false);
            } else {
                self.job("start-menu-restore", false);
            }
        }
        self.repaint();
    }

    fn spawn_update_check(&self) {
        let hwnd_raw = self.window.0 as isize;
        let slot = Arc::clone(&self.update_pending);
        std::thread::spawn(move || {
            let info = updates::check_for_update(false);
            if let Ok(mut guard) = slot.lock() {
                *guard = Some(info);
            }
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_raw as *mut _)),
                    UPDATE_MESSAGE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
    }

    fn scroll_panes(&mut self) {
        let clamp = |value: &mut i32, total: f32, height: f32| {
            *value = (*value).clamp(0, (total - height).max(0.0) as i32);
        };
        let page = self.page as usize;
        clamp(
            &mut self.center_scroll[page],
            self.scene.center_height,
            self.scene.center.h,
        );
        clamp(
            &mut self.right_scroll[page],
            self.scene.right_height,
            self.scene.right.h,
        );
        self.popup_layout();
        self.repaint();
    }

    fn popup_layout(&mut self) {
        let Some(widget) = self.control(self.popup).cloned() else {
            self.popup_rect = Rect::default();
            return;
        };
        let rect = self.screen_rect(&widget);
        let rows = 8.min(widget.items.len() as i32);
        let height = rows as f32 * 34.0;
        let mut y = rect.y + rect.h + 4.0;
        if y + height > self.scene.height - 12.0 {
            y = (rect.y - height - 4.0).max(8.0);
        }
        self.popup_rect = Rect::new(rect.x, y, rect.w, height);
        let max = (widget.items.len() as i32 - rows).max(0);
        self.popup_top = self.popup_top.clamp(0, max);
    }

    fn screen_rect(&self, widget: &Widget) -> Rect {
        let mut rect = widget.rect;
        if widget.pane != Pane::Shell {
            let viewport = self.viewport(widget.pane);
            let scroll = if widget.pane == Pane::Center {
                self.center_scroll[self.page as usize]
            } else {
                self.right_scroll[self.page as usize]
            };
            rect.x += viewport.x;
            rect.y += viewport.y - scroll as f32;
        }
        rect
    }

    fn viewport(&self, pane: Pane) -> Rect {
        match pane {
            Pane::Center => self.scene.center,
            Pane::Right => self.scene.right,
            Pane::Shell => Rect::new(0.0, 0.0, self.scene.width, self.scene.height),
        }
    }

    fn hit(&self, x: f32, y: f32) -> i32 {
        for placement in self.scene.controls.iter().rev() {
            if let Some(widget) = self.control(placement.id) {
                if widget.visible
                    && widget.kind != Kind::Label
                    && self.viewport(widget.pane).contains(x, y)
                    && self.screen_rect(widget).contains(x, y)
                {
                    return widget.id;
                }
            }
        }
        0
    }

    fn selected_library(&self) -> Option<usize> {
        let widget = self.control(LIBRARY_LIST)?;
        if widget.selected < 0 {
            return None;
        }
        self.library_view.get(widget.selected as usize).copied()
    }

    fn canonical_output_key(&self, raw: &str) -> String {
        if raw.is_empty() {
            return "*".into();
        }
        if raw == PRIMARY_TARGET {
            if let Some(mapping) = resolve_target(PRIMARY_TARGET, "", &self.outputs, true) {
                return mapping.monitor.clone();
            }
        }
        raw.to_string()
    }

    fn reconcile_drafts(&mut self) {
        if self.outputs.is_empty() {
            return;
        }
        if let Some(primary) = resolve_target(PRIMARY_TARGET, "", &self.outputs, true).cloned() {
            if let Some(primary_draft) = self.drafts.remove(PRIMARY_TARGET) {
                let replace_existing = self.selected_output == PRIMARY_TARGET
                    || !self.drafts.contains_key(&primary.monitor);
                if replace_existing {
                    let mut migrated = primary_draft;
                    migrated.monitor = primary.monitor.clone();
                    migrated.identity = primary.stable_identity.clone();
                    self.drafts.insert(primary.monitor.clone(), migrated);
                }
            }
        }
        for draft in self.drafts.values_mut() {
            if draft.monitor != "*" {
                if let Some(mapping) =
                    resolve_target(&draft.monitor, &draft.identity, &self.outputs, false)
                {
                    draft.identity = mapping.stable_identity.clone();
                }
            }
            sync_global_behavior(&mut draft.settings.behavior, &self.settings.behavior);
        }
    }

    fn save_taskbar(&self) {
        let _ = fileio::write_json(&self.directory.join("taskbar.json"), &self.taskbar.json());
    }

    fn save_top_bar(&self) {
        let _ = fileio::write_json(&self.directory.join("top-bar.json"), &self.top_bar.json());
    }

    fn save_start_menu(&self) {
        let _ = fileio::write_json(
            &self.directory.join("start-menu.json"),
            &self.start_menu.json(),
        );
    }

    fn save_shell_panels(&self) {
        let _ = fileio::write_json(
            &self.directory.join("shell-panels.json"),
            &self.shell_panels.json(),
        );
    }

    fn save_explorer(&self) {
        let _ = fileio::write_json(&self.directory.join("explorer.json"), &self.explorer.json());
    }

    fn save_widgets(&self) {
        let _ = fileio::write_json(&self.directory.join("widgets.json"), &self.widgets.json());
    }

    fn primary_work_area_dip(&self) -> (i32, i32, i32, i32) {
        let dpi = self.dpi.max(96) as i32;
        let monitor = unsafe { MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
            let l = info.rcWork.left * 96 / dpi;
            let t = info.rcWork.top * 96 / dpi;
            let w = ((info.rcWork.right - info.rcWork.left) * 96 / dpi).max(640);
            let h = ((info.rcWork.bottom - info.rcWork.top) * 96 / dpi).max(480);
            (l, t, w, h)
        } else {
            (0, 0, 1280, 720)
        }
    }

    fn selected_widget_index(&self) -> Option<usize> {
        let sel = self.control(LST_WGT_ACTIVE)?.selected;
        if sel < 0 {
            return None;
        }
        let idx = sel as usize;
        (idx < self.widgets.widgets.len()).then_some(idx)
    }

    fn inspected_catalog_entry(&self) -> Option<&'static krack_core::widgets::WidgetCatalogEntry> {
        let sel = self
            .control(LST_WGT_CATALOG)
            .map(|w| w.selected)
            .unwrap_or(0);
        let idx = if sel >= 0 {
            self.wgt_catalog_view.get(sel as usize).copied()
        } else {
            self.wgt_catalog_view.first().copied()
        }?;
        WIDGET_CATALOG.get(idx)
    }

    /// Lazily generates visible catalog/active thumbnails and right-pane Hero Preview only on Widgets page.
    fn ensure_wgt_previews(&mut self) {
        if self.page != layout::PAGE_WIDGETS {
            return;
        }
        let mut needed: Vec<(String, &'static krack_core::widgets::WidgetCatalogEntry)> =
            Vec::new();
        if let Some(cat) = self.control(LST_WGT_CATALOG) {
            let start = cat.top.max(0) as usize;
            let end = (start + 4).min(self.wgt_catalog_view.len());
            for &ei in &self.wgt_catalog_view[start..end] {
                if let Some(entry) = WIDGET_CATALOG.get(ei) {
                    let k = entry.slug.to_string();
                    if !self.wgt_thumbs.contains_key(&k) {
                        needed.push((k, entry));
                    }
                }
            }
        }
        if let Some(act) = self.control(LST_WGT_ACTIVE) {
            let start = act.top.max(0) as usize;
            let end = (start + 3).min(self.widgets.widgets.len());
            for w in &self.widgets.widgets[start..end] {
                if let Some(entry) = find_catalog(&w.kind) {
                    let key = entry.slug.to_string();
                    if !self.wgt_thumbs.contains_key(&key) {
                        needed.push((key, entry));
                    }
                }
            }
        }
        for (key, entry) in needed {
            if let std::collections::btree_map::Entry::Vacant(slot) = self.wgt_thumbs.entry(key) {
                if let Some(still) = render_widget_preview_still(entry, None) {
                    slot.insert(Arc::new(still));
                }
            }
        }
        // Keep widget thumbnail cache bounded to 8 entries so 2.0x previews stay light in RAM.
        if self.wgt_thumbs.len() > 8 {
            let selected_key = self
                .inspected_catalog_entry()
                .map(|e| e.slug.to_string());
            let active_key = self
                .selected_widget_index()
                .and_then(|i| self.widgets.widgets.get(i))
                .map(|w| w.kind.clone());
            let mut drop_keys = Vec::new();
            for key in self.wgt_thumbs.keys() {
                if self.wgt_thumbs.len() - drop_keys.len() <= 8 {
                    break;
                }
                if selected_key.as_ref() != Some(key) && active_key.as_ref() != Some(key) {
                    drop_keys.push(key.clone());
                }
            }
            for k in drop_keys {
                if let Some(still) = self.wgt_thumbs.remove(&k) {
                    if self.wgt_preview_still.as_ref().is_none_or(|p| p.id != still.id) {
                        self.canvas.remove_image(still.id);
                    }
                }
            }
        }

        let active_target = if !self.wgt_inspect_catalog {
            self.selected_widget_index()
                .and_then(|idx| self.widgets.widgets.get(idx))
        } else {
            None
        };
        if let Some(w) = active_target {
            if let Some(entry) = find_catalog(&w.kind) {
                let key = format!(
                    "inst:{}:{}:{}:{}:{}:{}:{:?}:{:?}:{:?}:{:?}",
                    w.kind,
                    w.param,
                    w.effective_surface(),
                    w.accent_rgb,
                    w.text_mode,
                    w.opacity_pct,
                    w.color_rgb,
                    w.day_rgb,
                    w.date_rgb,
                    w.time_rgb
                );
                if self.wgt_preview_key != key {
                    let next = render_widget_preview_still(entry, Some(w)).map(Arc::new);
                    self.set_wgt_preview_still(next);
                    self.wgt_preview_key = key;
                }
                self.wgt_preview_summary = entry.summary.to_string();
                return;
            }
        }
        if let Some(entry) = self.inspected_catalog_entry() {
            let thumb_key = entry.slug.to_string();
            let key = format!("cat:{thumb_key}");
            if self.wgt_preview_key != key {
                let cached = self.wgt_thumbs.get(&thumb_key).cloned().or_else(|| {
                    render_widget_preview_still(entry, None).map(|still| {
                        let arc = Arc::new(still);
                        self.wgt_thumbs.insert(thumb_key.clone(), arc.clone());
                        arc
                    })
                });
                self.set_wgt_preview_still(cached);
                self.wgt_preview_key = key;
            }
            let active = self
                .widgets
                .widgets
                .iter()
                .any(|w| w.kind == entry.slug && w.enabled);
            self.wgt_preview_summary = if active {
                format!("{} · Active on desktop", entry.summary)
            } else {
                format!("{} · Click + Add to Desktop", entry.summary)
            };
            return;
        }
        self.wgt_preview_key.clear();
        self.set_wgt_preview_still(None);
        self.wgt_preview_summary.clear();
    }

    fn set_wgt_preview_still(&mut self, next: Option<Arc<Still>>) {
        let next_id = next.as_ref().map(|still| still.id);
        if let Some(prev) = self.wgt_preview_still.take() {
            if Some(prev.id) != next_id
                && !self.wgt_thumbs.values().any(|still| still.id == prev.id)
            {
                self.canvas.remove_image(prev.id);
            }
        }
        self.wgt_preview_still = next;
    }

    fn clear_widget_previews(&mut self) {
        let thumbs = std::mem::take(&mut self.wgt_thumbs);
        for still in thumbs.into_values() {
            self.canvas.remove_image(still.id);
        }
        self.set_wgt_preview_still(None);
        self.wgt_preview_key.clear();
        self.wgt_preview_summary.clear();
        krack_win::widgets::release_widget_preview_canvas();
    }

    fn clear_desktop_preview_caches(&mut self) {
        let icons = std::mem::take(&mut self.shell_preview_icons);
        for (_, opt) in icons {
            if let Some(still) = opt {
                self.canvas.remove_image(still.id);
            }
        }
        self.shell_preview_loaded = false;
    }

    fn on_minimized(&mut self) {
        self.minimized = true;
        self.library_bitmaps.clear();
        self.preview_bitmap = None;
        self.thumbnail = None;
        self.preview_path.clear();
        self.clear_widget_previews();
        self.clear_desktop_preview_caches();
        self.still_dirty = true;
        self.canvas.release_render_target();
        krack_win::d2d_shared::release_target();
        krack_win::process::trim_working_set();
    }

    fn refresh_wgt_catalog(&mut self) {
        let cat_filter = WGT_CATEGORIES.get(self.wgt_category_filter as usize).map(|x| x.0);
        self.wgt_catalog_view.clear();
        let mut items = Vec::new();
        for (idx, entry) in WIDGET_CATALOG.iter().enumerate() {
            if let Some(cat) = cat_filter {
                if entry.category != cat {
                    continue;
                }
            }
            self.wgt_catalog_view.push(idx);
            let active = self.widgets.widgets.iter().any(|w| w.kind == entry.slug && w.enabled);
            items.push(format!(
                "#{}  {}{}",
                entry.number,
                entry.name,
                if active { "  ✓" } else { "" }
            ));
        }
        if let Some(widget) = self.control_mut(LST_WGT_CATALOG) {
            let prev_sel = widget.selected;
            let prev_top = widget.top;
            widget.items = items;
            if widget.items.is_empty() {
                widget.selected = -1;
                widget.top = 0;
            } else {
                widget.selected = if prev_sel >= 0 && (prev_sel as usize) < widget.items.len() {
                    prev_sel
                } else {
                    0
                };
                let rows = ((widget.rect.h / list_row_height(LST_WGT_CATALOG)) as i32).max(1);
                let max_top = (widget.items.len() as i32 - rows).max(0);
                widget.top = prev_top.clamp(0, max_top);
            }
        }
    }

    fn pick_custom_color(&mut self, current: u32) -> Option<u32> {
        let r = (current >> 16) & 0xFF;
        let g = (current >> 8) & 0xFF;
        let b = current & 0xFF;
        let initial = COLORREF((b << 16) | (g << 8) | r);
        let mut cc = CHOOSECOLORW {
            lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: self.window,
            rgbResult: initial,
            lpCustColors: self.top_bar_custom_palette.as_mut_ptr(),
            Flags: CC_RGBINIT | CC_FULLOPEN | CC_ANYCOLOR,
            ..Default::default()
        };
        if !unsafe { ChooseColorW(&mut cc) }.as_bool() {
            return None;
        }
        let c = cc.rgbResult.0;
        let rgb = ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF);
        Some(rgb & 0x00FF_FFFF)
    }

    fn choose_custom_glow_color(&mut self) -> Option<u32> {
        let current = if self.top_bar.glow_theme == "auto" {
            self.top_bar.glow_rgb
        } else {
            resolve_top_bar_glow_rgb(&self.top_bar.glow_theme, self.top_bar.glow_rgb)
        };
        self.pick_custom_color(current)
    }

    fn save(&mut self) {
        let mut value = Json::object();
        value
            .set("schema", 1)
            .set(
                "defaults_version",
                f64::from(krack_win::paths::CURRENT_DEFAULTS_VERSION),
            )
            .set("optimizer_preset", self.optimizer_choice.clone())
            .set("auto_optimize_wallpapers", self.auto_optimize_wallpapers)
            .set("replace_uncompressed_on_optimize", self.replace_uncompressed_on_optimize)
            .set("path", self.path.clone())
            .set("output", self.selected_output.clone())
            .set("fit", self.fit.clone())
            .set("ui_theme", "dark")
            .set("rotation", f64::from(self.rotation))
            .set("monitor_mode", self.monitor_mode.clone())
            .set("settings", self.settings.json());
        for other in self.drafts.values_mut() {
            sync_global_behavior(&mut other.settings.behavior, &self.settings.behavior);
        }
        if !self.path.is_empty() && self.preview.is_object() {
            let key = self.canonical_output_key(&self.selected_output);
            let mut draft = OutputAssignment::default();
            draft.monitor = key.clone();
            draft.path = self.path.clone();
            draft.poster = text(&self.preview, "poster", "");
            draft.fit = self.fit.clone();
            draft.rotation = self.rotation;
            draft.settings = self.settings.clone();
            if key != "*" {
                if let Some(mapping) = resolve_target(&key, "", &self.outputs, key == PRIMARY_TARGET)
                {
                    draft.identity = mapping.stable_identity.clone();
                }
            }
            self.drafts.insert(key, draft);
        }
        let mut drafts = Json::array();
        for draft in self.drafts.values() {
            drafts.push(draft.json());
        }
        value.set("drafts", drafts);
        let _ = fileio::write_json(&self.directory.join("selection.json"), &value);
    }

    fn read_selection(&mut self) -> Result<()> {
        let selection_path = self.directory.join("selection.json");
        let config_path = self.directory.join("config.json");
        let has_selection = selection_path.is_file();
        let has_config = config_path.is_file();
        let mut selection_broken = false;
        let selection = if has_selection {
            match fileio::read_json(&selection_path, fileio::MESSAGE_LIMIT) {
                Ok(val) => Some(val),
                Err(_) => {
                    selection_broken = true;
                    None
                }
            }
        } else {
            None
        };
        if let Some(ref selection) = selection {
            let choice = text(selection, "optimizer_preset", "efficient");
            self.optimizer_choice = match choice.as_str() {
                "efficient" => "efficient".into(),
                "balanced" | "quality" => "balanced".into(),
                _ => "efficient".into(),
            };
            self.auto_optimize_wallpapers = selection
                .get("auto_optimize_wallpapers")
                .and_then(Json::as_bool)
                .unwrap_or(true);
            self.replace_uncompressed_on_optimize = selection
                .get("replace_uncompressed_on_optimize")
                .and_then(Json::as_bool)
                .unwrap_or(false);
            self.path = text(selection, "path", "");
            self.selected_output = text(selection, "output", "");
            self.fit = text(selection, "fit", "fill");
            self.dark_theme = true;
            let rot = number(selection, "rotation") as u16;
            self.rotation = if matches!(rot, 0 | 90 | 180 | 270) { rot } else { 0 };
            let mode = text(selection, "monitor_mode", "per-monitor");
            self.monitor_mode = if matches!(mode.as_str(), "per-monitor" | "duplicate" | "span") {
                mode
            } else {
                "per-monitor".into()
            };
            if let Some(settings) = selection.get("settings") {
                match PlaybackSettings::parse(settings) {
                    Ok(parsed) => self.settings = parsed,
                    Err(_) => selection_broken = true,
                }
            }
            if let Some(drafts) = selection.get("drafts").and_then(Json::as_array) {
                for item in drafts {
                    if let Ok(assignment) = OutputAssignment::parse(item) {
                        self.drafts.insert(assignment.monitor.clone(), assignment);
                    }
                }
            }
            if selection.get("settings").is_none() {
                let key = if self.selected_output.is_empty() {
                    "*".to_string()
                } else {
                    self.selected_output.clone()
                };
                if let Some(active) = self.drafts.get(&key) {
                    if active.path == self.path {
                        self.settings = active.settings.clone();
                    }
                }
            }
        }
        if has_config {
            if let Ok(config) =
                fileio::read_json(&config_path, fileio::MESSAGE_LIMIT).and_then(|v| Config::parse(&v))
            {
                if selection.is_none() {
                    self.path = config.path.clone();
                    self.selected_output = config.output.clone();
                    self.fit = config.fit.clone();
                    self.rotation = config.rotation;
                    self.monitor_mode = if matches!(
                        config.monitor_mode.as_str(),
                        "per-monitor" | "duplicate" | "span"
                    ) {
                        config.monitor_mode.clone()
                    } else {
                        "per-monitor".into()
                    };
                    self.settings = config.settings.clone();
                }
                if selection.is_none() || self.drafts.is_empty() {
                    if config.assignments.is_empty() && !config.path.is_empty() {
                        let assignment = config.assignment(if self.selected_output.is_empty() {
                            "*"
                        } else {
                            &self.selected_output
                        });
                        self.drafts.insert(assignment.monitor.clone(), assignment);
                    } else {
                        for assignment in &config.assignments {
                            self.drafts
                                .insert(assignment.monitor.clone(), assignment.clone());
                        }
                    }
                }
            } else {
                selection_broken = true;
            }
        }
        let lib_err = self.library.load().is_err();
        let pl_err = match load_playlists() {
            Ok(lists) => {
                self.playlists = lists;
                if let Some(pl) = self.playlists.iter().find(|p| p.id == LIB_ROTATE_ID) {
                    self.lib_rotate_seconds = pl.seconds;
                    self.lib_rotate_shuffle = pl.shuffle;
                }
                false
            }
            Err(_) => true,
        };
        let fresh_store = !has_selection
            && !has_config
            && !self
                .directory
                .join("Library")
                .join("library.json")
                .is_file()
            && !self.directory.join("playlists.json").is_file();
        if fresh_store {
            if startup_task::task_startup_enabled() || startup_task::legacy_startup_enabled() {
                self.startup_enabled = true;
            } else if let Ok(runtime) = runtime_executable() {
                if startup_task::configure_startup_task(true, &runtime).is_ok() {
                    self.startup_enabled = true;
                }
            }
            self.save();
            let is_win11 = krack_win::session::windows_build() >= 22000;
            if !self.directory.join("taskbar.json").is_file() {
                self.save_taskbar();
            }
            if !self.directory.join("start-menu.json").is_file() {
                self.start_menu.enabled = is_win11;
                self.save_start_menu();
            }
            if !self.directory.join("shell-panels.json").is_file() {
                self.shell_panels.enabled = is_win11;
                self.save_shell_panels();
            }
            if !self.directory.join("explorer.json").is_file() {
                self.explorer.enabled = is_win11;
                self.save_explorer();
            }
            if !self.directory.join("top-bar.json").is_file() {
                self.save_top_bar();
            }
        }
        if !matches!(self.fit.as_str(), "fill" | "fit" | "stretch" | "center") {
            self.fit = "fill".into();
        }
        fn load_optional_tool_cfg<T>(
            dir: &Path,
            name: &str,
            parse: impl FnOnce(&Json) -> Result<T>,
            broken: &mut bool,
        ) -> Option<T> {
            let path = dir.join(name);
            if !path.is_file() {
                return None;
            }
            match fileio::read_json(&path, fileio::MESSAGE_LIMIT).and_then(|v| parse(&v)) {
                Ok(parsed) => Some(parsed),
                Err(_) => {
                    let backup = path.with_extension("json.corrupt");
                    if !backup.exists() {
                        let _ = std::fs::copy(&path, &backup);
                    }
                    *broken = true;
                    None
                }
            }
        }
        if let Some(parsed) = load_optional_tool_cfg(
            &self.directory,
            "taskbar.json",
            TaskbarSettings::parse,
            &mut selection_broken,
        ) {
            self.taskbar = parsed;
        }
        if let Some(parsed) = load_optional_tool_cfg(
            &self.directory,
            "top-bar.json",
            TopBarSettings::parse,
            &mut selection_broken,
        ) {
            self.top_bar = parsed;
        }
        if let Some(parsed) = load_optional_tool_cfg(
            &self.directory,
            "start-menu.json",
            StartMenuSettings::parse,
            &mut selection_broken,
        ) {
            self.start_menu = parsed;
        }
        if let Some(parsed) = load_optional_tool_cfg(
            &self.directory,
            "shell-panels.json",
            ShellPanelsSettings::parse,
            &mut selection_broken,
        ) {
            self.shell_panels = parsed;
        }
        if let Some(parsed) = load_optional_tool_cfg(
            &self.directory,
            "explorer.json",
            ExplorerSettings::parse,
            &mut selection_broken,
        ) {
            self.explorer = parsed;
        }
        let w_path = self.directory.join("widgets.json");
        if w_path.is_file() {
            if let Some(mut parsed) = load_optional_tool_cfg(
                &self.directory,
                "widgets.json",
                WidgetsSettings::parse,
                &mut selection_broken,
            ) {
                let work_w = self.primary_work_area_dip().2;
                if parsed.migrate_legacy_default_clock(work_w) {
                    let _ = fileio::write_json(&w_path, &parsed.json());
                }
                self.widgets = parsed;
            }
        } else {
            let work_w = self.primary_work_area_dip().2;
            self.widgets = WidgetsSettings::default_centered(work_w);
        }
        self.wgt_inspect_catalog = self.widgets.widgets.is_empty();
        if selection_broken || lib_err || pl_err {
            self.selection_error =
                "Some saved settings could not be read cleanly; library was preserved.".into();
        }
        Ok(())
    }
}
impl App {
    fn size_window(&mut self, position: Option<RECT>) {
        self.size_window_to(position, 1580, 900);
    }

    fn size_window_to(&mut self, position: Option<RECT>, client_w: i32, client_h: i32) {
        let mut bounds = RECT {
            left: 0,
            top: 0,
            right: self.px(client_w),
            bottom: self.px(client_h),
        };
        let style = unsafe { GetWindowLongPtrW(self.window, GWL_STYLE) } as u32;
        let _ = adjust_window_rect_ex_for_dpi(
            &mut bounds,
            WINDOW_STYLE(style),
            false,
            WINDOW_EX_STYLE(0),
            self.dpi,
        );
        let monitor = unsafe { MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        unsafe {
            let _ = GetMonitorInfoW(monitor, &mut info);
        }
        let work_width = info.rcWork.right - info.rcWork.left;
        let work_height = info.rcWork.bottom - info.rcWork.top;
        let width = (bounds.right - bounds.left).min(work_width - 24);
        let height = (bounds.bottom - bounds.top).min(work_height - 24);
        let x = position
            .map(|value| value.left)
            .unwrap_or(info.rcWork.left + (work_width - width) / 2);
        let y = position
            .map(|value| value.top)
            .unwrap_or(info.rcWork.top + (work_height - height) / 2);
        unsafe {
            let _ = SetWindowPos(
                self.window,
                None,
                x,
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    fn set(&mut self, id: i32, value: &str) {
        if let Some(widget) = self.control_mut(id) {
            if widget.text != value {
                widget.text = value.to_string();
                self.repaint();
            }
        }
    }

    fn optimizer_state(&self) -> OptimizerActions {
        let available = !self.busy
            || matches!(
                self.active_job.as_str(),
                "status"
                    | "startup-query"
                    | "repair-preview"
                    | "preview"
                    | "preview-still"
                    | "settings"
                    | "live"
                    | "taskbar-config"
                    | "taskbar-restore"
                    | "top-bar-config"
                    | "top-bar-restore"
                    | "top-bar-capture-on"
                    | "top-bar-capture-off"
                    | "start-menu-config"
                    | "start-menu-restore"
                    | "shell-panels-config"
                    | "shell-panels-restore"
                    | "explorer-config"
                    | "explorer-restore"
                    | "widgets-config"
                    | "widgets-restore"
            );
        compute_optimizer_actions(
            &self.library.entries,
            &self.path,
            |item| self.library.evidence(item),
            available,
            false,
            self.busy && matches!(self.active_job.as_str(), "convert" | "apply" | "apply-playlist"),
            &self.optimization,
        )
    }

    fn is_ui_available_for_job(busy: bool, active_job: &str) -> bool {
        !busy
            || matches!(
                active_job,
                "status"
                    | "startup-query"
                    | "repair-preview"
                    | "preview"
                    | "preview-still"
                    | "apply"
                    | "apply-playlist"
                    | "settings"
                    | "live"
                    | "taskbar-config"
                    | "taskbar-restore"
                    | "top-bar-config"
                    | "top-bar-restore"
                    | "top-bar-capture-on"
                    | "top-bar-capture-off"
                    | "start-menu-config"
                    | "start-menu-restore"
                    | "shell-panels-config"
                    | "shell-panels-restore"
                    | "explorer-config"
                    | "explorer-restore"
                    | "widgets-config"
                    | "widgets-restore"
            )
    }

    fn enabled(&mut self) {
        let optimizer = self.optimizer_state();
        let available = Self::is_ui_available_for_job(self.busy, &self.active_job);
        let selected = self.selected_library();
        let sort = self
            .control(SORT_COMBO)
            .map(|widget| widget.selected)
            .unwrap_or(0);
        let has_preview = self.preview.is_object()
            || (!self.path.is_empty() && self.selection_error.is_empty());
        let speed_modified = self.settings.rate_milli != 1000;
        for widget in self.controls.values_mut() {
            widget.enabled = available;
        }
        let outputs_ready = !self.outputs.is_empty();
        let running = self.running;
        if let Some(widget) = self.control_mut(APPLY) {
            widget.enabled = available && has_preview && outputs_ready;
        }
        if let Some(widget) = self.control_mut(BTN_FOOTER_AUTO_OPT) {
            widget.enabled = available;
        }
        if let Some(widget) = self.control_mut(PAUSE_BUTTON) {
            widget.enabled = available && running;
        }
        if let Some(widget) = self.control_mut(STOP_BUTTON) {
            widget.enabled = available && running;
        }
        if let Some(widget) = self.control_mut(REMOVE_ITEM) {
            widget.enabled = available && selected.is_some();
        }
        if let Some(widget) = self.control_mut(FAVORITE_BUTTON) {
            widget.enabled = available && selected.is_some();
        }
        if let Some(widget) = self.control_mut(PIN_BUTTON) {
            widget.enabled = available && selected.is_some();
        }
        if let Some(widget) = self.control_mut(LIBRARY_UP) {
            widget.enabled =
                available && sort == 0 && selected.is_some_and(|index| index > 0);
        }
        let library_len = self.library.entries.len();
        if let Some(widget) = self.control_mut(LIBRARY_DOWN) {
            widget.enabled =
                available && sort == 0 && selected.is_some_and(|index| index + 1 < library_len);
        }
        if let Some(widget) = self.control_mut(SPEED_RESET) {
            widget.enabled = available && speed_modified;
        }
        let has_lib = !self.library.entries.is_empty();
        let has_multi_lib = self.library.entries.len() > 1;
        for id in [CMB_LIB_AUTOROTATE, BTN_LIB_SHUFFLE] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && has_lib;
            }
        }
        if let Some(widget) = self.control_mut(BTN_LIB_NEXT) {
            widget.enabled = available && has_multi_lib;
        }
        for (id, enabled) in [
            (PLAY_ORIGINAL, optimizer.play_original),
            (PLAY_PREPARED, optimizer.play_prepared),
            (REMOVE_PREPARED, optimizer.remove),
            (RELINK_SOURCE, optimizer.relink),
            (OPTIMIZE_BUTTON, optimizer.analyze),
            (CONVERT_BUTTON, optimizer.convert),
            (CANCEL_CONVERSION, optimizer.cancel),
        ] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = enabled;
            }
        }
        let has_opt_dups = self.library.entries.iter().any(|copy| {
            let orig = text(copy, "original_path", "");
            let cp = text(copy, "path", "");
            !orig.is_empty()
                && !cp.is_empty()
                && orig != cp
                && self.library.entries.iter().any(|e| text(e, "path", "") == orig)
        });
        if let Some(widget) = self.control_mut(CHK_REPLACE_UNCOMPRESSED) {
            widget.enabled = available;
        }
        if let Some(widget) = self.control_mut(BTN_REMOVE_DUPLICATES) {
            widget.enabled = available && has_opt_dups;
        }
        let startup_enabled = self.queued_startup_target.unwrap_or(self.startup_enabled);
        let startup_queued = self.queued_startup_target.is_some();
        if let Some(widget) = self.control_mut(STARTUP_BUTTON) {
            widget.enabled = available && !startup_queued;
            widget.text = if startup_enabled {
                "[x] Start with Windows".into()
            } else {
                "[ ] Start with Windows".into()
            };
        }
        let audio_muted = self.settings.audio.muted;
        if let Some(widget) = self.control_mut(AUDIO_VOLUME) {
            widget.enabled = available && !audio_muted;
        }
        let has_day = !self.settings.behavior.day_path.is_empty();
        if let Some(widget) = self.control_mut(CLEAR_DAY_WALLPAPER) {
            widget.enabled = available && has_day;
        }
        let has_night = !self.settings.behavior.night_path.is_empty();
        if let Some(widget) = self.control_mut(CLEAR_NIGHT_WALLPAPER) {
            widget.enabled = available && has_night;
        }
        let tb_on = self.taskbar.enabled;
        let tb_full_bar = matches!(
            self.taskbar.style.as_str(),
            "clear" | "blur" | "acrylic" | "opaque"
        );
        let tb_not_opaque = self.taskbar.style != "opaque";
        let tb_float_cap = self.taskbar.floating && tb_not_opaque;
        for i in 0..UI_TASKBAR_STYLES.len() {
            if let Some(widget) = self.control_mut(tb_style_btn_id(i)) {
                widget.enabled = available && tb_on;
            }
        }
        if let Some(widget) = self.control_mut(CHK_TB_FLOATING) {
            widget.enabled = available && tb_on && tb_full_bar && tb_not_opaque;
        }
        for id in [
            CHK_TB_HIDE_BORDER,
            CHK_TB_MAXIMIZED,
            CHK_TB_ADAPTIVE_FROST,
            CHK_TB_COMPACT,
            CHK_TB_TRAY_MENUS,
        ] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && tb_on;
            }
        }
        for id in [SLD_TB_OPACITY, SLD_TB_RIM] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && tb_on;
            }
        }
        if let Some(widget) = self.control_mut(SLD_TB_RADIUS) {
            widget.enabled = available && tb_on && (tb_float_cap || !tb_full_bar);
        }
        let sm_supported = start_menu_supported();
        let sm_on = sm_supported && self.start_menu.enabled;
        for id in [
            BTN_DESKTOP_TAB_TB,
            BTN_DESKTOP_TAB_TOP_BAR,
            BTN_DESKTOP_TAB_SM,
            BTN_DESKTOP_TAB_PANELS,
            BTN_DESKTOP_TAB_EXPLORER,
            BTN_DESKTOP_THEME_BASE,
            BTN_DESKTOP_THEME_BASE + 1,
            BTN_DESKTOP_THEME_BASE + 2,
            BTN_DESKTOP_THEME_BASE + 3,
            BTN_DESKTOP_THEME_BASE + 4,
            BTN_PREFS_TAB_GENERAL,
            BTN_PREFS_TAB_AUTOMATION,
            BTN_PREF_PROF_ADAPTIVE,
            BTN_PREF_PROF_ECO,
            BTN_PREF_PROF_CINEMA,
            BTN_TOPBAR_PREVIEW_MODE,
            BTN_TOPBAR_SUBTAB_STYLE,
            BTN_TOPBAR_SUBTAB_BEHAVIOR,
            BTN_ADD_WEB_URL,
            CHK_TOPBAR_ENABLED,
            BTN_TOPBAR_RESTORE,
        ] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available;
            }
        }
        let bar_on = self.top_bar.enabled;
        for id in TOPBAR_MODE_IDS
            .into_iter()
            .chain(TOPBAR_SURFACE_IDS)
            .chain(BTN_TOPBAR_SCALE_BASE..BTN_TOPBAR_SCALE_BASE + TOP_BAR_SCALES.len() as i32)
            .chain([
                BTN_TOPBAR_GLOW_BASE,
                BTN_TOPBAR_GLOW_CUSTOM,
                SLD_TOPBAR_OPACITY,
                SLD_TOPBAR_HEIGHT,
                CHK_TOPBAR_MEDIA,
                CHK_TOPBAR_MEDIA_PLAYING,
                CHK_TOPBAR_BRIGHTNESS,
                CHK_TOPBAR_VOLUME,
                CHK_TOPBAR_CLOCK,
                CHK_TOPBAR_CLOCK_24H,
                CHK_TOPBAR_FOCUS,
                CHK_TOPBAR_BATTERY,
                CHK_TOPBAR_NOTIFS,
                CHK_TOPBAR_QUICK,
                CHK_TOPBAR_SHELF,
                CHK_TOPBAR_MINIMAL,
                CHK_TOPBAR_ALL_MONS,
                CHK_TOPBAR_HIDE_FS,
                BTN_TOPBAR_TRIGGER_BASE,
                BTN_TOPBAR_TRIGGER_BASE + 1,
                BTN_TOPBAR_TRIGGER_BASE + 2,
                BTN_TOPBAR_TRIGGER_BASE + 3,
                SLD_TOPBAR_DELAY,
                BTN_TOPBAR_HOTKEY,
                BTN_TOPBAR_HOTKEY_CLEAR,
                BTN_TOPBAR_POS_BASE,
                BTN_TOPBAR_POS_BASE + 1,
                BTN_TOPBAR_POS_BASE + 2,
                BTN_TOPBAR_POS_BASE + 3,
                BTN_TOPBAR_POS_BASE + 4,
                BTN_TOPBAR_POS_BASE + 5,
                EDT_TOPBAR_HIDE_APPS,
                EDT_TOPBAR_MOVE_APPS,
                BTN_TOPBAR_MOVEPOS_BASE,
                BTN_TOPBAR_MOVEPOS_BASE + 1,
                BTN_TOPBAR_MOVEPOS_BASE + 2,
                BTN_TOPBAR_MOVEPOS_BASE + 3,
                BTN_TOPBAR_MOVEPOS_BASE + 4,
                BTN_TOPBAR_MOVEPOS_BASE + 5,
            ])
        {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && bar_on;
            }
        }
        for id in [CHK_SM_ENABLED, BTN_SM_RESTORE] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && sm_supported;
            }
        }
        let pnl_on = self.shell_panels.enabled;
        for id in [CHK_PNL_ENABLED, BTN_PNL_RESTORE] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available;
            }
        }
        for id in (BTN_PNL_STYLE_BASE..=BTN_PNL_STYLE_BASE + 2)
            .chain(BTN_PNL_TILE_BASE..=BTN_PNL_TILE_BASE + 2)
            .chain([
            SLD_PNL_OPACITY,
            SLD_PNL_BLUR,
            SLD_PNL_RADIUS,
            CHK_PNL_NOTIFS,
            CHK_PNL_CC,
            CHK_PNL_TOASTS,
            CHK_PNL_HIDE_FOCUS,
            CHK_PNL_HIDE_SCROLL,
            CHK_PNL_HIDE_PIPS,
        ])
        {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && pnl_on;
            }
        }
        let exp_on = self.explorer.enabled;
        for id in [CHK_EXP_ENABLED, BTN_EXP_RESTORE] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available;
            }
        }
        for id in (BTN_EXP_DRIVE_BASE..=BTN_EXP_DRIVE_BASE + 4)
            .chain(BTN_EXP_ICON_BASE..=BTN_EXP_ICON_BASE + 1)
            .chain([
                SLD_EXP_BLUR,
                SLD_EXP_OPACITY,
                SLD_EXP_RADIUS,
                CHK_EXP_SCROLL,
                CHK_EXP_DIVIDERS,
                CHK_EXP_COMPACT_TABS,
            ])
        {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && exp_on;
            }
        }
        for i in 0..START_MENU_THEMES.len() {
            if let Some(widget) = self.control_mut(sm_style_btn_id(i)) {
                widget.enabled = available && sm_on;
            }
        }
        for i in 0..START_MENU_SIZES.len() as i32 {
            if let Some(widget) = self.control_mut(BTN_SM_SIZE_BASE + i) {
                widget.enabled = available && sm_on;
            }
        }
        for id in [
            BTN_SM_MINIMAL_PRESET,
            CHK_SM_HIDE_REC,
            CHK_SM_HIDE_ALL,
            CHK_SM_HIDE_SEARCH,
            CHK_SM_HIDE_FOOTER,
            CHK_SM_PINNED_CARDS,
            CHK_SM_HIDE_HEADERS,
            SLD_SM_OPACITY,
            SLD_SM_BLUR,
            SLD_SM_RADIUS,
            SLD_SM_FLOAT_GAP,
        ] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && sm_on;
            }
        }
        let cat_sel_ok = self
            .control(LST_WGT_CATALOG)
            .map(|w| w.selected >= 0 && (w.selected as usize) < self.wgt_catalog_view.len())
            .unwrap_or(false);
        let wgt_len = self.widgets.widgets.len();
        if let Some(widget) = self.control_mut(BTN_WGT_ADD) {
            widget.enabled = available && cat_sel_ok && wgt_len < MAX_WIDGETS;
        }
        if let Some(widget) = self.control_mut(BTN_WGT_CLEAR_ALL) {
            widget.enabled = available && wgt_len > 0;
        }
        if let Some(widget) = self.control_mut(BTN_WGT_SAVE_PRESET) {
            widget.enabled = available && wgt_len > 0;
        }
        let has_path = !self.path.is_empty();
        if let Some(widget) = self.control_mut(BTN_WGT_LINK_PRESET) {
            widget.enabled = available && has_path;
        }
        let wgt_sel = self.selected_widget_index();
        let has_wgt_sel = wgt_sel.is_some();
        let can_browse = wgt_sel
            .and_then(|i| self.widgets.widgets.get(i))
            .is_some_and(|w| krack_core::widgets::is_clock_format_widget(&w.kind));
        let is_borderless = wgt_sel
            .and_then(|i| self.widgets.widgets.get(i))
            .is_some_and(|w| is_borderless_clock_widget(&w.kind));
        if let Some(widget) = self.control_mut(BTN_WGT_CONFIGURE) {
            widget.enabled = available && has_wgt_sel;
        }
        for id in [
            BTN_WGT_TOGGLE_VIS,
            BTN_WGT_REMOVE,
            CHK_WGT_LOCK_ONE,
            CHK_WGT_AUTO_SNAP,
            BTN_WGT_SNAP_CENTER,
            CMB_WGT_TEXT_MODE,
            CMB_WGT_SNAP,
            CMB_WGT_VISIBILITY,
            SLD_WGT_SCALE,
            EDT_WGT_PARAM,
            BTN_WGT_PARAM_SAVE,
            BTN_WGT_PARAM_RESET,
            BTN_WGT_COLOR_ALL,
            BTN_WGT_COLOR_RESET,
        ] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && has_wgt_sel;
            }
        }
        for id in [BTN_WGT_COLOR_DAY, BTN_WGT_COLOR_DATE, BTN_WGT_COLOR_TIME] {
            if let Some(widget) = self.control_mut(id) {
                widget.enabled = available && has_wgt_sel && is_borderless;
            }
        }
        if let Some(widget) = self.control_mut(SLD_WGT_OPACITY) {
            widget.enabled = available && has_wgt_sel && !is_borderless;
        }
        for i in 0..4 {
            if let Some(widget) = self.control_mut(BTN_WGT_SURF_BASE + i) {
                widget.enabled = available && has_wgt_sel && !is_borderless;
            }
        }
        if let Some(widget) = self.control_mut(BTN_WGT_PARAM_BROWSE) {
            widget.enabled = available && can_browse;
        }
        self.repaint();
    }

    fn refresh_library(&mut self) {
        self.still_dirty = true;
        self.library_view.clear();
        let needle = self
            .control(SEARCH_BOX)
            .map(|widget| widget.text.to_lowercase())
            .unwrap_or_default();
        let sort = self
            .control(SORT_COMBO)
            .map(|widget| widget.selected)
            .unwrap_or(0);
        for (index, entry) in self.library.entries.iter().enumerate() {
            let title = text(entry, "path", "").to_lowercase();
            if !title.contains(&needle)
                || ((sort == 3 || self.library_filter == 1) && !flag(entry, "favorite"))
                || (self.library_filter == 2 && !flag(entry, "pinned"))
            {
                continue;
            }
            self.library_view.push(index);
        }
        let entries = self.library.entries.clone();
        self.library_view.sort_by(|a, b| {
            let x = &entries[*a];
            let y = &entries[*b];
            if flag(x, "pinned") != flag(y, "pinned") {
                return flag(y, "pinned").cmp(&flag(x, "pinned"));
            }
            if sort == 1 {
                let name = |entry: &Json| {
                    Path::new(&text(entry, "path", ""))
                        .file_name()
                        .map(|value| value.to_string_lossy().to_lowercase())
                        .unwrap_or_default()
                };
                name(x).cmp(&name(y))
            } else if sort == 2 {
                number(y, "recent")
                    .partial_cmp(&number(x, "recent"))
                    .unwrap_or(std::cmp::Ordering::Equal)
            } else {
                a.cmp(b)
            }
        });
        let preview_poster = text(&self.preview, "poster", "");
        let entries = self.library.entries.clone();
        self.library_bitmaps.retain(|key, _| {
            key == &preview_poster
                || entries
                    .iter()
                    .any(|entry| text(entry, "poster", "") == *key)
        });
        let mut items = Vec::new();
        let mut selected = -1;
        for (view_index, library_index) in self.library_view.iter().enumerate() {
            let entry = &self.library.entries[*library_index];
            let entry_path = text(entry, "path", "");
            let name = if entry.str_field("kind") == Some("web")
                || krack_core::web_wallpaper::is_web_source_path(&entry_path)
            {
                text(entry, "name", &entry_path)
            } else {
                Path::new(&entry_path)
                    .file_name()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_default()
            };
            let prefix = if flag(entry, "pinned") { "↑ " } else { "" };
            let star = if flag(entry, "favorite") { "★ " } else { "" };
            items.push(format!("{prefix}{star}{name}"));
            if entry_path == self.path {
                selected = view_index as i32;
            }
        }
        let saved_top = self
            .control(LIBRARY_LIST)
            .map(|widget| widget.top)
            .unwrap_or(0);
        let view_len = self.library_view.len();
        if let Some(widget) = self.control_mut(LIBRARY_LIST) {
            widget.items = items;
            widget.selected = selected;
            let rows = ((widget.rect.h / list_row_height(LIBRARY_LIST)) as i32).max(1);
            let max_top = (view_len as i32 - rows).max(0);
            widget.top = saved_top.clamp(0, max_top);
            if selected >= 0 {
                if selected < widget.top {
                    widget.top = selected;
                } else if selected >= widget.top + rows {
                    widget.top = selected - rows + 1;
                }
            }
        }
        self.enabled();
        self.repaint();
    }

    fn queue_library_repairs(&mut self) {
        for entry in &self.library.entries {
            let p = text(entry, "path", "");
            let is_web = entry.str_field("kind") == Some("web")
                || krack_core::web_wallpaper::is_web_source_path(&p);
            let source_ok = if is_web {
                let low = p.to_ascii_lowercase();
                low.starts_with("https://") || low.starts_with("http://") || Path::new(&p).is_file()
            } else {
                Path::new(&p).is_file()
            };
            if !p.is_empty()
                && p != self.path
                && source_ok
                && !self.library.fresh(entry)
                && !self.repair_queue.contains(&p)
            {
                self.repair_queue.push(p);
            }
        }
    }

    fn load_thumbnail(&mut self) {
        self.still_dirty = true;
        self.job("status", false);
    }

    fn select_library(&mut self, index: usize, apply_now: bool) {
        if index >= self.library.entries.len() {
            return;
        }
        if self.busy {
            self.pending_selection = text(&self.library.entries[index], "path", "");
            self.pending_selection_apply |= apply_now;
            return;
        }
        let item = self.library.entries[index].clone();
        self.path = text(&item, "path", "");
        if let Some(view_index) = self
            .library_view
            .iter()
            .position(|&entry_idx| entry_idx == index)
        {
            let row_h = list_row_height(LIBRARY_LIST);
            if let Some(widget) = self.controls.get_mut(&LIBRARY_LIST) {
                widget.selected = view_index as i32;
                if widget.rect.h > 0.0 && row_h > 0.0 {
                    let rows = ((widget.rect.h / row_h) as i32).max(1);
                    widget.top =
                        clamp_list_scroll(widget.top, widget.selected, widget.items.len(), rows);
                }
            }
        }
        self.selection_error.clear();
        self.save();
        let is_web = item.str_field("kind") == Some("web")
            || krack_core::web_wallpaper::is_web_source_path(&self.path);
        if is_web {
            let local_missing = {
                let low = self.path.to_ascii_lowercase();
                !low.starts_with("https://")
                    && !low.starts_with("http://")
                    && !Path::new(&self.path).is_file()
            };
            if local_missing {
                self.preview = Json::Null;
                self.preview_bitmap = None;
                self.thumbnail = None;
                self.selection_error = "Local HTML file is missing or moved.".into();
                self.set(STATUS_TITLE, "Source file is missing");
                let missing = self.selection_error.clone();
                self.set(STATUS_DETAIL, &missing);
                self.enabled();
                return;
            }
            self.optimization = Json::Null;
            self.preview = item.clone();
            let poster = text(&item, "poster", "");
            let has_poster = !poster.is_empty() && Path::new(&poster).is_file();
            let title = text(&item, "name", "Web Wallpaper");
            let detail = self.path.clone();
            self.set(STATUS_TITLE, &title);
            self.set(STATUS_DETAIL, &detail);
            self.enabled();
            if has_poster {
                if let Some(still) = self.library_bitmaps.get(&poster) {
                    self.preview_bitmap = Some(still.clone());
                    self.thumbnail = Some(still.clone());
                    self.preview_path = poster;
                } else {
                    self.preview_bitmap = None;
                    self.thumbnail = None;
                    self.preview_path.clear();
                    self.still_dirty = true;
                    self.job("preview-still", false);
                }
                self.job("status", false);
                if apply_now {
                    self.job("apply", false);
                }
            } else {
                self.preview_bitmap = None;
                self.thumbnail = None;
                self.preview_path.clear();
                self.set(STATUS_TITLE, "Fetching web preview...");
                if apply_now {
                    self.pending_action = "apply".into();
                }
                self.job("preview", false);
            }
            return;
        }
        if !Path::new(&self.path).is_file() {
            self.preview = Json::Null;
            self.preview_bitmap = None;
            self.thumbnail = None;
            self.selection_error =
                "Source file is missing or moved. Relink its new location; originals are never moved."
                    .into();
            self.set(STATUS_TITLE, "Source file is missing");
            let missing = self.selection_error.clone();
            self.set(STATUS_DETAIL, &missing);
            self.enabled();
            return;
        }
        if !self.library.fresh(&item) {
            self.preview = Json::Null;
            self.preview_bitmap = None;
            self.thumbnail = None;
            self.selection_error.clear();
            self.set(STATUS_TITLE, "Refreshing wallpaper preview...");
            self.set(STATUS_DETAIL, &paths::file_name(&self.path));
            if apply_now {
                self.pending_action = "apply".into();
            }
            self.enabled();
            self.job("preview", false);
            return;
        }
        self.optimization = Json::Null;
        self.preview = item.clone();
        let poster = text(&item, "poster", "");
        if !poster.is_empty() {
            if let Some(still) = self.library_bitmaps.get(&poster) {
                self.preview_bitmap = Some(still.clone());
                self.thumbnail = Some(still.clone());
            }
            if self.preview_path != poster {
                self.still_dirty = true;
                self.job("preview-still", false);
            }
        }
        self.job("status", false);
        if apply_now {
            self.job("apply", false);
        }
    }

    fn sync_library_autorotate_playlist(&mut self) {
        let items: Vec<String> = self
            .library
            .entries
            .iter()
            .filter_map(|entry| {
                let p = text(entry, "path", "");
                if p.is_empty() {
                    return None;
                }
                let is_web = entry.str_field("kind") == Some("web")
                    || krack_core::web_wallpaper::is_web_source_path(&p);
                (is_web || Path::new(&p).is_file()).then_some(p)
            })
            .collect();
        let mut pl = Playlist::default();
        pl.id = LIB_ROTATE_ID.into();
        pl.name = "Library Auto-Rotate".into();
        pl.seconds = self.lib_rotate_seconds;
        pl.rotation_mode = if self.lib_rotate_seconds > 0 {
            "interval".into()
        } else {
            "manual".into()
        };
        pl.shuffle = self.lib_rotate_shuffle;
        pl.looped = true;
        pl.items = items;
        if let Some(existing) = self.playlists.iter_mut().find(|p| p.id == LIB_ROTATE_ID) {
            *existing = pl;
        } else {
            self.playlists.push(pl);
        }
        self.save_playlists();
    }

    fn set_controls(&mut self) {
        self.sync_preset();
        let mode_index = match self.monitor_mode.as_str() {
            "duplicate" => 1,
            "span" => 2,
            _ => 0,
        };
        if let Some(widget) = self.control_mut(MONITOR_MODE_COMBO) {
            widget.selected = mode_index;
        }
        let muted = self.settings.audio.muted;
        let auto_other = self.settings.audio.auto_mute_other_audio;
        let auto_fs = self.settings.audio.auto_mute_fullscreen;
        let vol = self.settings.audio.volume.clamp(0, 100);
        if let Some(widget) = self.control_mut(AUDIO_MUTE) {
            widget.text = if muted {
                "[x] Mute audio".into()
            } else {
                "[ ] Mute audio".into()
            };
        }
        if let Some(widget) = self.control_mut(AUDIO_VOLUME) {
            widget.value = vol;
        }
        self.set(AUDIO_VOLUME_VAL, &format!("{vol}%"));
        if let Some(widget) = self.control_mut(AUDIO_AUTO_OTHER) {
            widget.text = if auto_other {
                "[x] Auto-mute on other audio".into()
            } else {
                "[ ] Auto-mute on other audio".into()
            };
        }
        if let Some(widget) = self.control_mut(AUDIO_AUTO_FS) {
            widget.text = if auto_fs {
                "[x] Auto-mute in fullscreen".into()
            } else {
                "[ ] Auto-mute in fullscreen".into()
            };
        }
        let rate = self.settings.rate_milli;
        if let Some(widget) = self.control_mut(SPEED_SLIDER) {
            widget.value = rate;
        }
        self.set(SPEED_VALUE, &format!("{:.2}", rate as f64 / 1000.0));
        let fullscreen = if self.settings.behavior.fullscreen == "keep" {
            1
        } else if self.settings.behavior.fullscreen == "release" {
            2
        } else {
            0
        };
        if let Some(widget) = self.control_mut(FULLSCREEN_COMBO) {
            widget.selected = fullscreen;
        }
        let focus = if self.settings.behavior.focus == "pause" {
            1
        } else {
            0
        };
        if let Some(widget) = self.control_mut(FOCUS_COMBO) {
            widget.selected = focus;
        }
        let covered = if self.settings.behavior.covered == "keep" {
            1
        } else {
            0
        };
        if let Some(widget) = self.control_mut(COVERED_COMBO) {
            widget.selected = covered;
        }
        let power = if self.settings.behavior.power == "normal" {
            0
        } else if self.settings.behavior.power == "reduce" {
            1
        } else {
            2
        };
        if let Some(widget) = self.control_mut(POWER_COMBO) {
            widget.selected = power;
        }
        let hotkeys_on = self.settings.behavior.hotkeys;
        if let Some(widget) = self.control_mut(HOTKEYS_TOGGLE) {
            widget.text = if hotkeys_on {
                "[x] Global hotkeys".into()
            } else {
                "[ ] Global hotkeys".into()
            };
        }
        let auto_opt_on = self.auto_optimize_wallpapers;
        if let Some(widget) = self.control_mut(AUTO_OPTIMIZE_TOGGLE) {
            widget.text = if auto_opt_on {
                "[x] Auto-optimize".into()
            } else {
                "[ ] Auto-optimize".into()
            };
        }
        let scheme_idx = self.detected_hotkey_scheme();
        if let Some(widget) = self.control_mut(HOTKEY_SCHEME_COMBO) {
            let mut items = vec![
                "Ctrl + Alt".into(),
                "Ctrl + Shift".into(),
                "Alt + Shift".into(),
                "Win + Alt".into(),
            ];
            if scheme_idx == 4 {
                items.push("Custom".into());
            }
            widget.items = items;
            widget.selected = scheme_idx;
        }
        let pause_csv = format_pause_apps_csv(&self.settings.behavior.pause_apps);
        if self.focused != PAUSE_APPS_EDIT {
            if let Some(widget) = self.control_mut(PAUSE_APPS_EDIT) {
                widget.text = pause_csv;
            }
        }
        if let Some(widget) = self.control_mut(PAUSE_APPS_CYCLE) {
            widget.text = "Presets".into();
        }
        let mode_sel = match self.settings.behavior.auto_switch_mode.as_str() {
            "theme" => 1,
            "schedule" => 2,
            _ => 0,
        };
        if let Some(widget) = self.control_mut(AUTO_SWITCH_MODE) {
            widget.selected = mode_sel;
        }
        let day_h = self.settings.behavior.day_hour.min(23);
        let night_h = self.settings.behavior.night_hour.min(23);
        if let Some(widget) = self.control_mut(AUTO_SWITCH_HOURS) {
            widget.selected = i32::from(day_h);
        }
        if let Some(widget) = self.control_mut(AUTO_SWITCH_NIGHT_HOUR) {
            widget.selected = i32::from(night_h);
        }
        let day_name = if self.settings.behavior.day_path.is_empty() {
            "Set Day Wallpaper".into()
        } else {
            format!("Day: {}", paths::file_name(&self.settings.behavior.day_path))
        };
        if let Some(widget) = self.control_mut(SET_DAY_WALLPAPER) {
            widget.text = day_name;
        }
        let night_name = if self.settings.behavior.night_path.is_empty() {
            "Set Night Wallpaper".into()
        } else {
            format!(
                "Night: {}",
                paths::file_name(&self.settings.behavior.night_path)
            )
        };
        if let Some(widget) = self.control_mut(SET_NIGHT_WALLPAPER) {
            widget.text = night_name;
        }
        // Taskbar Studio controls
        let check_text = |on: bool, label: &str| {
            if on {
                format!("[x] {label}")
            } else {
                format!("[ ] {label}")
            }
        };
        let tb = self.taskbar.clone();
        if let Some(widget) = self.control_mut(CHK_TB_ENABLED) {
            widget.text = check_text(tb.enabled, "Enable taskbar");
        }
        if let Some(widget) = self.control_mut(CHK_TB_FLOATING) {
            widget.text = check_text(tb.floating, "Floating bar");
        }
        if let Some(widget) = self.control_mut(CHK_TB_HIDE_BORDER) {
            widget.text = check_text(tb.hide_border, "Hide top line");
        }
        if let Some(widget) = self.control_mut(CHK_TB_MAXIMIZED) {
            widget.text = check_text(tb.maximized_style != "same", "Solid when maximized");
        }
        if let Some(widget) = self.control_mut(CHK_TB_ADAPTIVE_FROST) {
            widget.text = check_text(tb.adaptive_frost, "Adaptive frost");
        }
        if let Some(widget) = self.control_mut(CHK_TB_COMPACT) {
            widget.text = check_text(tb.compact_height, "Compact height");
        }
        if let Some(widget) = self.control_mut(CHK_TB_TRAY_MENUS) {
            widget.text = check_text(tb.style_tray_menus, "Tray & right-click menus");
        }
        if let Some(widget) = self.control_mut(SLD_TB_OPACITY) {
            widget.value = i32::from(tb.opacity);
        }
        self.set(
            LBL_TB_OPACITY,
            &if tb.opacity == 0 {
                if tb.style == "clear" {
                    "Tint / Opacity · 0% (Clear)".to_string()
                } else {
                    "Tint / Opacity · 0% (Crystal)".to_string()
                }
            } else {
                format!("Tint / Opacity · {}%", tb.opacity)
            },
        );
        if let Some(widget) = self.control_mut(SLD_TB_RIM) {
            widget.value = i32::from(tb.rim_intensity);
        }
        self.set(LBL_TB_RIM, &format!("Rim Glow · {}%", tb.rim_intensity));
        if let Some(widget) = self.control_mut(SLD_TB_RADIUS) {
            widget.value = i32::from(tb.corner_radius);
        }
        self.set(
            LBL_TB_RADIUS,
            &if tb.corner_radius == 0 && tb.style != "clear" {
                "Corner roundness · Auto".to_string()
            } else {
                format!("Corner roundness · {} px", tb.corner_radius)
            },
        );
        let tb_status = self.taskbar_status_text.clone();
        self.set(LBL_TB_STATUS, &tb_status);

        let bar = self.top_bar.clone();
        for (id, checked, label) in [
            (CHK_TOPBAR_ENABLED, bar.enabled, "Enable Dynamic Island"),
            (CHK_TOPBAR_MEDIA, bar.show_media, "Media controls"),
            (CHK_TOPBAR_MEDIA_PLAYING, bar.media_only_when_playing, "Only while playing"),
            (CHK_TOPBAR_BRIGHTNESS, bar.show_brightness, "Brightness slider"),
            (CHK_TOPBAR_VOLUME, bar.show_volume, "Volume slider"),
            (CHK_TOPBAR_CLOCK, bar.show_clock, "Clock"),
            (CHK_TOPBAR_BATTERY, bar.show_battery, "Battery"),
            (CHK_TOPBAR_NOTIFS, bar.show_notifications, "Notifications"),
            (CHK_TOPBAR_QUICK, bar.show_quick_actions, "Quick actions"),
            (CHK_TOPBAR_SHELF, bar.show_shelf, "File Drop Shelf"),
            (CHK_TOPBAR_MINIMAL, bar.minimal_notch, "Minimal idle"),
            (CHK_TOPBAR_ALL_MONS, bar.all_monitors, "All monitors"),
            (CHK_TOPBAR_HIDE_FS, bar.hide_in_fullscreen, "Hide in fullscreen"),
        ] {
            if let Some(widget) = self.control_mut(id) {
                widget.text = check_text(checked, label);
            }
        }
        if let Some(widget) = self.control_mut(CHK_TOPBAR_CLOCK_24H) {
            widget.text = if bar.clock_24h { "24h" } else { "12h" }.into();
        }
        if let Some(widget) = self.control_mut(BTN_TOPBAR_GLOW_CUSTOM) {
            widget.text = format!("Pick Color · #{:06X}", bar.glow_rgb & 0x00FF_FFFF);
        }
        if let Some(widget) = self.control_mut(CHK_TOPBAR_FOCUS) {
            widget.text = check_text(bar.show_focus, "Focus timer tab");
        }
        if let Some(widget) = self.control_mut(SLD_TOPBAR_OPACITY) {
            widget.value = i32::from(bar.opacity);
        }
        self.set(LBL_TOPBAR_OPACITY, &format!("Opacity · {}%", bar.opacity));
        if let Some(widget) = self.control_mut(SLD_TOPBAR_HEIGHT) {
            widget.value = i32::from(bar.height_px);
        }
        self.set(LBL_TOPBAR_HEIGHT, &format!("Bar height · {} px", bar.height_px));
        if let Some(widget) = self.control_mut(SLD_TOPBAR_DELAY) {
            widget.value = i32::from(bar.hover_delay_ms.min(1000));
        }
        self.set(
            LBL_TOPBAR_DELAY,
            &if bar.trigger_mode == "click" {
                "Hover delay · disabled in Click Only mode".into()
            } else if bar.hover_delay_ms == 0 {
                "Hover delay · 0 ms (instant)".into()
            } else {
                format!("Hover delay · {} ms", bar.hover_delay_ms)
            },
        );
        let rec_tb_hk = self.recording_top_bar_hotkey;
        if let Some(widget) = self.control_mut(BTN_TOPBAR_HOTKEY) {
            widget.text = if rec_tb_hk {
                "Press shortcut keys… (Esc cancels)".into()
            } else if bar.hotkey.trim().is_empty() {
                "None · Click to set hotkey".into()
            } else {
                bar.hotkey.clone()
            };
        }
        let pos_hint = if bar.position == "custom" {
            format!(
                "Custom ({}%, {}%) · Hold Alt+drag pill to adjust",
                bar.custom_x_pct, bar.custom_y_pct
            )
        } else {
            "Tip: Hold Alt and drag the pill to place anywhere".into()
        };
        self.set(LBL_TOPBAR_POS_HINT, &pos_hint);
        if self.focused != EDT_TOPBAR_HIDE_APPS {
            if let Some(widget) = self.control_mut(EDT_TOPBAR_HIDE_APPS) {
                widget.text = format_top_bar_apps(&bar.hide_apps);
            }
        }
        if self.focused != EDT_TOPBAR_MOVE_APPS {
            if let Some(widget) = self.control_mut(EDT_TOPBAR_MOVE_APPS) {
                widget.text = format_top_bar_apps(&bar.reposition_apps);
            }
        }
        let top_bar_status = self.top_bar_status_text.clone();
        self.set(LBL_TOPBAR_STATUS, &top_bar_status);

        let replace_uncompressed = self.replace_uncompressed_on_optimize;
        if let Some(widget) = self.control_mut(CHK_REPLACE_UNCOMPRESSED) {
            widget.text = check_text(
                replace_uncompressed,
                "Remove original entry after optimize",
            );
        }

        let tb_expanded = self.top_bar_preview_expanded;
        if let Some(widget) = self.control_mut(BTN_TOPBAR_PREVIEW_MODE) {
            widget.text = if tb_expanded {
                "Preview: Expanded".into()
            } else {
                "Preview: Idle".into()
            };
        }

        let sm = self.start_menu.clone();
        if let Some(widget) = self.control_mut(CHK_SM_ENABLED) {
            widget.text = check_text(start_menu_supported() && sm.enabled, "Enable Start Menu");
        }
        if let Some(widget) = self.control_mut(SLD_SM_OPACITY) {
            widget.value = i32::from(sm.opacity);
        }
        if let Some(widget) = self.control_mut(SLD_SM_BLUR) {
            widget.value = i32::from(sm.blur_amount.min(40));
        }
        self.set(
            LBL_SM_BLUR,
            &format!("Blur intensity · {} px", sm.blur_amount.min(40)),
        );
        self.set(
            LBL_SM_OPACITY,
            &if sm.opacity == 0 {
                if sm.style == "clear" {
                    "Surface tint · 0% (Clear)".to_string()
                } else {
                    "Surface tint · 0% (Crystal)".to_string()
                }
            } else {
                format!("Surface tint · {}%", sm.opacity)
            },
        );
        if let Some(widget) = self.control_mut(CHK_SM_HIDE_REC) {
            widget.text = check_text(sm.hide_recommended, "Pinned only");
        }
        if let Some(widget) = self.control_mut(CHK_SM_HIDE_ALL) {
            widget.text = check_text(sm.hide_all_apps, "Hide All Apps");
        }
        if let Some(widget) = self.control_mut(CHK_SM_HIDE_SEARCH) {
            widget.text = check_text(sm.hide_search, "Hide search bar");
        }
        if let Some(widget) = self.control_mut(CHK_SM_HIDE_FOOTER) {
            widget.text = check_text(sm.hide_footer, "Hide power & account");
        }
        if let Some(widget) = self.control_mut(CHK_SM_PINNED_CARDS) {
            widget.text = check_text(sm.pinned_cards, "Pinned tile cards");
        }
        if let Some(widget) = self.control_mut(CHK_SM_HIDE_HEADERS) {
            widget.text = check_text(sm.hide_headers, "Hide section headers");
        }
        if let Some(widget) = self.control_mut(SLD_SM_RADIUS) {
            widget.value = i32::from(sm.corner_radius);
        }
        self.set(
            LBL_SM_RADIUS,
            &format!("Corner roundness · {} px", sm.corner_radius),
        );
        if let Some(widget) = self.control_mut(SLD_SM_FLOAT_GAP) {
            widget.value = i32::from(sm.float_gap);
        }
        self.set(
            LBL_SM_FLOAT_GAP,
            &format!("Float gap · {} px", sm.float_gap),
        );
        let sm_status = self.start_menu_status_text.clone();
        self.set(LBL_SM_STATUS, &sm_status);

        let pnl = self.shell_panels.clone();
        if let Some(w) = self.control_mut(CHK_PNL_ENABLED) {
            w.text = check_text(pnl.enabled, "Enable Panels");
        }
        for (id, v) in [
            (SLD_PNL_OPACITY, i32::from(pnl.opacity)),
            (SLD_PNL_BLUR, i32::from(pnl.blur_amount)),
            (SLD_PNL_RADIUS, i32::from(pnl.corner_radius)),
        ] {
            if let Some(w) = self.control_mut(id) {
                w.value = v;
            }
        }
        self.set(LBL_PNL_OPACITY, &format!("Tint · {}%", pnl.opacity));
        let pnl_blur_label = if pnl.blur_amount == 0 {
            "Blur · Off".to_string()
        } else {
            format!("Blur · {} px", pnl.blur_amount)
        };
        self.set(LBL_PNL_BLUR, &pnl_blur_label);
        self.set(LBL_PNL_RADIUS, &format!("Corners · {} px", pnl.corner_radius));
        for (id, checked, lbl) in [
            (CHK_PNL_NOTIFS, pnl.style_notifications, "Notifications & Cal."),
            (CHK_PNL_CC, pnl.style_control_center, "Control Center"),
            (CHK_PNL_TOASTS, pnl.style_toasts, "Toasts"),
            (CHK_PNL_HIDE_FOCUS, pnl.hide_focus_section, "Hide Focus bar"),
            (CHK_PNL_HIDE_SCROLL, pnl.hide_scrollbars, "Clean scrollbars"),
            (CHK_PNL_HIDE_PIPS, pnl.hide_pipspager, "Hide pager dots"),
        ] {
            if let Some(w) = self.control_mut(id) {
                w.text = check_text(checked, lbl);
            }
        }
        let pnl_status = self.shell_panels_status_text.clone();
        self.set(LBL_PNL_STATUS, &pnl_status);

        let exp = self.explorer.clone();
        if let Some(w) = self.control_mut(CHK_EXP_ENABLED) {
            w.text = check_text(exp.enabled, "Enable Explorer");
        }
        for (id, v) in [
            (SLD_EXP_BLUR, i32::from(exp.blur_amount)),
            (SLD_EXP_OPACITY, i32::from(exp.opacity)),
            (SLD_EXP_RADIUS, i32::from(exp.corner_radius)),
        ] {
            if let Some(w) = self.control_mut(id) {
                w.value = v;
            }
        }
        let blur_label = if exp.blur_amount == 0 {
            "Blur · Off".to_string()
        } else {
            format!("Blur · {} px", exp.blur_amount)
        };
        self.set(LBL_EXP_BLUR, &blur_label);
        let tint_label = if exp.opacity == 0 {
            "Tint · 0% (Clear)".to_string()
        } else {
            format!("Tint · {}%", exp.opacity)
        };
        self.set(LBL_EXP_OPACITY, &tint_label);
        self.set(LBL_EXP_RADIUS, &format!("Corners · {} px", exp.corner_radius));
        for (id, checked, lbl) in [
            (CHK_EXP_SCROLL, exp.clean_scrollbars, "Clean scrollbars"),
            (CHK_EXP_DIVIDERS, exp.hide_command_dividers, "Hide cmd dividers"),
            (CHK_EXP_COMPACT_TABS, exp.compact_tabs, "Compact tabs"),
        ] {
            if let Some(w) = self.control_mut(id) {
                w.text = check_text(checked, lbl);
            }
        }
        let exp_status = self.explorer_status_text.clone();
        self.set(LBL_EXP_STATUS, &exp_status);

        let rot_secs = self.lib_rotate_seconds;
        if let Some(widget) = self.control_mut(CMB_LIB_AUTOROTATE) {
            widget.selected = LIB_ROTATE_INTERVALS
                .iter()
                .position(|&(secs, _)| secs == rot_secs)
                .unwrap_or(0) as i32;
        }
        if let Some(widget) = self.control_mut(BTN_LIB_SHUFFLE) {
            widget.text = "Shuf".into();
        }

        // Desktop Widgets controls
        let wgt_enabled = self.widgets.enabled;
        let wgt_global_lock = self.widgets.global_locked;
        if let Some(widget) = self.control_mut(CHK_WGT_ENABLED) {
            widget.text = check_text(wgt_enabled, "Enable Desktop Widgets");
        }
        if let Some(widget) = self.control_mut(BTN_WGT_LOCK_ALL) {
            widget.text = if wgt_global_lock {
                "Unlock All".into()
            } else {
                "Lock All".into()
            };
        }
        let wgt_status = self.widgets_status_text.clone();
        self.set(LBL_WGT_STATUS, &wgt_status);
        self.refresh_wgt_catalog();
        let active_items: Vec<String> = self
            .widgets
            .widgets
            .iter()
            .map(|w| {
                let entry = find_catalog(&w.kind);
                let num = entry.map(|e| e.number).unwrap_or(0);
                let name = entry.map(|e| e.name).unwrap_or(w.kind.as_str());
                let state = if w.enabled { "On" } else { "Off" };
                let lock = if w.locked || wgt_global_lock {
                    " · Locked"
                } else {
                    ""
                };
                format!("#{num}  {name} · {state}{lock}")
            })
            .collect();
        if let Some(widget) = self.control_mut(LST_WGT_ACTIVE) {
            let prev_sel = widget.selected;
            let prev_top = widget.top;
            widget.items = active_items;
            if widget.items.is_empty() {
                widget.selected = -1;
                widget.top = 0;
            } else {
                widget.selected = if prev_sel >= 0 && (prev_sel as usize) < widget.items.len() {
                    prev_sel
                } else {
                    0
                };
                let rows = ((widget.rect.h / list_row_height(LST_WGT_ACTIVE)) as i32).max(1);
                let max_top = (widget.items.len() as i32 - rows).max(0);
                widget.top = prev_top.clamp(0, max_top);
            }
        }
        let sel_w = self
            .selected_widget_index()
            .and_then(|i| self.widgets.widgets.get(i))
            .cloned();
        let cfg_active = self.wgt_configuring && sel_w.is_some();
        if let Some(widget) = self.control_mut(BTN_WGT_CONFIGURE) {
            widget.text = if cfg_active { "Done" } else { "Configure" }.into();
        }
        if let Some(w) = sel_w {
            let entry = find_catalog(&w.kind);
            let num = entry.map(|e| e.number).unwrap_or(0);
            let name = entry.map(|e| e.name).unwrap_or(w.kind.as_str());
            let param_label = entry.map(|e| e.param_label).unwrap_or("Widget Option");
            if self.wgt_inspect_catalog {
                if let Some(cat_entry) = self.inspected_catalog_entry() {
                    self.set(
                        LBL_WGT_SELECTED,
                        &format!("#{} {} · Preview", cat_entry.number, cat_entry.name),
                    );
                } else {
                    self.set(LBL_WGT_SELECTED, &format!("#{num} {name} ({}, {})", w.x, w.y));
                }
            } else {
                self.set(LBL_WGT_SELECTED, &format!("#{num} {name} · ({}, {})", w.x, w.y));
            }
            if let Some(widget) = self.control_mut(CHK_WGT_LOCK_ONE) {
                widget.text = check_text(w.locked, "Lock widget");
            }
            if let Some(widget) = self.control_mut(CHK_WGT_AUTO_SNAP) {
                widget.text = check_text(w.auto_snap, "Auto-snap");
            }
            if let Some(widget) = self.control_mut(BTN_WGT_TOGGLE_VIS) {
                widget.text = if w.enabled { "Hide" } else { "Show" }.into();
            }
            if let Some(widget) = self.control_mut(CMB_WGT_TEXT_MODE) {
                widget.selected = WIDGET_TEXT_MODES
                    .iter()
                    .position(|&(k, _)| k == w.text_mode)
                    .unwrap_or(0) as i32;
            }
            if let Some(widget) = self.control_mut(CMB_WGT_SNAP) {
                widget.selected = 0;
            }
            if let Some(widget) = self.control_mut(CMB_WGT_VISIBILITY) {
                widget.selected = WIDGET_VISIBILITY_RULES
                    .iter()
                    .position(|&(k, _)| k == w.visibility)
                    .unwrap_or(0) as i32;
            }
            if let Some(widget) = self.control_mut(SLD_WGT_SCALE) {
                widget.value = i32::from(w.scale_pct);
            }
            self.set(LBL_WGT_SCALE, &format!("Scale · {}%", w.scale_pct));
            if let Some(widget) = self.control_mut(SLD_WGT_OPACITY) {
                widget.value = i32::from(w.opacity_pct);
            }
            self.set(LBL_WGT_OPACITY, &format!("Surface Opacity · {}%", w.opacity_pct));
            self.set(LBL_WGT_PARAM, param_label);
            if self.focused != EDT_WGT_PARAM || self.wgt_loaded_uid != w.uid {
                if let Some(widget) = self.control_mut(EDT_WGT_PARAM) {
                    widget.text = w.param.clone();
                    widget.select_all = false;
                }
                self.wgt_loaded_uid = w.uid.clone();
            }
            if let Some(widget) = self.control_mut(BTN_WGT_PARAM_SAVE) {
                widget.text = if w.kind == "github_heatmap" {
                    "Connect"
                } else {
                    "Save"
                }
                .into();
            }
            if let Some(widget) = self.control_mut(BTN_WGT_PARAM_BROWSE) {
                widget.text = if krack_core::widgets::is_clock_format_widget(&w.kind) {
                    if krack_core::widgets::parse_is_12h_param(&w.param) {
                        "Use 24h"
                    } else {
                        "Use 12h"
                    }
                } else {
                    "Browse…"
                }
                .into();
            }
            if let Some(widget) = self.control_mut(BTN_WGT_COLOR_ALL) {
                widget.text = fmt_color_btn("Whole", w.color_rgb);
            }
            if let Some(widget) = self.control_mut(BTN_WGT_COLOR_DAY) {
                widget.text = fmt_color_btn("Day", w.day_rgb);
            }
            if let Some(widget) = self.control_mut(BTN_WGT_COLOR_DATE) {
                widget.text = fmt_color_btn("Date", w.date_rgb);
            }
            if let Some(widget) = self.control_mut(BTN_WGT_COLOR_TIME) {
                widget.text = fmt_color_btn("Time", w.time_rgb);
            }
        } else {
            if let Some(entry) = self.inspected_catalog_entry() {
                self.set(
                    LBL_WGT_SELECTED,
                    &format!("#{} {} · Preview", entry.number, entry.name),
                );
            } else {
                self.set(LBL_WGT_SELECTED, "Select a widget");
            }
            if let Some(widget) = self.control_mut(CHK_WGT_LOCK_ONE) {
                widget.text = "[ ] Lock widget".into();
            }
            if let Some(widget) = self.control_mut(CHK_WGT_AUTO_SNAP) {
                widget.text = "[x] Auto-snap".into();
            }
            if let Some(widget) = self.control_mut(BTN_WGT_TOGGLE_VIS) {
                widget.text = "Hide".into();
            }
            if let Some(widget) = self.control_mut(CMB_WGT_TEXT_MODE) {
                widget.selected = 0;
            }
            if let Some(widget) = self.control_mut(CMB_WGT_SNAP) {
                widget.selected = 0;
            }
            if let Some(widget) = self.control_mut(CMB_WGT_VISIBILITY) {
                widget.selected = 0;
            }
            if let Some(widget) = self.control_mut(SLD_WGT_SCALE) {
                widget.value = 100;
            }
            self.set(LBL_WGT_SCALE, "Scale · 100%");
            if let Some(widget) = self.control_mut(SLD_WGT_OPACITY) {
                widget.value = 85;
            }
            self.set(LBL_WGT_OPACITY, "Surface Opacity · 85%");
            self.set(LBL_WGT_PARAM, "Widget Option");
            if let Some(widget) = self.control_mut(BTN_WGT_PARAM_SAVE) {
                widget.text = "Save".into();
            }
            if let Some(widget) = self.control_mut(BTN_WGT_PARAM_BROWSE) {
                widget.text = "Browse…".into();
            }
            if self.focused != EDT_WGT_PARAM {
                if let Some(widget) = self.control_mut(EDT_WGT_PARAM) {
                    widget.text.clear();
                    widget.select_all = false;
                }
            }
            self.wgt_loaded_uid.clear();
        }
        self.ensure_wgt_previews();
    }

    fn read_controls(&mut self, persist: bool) {
        let selected = |widget: Option<&Widget>| widget.map(|widget| widget.selected).unwrap_or(-1);
        if let Some(widget) = self.control(SPEED_SLIDER) {
            self.settings.rate_milli = widget.value;
        }
        if let Some(widget) = self.control(AUDIO_VOLUME) {
            self.settings.audio.volume = widget.value.clamp(0, 100);
        }
        self.settings.visual = krack_core::settings::VisualSettings::default();
        let full = selected(self.control(FULLSCREEN_COMBO));
        self.settings.behavior.fullscreen = if full == 1 {
            "keep".into()
        } else if full == 2 {
            "release".into()
        } else {
            "pause".into()
        };
        self.settings.behavior.focus = if selected(self.control(FOCUS_COMBO)) == 1 {
            "pause".into()
        } else {
            "keep".into()
        };
        self.settings.behavior.covered = if selected(self.control(COVERED_COMBO)) == 1 {
            "keep".into()
        } else {
            "pause".into()
        };
        let power = selected(self.control(POWER_COMBO));
        self.settings.behavior.power = if power == 0 {
            "normal".into()
        } else if power == 1 {
            "reduce".into()
        } else {
            "pause".into()
        };
        self.sync_preset();
        if persist {
            self.save();
        }
    }

    fn sync_preset(&mut self) {
        let mut selected = 4;
        let cur = &self.settings.behavior;
        for (index, name) in ["balanced", "efficiency", "quality", "always"]
            .iter()
            .enumerate()
        {
            if let Ok(preset) = performance_preset(name) {
                let p = &preset.behavior;
                if p.fullscreen == cur.fullscreen
                    && p.focus == cur.focus
                    && p.covered == cur.covered
                    && p.power == cur.power
                    && p.adaptive_mode == cur.adaptive_mode
                {
                    selected = index as i32;
                }
            }
        }
        if let Some(widget) = self.control_mut(PRESET_COMBO) {
            widget.selected = selected;
        }
    }

    fn switch_output(&mut self, monitor: &str) {
        self.save();
        self.selected_output = monitor.to_string();
        let canonical = self.canonical_output_key(monitor);
        let raw_key = if monitor.is_empty() { "*" } else { monitor };
        if let Some(draft) = self
            .drafts
            .get(&canonical)
            .or_else(|| self.drafts.get(raw_key))
            .cloned()
        {
            self.path = draft.path;
            self.fit = draft.fit;
            self.rotation = draft.rotation;
            self.settings = draft.settings;
            self.set_controls();
            if let Some(index) = self.library.find(&self.path) {
                self.select_library(index, false);
            } else {
                self.preview = Json::Null;
                self.preview_bitmap = None;
                self.thumbnail = None;
                if !self.path.is_empty() {
                    self.selection_error = "Add this source to the library before applying.".into();
                }
            }
        }
        self.save();
        self.job("status", false);
    }

    fn live_settings(&mut self) {
        if !self.live_pending {
            unsafe {
                let _ = SetTimer(Some(self.window), 2, 40, None);
            }
        }
        self.live_pending = true;
        self.repaint();
    }

    fn map_outputs(&mut self, outputs: Vec<OutputMapping>) {
        self.outputs = outputs;
        self.reconcile_drafts();
        let mut items = Vec::new();
        let primary = resolve_target(PRIMARY_TARGET, "", &self.outputs, true);
        let mut primary_label = "Primary display".to_string();
        if let Some(primary) = primary {
            primary_label += &format!(
                "   ·   {} × {}",
                primary.bounds.right - primary.bounds.left,
                primary.bounds.bottom - primary.bounds.top
            );
        } else {
            primary_label += " · waiting";
        }
        items.push(primary_label);
        items.push("All supported displays".into());
        let mut selected = if self.selected_output == PRIMARY_TARGET {
            0
        } else {
            1
        };
        let mut resolved =
            self.selected_output.is_empty() || self.selected_output == PRIMARY_TARGET;
        let identity = self
            .drafts
            .get(&self.selected_output)
            .map(|draft| draft.identity.clone())
            .unwrap_or_default();
        let outputs_snapshot = self.outputs.clone();
        let chosen = if self.selected_output.is_empty() {
            None
        } else {
            resolve_target(&self.selected_output, &identity, &outputs_snapshot, true)
        };
        if let Some(chosen) = chosen {
            if self.selected_output != PRIMARY_TARGET
                && !identity.is_empty()
                && chosen.stable_identity == identity
                && chosen.monitor != self.selected_output
            {
                if let Some(mut draft) = self.drafts.remove(&self.selected_output) {
                    draft.monitor = chosen.monitor.clone();
                    self.drafts.insert(draft.monitor.clone(), draft);
                }
                self.selected_output = chosen.monitor.clone();
                self.save();
            }
        }
        for (index, mapping) in self.outputs.iter().enumerate() {
            let mw = mapping.bounds.right - mapping.bounds.left;
            let mh = mapping.bounds.bottom - mapping.bounds.top;
            let orient = if mh > mw { "Portrait" } else { "Landscape" };
            items.push(format!(
                "Display {}{} · {}×{} {}",
                index + 1,
                if mapping.primary { " (Primary)" } else { "" },
                mw,
                mh,
                orient
            ));
            if self.selected_output != PRIMARY_TARGET
                && chosen
                    .map(|chosen| chosen.monitor == mapping.monitor)
                    .unwrap_or(false)
            {
                selected = index as i32 + 2;
                resolved = true;
            }
        }
        if !resolved {
            items.push("Selected display unresolved · waiting".into());
            selected = self.outputs.len() as i32 + 2;
        }
        if let Some(widget) = self.control_mut(OUTPUT_COMBO) {
            widget.items = items;
            widget.selected = selected;
        }
    }

    fn view(&self) -> View {
        let has_meta = self.preview.is_object()
            && number(&self.preview, "width") > 0.0
            && number(&self.preview, "height") > 0.0;
        let mut view = View {
            page: self.page,
            inspector_tab: if self.page == PAGE_DESKTOP {
                self.desktop_tab
            } else {
                self.inspector_tab
            },
            prefs_tab: self.prefs_tab,
            library_count: self.library_view.len() as i32,
            library_total: self.library.entries.len() as i32,
            busy: self.busy,
            error: self.selection_error.clone(),
            fit: self.fit.clone(),
            filename: if self.path.is_empty() {
                "Studio ready".into()
            } else if self.preview.str_field("kind") == Some("web")
                || krack_core::web_wallpaper::is_web_source_path(&self.path)
            {
                let name = text(&self.preview, "name", "");
                if !name.is_empty() {
                    name
                } else {
                    self.path.clone()
                }
            } else {
                paths::file_name(&self.path)
            },
            preview: self.thumbnail.clone(),
            has_meta,
            ..Default::default()
        };
        if has_meta {
            view.resolution = format!(
                "{} × {}",
                number(&self.preview, "width") as i64,
                number(&self.preview, "height") as i64
            );
            view.rate = format!("{:.2} FPS", number(&self.preview, "fps"));
            let seconds = number(&self.preview, "seconds") as i64;
            view.duration = format!("{}:{:02}", seconds / 60, seconds % 60);
            let bytes = number(&self.preview, "bytes");
            view.size = if bytes < 1_048_576.0 {
                format!("{:.1} KB", bytes / 1024.0)
            } else {
                format!("{:.1} MB", bytes / 1_048_576.0)
            };
            view.codec = text(&self.preview, "codec", "—");
            view.compatibility = text(&self.preview, "compatibility", "Checked on Apply");
        } else {
            view.resolution = "—".into();
            view.rate = "—".into();
            view.duration = "—".into();
            view.size = "—".into();
            view.codec = "—".into();
            view.compatibility = if self.path.is_empty() {
                "—".into()
            } else if self.busy && self.selection_error.is_empty() {
                "Loading…".into()
            } else {
                "Unavailable".into()
            };
        }
        view.telemetry = self.telemetry_text();
        if let Some(info) = &self.available_update {
            view.update_version = krack_core::updates::short_version(&info.version);
            view.update_glow = self.current_update_glow();
        }
        let rules_str = if self.settings.behavior.pause_apps.is_empty() {
            "None".into()
        } else {
            format_pause_apps_csv(&self.settings.behavior.pause_apps)
        };
        let day_str = if self.settings.behavior.day_path.is_empty() {
            "Unassigned".into()
        } else {
            paths::file_name(&self.settings.behavior.day_path)
        };
        let night_str = if self.settings.behavior.night_path.is_empty() {
            "Unassigned".into()
        } else {
            paths::file_name(&self.settings.behavior.night_path)
        };
        let hk_summary = if !self.settings.behavior.hotkeys {
            "Hotkeys: Disabled".into()
        } else {
            let (p, m, n, prev) = self.effective_hotkey_tuple();
            let reg_info = if self.running {
                let count = self.last_status.num_field("hotkeys_registered").unwrap_or(0.0) as u32;
                format!(" ({count}/4 active)")
            } else {
                String::new()
            };
            format!("Hotkeys: {p}, {m}, {n}, {prev}{reg_info}")
        };
        let slot = text(&self.last_status, "auto_switch_active_slot", "");
        view.automation_summary = format!(
            "{hk_summary}\nPause apps: {rules_str}\nDay: {day_str}   ·   Night: {night_str}{}",
            if slot.is_empty() {
                String::new()
            } else {
                format!("   ·   Active: {slot}")
            }
        );
        view.taskbar_style = self.taskbar.style.clone();
        view.widget_preview = self.wgt_preview_still.clone();
        view.widget_preview_summary = self.wgt_preview_summary.clone();
        view.widget_enabled = self.widgets.enabled;
        let active_meta = if !self.wgt_inspect_catalog {
            self.selected_widget_index()
                .and_then(|idx| self.widgets.widgets.get(idx))
        } else {
            None
        };
        if let Some(w) = active_meta {
            view.widget_scale_pct = w.scale_pct;
            view.widget_is_borderless = is_borderless_clock_widget(&w.kind);
            view.widget_configure = self.wgt_configuring;
            view.widget_coords = format!("({}, {})  ·  {}×{}", w.x, w.y, w.scaled_size().0, w.scaled_size().1);
            view.widget_active_surface = WGT_UI_SURFACES
                .iter()
                .find(|&&(k, _)| k == w.effective_surface())
                .map(|&(_, l)| l)
                .unwrap_or("Clear")
                .to_string();
            view.widget_preview_kind = w.kind.clone();
            view.widget_preview_param = w.param.clone();
            view.widget_preview_name = find_catalog(&w.kind)
                .map(|e| e.name)
                .unwrap_or(w.kind.as_str())
                .to_string();
        } else if let Some(entry) = self.inspected_catalog_entry() {
            view.widget_scale_pct = 100;
            view.widget_is_borderless = is_borderless_clock_widget(entry.slug);
            view.widget_configure = false;
            view.widget_coords.clear();
            view.widget_active_surface = entry.default_surface.to_string();
            view.widget_preview_kind = entry.slug.to_string();
            view.widget_preview_param = entry.default_param.to_string();
            view.widget_preview_name = entry.name.to_string();
        } else {
            view.widget_preview_kind.clear();
            view.widget_preview_param.clear();
        }
        let kind = text(&self.preview, "kind", "");
        let is_video = if kind.is_empty() {
            media_jobs::media_kind_for_path(Path::new(&self.path)) == "video"
        } else {
            kind == "video"
        };
        view.auto_optimize_wallpapers = self.auto_optimize_wallpapers;
        view.adaptive_mode = self.settings.behavior.adaptive_mode.clone();
        view.is_high_load_source = has_meta
            && is_video
            && (number(&self.preview, "width") > 1920.0
                || number(&self.preview, "height") > 1080.0
                || number(&self.preview, "fps") > 35.0);
        view.anim_time = self.anim_epoch.elapsed().as_secs_f32();
        view.cursor_x = self.cursor_pos.0;
        view.cursor_y = self.cursor_pos.1;
        view.cursor_active = self.cursor_inside;
        view.tb_enabled = self.taskbar.enabled;
        view.tb_opacity = self.taskbar.opacity;
        view.tb_radius = self.taskbar.corner_radius.min(255) as u8;
        view.tb_floating = self.taskbar.floating;
        view.tb_compact = self.taskbar.compact_height;
        view.tb_rim = self.taskbar.rim_intensity;
        view.tb_hide_border = self.taskbar.hide_border;
        view.tb_adaptive_frost = self.taskbar.adaptive_frost;
        view.tb_solid_maximized = self.taskbar.maximized_style != "same";
        view.sm_enabled = self.start_menu.enabled;
        view.sm_style = self.start_menu.style.clone();
        view.sm_opacity = self.start_menu.opacity;
        view.sm_radius = self.start_menu.corner_radius.min(255) as u8;
        view.sm_float_gap = self.start_menu.float_gap.min(255) as u8;
        view.sm_size = self.start_menu.size.clone();
        view.sm_hide_rec = self.start_menu.hide_recommended;
        view.sm_hide_all_apps = self.start_menu.hide_all_apps;
        view.sm_hide_search = self.start_menu.hide_search;
        view.sm_hide_footer = self.start_menu.hide_footer;
        view.sm_blur = self.start_menu.blur_amount;
        view.sm_pinned_cards = self.start_menu.pinned_cards;
        view.sm_hide_headers = self.start_menu.hide_headers;
        view.pnl_enabled = self.shell_panels.enabled;
        view.pnl_style = self.shell_panels.style.clone();
        view.pnl_cc_style = self.shell_panels.control_center_style.clone();
        view.pnl_opacity = self.shell_panels.opacity;
        view.pnl_blur = self.shell_panels.blur_amount;
        view.pnl_radius = self.shell_panels.corner_radius.min(255) as u8;
        view.pnl_tile_shape = self.shell_panels.tile_shape.clone();
        view.pnl_hide_focus = self.shell_panels.hide_focus_section;
        view.exp_enabled = self.explorer.enabled;
        view.exp_blur = self.explorer.blur_amount;
        view.exp_opacity = self.explorer.opacity;
        view.exp_radius = self.explorer.corner_radius.min(255) as u8;
        view.exp_drive_shape = self.explorer.drive_shape.clone();
        view.exp_icon_style = self.explorer.icon_style.clone();
        view.exp_compact_tabs = self.explorer.compact_tabs;
        view.dark_theme = self.dark_theme;
        view.nav_slide_slot = Some(self.anim_nav_slot);
        view.desktop_tab_slide_slot = Some(self.anim_desktop_slot);
        view.prefs_tab_slide_slot = Some(self.anim_prefs_slot);
        view.inspector_tab_slide_slot = Some(self.anim_inspector_slot);
        view.sm_username = std::env::var("USERNAME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "User".into());
        view.shell_preview_icons = self.shell_preview_icons.clone();
        view.top_bar_enabled = self.top_bar.enabled;
        view.top_bar_mode = self.top_bar.mode.clone();
        view.top_bar_surface = self.top_bar.surface.clone();
        view.top_bar_opacity = self.top_bar.opacity;
        view.top_bar_scale = self.top_bar.scale_pct.min(255) as u8;
        view.top_bar_glow_rgb =
            resolve_top_bar_glow_rgb(&self.top_bar.glow_theme, self.top_bar.glow_rgb);
        view.top_bar_position = self.top_bar.position.clone();
        view.top_bar_custom_x_pct = self.top_bar.custom_x_pct;
        view.top_bar_custom_y_pct = self.top_bar.custom_y_pct;
        view.top_bar_preview_expanded = self.top_bar_preview_expanded;
        view.top_bar_show_media = self.top_bar.show_media;
        view.top_bar_show_brightness = self.top_bar.show_brightness;
        view.top_bar_show_volume = self.top_bar.show_volume;
        view.top_bar_show_shelf = self.top_bar.show_shelf;
        view.top_bar_show_focus = self.top_bar.show_focus;
        view.top_bar_show_notifs = self.top_bar.show_notifications;
        view.top_bar_show_quick = self.top_bar.show_quick_actions;
        view.top_bar_show_battery = self.top_bar.show_battery;
        view
    }

    fn telemetry_text(&self) -> String {
        let priv_ws_mb = self
            .last_status
            .get("process_memory")
            .and_then(|m| m.num_field("private_working_set_bytes"))
            .unwrap_or(0.0)
            / 1_048_576.0;
        let app_rule_paused = self.last_status.bool_field("paused_by_app_rule") == Some(true);
        let fg_app = text(&self.last_status, "foreground_app", "");
        let slot = text(&self.last_status, "auto_switch_active_slot", "");
        if self.running {
            let mut badge = if app_rule_paused && !fg_app.is_empty() {
                format!("App Rule ({fg_app})")
            } else if self.paused_now {
                "Paused".into()
            } else if self.playback_active {
                "Live".into()
            } else {
                "Suspended".into()
            };
            if self.settings.behavior.hotkeys {
                badge.push_str("  ·  HK");
            }
            if !slot.is_empty() {
                badge.push_str(&format!("  ·  {slot}"));
            }
            format!("{badge}  ·  RAM {priv_ws_mb:.1} MB")
        } else if self.settings.behavior.hotkeys {
            "Engine Idle  ·  Hotkeys Ready".into()
        } else {
            "Engine Idle  ·  RAM 0.0 MB".into()
        }
    }

    fn paint_widget(&mut self, widget: &Widget) {
        let pal = render::ui_palette(self.dark_theme);
        let mut component = Component {
            id: widget.id,
            enabled: widget.enabled,
            focus: self.focused == widget.id,
            hover: self.hovered == widget.id,
            pressed: self.pressed == widget.id,
            dark: self.dark_theme,
            skip_selected_bg: matches!(
                widget.id,
                TAB_WALLPAPER
                    | TAB_TOOLS
                    | TAB_DESKTOP
                    | TAB_WIDGETS
                    | BTN_DESKTOP_TAB_TB
                    | BTN_DESKTOP_TAB_SM
                    | BTN_DESKTOP_TAB_PANELS
                    | BTN_DESKTOP_TAB_EXPLORER
                    | BTN_DESKTOP_TAB_TOP_BAR
                    | BTN_PREFS_TAB_GENERAL
                    | BTN_PREFS_TAB_AUTOMATION
                    | INSPECTOR_PLAYBACK
                    | INSPECTOR_ADJUST
            ),
            label: widget.text.clone(),
            value: widget.value,
            low: widget.low,
            high: widget.high,
            ..Default::default()
        };
        let rect = widget.rect;
        if widget.id == UPDATE_BUTTON {
            let glow = self.current_update_glow();
            render::update_pill(&mut self.canvas, rect, &component, glow);
            return;
        }
        if widget.id == BTN_FOOTER_AUTO_OPT {
            let cinema_override = self.settings.behavior.adaptive_mode == "quality";
            render::auto_opt_footer_pill(
                &mut self.canvas,
                rect,
                &component,
                self.auto_optimize_wallpapers,
                cinema_override,
            );
            return;
        }
        match widget.kind {
            Kind::Slider => render::slider(&mut self.canvas, rect, &component),
            Kind::Combo => {
                component.label =
                    if widget.selected >= 0 && (widget.selected as usize) < widget.items.len() {
                        widget.items[widget.selected as usize].clone()
                    } else {
                        "Select…".into()
                    };
                component.pressed = self.popup == widget.id;
                render::dropdown(&mut self.canvas, rect, &component);
            }
            Kind::Edit => {
                self.canvas.fill(
                    rect,
                    if !component.enabled {
                        pal.panel
                    } else if component.hover || component.focus {
                        pal.raised
                    } else {
                        pal.bg
                    },
                    8.0,
                );
                self.canvas.border(
                    rect,
                    if component.focus { pal.selected_border } else { pal.border },
                    1.0,
                    8.0,
                );
                if component.focus && widget.select_all {
                    self.canvas.fill(
                        Rect::new(rect.x + 8.0, rect.y + 6.0, rect.w - 16.0, rect.h - 12.0),
                        pal.raised,
                        5.0,
                    );
                }
                let label = if widget.text.is_empty() {
                    widget.hint.clone()
                } else {
                    widget.text.clone()
                };
                self.canvas.label(
                    &label,
                    Rect::new(rect.x + 12.0, rect.y, rect.w - 24.0, rect.h),
                    11.5,
                    if !widget.enabled {
                        pal.faint
                    } else if widget.text.is_empty() {
                        pal.text2
                    } else {
                        pal.text
                    },
                    false,
                    false,
                );
                if component.focus && !widget.select_all {
                    let caret = rect.x + 12.0 + (rect.w - 28.0).min(widget.text.len() as f32 * 6.4);
                    self.canvas.line(
                        caret,
                        rect.y + 7.0,
                        caret,
                        rect.y + rect.h - 7.0,
                        pal.text,
                        1.2,
                    );
                }
            }
            Kind::Label => {
                let size = if widget.id == STATUS_DETAIL {
                    10.5
                } else {
                    11.5
                };
                self.canvas.label(
                    &widget.text,
                    rect,
                    size,
                    if widget.id == STATUS_TITLE {
                        pal.text
                    } else {
                        pal.text2
                    },
                    widget.id == STATUS_TITLE,
                    false,
                );
            }
            Kind::List => {
                self.canvas.clip(rect);
                let row = list_row_height(widget.id);
                let list_focused = component.focus;
                if widget.id == LST_WGT_ACTIVE && widget.items.is_empty() {
                    self.canvas.label(
                        "No active widgets · Pick one above and click + Add Widget",
                        rect,
                        10.5,
                        pal.text2,
                        false,
                        true,
                    );
                }
                for index in widget.top.max(0)..widget.items.len() as i32 {
                    let y = rect.y + (index - widget.top) as f32 * row;
                    if y >= rect.bottom() {
                        break;
                    }
                    let item = Rect::new(rect.x, y, rect.w - 4.0, row - 4.0);
                    component.selected = index == widget.selected;
                    component.focus = list_focused && component.selected;
                    component.hover = index == self.hovered_item;
                    component.label = widget.items[index as usize].clone();
                    if widget.id == LIBRARY_LIST {
                        if let Some(library_index) = self.library_view.get(index as usize) {
                            let entry = &self.library.entries[*library_index];
                            let poster = text(entry, "poster", "");
                            let kind = text(entry, "kind", "video");
                            component.image = self
                                .library_bitmaps
                                .get(&poster)
                                .cloned()
                                .or_else(|| {
                                    (poster == self.preview_path)
                                        .then(|| self.preview_bitmap.clone())
                                        .flatten()
                                });
                            let width = number(entry, "width") as i32;
                            let height = number(entry, "height") as i32;
                            let detail = if width > 0 && height > 0 {
                                if kind == "image" {
                                    format!("{width} × {height} · Image")
                                } else if kind == "gif" {
                                    format!("{width} × {height} · GIF ({:.0} FPS)", number(entry, "fps"))
                                } else {
                                    format!("{width} × {height} · {} FPS", number(entry, "fps"))
                                }
                            } else if entry.get("error").is_some() {
                                "Unavailable".into()
                            } else {
                                "Metadata pending".into()
                            };
                            let status = if entry.get("error").is_some() {
                                "Needs attention"
                            } else if text(entry, "path", "") == self.current_asset {
                                if self.playback_active {
                                    "Playing"
                                } else {
                                    "Current"
                                }
                            } else if kind == "image" {
                                "Image"
                            } else if kind == "gif" {
                                "GIF"
                            } else {
                                "Video"
                            };
                            render::library_item(
                                &mut self.canvas,
                                item,
                                &component,
                                &detail,
                                status,
                            );
                        }
                    } else if widget.id == LST_WGT_CATALOG || widget.id == LST_WGT_ACTIVE {
                        if component.selected {
                            render::draw_selected_state(&mut self.canvas, item, &pal, 10.0, component.focus);
                        } else if component.hover {
                            self.canvas.fill(item, pal.raised, 10.0);
                        }
                        let is_cat = widget.id == LST_WGT_CATALOG;
                        let thumb_w = if is_cat { 74.0 } else { 60.0 };
                        let thumb_box = Rect::new(item.x + 10.0, item.y + 5.0, thumb_w, item.h - 10.0);
                        self.canvas.fill_rgba(
                            thumb_box,
                            render::PURE_BLACK,
                            if self.dark_theme { 0.45 } else { 0.85 },
                            7.0,
                        );
                        let (title, subtitle, badge, thumb_key): (String, String, &'static str, Option<String>) = if is_cat {
                            match self.wgt_catalog_view.get(index as usize).and_then(|&ei| WIDGET_CATALOG.get(ei)) {
                                Some(entry) => {
                                    let active = self
                                        .widgets
                                        .widgets
                                        .iter()
                                        .any(|w| w.kind == entry.slug && w.enabled);
                                    (
                                        format!("#{}  {}", entry.number, entry.name),
                                        entry.summary.to_string(),
                                        if active { "ACTIVE" } else { "" },
                                        Some(entry.slug.to_string()),
                                    )
                                }
                                None => (component.label.clone(), String::new(), "", None),
                            }
                        } else if let Some(w) = self.widgets.widgets.get(index as usize) {
                            let entry = find_catalog(&w.kind);
                            let name = entry.map(|e| e.name).unwrap_or(w.kind.as_str()).to_string();
                            let num = entry.map(|e| e.number).unwrap_or(0);
                            let vis = if w.enabled { "Live" } else { "Hidden" };
                            let lock = if w.locked || self.widgets.global_locked {
                                " · Locked"
                            } else {
                                ""
                            };
                            let tk = entry.map(|e| e.slug.to_string()).unwrap_or_default();
                            (
                                format!("#{num}  {name}"),
                                format!("{vis}{lock} · ({}, {}) · {}%", w.x, w.y, w.opacity_pct),
                                if w.enabled { "ON" } else { "OFF" },
                                (!tk.is_empty()).then_some(tk),
                            )
                        } else {
                            (component.label.clone(), String::new(), "", None)
                        };
                        if let Some(still) = thumb_key.as_ref().and_then(|s| self.wgt_thumbs.get(s)) {
                            self.canvas.image_fit(
                                still,
                                Rect::new(
                                    thumb_box.x + 4.0,
                                    thumb_box.y + 3.0,
                                    thumb_box.w - 8.0,
                                    thumb_box.h - 6.0,
                                ),
                                "fit",
                            );
                        }
                        let tx = thumb_box.right() + 10.0;
                        let badge_w = if badge.is_empty() { 0.0 } else { 44.0 };
                        let tw = (item.right() - tx - badge_w - 8.0).max(40.0);
                        let title_y = item.y + if is_cat { 6.0 } else { 4.0 };
                        let sub_y = title_y + 18.0;
                        self.canvas.label(
                            &title,
                            Rect::new(tx, title_y, tw, 17.0),
                            11.5,
                            if component.selected {
                                pal.selected_text
                            } else {
                                pal.text
                            },
                            component.selected,
                            false,
                        );
                        self.canvas.label(
                            &subtitle,
                            Rect::new(tx, sub_y, (item.right() - tx - 10.0).max(40.0), 15.0),
                            9.5,
                            pal.text2,
                            false,
                            false,
                        );
                        if !badge.is_empty() {
                            self.canvas.label(
                                badge,
                                Rect::new(item.right() - badge_w - 8.0, title_y, badge_w, 16.0),
                                9.0,
                                if badge == "ACTIVE" || badge == "ON" {
                                    pal.text
                                } else {
                                    pal.text2
                                },
                                true,
                                true,
                            );
                        }
                    } else {
                        if component.selected {
                            render::draw_selected_state(&mut self.canvas, item, &pal, 8.0, component.focus);
                        } else if component.hover {
                            self.canvas.fill(item, pal.raised, 8.0);
                        }
                        let (badge, title_text) =
                            if (widget.id == LST_WGT_CATALOG || widget.id == LST_WGT_ACTIVE)
                                && component.label.starts_with('#')
                            {
                                component
                                    .label
                                    .split_once("  ")
                                    .map(|(b, r)| (b.to_string(), r))
                                    .unwrap_or_else(|| (String::new(), component.label.as_str()))
                            } else {
                                ((index + 1).to_string(), component.label.as_str())
                            };
                        let badge_w = if badge.starts_with('#') { 30.0 } else { 24.0 };
                        self.canvas.label(
                            &badge,
                            Rect::new(item.x + 10.0, item.y, badge_w, item.h),
                            9.5,
                            pal.text2,
                            false,
                            false,
                        );
                        self.canvas.label(
                            title_text,
                            Rect::new(
                                item.x + 12.0 + badge_w,
                                item.y,
                                item.w - (22.0 + badge_w),
                                item.h,
                            ),
                            11.5,
                            if component.selected {
                                pal.selected_text
                            } else {
                                pal.text2
                            },
                            component.selected,
                            false,
                        );
                    }
                }
                let rows = if row > 0.0 {
                    ((rect.h / row) as i32).max(1)
                } else {
                    1
                };
                let total = widget.items.len() as i32;
                if total > rows {
                    let track_h = (rect.h - 8.0).max(12.0);
                    let thumb_h = ((rows as f32 / total as f32) * track_h).clamp(18.0, track_h);
                    let max_top = (total - rows).max(1) as f32;
                    let frac = (widget.top as f32 / max_top).clamp(0.0, 1.0);
                    let thumb_y = rect.y + 4.0 + frac * (track_h - thumb_h);
                    self.canvas.fill(
                        Rect::new(rect.right() - 4.0, thumb_y, 3.0, thumb_h),
                        pal.border,
                        1.5,
                    );
                }
                self.canvas.unclip();
            }
            Kind::Button => {
                component.toggle = widget.text.starts_with("[x]") || widget.text.starts_with("[ ]");
                component.selected = widget.text.starts_with("[x]");
                if component.toggle {
                    component.label = widget.text[4..].to_string();
                }
                component.selected |= (matches!(
                    widget.id,
                    TAB_WALLPAPER | TAB_TOOLS | TAB_DESKTOP | TAB_WIDGETS
                ) && widget.id - TAB_WALLPAPER == self.page)
                    || (widget.id == BTN_LIB_SHUFFLE && self.lib_rotate_shuffle)
                    || ((196..=198).contains(&widget.id) && widget.id - 196 == self.library_filter)
                    || (widget.id == INSPECTOR_PLAYBACK && self.inspector_tab == 0)
                    || (widget.id == INSPECTOR_ADJUST && self.inspector_tab == 1)
                    || (widget.id == FIT_FILL && self.fit == "fill")
                    || (widget.id == FIT_FIT && self.fit == "fit")
                    || (widget.id == FIT_STRETCH && self.fit == "stretch")
                    || (widget.id == FIT_CENTER && self.fit == "center")
                    || (widget.id == FPS_CAP_NATIVE && self.settings.fps_cap == 0)
                    || (widget.id == FPS_CAP_30 && self.settings.fps_cap == 30)
                    || (widget.id == FPS_CAP_60 && self.settings.fps_cap == 60)
                    || (widget.id == FPS_CAP_120 && self.settings.fps_cap == 120)
                    || (widget.id == TRANSITION_OFF && self.settings.behavior.transition_ms == 0)
                    || (widget.id == TRANSITION_300 && self.settings.behavior.transition_ms == 300)
                    || (widget.id == TRANSITION_500
                        && self.settings.behavior.transition_ms != 0
                        && self.settings.behavior.transition_ms != 300
                        && self.settings.behavior.transition_ms != 1000)
                    || (widget.id == TRANSITION_1000
                        && self.settings.behavior.transition_ms == 1000)
                    || (widget.id == BTN_DESKTOP_TAB_TB && self.desktop_tab == DESKTOP_TAB_TASKBAR)
                    || (widget.id == BTN_DESKTOP_TAB_TOP_BAR
                        && (self.desktop_tab == DESKTOP_TAB_TOP_BAR
                            || self.desktop_tab == DESKTOP_TAB_TOP_BAR_BEHAVIOR))
                    || (widget.id == BTN_TOPBAR_SUBTAB_STYLE
                        && self.desktop_tab == DESKTOP_TAB_TOP_BAR)
                    || (widget.id == BTN_TOPBAR_SUBTAB_BEHAVIOR
                        && self.desktop_tab == DESKTOP_TAB_TOP_BAR_BEHAVIOR)
                    || (widget.id == BTN_TOPBAR_HOTKEY && self.recording_top_bar_hotkey)
                    || TOP_BAR_TRIGGERS.iter().enumerate().any(|(i, &(tr, _))| {
                        widget.id == BTN_TOPBAR_TRIGGER_BASE + i as i32
                            && self.top_bar.trigger_mode == tr
                    })
                    || TOP_BAR_POSITIONS.iter().enumerate().any(|(i, &(pos, _))| {
                        widget.id == BTN_TOPBAR_POS_BASE + i as i32 && self.top_bar.position == pos
                    })
                    || TOP_BAR_POSITIONS.iter().enumerate().any(|(i, &(pos, _))| {
                        widget.id == BTN_TOPBAR_MOVEPOS_BASE + i as i32
                            && self.top_bar.reposition_position == pos
                    })
                    || (widget.id == BTN_DESKTOP_TAB_SM && self.desktop_tab == DESKTOP_TAB_START_MENU)
                    || (widget.id == BTN_DESKTOP_TAB_PANELS && self.desktop_tab == DESKTOP_TAB_SHELL_PANELS)
                    || (widget.id == BTN_DESKTOP_TAB_EXPLORER && self.desktop_tab == DESKTOP_TAB_EXPLORER)
                    || DESKTOP_THEMES.iter().enumerate().any(|(i, &(id, _))| {
                        widget.id == BTN_DESKTOP_THEME_BASE + i as i32
                            && active_desktop_theme(
                                &self.taskbar,
                                &self.start_menu,
                                &self.shell_panels,
                                &self.top_bar,
                            ) == Some(id)
                    })
                    || (widget.id == BTN_PREFS_TAB_GENERAL && self.prefs_tab == PREFS_TAB_GENERAL)
                    || (widget.id == BTN_PREFS_TAB_AUTOMATION && self.prefs_tab == PREFS_TAB_AUTOMATION)
                    || (widget.id == BTN_PREF_PROF_ADAPTIVE
                        && self.control(PRESET_COMBO).map(|c| c.selected) == Some(0))
                    || (widget.id == BTN_PREF_PROF_ECO
                        && self.control(PRESET_COMBO).map(|c| c.selected) == Some(1))
                    || (widget.id == BTN_PREF_PROF_CINEMA
                        && self.control(PRESET_COMBO).map(|c| c.selected) == Some(2))
                    || (widget.id == BTN_TOPBAR_PREVIEW_MODE && self.top_bar_preview_expanded)
                    || TOP_BAR_MODES.iter().enumerate().any(|(i, &(m, _))| {
                        TOPBAR_MODE_IDS.get(i).copied() == Some(widget.id) && self.top_bar.mode == m
                    })
                    || TOP_BAR_SURFACES.iter().enumerate().any(|(i, &(s, _))| {
                        TOPBAR_SURFACE_IDS.get(i).copied() == Some(widget.id)
                            && self.top_bar.surface == s
                    })
                    || TOP_BAR_SCALES.iter().enumerate().any(|(i, &sc)| {
                        widget.id == BTN_TOPBAR_SCALE_BASE + i as i32 && self.top_bar.scale_pct == sc
                    })
                    || (widget.id == BTN_TOPBAR_GLOW_BASE && self.top_bar.glow_theme == "auto")
                    || (widget.id == BTN_TOPBAR_GLOW_CUSTOM && self.top_bar.glow_theme == "custom")
                    || UI_TASKBAR_STYLES
                        .iter()
                        .enumerate()
                        .any(|(i, &(style_id, _))| {
                            widget.id == tb_style_btn_id(i) && self.taskbar.style == style_id
                        })
                    || START_MENU_THEMES
                        .iter()
                        .enumerate()
                        .any(|(i, &(style_id, _))| {
                            widget.id == sm_style_btn_id(i) && self.start_menu.style == style_id
                        })
                    || (widget.id == BTN_SM_MINIMAL_PRESET
                        && self.start_menu.size == "compact"
                        && self.start_menu.hide_recommended
                        && self.start_menu.hide_all_apps
                        && !self.start_menu.hide_search
                        && !self.start_menu.hide_footer)
                    || START_MENU_SIZES
                        .iter()
                        .enumerate()
                        .any(|(i, &(size_id, _))| {
                            widget.id == BTN_SM_SIZE_BASE + i as i32
                                && self.start_menu.size == size_id
                        })
                    || SHELL_PANEL_THEMES.iter().enumerate().any(|(i, &(s, _))| {
                        widget.id == BTN_PNL_STYLE_BASE + i as i32
                            && self.shell_panels.style == s
                    })
                    || SHELL_PANEL_TILE_SHAPES.iter().enumerate().any(|(i, &(s, _))| {
                        widget.id == BTN_PNL_TILE_BASE + i as i32
                            && self.shell_panels.tile_shape == s
                    })
                    || EXPLORER_DRIVE_SHAPES.iter().enumerate().any(|(i, &(s, _))| {
                        widget.id == BTN_EXP_DRIVE_BASE + i as i32
                            && self.explorer.drive_shape == s
                    })
                    || EXPLORER_ICON_STYLES.iter().enumerate().any(|(i, &(s, _))| {
                        widget.id == BTN_EXP_ICON_BASE + i as i32 && self.explorer.icon_style == s
                    })
                    || (widget.id == BTN_WGT_LOCK_ALL && self.widgets.global_locked)
                    || (widget.id == BTN_WGT_CONFIGURE && self.wgt_configuring)
                    || (widget.id == BTN_WGT_CAT_ALL && self.wgt_category_filter == -1)
                    || (0..WGT_CATEGORIES.len())
                        .any(|i| widget.id == wgt_cat_btn_id(i) && self.wgt_category_filter == i as i32)
                    || self
                        .selected_widget_index()
                        .and_then(|idx| self.widgets.widgets.get(idx))
                        .is_some_and(|w| {
                            (0..WGT_UI_SURFACES.len() as i32).any(|i| {
                                widget.id == BTN_WGT_SURF_BASE + i
                                    && w.effective_surface() == WGT_UI_SURFACES[i as usize].0
                            }) || (widget.id == BTN_WGT_COLOR_ALL && w.color_rgb.is_some())
                                || (widget.id == BTN_WGT_COLOR_DAY && w.day_rgb.is_some())
                                || (widget.id == BTN_WGT_COLOR_DATE && w.date_rgb.is_some())
                                || (widget.id == BTN_WGT_COLOR_TIME && w.time_rgb.is_some())
                        });
                if let Some(index) = self.selected_library() {
                    if widget.id == FAVORITE_BUTTON || widget.id == PIN_BUTTON {
                        component.selected = flag(
                            &self.library.entries[index],
                            if widget.id == FAVORITE_BUTTON {
                                "favorite"
                            } else {
                                "pinned"
                            },
                        );
                    }
                }
                component.primary =
                    widget.id == APPLY
                        || widget.id == BTN_WGT_ADD
                        || widget.id == PAUSE_APPS_SAVE;
                render::button(&mut self.canvas, rect, &component);
            }
        }
    }

    fn paint(&mut self, supplied: Option<HDC>) {
        let mut paint = PAINTSTRUCT::default();
        let dc = match supplied {
            Some(dc) => dc,
            None => unsafe { BeginPaint(self.window, &mut paint) },
        };
        let mut bounds = RECT::default();
        unsafe {
            let _ = GetClientRect(self.window, &mut bounds);
        }
        let began = if supplied.is_none() {
            self.canvas.begin_window(self.window, bounds, self.dpi)
                || self.canvas.begin(dc, bounds, self.dpi)
        } else {
            self.canvas.begin(dc, bounds, self.dpi)
        };
        let paint_ok = if began {
            let scene = self.scene.clone();
            let view = self.view();
            render::shell(&mut self.canvas, &scene, &view);
            for placement in &scene.controls {
                if placement.visible && placement.pane == Pane::Shell {
                    if let Some(widget) = self.control(placement.id).cloned() {
                        self.paint_widget(&widget);
                    }
                }
            }
            for pane in [Pane::Center, Pane::Right] {
                let viewport = self.viewport(pane);
                let right = pane == Pane::Right;
                let offset = if right {
                    self.right_scroll[self.page as usize] as f32
                } else {
                    self.center_scroll[self.page as usize] as f32
                };
                self.canvas.offset(0.0, 0.0);
                self.canvas.clip(viewport);
                self.canvas.offset(viewport.x, viewport.y - offset);
                render::content(&mut self.canvas, &scene, &view, right);
                for placement in &scene.controls {
                    if placement.visible && placement.pane == pane {
                        if let Some(widget) = self.control(placement.id).cloned() {
                            self.paint_widget(&widget);
                        }
                    }
                }
                self.canvas.offset(0.0, 0.0);
                self.canvas.unclip();
                let total = if right {
                    scene.right_height
                } else {
                    scene.center_height
                };
                if total > viewport.h {
                    let thumb = (24.0f32).max(viewport.h * viewport.h / total);
                    let y = viewport.y + (viewport.h - thumb) * offset / (total - viewport.h);
                    let pal = render::ui_palette(self.dark_theme);
                    self.canvas.fill(
                        Rect::new(viewport.x + viewport.w - 5.0, y, 4.0, thumb),
                        pal.border,
                        2.0,
                    );
                }
            }
            if self.popup != 0 {
                if let Some(widget) = self.control(self.popup).cloned() {
                    let pal = render::ui_palette(self.dark_theme);
                    let rect = self.popup_rect;
                    self.canvas.fill_rgba(
                        Rect::new(rect.x + 2.0, rect.y + 4.0, rect.w, rect.h),
                        pal.bg,
                        0.45,
                        9.0,
                    );
                    self.canvas.fill(rect, pal.panel, 9.0);
                    self.canvas.border(rect, pal.border, 1.0, 9.0);
                    self.canvas.clip(rect);
                    for index in self.popup_top..widget.items.len() as i32 {
                        if index >= self.popup_top + 8 {
                            break;
                        }
                        let row = Rect::new(
                            rect.x + 4.0,
                            rect.y + 4.0 + (index - self.popup_top) as f32 * 34.0,
                            rect.w - 8.0,
                            32.0,
                        );
                        if index == self.popup_selected {
                            render::draw_selected_state(&mut self.canvas, row, &pal, 6.0, false);
                        }
                        self.canvas.label(
                            &widget.items[index as usize],
                            Rect::new(row.x + 10.0, row.y, row.w - 20.0, row.h),
                            11.5,
                            if index == self.popup_selected {
                                pal.selected_text
                            } else {
                                pal.text2
                            },
                            index == self.popup_selected,
                            false,
                        );
                    }
                    self.canvas.unclip();
                }
            }
            if self.update_modal_open {
                if let Some(info) = &self.available_update {
                    render::update_modal(
                        &mut self.canvas,
                        self.scene.width,
                        self.scene.height,
                        info,
                        &self.update_install_state,
                        self.dark_theme,
                        self.update_modal_hover,
                        self.update_modal_pressed,
                    );
                }
            }
            if self.setup_modal_open {
                let state = render::SetupModalState {
                    apply_taskbar: self.setup_draft.apply_taskbar,
                    apply_start_menu: self.setup_draft.apply_start_menu,
                    auto_optimize_wallpapers: self.setup_draft.auto_optimize_wallpapers,
                    is_win11: krack_win::session::windows_build() >= 22000,
                    dark_theme: self.dark_theme,
                    hover_hit: self.setup_modal_hover,
                    pressed_hit: self.setup_modal_pressed,
                };
                render::setup_modal(
                    &mut self.canvas,
                    self.scene.width,
                    self.scene.height,
                    &state,
                );
            } else if self.web_url_modal_open {
                let parsed = parse_web_source(&self.web_url_input);
                let (hint, badge, preview_title, is_valid) = match parsed {
                    Ok(src) => {
                        let same_key = self.web_modal_preview_key == src.raw_url;
                        let title_show = if same_key && !self.web_modal_preview_title.is_empty() {
                            self.web_modal_preview_title.clone()
                        } else {
                            src.title.clone()
                        };
                        let badge_label = if src.is_youtube {
                            "YOUTUBE · HD"
                        } else if src.resolved_url.starts_with("file://") {
                            "LOCAL HTML"
                        } else {
                            "WEB PAGE"
                        };
                        let label = if same_key && self.web_modal_preview_loading {
                            format!("Loading live preview for {}…", src.title)
                        } else if src.is_youtube {
                            format!("YouTube · ID {} · zero-chrome live wallpaper", src.youtube_id.as_deref().unwrap_or(""))
                        } else if src.resolved_url.starts_with("file://") {
                            format!("Local HTML · {}", src.title)
                        } else {
                            format!("HTTPS Wallpaper · {}", src.title)
                        };
                        (label, badge_label, title_show, true)
                    }
                    Err(err) => {
                        let msg = if self.web_url_input.trim().is_empty() {
                            "Paste a URL from YouTube, any HTTPS webpage, or choose a local .html file.".to_string()
                        } else {
                            err.to_string()
                        };
                        (msg, "", String::new(), false)
                    }
                };
                let state = render::WebUrlModalState {
                    text: &self.web_url_input,
                    status_hint: &hint,
                    is_valid,
                    dark_theme: self.dark_theme,
                    hover_hit: self.web_url_hover,
                    pressed_hit: self.web_url_pressed,
                    preview_loading: is_valid && self.web_modal_preview_loading,
                    preview_title: &preview_title,
                    preview_badge: badge,
                    preview_still: if is_valid {
                        self.web_modal_preview_still.as_deref()
                    } else {
                        None
                    },
                };
                render::web_url_modal(
                    &mut self.canvas,
                    self.scene.width,
                    self.scene.height,
                    &state,
                );
            }
            let ended = self.canvas.end();
            if ended {
                self.paint_retries = 0;
            }
            ended
        } else {
            unsafe {
                let _ = FillRect(dc, &bounds, HBRUSH::default());
            }
            true
        };
        if supplied.is_none() {
            unsafe {
                let _ = EndPaint(self.window, &paint);
            }
        }
        if !paint_ok && self.paint_retries < 2 && supplied.is_none() && !self.window.0.is_null() {
            self.paint_retries = self.paint_retries.saturating_add(1);
            unsafe {
                let _ = InvalidateRect(Some(self.window), None, false);
            }
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        OBSERVED.store(std::ptr::null_mut(), Ordering::SeqCst);
        self.accessibility_state
            .app
            .store(std::ptr::null_mut(), Ordering::Release);
        self.accessible = None;
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            if worker.is_finished() {
                let _ = worker.join();
            }
        }
        self.library_bitmaps.clear();
        self.preview_bitmap = None;
        self.thumbnail = None;
        self.canvas.release_all();
        krack_win::widgets::release_widget_preview_canvas();
        krack_win::d2d_shared::release_all();
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let pointer = OBSERVED.load(Ordering::Acquire);
    if pointer.is_null() {
        return unsafe { DefWindowProcW(hwnd, message, w, l) };
    }
    if message == WM_NCCREATE {
        return unsafe { DefWindowProcW(hwnd, message, w, l) };
    }
    if UI_ACTIVE.with(|active| active.get()) {
        if message == WM_PAINT {
            let mut paint = PAINTSTRUCT::default();
            unsafe {
                let _ = BeginPaint(hwnd, &mut paint);
                let _ = EndPaint(hwnd, &paint);
            }
            PAINT_DEFERRED.store(true, Ordering::Release);
            return LRESULT(0);
        }
        if message == LAYOUT_MESSAGE {
            // A layout message is already pending. Do not re-post it from a
            // nested modal loop; the outer handler will post it once after
            // releasing the application borrow.
            return LRESULT(0);
        }
        if message == WM_CLOSE {
            // DefWindowProc would destroy the window without running the
            // application's close path, leaving a windowless process behind.
            CLOSE_PENDING.store(true, Ordering::Release);
            return LRESULT(0);
        }
        if message == WM_DESTROY {
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        if matches!(
            message,
            WM_SIZE | WM_DPICHANGED | WM_EXITSIZEMOVE | WM_DISPLAYCHANGE | WM_WINDOWPOSCHANGED
        ) && !LAYOUT_PENDING.swap(true, Ordering::AcqRel)
        {
            unsafe {
                let _ = PostMessageW(Some(hwnd), LAYOUT_MESSAGE, WPARAM(0), LPARAM(0));
            }
        }
        if message >= WM_APP {
            DEFERRED_MESSAGES.with(|queue| {
                let mut queue = queue.borrow_mut();
                if queue.len() < 64 {
                    queue.push((message, w, l));
                }
            });
            return LRESULT(0);
        }
        return unsafe { DefWindowProcW(hwnd, message, w, l) };
    }
    let app = unsafe { &mut *pointer };
    let _active = UiGuard::enter();
    let result = app.message(hwnd, message, w, l);
    drop(_active);
    if CLOSE_PENDING.swap(false, Ordering::AcqRel) {
        DEFERRED_MESSAGES.with(|queue| queue.borrow_mut().clear());
        unsafe {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    } else {
        let deferred = DEFERRED_MESSAGES.with(|queue| std::mem::take(&mut *queue.borrow_mut()));
        for (message, w, l) in deferred {
            unsafe {
                let _ = PostMessageW(Some(hwnd), message, w, l);
            }
        }
        if PAINT_DEFERRED.swap(false, Ordering::AcqRel) {
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
    }
    result
}

pub fn run(args: &[String]) -> Result<i32> {
    let capture_mode = args.iter().any(|value| value == "--capture");
    let _instance_mutex = if !capture_mode {
        let mutex_name = to_wide("Local\\KRACKControlSingleInstance");
        let handle = unsafe { CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) }
            .map_err(|_| Error::new("UI single-instance lock"))?;
        let owned = krack_win::OwnedHandle::new(handle)
            .ok_or_else(|| Error::new("UI single-instance handle"))?;
        if krack_win::error::last_error() == 183 {
            let class_name = to_wide("KRACKControl");
            for _ in 0..30 {
                if let Ok(existing) = unsafe { FindWindowW(PCWSTR(class_name.as_ptr()), None) } {
                    if !existing.0.is_null() {
                        unsafe {
                            let cmd = if IsIconic(existing).as_bool() {
                                SW_RESTORE
                            } else {
                                SW_SHOW
                            };
                            let _ = ShowWindow(existing, cmd);
                            let _ = SetForegroundWindow(existing);
                        }
                        break;
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            return Ok(0);
        }
        Some(owned)
    } else {
        None
    };
    let mut message = MSG::default();
    let mut app = App::create(capture_mode)?;
    if let Some(index) = args.iter().position(|value| value == "--capture") {
        let path = args
            .get(index + 1)
            .ok_or_else(|| Error::new("--capture requires a PNG path"))?;
        let page = args
            .iter()
            .position(|value| value == "--page")
            .and_then(|position| args.get(position + 1))
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(0)
            .clamp(0, 4);
        let tab = args
            .iter()
            .position(|value| value == "--tab")
            .and_then(|position| args.get(position + 1))
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(0)
            .clamp(0, DESKTOP_TAB_TOP_BAR_BEHAVIOR);
        let size = args
            .iter()
            .position(|value| value == "--size")
            .and_then(|position| args.get(position + 1))
            .and_then(|raw| {
                let (w, h) = raw.split_once('x').or_else(|| raw.split_once('X'))?;
                Some((w.parse::<i32>().ok()?.max(860), h.parse::<i32>().ok()?.max(580)))
            });
        app.prepare_capture(page, tab, size);
        app.anim_nav_slot = page_to_rail_slot(app.page);
        app.anim_desktop_slot = desktop_tab_to_slot(app.desktop_tab);
        app.anim_prefs_slot = prefs_tab_to_slot(app.prefs_tab);
        app.anim_inspector_slot = app.inspector_tab as f32;
        let started = Instant::now();
        let mut message = MSG::default();
        while started.elapsed() < Duration::from_millis(3500) {
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            if started.elapsed() > Duration::from_millis(600) && !app.busy {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
        app.capture_window(Path::new(path))?;
        app.canvas.release_render_target();
        krack_win::widgets::release_widget_preview_canvas();
        krack_win::d2d_shared::release_all();
        unsafe {
            let _ = DestroyWindow(app.window);
        }
        return Ok(0);
    }
    let open_update = args.iter().any(|value| value == "--open-update");
    if open_update && app.available_update.is_some() {
        app.update_modal_open = true;
        app.update_modal_hover = 0;
        app.update_modal_pressed = 0;
        app.repaint();
    }
    let hwnd = app.window;
    unsafe {
        let _ = SetFocus(Some(hwnd));
    }
    loop {
        let result = unsafe { GetMessageW(&mut message, None, 0, 0) };
        if result.0 <= 0 {
            break;
        }
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(0)
}
impl App {
    fn message(&mut self, hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if message == WM_GETOBJECT {
            return self.accessibility_result(hwnd, w, l);
        }
        if message == WM_NCCREATE {
            return unsafe { DefWindowProcW(hwnd, message, w, l) };
        }
        match message {
            WM_GETMINMAXINFO => {
                let limits = unsafe { &mut *(l.0 as *mut MINMAXINFO) };
                let mut bounds = RECT {
                    left: 0,
                    top: 0,
                    right: self.px(860),
                    bottom: self.px(580),
                };
                let style = unsafe { GetWindowLongPtrW(self.window, GWL_STYLE) } as u32;
                let ok = adjust_window_rect_ex_for_dpi(
                    &mut bounds,
                    WINDOW_STYLE(style),
                    false,
                    WINDOW_EX_STYLE(0),
                    self.dpi.max(96),
                );
                if ok {
                    limits.ptMinTrackSize.x = bounds.right - bounds.left;
                    limits.ptMinTrackSize.y = bounds.bottom - bounds.top;
                } else {
                    limits.ptMinTrackSize.x = self.px(860) + 16;
                    limits.ptMinTrackSize.y = self.px(580) + 39;
                }
                LRESULT(0)
            }
            WM_SIZE => {
                if w.0 as u32 == SIZE_MINIMIZED {
                    self.on_minimized();
                } else {
                    self.minimized = false;
                    self.place();
                    self.sync_anim_timer();
                    if self.initialized {
                        self.repaint_now();
                        if self.still_dirty && !self.busy {
                            self.job("preview-still", false);
                        }
                    }
                }
                LRESULT(0)
            }
            WM_DROPFILES => {
                self.handle_drop_files(HDROP(w.0 as *mut core::ffi::c_void));
                LRESULT(0)
            }
            LAYOUT_MESSAGE => {
                LAYOUT_PENDING.store(false, Ordering::Release);
                if unsafe { IsIconic(self.window).as_bool() } {
                    if !self.minimized {
                        self.on_minimized();
                    }
                    return LRESULT(0);
                }
                self.minimized = false;
                self.dpi = dpi_for_window(self.window);
                self.place();
                self.repaint();
                if self.initialized && self.still_dirty && !self.busy {
                    self.job("preview-still", false);
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                self.dpi = ((w.0 as u32) >> 16) & 0xFFFF;
                let rect = unsafe { &*(l.0 as *const RECT) };
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top,
                        SWP_NOZORDER,
                    );
                }
                self.place();
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                self.wheel(w, l);
                LRESULT(0)
            }
            WM_PAINT => {
                self.paint(None);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_PRINTCLIENT => {
                self.paint(Some(HDC(w.0 as *mut core::ffi::c_void)));
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let x = lo_word(l) as f32 * 96.0 / self.dpi as f32;
                let y = hi_word(l) as f32 * 96.0 / self.dpi as f32;
                self.cursor_pos = (x, y);
                self.cursor_inside = true;
                self.pointer(message, x, y);
                let mut track = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                unsafe {
                    let _ = TrackMouseEvent(&mut track);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                self.cursor_inside = false;
                self.hovered = 0;
                self.hovered_item = -1;
                self.update_modal_hover = 0;
                self.repaint_now();
                LRESULT(0)
            }
            WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                let x = lo_word(l) as f32 * 96.0 / self.dpi as f32;
                let y = hi_word(l) as f32 * 96.0 / self.dpi as f32;
                if message == WM_LBUTTONDOWN
                    && self.recording_top_bar_hotkey
                    && self.hit(x, y) != BTN_TOPBAR_HOTKEY
                {
                    self.stop_top_bar_hotkey_recording(true);
                }
                self.pointer(message, x, y);
                if message == WM_LBUTTONUP
                    && (self.tb_pending
                        || self.top_bar_pending
                        || self.sm_pending
                        || self.panels_pending
                        || self.explorer_pending
                        || self.widgets_pending)
                {
                    self.flush_desktop_debounce();
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                self.pressed = 0;
                self.drag_pane = 0;
                if self.tb_pending
                    || self.top_bar_pending
                    || self.sm_pending
                    || self.panels_pending
                    || self.explorer_pending
                    || self.widgets_pending
                {
                    self.flush_desktop_debounce();
                }
                self.repaint();
                LRESULT(0)
            }
            WM_KEYDOWN => {
                if self.recording_top_bar_hotkey {
                    self.handle_top_bar_record_key(w.0 as u32);
                } else {
                    self.key(w.0 as u32);
                }
                LRESULT(0)
            }
            WM_SYSKEYDOWN => {
                if self.recording_top_bar_hotkey {
                    self.handle_top_bar_record_key(w.0 as u32);
                    LRESULT(0)
                } else {
                    unsafe { DefWindowProcW(hwnd, message, w, l) }
                }
            }
            WM_CHAR => {
                if self.web_url_modal_open {
                    let unit = w.0 as u16;
                    if unit >= 0x20 && unit != 0x7F {
                        if let Some(ch) = char::from_u32(u32::from(unit)) {
                            if !ch.is_control() && self.web_url_input.len() < 1024 {
                                self.web_url_input.push(ch);
                                self.trigger_web_modal_preview();
                                self.repaint();
                            }
                        }
                    }
                } else if !self.recording_top_bar_hotkey
                    && !self.setup_modal_open
                    && !self.update_modal_open
                {
                    self.character(w.0 as u16);
                }
                LRESULT(0)
            }
            WM_SETFOCUS => {
                self.repaint();
                LRESULT(0)
            }
            WM_KILLFOCUS => {
                if self.recording_top_bar_hotkey {
                    self.stop_top_bar_hotkey_recording(true);
                }
                self.repaint();
                LRESULT(0)
            }
            WM_ACTIVATE => {
                if (w.0 as u32) & 0xFFFF == WA_INACTIVE {
                    self.window_active = false;
                    self.sync_anim_timer();
                    self.sync_update_badge();
                    if self.recording_top_bar_hotkey {
                        self.stop_top_bar_hotkey_recording(true);
                    }
                } else {
                    self.window_active = true;
                    self.sync_anim_timer();
                    self.sync_update_badge();
                    if self.initialized {
                        self.job("status", false);
                    }
                }
                LRESULT(0)
            }
            WM_DISPLAYCHANGE => {
                self.mapping_dirty = true;
                self.job("status", true);
                LRESULT(0)
            }
            WM_TIMER => {
                if w.0 == 3 {
                    unsafe {
                        let _ = KillTimer(Some(hwnd), 3);
                    }
                    self.job("status", false);
                } else if w.0 == 2 {
                    unsafe {
                        let _ = KillTimer(Some(hwnd), 2);
                    }
                    if self.live_pending {
                        self.live_pending = false;
                        self.save();
                        self.job("live", false);
                    }
                } else if w.0 == TIMER_DESKTOP_DEBOUNCE {
                    self.flush_desktop_debounce();
                } else if w.0 == TIMER_ANIM {
                    if self.step_animations() {
                        self.repaint_now();
                    } else {
                        self.sync_anim_timer();
                        if self.page == layout::PAGE_WIDGETS {
                            self.ensure_wgt_previews();
                        } else if self.page == PAGE_DESKTOP
                            && matches!(
                                self.desktop_tab,
                                DESKTOP_TAB_TASKBAR | DESKTOP_TAB_START_MENU
                            )
                        {
                            self.ensure_shell_preview_icons();
                        } else if self.page == layout::PAGE_PREFERENCES && !self.busy {
                            self.job("startup-query", false);
                        }
                        self.repaint();
                    }
                } else if w.0 == TIMER_UPDATE_GLOW {
                    let window_visible = unsafe {
                        !IsIconic(hwnd).as_bool() && IsWindowVisible(hwnd).as_bool()
                    };
                    if window_visible
                        && !self.update_modal_open
                        && !self.setup_modal_open
                    {
                        if let Some(widget) = self.controls.get(&UPDATE_BUTTON) {
                            if widget.visible {
                                let s = self.dpi as f32 / 96.0;
                                let r = widget.rect;
                                let dirty = RECT {
                                    left: ((r.x - 22.0) * s).floor() as i32,
                                    top: ((r.y - 14.0) * s).floor() as i32,
                                    right: ((r.right() + 22.0) * s).ceil() as i32,
                                    bottom: ((r.bottom() + 14.0) * s).ceil() as i32,
                                };
                                unsafe {
                                    let _ = InvalidateRect(Some(hwnd), Some(&dirty), false);
                                }
                            }
                        }
                    }
                }
                LRESULT(0)
            }
            UPDATE_MESSAGE => {
                let taken = self
                    .update_pending
                    .lock()
                    .ok()
                    .and_then(|mut guard| guard.take());
                if let Some(info) = taken {
                    self.available_update = info;
                    self.sync_update_badge();
                    self.repaint();
                }
                LRESULT(0)
            }
            UPDATE_DL_PROGRESS_MSG => {
                if matches!(
                    self.update_install_state,
                    render::UpdateInstallState::Downloading { .. }
                        | render::UpdateInstallState::Verifying
                ) {
                    if let Ok(guard) = self.update_dl_progress.lock() {
                        let (downloaded, total) = *guard;
                        self.update_install_state = if total > 0 && downloaded >= total {
                            render::UpdateInstallState::Verifying
                        } else {
                            render::UpdateInstallState::Downloading { downloaded, total }
                        };
                    }
                    self.repaint();
                }
                LRESULT(0)
            }
            UPDATE_DL_DONE_MSG => {
                let result = self
                    .update_dl_result
                    .lock()
                    .ok()
                    .and_then(|mut g| g.take());
                if let Some(res) = result {
                    match res {
                        Ok((path, sha256)) => {
                            self.update_install_state = render::UpdateInstallState::Launching;
                            self.repaint();
                            if krack_win::updates::launch_downloaded_installer(
                                Some(self.window),
                                &path,
                                &sha256,
                                true,
                            ) {
                                unsafe {
                                    let _ = PostMessageW(
                                        Some(self.window),
                                        WM_CLOSE,
                                        WPARAM(0),
                                        LPARAM(0),
                                    );
                                }
                            } else {
                                self.update_install_state = render::UpdateInstallState::Error(
                                    "Could not launch installer — use Go to Release.".into(),
                                );
                                self.repaint();
                            }
                        }
                        Err(msg) => {
                            self.update_install_state = render::UpdateInstallState::Error(msg);
                            self.repaint();
                        }
                    }
                }
                LRESULT(0)
            }
            COMPLETED_MESSAGE => {
                self.complete();
                LRESULT(0)
            }
            STILL_MESSAGE => {
                self.still_dirty = true;
                self.job("status", false);
                LRESULT(0)
            }
            WEB_MODAL_PREVIEW_MSG => {
                if let Ok(mut guard) = self.web_modal_preview_rx.lock() {
                    if let Some((gen, key, title, poster, still)) = guard.take() {
                        if gen == self.web_modal_preview_gen && key == self.web_modal_preview_key {
                            self.web_modal_preview_loading = false;
                            self.web_modal_preview_title = title;
                            self.web_modal_preview_poster = poster.clone();
                            if let Some(ref s) = still {
                                if !poster.is_empty() {
                                    self.library_bitmaps.insert(poster, s.clone());
                                }
                            }
                            self.web_modal_preview_still = still;
                            self.repaint();
                        }
                    }
                }
                LRESULT(0)
            }
            UI_REFRESH_MESSAGE => {
                let throttled = self
                    .last_ui_refresh_poll
                    .is_some_and(|t| t.elapsed() < Duration::from_millis(250));
                if self.busy {
                    self.queued_status = true;
                } else if throttled {
                    unsafe {
                        let _ = SetTimer(Some(hwnd), 3, 250, None);
                    }
                } else {
                    self.job("status", false);
                }
                LRESULT(0)
            }
            PROGRESS_MESSAGE => {
                if self.busy
                    && matches!(self.active_job.as_str(), "convert" | "apply" | "apply-playlist")
                    && w.0 as u32 == self.conversion_serial
                {
                    if self.active_job == "convert" {
                        self.set(
                            OPTIMIZATION_INFO,
                            &format!("Offline conversion / {}% · original untouched", l.0),
                        );
                    } else {
                        self.set(
                            OPTIMIZATION_INFO,
                            &format!("Efficient optimization · {}%", l.0),
                        );
                        self.set(
                            STATUS_DETAIL,
                            &format!("Optimizing video in efficient mode ({}%)…", l.0),
                        );
                    }
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                unsafe {
                    let _ = KillTimer(Some(hwnd), 2);
                    let _ = KillTimer(Some(hwnd), 3);
                    let _ = KillTimer(Some(hwnd), TIMER_UPDATE_GLOW);
                    let _ = KillTimer(Some(hwnd), TIMER_DESKTOP_DEBOUNCE);
                    let _ = KillTimer(Some(hwnd), TIMER_ANIM);
                }
                if self.live_pending {
                    self.live_pending = false;
                    self.save();
                    self.job("live", false);
                }
                self.flush_desktop_debounce();
                if self.recording_top_bar_hotkey {
                    self.stop_top_bar_hotkey_recording(true);
                }
                self.closing = true;
                self.cancel.store(true, Ordering::Relaxed);
                self.clear_widget_previews();
                self.clear_desktop_preview_caches();
                unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
                self.finish_worker(Duration::from_millis(800));
                self.canvas.release_render_target();
                krack_win::widgets::release_widget_preview_canvas();
                krack_win::d2d_shared::release_all();
                unsafe {
                    let _ = DestroyWindow(hwnd);
                    PostQuitMessage(0);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                unsafe { PostQuitMessage(0) };
                LRESULT(0)
            }
            _ => unsafe { DefWindowProcW(hwnd, message, w, l) },
        }
    }

    fn notify_accessibility_focus(&self) {
        if self.focused == 0 {
            return;
        }
        let mut child = 0i32;
        for placement in &self.scene.controls {
            if !placement.visible || self.control(placement.id).is_none() {
                continue;
            }
            child += 1;
            if placement.id == self.focused {
                unsafe {
                    NotifyWinEvent(EVENT_OBJECT_FOCUS, self.window, OBJID_CLIENT.0, child);
                }
                return;
            }
        }
    }

    fn accessibility_result(&mut self, hwnd: HWND, w: WPARAM, l: LPARAM) -> LRESULT {
        if l.0 as i32 != OBJID_CLIENT.0 {
            return unsafe { DefWindowProcW(hwnd, WM_GETOBJECT, w, l) };
        }
        if self.accessible.is_none() {
            let object: IAccessible =
                accessibility::Accessible::new(self.accessibility_state.clone()).into();
            self.accessible = Some(object);
        }
        if let Some(object) = &self.accessible {
            if let Ok(unknown) = object.cast::<windows::core::IUnknown>() {
                return unsafe { LresultFromObject(&IAccessible::IID, w, &unknown) };
            }
        }
        LRESULT(0)
    }

    fn edit_commit(&mut self, id: i32) {
        let Some(widget) = self.control(id).cloned() else {
            return;
        };
        match id {
            SPEED_VALUE => {
                if let Ok(rate) = widget.text.parse::<f64>() {
                    if (0.10..=4.0).contains(&rate) {
                        self.settings.rate_milli = (rate * 1000.0).round() as i32;
                        let milli = self.settings.rate_milli;
                        if let Some(slider) = self.control_mut(SPEED_SLIDER) {
                            slider.value = milli;
                        }
                        self.set_controls();
                        self.save();
                        self.live_settings();
                    } else {
                        self.selection_error = "Speed must be 0.10–4.00".into();
                    }
                }
            }
            PAUSE_APPS_EDIT => self.commit_pause_apps(),
            EDT_TOPBAR_HIDE_APPS => {
                self.top_bar.hide_apps = parse_top_bar_apps(&widget.text);
                let formatted = format_top_bar_apps(&self.top_bar.hide_apps);
                if let Some(w) = self.control_mut(EDT_TOPBAR_HIDE_APPS) {
                    w.text = formatted;
                    w.select_all = false;
                }
                self.save_top_bar();
                self.job("top-bar-config", false);
            }
            EDT_TOPBAR_MOVE_APPS => {
                self.top_bar.reposition_apps = parse_top_bar_apps(&widget.text);
                let formatted = format_top_bar_apps(&self.top_bar.reposition_apps);
                if let Some(w) = self.control_mut(EDT_TOPBAR_MOVE_APPS) {
                    w.text = formatted;
                    w.select_all = false;
                }
                self.save_top_bar();
                self.job("top-bar-config", false);
            }
            EDT_WGT_PARAM => {
                if let Some(idx) = self.selected_widget_index() {
                    self.wgt_inspect_catalog = false;
                    let trimmed = widget.text.trim();
                    self.widgets.widgets[idx].param =
                        if self.widgets.widgets[idx].kind == "github_heatmap" {
                            krack_core::widgets::normalize_github_username(trimmed)
                        } else {
                            trimmed.to_string()
                        };
                    self.wgt_loaded_uid.clear();
                    self.save_widgets();
                    self.set_controls();
                    self.enabled();
                    self.repaint();
                    if self.widgets.any_active() {
                        self.job("widgets-config", false);
                    }
                }
            }
            _ => {}
        }
    }

    fn effective_hotkey_tuple(&self) -> (String, String, String, String) {
        let b = &self.settings.behavior;
        let norm = |raw: &str, def: &str| {
            if raw.trim().is_empty() {
                def.to_string()
            } else {
                parse_hotkey_binding(raw)
                    .map(|h| h.canonical())
                    .unwrap_or_else(|| def.to_string())
            }
        };
        (
            norm(&b.hotkey_pause, "Ctrl+Alt+P"),
            norm(&b.hotkey_mute, "Ctrl+Alt+M"),
            norm(&b.hotkey_next, "Ctrl+Alt+Right"),
            norm(&b.hotkey_prev, "Ctrl+Alt+Left"),
        )
    }

    fn detected_hotkey_scheme(&self) -> i32 {
        let cur = self.effective_hotkey_tuple();
        if cur
            == (
                "Ctrl+Alt+P".into(),
                "Ctrl+Alt+M".into(),
                "Ctrl+Alt+Right".into(),
                "Ctrl+Alt+Left".into(),
            )
        {
            0
        } else if cur
            == (
                "Ctrl+Shift+P".into(),
                "Ctrl+Shift+M".into(),
                "Ctrl+Shift+Right".into(),
                "Ctrl+Shift+Left".into(),
            )
        {
            1
        } else if cur
            == (
                "Alt+Shift+P".into(),
                "Alt+Shift+M".into(),
                "Alt+Shift+Right".into(),
                "Alt+Shift+Left".into(),
            )
        {
            2
        } else if cur
            == (
                "Win+Alt+P".into(),
                "Win+Alt+M".into(),
                "Win+Alt+Right".into(),
                "Win+Alt+Left".into(),
            )
        {
            3
        } else {
            4
        }
    }

    fn apply_hotkey_scheme(&mut self, index: i32) {
        let scheme = match index {
            0 => ("", "", "", ""),
            1 => (
                "Ctrl+Shift+P",
                "Ctrl+Shift+M",
                "Ctrl+Shift+Right",
                "Ctrl+Shift+Left",
            ),
            2 => (
                "Alt+Shift+P",
                "Alt+Shift+M",
                "Alt+Shift+Right",
                "Alt+Shift+Left",
            ),
            3 => (
                "Win+Alt+P",
                "Win+Alt+M",
                "Win+Alt+Right",
                "Win+Alt+Left",
            ),
            _ => return,
        };
        self.settings.behavior.hotkey_pause = scheme.0.into();
        self.settings.behavior.hotkey_mute = scheme.1.into();
        self.settings.behavior.hotkey_next = scheme.2.into();
        self.settings.behavior.hotkey_prev = scheme.3.into();
    }

    fn commit_pause_apps(&mut self) {
        let raw = self
            .control(PAUSE_APPS_EDIT)
            .map(|w| w.text.clone())
            .unwrap_or_default();
        self.settings.behavior.pause_apps = parse_pause_apps_csv(&raw);
        let formatted = format_pause_apps_csv(&self.settings.behavior.pause_apps);
        if let Some(widget) = self.control_mut(PAUSE_APPS_EDIT) {
            widget.text = formatted;
            widget.select_all = false;
        }
        self.set_controls();
        self.enabled();
        self.save();
        if self.running {
            self.job("settings", false);
        }
        self.repaint();
    }

    fn sync_preset_values(&mut self) {
        let selected = self
            .control(PRESET_COMBO)
            .map(|widget| widget.selected)
            .unwrap_or(4);
        if (0..4).contains(&selected) {
            let visual = self.settings.visual;
            let rate = self.settings.rate_milli;
            let fps_cap = self.settings.fps_cap;
            let audio = self.settings.audio.clone();
            let hotkeys = self.settings.behavior.hotkeys;
            let hk_pause = self.settings.behavior.hotkey_pause.clone();
            let hk_mute = self.settings.behavior.hotkey_mute.clone();
            let hk_next = self.settings.behavior.hotkey_next.clone();
            let hk_prev = self.settings.behavior.hotkey_prev.clone();
            let pause_apps = self.settings.behavior.pause_apps.clone();
            let transition_ms = self.settings.behavior.transition_ms;
            let auto_mode = self.settings.behavior.auto_switch_mode.clone();
            let day_path = self.settings.behavior.day_path.clone();
            let day_poster = self.settings.behavior.day_poster.clone();
            let night_path = self.settings.behavior.night_path.clone();
            let night_poster = self.settings.behavior.night_poster.clone();
            let day_hour = self.settings.behavior.day_hour;
            let night_hour = self.settings.behavior.night_hour;
            let name = match selected {
                0 => "balanced",
                1 => "efficiency",
                2 => "quality",
                _ => "always",
            };
            if let Ok(mut preset) = performance_preset(name) {
                preset.visual = visual;
                preset.rate_milli = rate;
                preset.fps_cap = fps_cap;
                preset.audio = audio;
                preset.behavior.hotkeys = hotkeys;
                preset.behavior.hotkey_pause = hk_pause;
                preset.behavior.hotkey_mute = hk_mute;
                preset.behavior.hotkey_next = hk_next;
                preset.behavior.hotkey_prev = hk_prev;
                preset.behavior.pause_apps = pause_apps;
                preset.behavior.transition_ms = transition_ms;
                preset.behavior.auto_switch_mode = auto_mode;
                preset.behavior.day_path = day_path;
                preset.behavior.day_poster = day_poster;
                preset.behavior.night_path = night_path;
                preset.behavior.night_poster = night_poster;
                preset.behavior.day_hour = day_hour;
                preset.behavior.night_hour = night_hour;
                self.settings = preset;
            }
        }
    }

    fn activate(&mut self, id: i32, notification: u32) {
        if id == SPEED_SLIDER || id == AUDIO_VOLUME {
            self.read_controls(false);
            self.set_controls();
            self.live_settings();
            return;
        }
        if id == SLD_TB_OPACITY || id == SLD_TB_RADIUS || id == SLD_TB_RIM {
            self.taskbar.tint_rgb = 0;
            self.taskbar.use_accent_color = false;
            self.taskbar.start_menu_style = "same".into();
            if let Some(widget) = self.control(SLD_TB_OPACITY) {
                self.taskbar.opacity = widget.value.clamp(0, 100) as u8;
            }
            if let Some(widget) = self.control(SLD_TB_RIM) {
                self.taskbar.rim_intensity = widget.value.clamp(0, 100) as u8;
            }
            if let Some(widget) = self.control(SLD_TB_RADIUS) {
                self.taskbar.corner_radius = widget.value.clamp(0, 24) as u16;
            }
            self.set_controls();
            self.tb_pending = true;
            unsafe {
                let _ = SetTimer(Some(self.window), TIMER_DESKTOP_DEBOUNCE, 90, None);
            }
            return;
        }
        if id == SLD_TOPBAR_OPACITY || id == SLD_TOPBAR_HEIGHT || id == SLD_TOPBAR_DELAY {
            if let Some(widget) = self.control(SLD_TOPBAR_OPACITY) {
                self.top_bar.opacity = widget.value.clamp(0, 100) as u8;
            }
            if let Some(widget) = self.control(SLD_TOPBAR_HEIGHT) {
                self.top_bar.height_px = widget.value.clamp(28, 44) as u16;
            }
            if let Some(widget) = self.control(SLD_TOPBAR_DELAY) {
                self.top_bar.hover_delay_ms = widget.value.clamp(0, 1000) as u16;
            }
            self.set_controls();
            self.top_bar_pending = true;
            unsafe {
                let _ = SetTimer(Some(self.window), TIMER_DESKTOP_DEBOUNCE, 90, None);
            }
            return;
        }
        if matches!(id, SLD_SM_OPACITY | SLD_SM_BLUR | SLD_SM_RADIUS | SLD_SM_FLOAT_GAP) {
            if let Some(widget) = self.control(SLD_SM_OPACITY) {
                self.start_menu.opacity = widget.value.clamp(0, 100) as u8;
            }
            if let Some(widget) = self.control(SLD_SM_BLUR) {
                self.start_menu.blur_amount = widget.value.clamp(0, 40) as u8;
            }
            if let Some(widget) = self.control(SLD_SM_RADIUS) {
                self.start_menu.corner_radius = widget.value.clamp(0, 28) as u16;
            }
            if let Some(widget) = self.control(SLD_SM_FLOAT_GAP) {
                self.start_menu.float_gap = widget.value.clamp(0, 24) as u16;
            }
            self.set_controls();
            self.sm_pending = true;
            unsafe {
                let _ = SetTimer(Some(self.window), TIMER_DESKTOP_DEBOUNCE, 90, None);
            }
            return;
        }
        if matches!(id, SLD_PNL_OPACITY | SLD_PNL_BLUR | SLD_PNL_RADIUS) {
            if let Some(w) = self.control(SLD_PNL_OPACITY) {
                self.shell_panels.opacity = w.value.clamp(0, 100) as u8;
            }
            if let Some(w) = self.control(SLD_PNL_BLUR) {
                self.shell_panels.blur_amount = w.value.clamp(0, 40) as u8;
            }
            if let Some(w) = self.control(SLD_PNL_RADIUS) {
                self.shell_panels.corner_radius = w.value.clamp(0, 28) as u16;
            }
            self.set_controls();
            self.panels_pending = true;
            unsafe {
                let _ = SetTimer(Some(self.window), TIMER_DESKTOP_DEBOUNCE, 90, None);
            }
            return;
        }
        if matches!(id, SLD_EXP_BLUR | SLD_EXP_OPACITY | SLD_EXP_RADIUS) {
            if let Some(w) = self.control(SLD_EXP_BLUR) {
                self.explorer.blur_amount = w.value.clamp(0, 40) as u8;
            }
            if let Some(w) = self.control(SLD_EXP_OPACITY) {
                self.explorer.opacity = w.value.clamp(0, 100) as u8;
            }
            if let Some(w) = self.control(SLD_EXP_RADIUS) {
                self.explorer.corner_radius = w.value.clamp(0, 20) as u16;
            }
            self.set_controls();
            self.explorer_pending = true;
            unsafe {
                let _ = SetTimer(Some(self.window), TIMER_DESKTOP_DEBOUNCE, 90, None);
            }
            return;
        }
        if id == SLD_WGT_SCALE || id == SLD_WGT_OPACITY {
            if let Some(idx) = self.selected_widget_index() {
                self.wgt_inspect_catalog = false;
                if let Some(widget) = self.control(SLD_WGT_SCALE) {
                    self.widgets.widgets[idx].scale_pct = widget.value.clamp(70, 180) as u16;
                }
                if let Some(widget) = self.control(SLD_WGT_OPACITY) {
                    self.widgets.widgets[idx].opacity_pct = widget.value.clamp(0, 100) as u8;
                }
                self.set_controls();
                self.widgets_pending = true;
                unsafe {
                    let _ = SetTimer(Some(self.window), TIMER_DESKTOP_DEBOUNCE, 60, None);
                }
            }
            return;
        }
        if id == LIBRARY_LIST && (notification == LBN_SELCHANGE || notification == LBN_DBLCLK) {
            if let Some(index) = self.selected_library() {
                self.select_library(index, notification == LBN_DBLCLK);
            }
            return;
        }
        if id == LST_WGT_CATALOG {
            if notification == LBN_DBLCLK {
                self.add_selected_catalog_widget();
            } else {
                self.wgt_inspect_catalog = true;
                self.set_controls();
                self.enabled();
                self.repaint();
            }
            return;
        }
        if id == LST_WGT_ACTIVE {
            self.wgt_inspect_catalog = false;
            if self.wgt_configuring {
                self.place();
            }
            self.set_controls();
            self.enabled();
            self.repaint();
            return;
        }
        if id == SEARCH_BOX {
            self.refresh_library();
            return;
        }
        if notification == CBN_SELCHANGE {
            let index = self.control(id).map(|widget| widget.selected).unwrap_or(-1);
            match id {
                MONITOR_MODE_COMBO => {
                    self.monitor_mode = match index {
                        1 => "duplicate",
                        2 => "span",
                        _ => "per-monitor",
                    }
                    .into();
                    self.save();
                    if self.running {
                        self.job("monitor-mode", false);
                    }
                }
                OUTPUT_COMBO => {
                    let monitor = if index == 0 {
                        PRIMARY_TARGET.to_string()
                    } else if index == 1 {
                        String::new()
                    } else {
                        self.outputs
                            .get((index - 2).max(0) as usize)
                            .map(|mapping| mapping.monitor.clone())
                            .unwrap_or_default()
                    };
                    self.switch_output(&monitor);
                }
                OPTIMIZER_PRESET => {
                    self.optimizer_choice = if index == 0 {
                        "efficient"
                    } else {
                        "balanced"
                    }
                    .into();
                    self.optimization = Json::Null;
                    self.save();
                    self.set(
                        OPTIMIZATION_INFO,
                        "Preset updated. Click Analyze to estimate size and encoding target.",
                    );
                    self.enabled();
                }
                SORT_COMBO => self.refresh_library(),
                CMB_LIB_AUTOROTATE => {
                    self.lib_rotate_seconds = LIB_ROTATE_INTERVALS
                        .get(index as usize)
                        .map(|&(secs, _)| secs)
                        .unwrap_or(0);
                    self.sync_library_autorotate_playlist();
                    self.set_controls();
                    self.enabled();
                    if self.lib_rotate_seconds > 0 {
                        if self.running {
                            self.job("playlist", false);
                        } else if !self.path.is_empty() {
                            self.job("apply-playlist", false);
                        } else if let Some(&first_idx) = self.library_view.first() {
                            self.select_library(first_idx, false);
                            self.job("apply-playlist", false);
                        }
                    } else if self.running {
                        self.job("playlist", false);
                    }
                }
                PRESET_COMBO => {
                    if (0..4).contains(&index) {
                        self.sync_preset_values();
                        self.set_controls();
                        self.save();
                        if index == 1 {
                            let copy = text(&self.preview, "prepared_path", "");
                            if let Some(prepared) = self.library.find(&copy) {
                                let fps = number(&self.library.entries[prepared], "fps");
                                if fps > 0.0
                                    && fps <= 30.0
                                    && self.library.fresh(&self.library.entries[prepared])
                                {
                                    self.select_library(prepared, false);
                                }
                            }
                        }
                        self.job("settings", false);
                        if self.settings.behavior.adaptive_mode == "quality" {
                            if let Some(original) =
                                original_of_automatic_copy(&self.library.entries, &self.path)
                            {
                                if self.library.fresh(&self.library.entries[original]) {
                                    self.select_library(original, self.running);
                                }
                            }
                        }
                    }
                }
                FULLSCREEN_COMBO | FOCUS_COMBO | COVERED_COMBO | POWER_COMBO => {
                    self.read_controls(true);
                    if let Some(widget) = self.control_mut(PRESET_COMBO) {
                        widget.selected = 4;
                    }
                    self.job("settings", false);
                }
                HOTKEY_SCHEME_COMBO if (0..=3).contains(&index) => {
                    self.apply_hotkey_scheme(index);
                    self.set_controls();
                    self.save();
                    if self.running {
                        self.job("settings", false);
                    }
                }
                AUTO_SWITCH_MODE => {
                    self.settings.behavior.auto_switch_mode = match index {
                        1 => "theme",
                        2 => "schedule",
                        _ => "off",
                    }
                    .into();
                    self.set_controls();
                    self.save();
                    if self.running {
                        self.job("settings", false);
                    }
                }
                AUTO_SWITCH_HOURS if (0..24).contains(&index) => {
                    self.settings.behavior.day_hour = index as u8;
                    self.set_controls();
                    self.save();
                    if self.running {
                        self.job("settings", false);
                    }
                }
                AUTO_SWITCH_NIGHT_HOUR if (0..24).contains(&index) => {
                    self.settings.behavior.night_hour = index as u8;
                    self.set_controls();
                    self.save();
                    if self.running {
                        self.job("settings", false);
                    }
                }
                CMB_WGT_TEXT_MODE => {
                    if let Some(&(mode, _)) = WIDGET_TEXT_MODES.get(index as usize) {
                        if let Some(idx) = self.selected_widget_index() {
                            self.wgt_inspect_catalog = false;
                            self.widgets.widgets[idx].text_mode = mode.into();
                            self.save_widgets();
                            self.set_controls();
                            if self.widgets.any_active() {
                                self.job("widgets-config", false);
                            }
                        }
                    }
                }
                CMB_WGT_VISIBILITY => {
                    if let Some(&(vis, _)) = WIDGET_VISIBILITY_RULES.get(index as usize) {
                        if let Some(idx) = self.selected_widget_index() {
                            self.wgt_inspect_catalog = false;
                            self.widgets.widgets[idx].visibility = vis.into();
                            self.save_widgets();
                            self.set_controls();
                            if self.widgets.any_active() {
                                self.job("widgets-config", false);
                            }
                        }
                    }
                }
                CMB_WGT_SNAP if index > 0 => {
                    if let Some(&(preset, _)) = WIDGET_SNAP_PRESETS.get(index as usize) {
                        if let Some(idx) = self.selected_widget_index() {
                            self.wgt_inspect_catalog = false;
                            let (wl, wt, ww, wh) = self.primary_work_area_dip();
                            let (sw, sh) = self.widgets.widgets[idx].scaled_size();
                            let (nx, ny) = snap_position(
                                preset,
                                i32::from(sw),
                                i32::from(sh),
                                wl,
                                wt,
                                ww,
                                wh,
                            );
                            self.widgets.widgets[idx].x = nx;
                            self.widgets.widgets[idx].y = ny;
                            self.save_widgets();
                            self.set_controls();
                            if self.widgets.any_active() {
                                self.job("widgets-config", false);
                            }
                        }
                    }
                }
                _ => {}
            }
            self.repaint();
            return;
        }
        if notification == BN_CLICKED || notification == 0 {
            if matches!(
                id,
                TAB_WALLPAPER | TAB_TOOLS | TAB_DESKTOP | TAB_WIDGETS
            ) {
                if self.recording_top_bar_hotkey {
                    self.stop_top_bar_hotkey_recording(true);
                }
                self.page = match id {
                    TAB_TOOLS => PAGE_PREFERENCES,
                    TAB_DESKTOP => PAGE_DESKTOP,
                    TAB_WIDGETS => layout::PAGE_WIDGETS,
                    _ => layout::PAGE_WALLPAPER,
                };
                self.place();
                self.sync_anim_timer();
                self.repaint_now();
                if self.page == layout::PAGE_PREFERENCES && !self.anim_active() && !self.busy {
                    self.job("startup-query", false);
                }
                return;
            }
            if id == INSPECTOR_PLAYBACK || id == INSPECTOR_ADJUST {
                self.inspector_tab = id - INSPECTOR_PLAYBACK;
                self.place();
                self.sync_anim_timer();
                self.repaint_now();
                return;
            }
            if id == BTN_PREFS_TAB_GENERAL || id == BTN_PREFS_TAB_AUTOMATION {
                self.prefs_tab = if id == BTN_PREFS_TAB_AUTOMATION {
                    PREFS_TAB_AUTOMATION
                } else {
                    PREFS_TAB_GENERAL
                };
                self.place();
                self.sync_anim_timer();
                self.repaint_now();
                return;
            }
            if id == BTN_PREF_PROF_ADAPTIVE
                || id == BTN_PREF_PROF_ECO
                || id == BTN_PREF_PROF_CINEMA
            {
                let idx = if id == BTN_PREF_PROF_ECO {
                    1
                } else if id == BTN_PREF_PROF_CINEMA {
                    2
                } else {
                    0
                };
                if let Some(combo) = self.control_mut(PRESET_COMBO) {
                    combo.selected = idx;
                }
                self.sync_preset_values();
                self.set_controls();
                self.save();
                if self.running {
                    self.job("settings", false);
                }
                self.repaint();
                return;
            }
            if id == BTN_TOPBAR_PREVIEW_MODE {
                self.top_bar_preview_expanded = !self.top_bar_preview_expanded;
                self.set_controls();
                self.repaint();
                return;
            }
            if id == BTN_DESKTOP_TAB_TB
                || id == BTN_DESKTOP_TAB_TOP_BAR
                || id == BTN_DESKTOP_TAB_SM
                || id == BTN_DESKTOP_TAB_PANELS
                || id == BTN_DESKTOP_TAB_EXPLORER
            {
                if self.recording_top_bar_hotkey {
                    self.stop_top_bar_hotkey_recording(true);
                }
                self.desktop_tab = if id == BTN_DESKTOP_TAB_SM {
                    DESKTOP_TAB_START_MENU
                } else if id == BTN_DESKTOP_TAB_PANELS {
                    DESKTOP_TAB_SHELL_PANELS
                } else if id == BTN_DESKTOP_TAB_EXPLORER {
                    DESKTOP_TAB_EXPLORER
                } else if id == BTN_DESKTOP_TAB_TOP_BAR {
                    DESKTOP_TAB_TOP_BAR
                } else {
                    DESKTOP_TAB_TASKBAR
                };
                self.place();
                self.sync_anim_timer();
                self.repaint_now();
                return;
            }
            if id == SPEED_RESET {
                self.settings.rate_milli = 1000;
                if let Some(slider) = self.control_mut(SPEED_SLIDER) {
                    slider.value = 1000;
                }
                self.set_controls();
                self.save();
                self.live_settings();
                self.enabled();
                return;
            }
            if self.product_action(id, notification) {
                return;
            }
        }
        if id == BROWSE {
            self.choose();
        } else if id == APPLY {
            if let Some(blocked) = self.position_blocked_text() {
                let message = format!(
                    "Windows wallpaper is set to 'Span', which blocks per-display wallpapers.\n\nSet the fit to 'Fill' and continue?\n\n{blocked}"
                );
                let title = to_wide("KRACK");
                let message = to_wide(&message);
                let answer = unsafe {
                    MessageBoxW(
                        Some(self.window),
                        PCWSTR(message.as_ptr()),
                        PCWSTR(title.as_ptr()),
                        MB_YESNO | MB_ICONWARNING,
                    )
                };
                if answer == IDYES {
                    self.fix_fit_pending = true;
                }
            }
            self.save();
            self.job("apply", false);
        } else if id == PAUSE_BUTTON {
            self.job(if self.paused_now { "resume" } else { "pause" }, false);
        } else if id == STOP_BUTTON {
            self.job("restore", false);
        } else if id == REMOVE_ITEM {
            if let Some(index) = self.selected_library() {
                let selected = self.library.find(&self.path) == Some(index);
                self.library.remove(index);
                if selected {
                    self.path.clear();
                    self.preview = Json::Null;
                    self.preview_bitmap = None;
                    self.thumbnail = None;
                    self.save();
                }
                self.refresh_library();
                self.sync_library_autorotate_playlist();
                self.enabled();
            }
        }
        self.repaint();
    }

    fn pointer(&mut self, message: u32, x: f32, y: f32) {
        if self.web_url_modal_open {
            let hit = render::web_url_modal_hit(x, y, self.scene.width, self.scene.height);
            if message == WM_MOUSEMOVE {
                let hover = hit.max(0);
                if self.web_url_hover != hover {
                    self.web_url_hover = hover;
                    self.repaint();
                }
            } else if message == WM_LBUTTONDOWN || message == WM_LBUTTONDBLCLK {
                self.web_url_pressed = hit.max(0);
                if (1..=5).contains(&hit) {
                    unsafe { SetCapture(self.window); }
                }
                self.repaint();
            } else if message == WM_LBUTTONUP {
                unsafe { let _ = ReleaseCapture(); }
                let pressed = std::mem::take(&mut self.web_url_pressed);
                if pressed == hit {
                    match hit {
                        1 => self.submit_web_url_modal(true),
                        2 => self.submit_web_url_modal(false),
                        3 => {
                            if let Some(clip) = clipboard_text(self.window) {
                                self.web_url_input = clean_pasted_text(&clip, 1024).trim().to_string();
                                self.trigger_web_modal_preview();
                                self.repaint();
                            }
                        }
                        4 => self.choose_local_html_for_modal(),
                        5 | -1 => {
                            self.web_url_modal_open = false;
                            self.repaint();
                        }
                        _ => {}
                    }
                } else {
                    self.repaint();
                }
            }
            return;
        }
        if self.setup_modal_open {
            let hit = render::setup_modal_hit(x, y, self.scene.width, self.scene.height);
            let is_win11 = krack_win::session::windows_build() >= 22000;
            if message == WM_MOUSEMOVE {
                let hover = hit.max(0);
                if self.setup_modal_hover != hover {
                    self.setup_modal_hover = hover;
                    self.repaint();
                }
            } else if message == WM_LBUTTONDOWN || message == WM_LBUTTONDBLCLK {
                self.setup_modal_pressed = hit.max(0);
                if (1..=4).contains(&hit) {
                    unsafe {
                        SetCapture(self.window);
                    }
                }
                self.repaint();
            } else if message == WM_LBUTTONUP {
                unsafe {
                    let _ = ReleaseCapture();
                }
                let pressed = std::mem::take(&mut self.setup_modal_pressed);
                if pressed == hit {
                    match hit {
                        1 => self.setup_draft.apply_taskbar = !self.setup_draft.apply_taskbar,
                        2 if is_win11 => {
                            self.setup_draft.apply_start_menu = !self.setup_draft.apply_start_menu
                        }
                        3 => {
                            self.setup_draft.auto_optimize_wallpapers =
                                !self.setup_draft.auto_optimize_wallpapers
                        }
                        4 => {
                            self.apply_setup_recommendations();
                            return;
                        }
                        _ => {}
                    }
                }
                self.repaint();
            }
            return;
        }
        if self.update_modal_open {
            let has_installer = self
                .available_update
                .as_ref()
                .is_some_and(|i| !i.installer_url.is_empty());
            let busy = matches!(
                self.update_install_state,
                render::UpdateInstallState::Downloading { .. }
                    | render::UpdateInstallState::Verifying
                    | render::UpdateInstallState::Launching
            );
            let hit = render::update_modal_hit_for(
                x,
                y,
                self.scene.width,
                self.scene.height,
                has_installer,
            );
            if message == WM_MOUSEMOVE {
                let hover = hit.max(0);
                if self.update_modal_hover != hover {
                    self.update_modal_hover = hover;
                    self.repaint();
                }
            } else if message == WM_LBUTTONDOWN {
                if hit == -1 {
                    if !busy {
                        self.update_modal_open = false;
                        self.update_modal_hover = 0;
                        self.update_modal_pressed = 0;
                    }
                } else {
                    self.update_modal_pressed = hit;
                }
                self.repaint();
            } else if message == WM_LBUTTONUP {
                let pressed = std::mem::take(&mut self.update_modal_pressed);
                if pressed != 0 && pressed == hit {
                    match pressed {
                        1 if has_installer && !busy => {
                            self.start_update_download();
                        }
                        2 => {
                            if let Some(info) = self.available_update.clone() {
                                self.open_external(&krack_core::updates::release_page_url(
                                    &info.url,
                                    &info.version,
                                ));
                            }
                            if !busy {
                                self.update_modal_open = false;
                                self.update_modal_hover = 0;
                            }
                        }
                        3 if !busy => {
                            self.update_modal_open = false;
                            self.update_modal_hover = 0;
                        }
                        _ => {}
                    }
                }
                self.repaint();
            }
            return;
        }
        if message == WM_MOUSEMOVE {
            if self.popup != 0 && self.popup_rect.contains(x, y) {
                if let Some(widget) = self.control(self.popup) {
                    let item = self.popup_top + ((y - self.popup_rect.y - 4.0) / 34.0) as i32;
                    if item >= 0 && item < widget.items.len() as i32 && item != self.popup_selected
                    {
                        self.popup_selected = item;
                        self.repaint();
                    }
                }
                return;
            }
            let id = self.hit(x, y);
            let mut row = -1;
            if id == LIBRARY_LIST
                || id == LST_WGT_CATALOG
                || id == LST_WGT_ACTIVE
            {
                if let Some(widget) = self.control(id) {
                    let rect = self.screen_rect(widget);
                    let row_height = list_row_height(id);
                    let candidate = widget.top + ((y - rect.y) / row_height) as i32;
                    if candidate >= 0 && candidate < widget.items.len() as i32 {
                        row = candidate;
                    }
                }
            }
            if self.hovered != id || self.hovered_item != row {
                self.hovered = id;
                self.hovered_item = row;
                self.repaint_now();
            }
            if self.pressed != 0 {
                if let Some(widget) = self.control(self.pressed).cloned() {
                    if widget.kind == Kind::Slider {
                        let rect = self.screen_rect(&widget);
                        let t = ((x - rect.x - 8.0) / (rect.w - 16.0)).clamp(0.0, 1.0);
                        let step = if widget.id == SPEED_SLIDER { 10 } else { 1 };
                        let value = if widget.id == SPEED_SLIDER {
                            krack_core::speed::speed_from_fraction(t as f64)
                        } else {
                            widget.low
                                + ((widget.high - widget.low) as f32 * t / step as f32).round()
                                    as i32
                                    * step
                        };
                        if let Some(slider) = self.control_mut(widget.id) {
                            if slider.value != value {
                                slider.value = value;
                                self.activate(widget.id, 0);
                                self.repaint();
                            }
                        }
                    }
                }
            }
            if self.drag_pane != 0 {
                let viewport = if self.drag_pane == 1 {
                    self.scene.center
                } else {
                    self.scene.right
                };
                let total = if self.drag_pane == 1 {
                    self.scene.center_height
                } else {
                    self.scene.right_height
                };
                let thumb = (24.0f32).max(viewport.h * viewport.h / total);
                let offset = self.drag_offset
                    + (y - self.drag_start) * (total - viewport.h) / (viewport.h - thumb);
                if self.drag_pane == 1 {
                    self.center_scroll[self.page as usize] = offset as i32;
                } else {
                    self.right_scroll[self.page as usize] = offset as i32;
                }
                self.scroll_panes();
            }
            return;
        }
        if message == WM_LBUTTONDOWN {
            unsafe {
                let _ = SetFocus(Some(self.window));
            }
            if self.popup != 0 {
                if self.popup_rect.contains(x, y) {
                    let id = self.popup;
                    let item = self.popup_top + ((y - self.popup_rect.y - 4.0) / 34.0) as i32;
                    let count = self
                        .control(id)
                        .map(|widget| widget.items.len() as i32)
                        .unwrap_or(0);
                    self.popup = 0;
                    if item >= 0 && item < count {
                        if let Some(widget) = self.control_mut(id) {
                            widget.selected = item;
                        }
                        self.activate(id, CBN_SELCHANGE);
                    }
                    self.repaint();
                    return;
                }
                self.popup = 0;
                self.repaint();
            }
            for pane in 1..=2 {
                let viewport = if pane == 1 {
                    self.scene.center
                } else {
                    self.scene.right
                };
                let total = if pane == 1 {
                    self.scene.center_height
                } else {
                    self.scene.right_height
                };
                if total > viewport.h
                    && Rect::new(viewport.right() - 10.0, viewport.y, 10.0, viewport.h)
                        .contains(x, y)
                {
                    self.drag_pane = pane;
                    self.drag_start = y;
                    self.drag_offset = if pane == 1 {
                        self.center_scroll[self.page as usize] as f32
                    } else {
                        self.right_scroll[self.page as usize] as f32
                    };
                    unsafe {
                        SetCapture(self.window);
                    }
                    return;
                }
            }
            let id = self.hit(x, y);
            let Some(widget) = self.control(id).cloned() else {
                return;
            };
            if !widget.enabled {
                return;
            }
            if self.focused != id {
                self.edit_commit(self.focused);
            }
            let focus_changed = self.focused != id;
            self.focused = id;
            if focus_changed {
                self.focus_visible();
                self.notify_accessibility_focus();
            }
            if widget.kind == Kind::Combo {
                self.popup = id;
                self.popup_selected = widget.selected.max(0);
                self.popup_top = (self.popup_selected - 3).max(0);
                self.popup_layout();
                self.repaint();
                return;
            }
            if widget.kind == Kind::List {
                let rect = self.screen_rect(&widget);
                let row_height = list_row_height(id);
                let row = widget.top + ((y - rect.y) / row_height) as i32;
                if row >= 0 && row < widget.items.len() as i32 {
                    if let Some(list) = self.control_mut(id) {
                        list.selected = row;
                    }
                    self.activate(id, LBN_SELCHANGE);
                }
                self.repaint();
                return;
            }
            if widget.kind == Kind::Edit {
                if let Some(edit) = self.control_mut(id) {
                    edit.select_all = true;
                }
                self.repaint();
                return;
            }
            self.pressed = id;
            unsafe {
                SetCapture(self.window);
            }
            if widget.kind == Kind::Slider {
                self.pointer(WM_MOUSEMOVE, x, y);
            }
            self.repaint_now();
            return;
        }
        if message == WM_LBUTTONUP {
            let id = std::mem::take(&mut self.pressed);
            self.drag_pane = 0;
            unsafe {
                let _ = ReleaseCapture();
            }
            if let Some(widget) = self.control(id).cloned() {
                if widget.enabled && widget.kind == Kind::Button && self.hit(x, y) == id {
                    self.activate(id, BN_CLICKED);
                }
            }
            self.repaint_now();
            return;
        }
        if message == WM_LBUTTONDBLCLK {
            let hit_id = self.hit(x, y);
            if hit_id == LIBRARY_LIST {
                self.activate(LIBRARY_LIST, LBN_DBLCLK);
            } else if hit_id == LST_WGT_CATALOG {
                self.activate(LST_WGT_CATALOG, LBN_DBLCLK);
            }
        }
    }

    fn key(&mut self, key: u32) {
        if self.web_url_modal_open {
            let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
            if key == VK_ESCAPE.0 as u32 {
                self.web_url_modal_open = false;
                self.repaint();
            } else if key == VK_RETURN.0 as u32 {
                self.submit_web_url_modal(true);
            } else if key == 0x08u32 {
                self.web_url_input.pop();
                self.trigger_web_modal_preview();
                self.repaint();
            } else if ctrl && (key == b'V' as u32 || key == b'v' as u32) {
                if let Some(clip) = clipboard_text(self.window) {
                    self.web_url_input = clean_pasted_text(&clip, 1024).trim().to_string();
                    self.trigger_web_modal_preview();
                    self.repaint();
                }
            } else if ctrl && (key == b'A' as u32 || key == b'a' as u32) {
                self.web_url_input.clear();
                self.trigger_web_modal_preview();
                self.repaint();
            }
            return;
        }
        if self.setup_modal_open {
            if key == VK_RETURN.0 as u32 {
                self.apply_setup_recommendations();
            }
            return;
        }
        if self.update_modal_open {
            let busy = matches!(
                self.update_install_state,
                render::UpdateInstallState::Downloading { .. }
                    | render::UpdateInstallState::Verifying
                    | render::UpdateInstallState::Launching
            );
            if key == VK_ESCAPE.0 as u32 && !busy {
                self.update_modal_open = false;
                self.update_modal_hover = 0;
                self.update_modal_pressed = 0;
                self.repaint();
            } else if key == VK_RETURN.0 as u32 && !busy {
                if let Some(info) = self.available_update.clone() {
                    if !info.installer_url.is_empty() {
                        self.start_update_download();
                    } else {
                        self.open_external(&krack_core::updates::release_page_url(
                            &info.url,
                            &info.version,
                        ));
                        self.update_modal_open = false;
                        self.update_modal_hover = 0;
                        self.update_modal_pressed = 0;
                    }
                }
                self.repaint();
            }
            return;
        }
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        if key == VK_ESCAPE.0 as u32 {
            if self.popup != 0 {
                self.popup = 0;
                self.repaint();
            } else if self
                .control(self.focused)
                .is_some_and(|widget| widget.kind == Kind::Edit)
            {
                if self.focused == SPEED_VALUE {
                    self.set_controls();
                }
                if let Some(edit) = self.control_mut(self.focused) {
                    edit.select_all = false;
                }
                self.pending_high_surrogate = None;
                self.repaint();
            }
            return;
        }
        if self.popup != 0 {
            let Some(widget) = self.control(self.popup).cloned() else {
                return;
            };
            let len = widget.items.len() as i32;
            if key == VK_UP.0 as u32
                || key == VK_DOWN.0 as u32
                || key == VK_HOME.0 as u32
                || key == VK_END.0 as u32
            {
                self.popup_selected = if key == VK_HOME.0 as u32 {
                    0
                } else if key == VK_END.0 as u32 {
                    len - 1
                } else {
                    (self.popup_selected + if key == VK_UP.0 as u32 { -1 } else { 1 })
                        .clamp(0, (len - 1).max(0))
                };
                if self.popup_selected < self.popup_top {
                    self.popup_top = self.popup_selected;
                }
                if self.popup_selected >= self.popup_top + 8 {
                    self.popup_top = self.popup_selected - 7;
                }
                self.popup_layout();
                self.repaint();
            }
            if key == VK_RETURN.0 as u32 || key == VK_SPACE.0 as u32 {
                let id = self.popup;
                let chosen = self.popup_selected;
                self.popup = 0;
                if let Some(widget) = self.control_mut(id) {
                    widget.selected = chosen;
                }
                self.activate(id, CBN_SELCHANGE);
                self.repaint();
            }
            return;
        }
        if key == VK_TAB.0 as u32 {
            self.edit_commit(self.focused);
            let mut order = Vec::new();
            for placement in &self.scene.controls {
                if let Some(widget) = self.control(placement.id) {
                    if widget.visible && widget.enabled && widget.kind != Kind::Label {
                        order.push(widget.id);
                    }
                }
            }
            if order.is_empty() {
                return;
            }
            let position = order.iter().position(|id| *id == self.focused);
            let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
            let next = match position {
                None => 0,
                Some(index) => {
                    (index as i32 + if shift { -1 } else { 1 } + order.len() as i32) as usize
                        % order.len()
                }
            };
            self.focused = order[next];
            self.focus_visible();
            self.notify_accessibility_focus();
            return;
        }
        let Some(widget) = self.control(self.focused).cloned() else {
            return;
        };
        if !widget.enabled {
            return;
        }
        if widget.kind == Kind::Edit {
            if ctrl && key == b'A' as u32 {
                if let Some(edit) = self.control_mut(widget.id) {
                    edit.select_all = true;
                }
                self.repaint();
            }
            if ctrl && key == b'C' as u32 {
                set_clipboard_text(self.window, &widget.text);
            }
            if ctrl && key == b'V' as u32 {
                if let Some(raw) = clipboard_text(self.window) {
                    let pasted = clean_pasted_text(&raw, widget.limit);
                    let mut text = widget.text.clone();
                    if widget.select_all {
                        text.clear();
                    }
                    text.push_str(&pasted);
                    if let Some(edit) = self.control_mut(widget.id) {
                        edit.text = text;
                        edit.select_all = false;
                    }
                    if widget.id == SEARCH_BOX {
                        self.refresh_library();
                    }
                    self.repaint();
                }
            }
            if key == VK_RETURN.0 as u32 {
                self.edit_commit(widget.id);
            }
            if key == VK_DELETE.0 as u32 {
                if let Some(edit) = self.control_mut(widget.id) {
                    edit.text.clear();
                }
                if widget.id == SEARCH_BOX {
                    self.refresh_library();
                }
                self.repaint();
            }
            return;
        }
        if widget.kind == Kind::List && (key == VK_UP.0 as u32 || key == VK_DOWN.0 as u32) {
            if let Some(list) = self.control_mut(widget.id) {
                list.selected = (list.selected + if key == VK_UP.0 as u32 { -1 } else { 1 })
                    .clamp(0, (list.items.len() as i32 - 1).max(0));
                let rows = ((list.rect.h / list_row_height(widget.id)) as i32).max(1);
                if list.selected < list.top {
                    list.top = list.selected;
                }
                if list.selected >= list.top + rows {
                    list.top = list.selected - rows + 1;
                }
            }
            self.activate(widget.id, LBN_SELCHANGE);
            self.repaint();
            return;
        }
        if widget.kind == Kind::Slider
            && [
                VK_LEFT.0 as u32,
                VK_RIGHT.0 as u32,
                VK_HOME.0 as u32,
                VK_END.0 as u32,
            ]
            .contains(&key)
        {
            if let Some(slider) = self.control_mut(widget.id) {
                slider.value = if key == VK_HOME.0 as u32 {
                    slider.low
                } else if key == VK_END.0 as u32 {
                    slider.high
                } else {
                    (slider.value
                        + if key == VK_LEFT.0 as u32 { -1 } else { 1 }
                            * if slider.id == SPEED_SLIDER { 10 } else { 1 })
                    .clamp(slider.low, slider.high)
                };
            }
            self.activate(widget.id, 0);
            self.repaint();
            return;
        }
        if key == VK_SPACE.0 as u32
            || key == VK_RETURN.0 as u32
            || (widget.kind == Kind::Combo && key == VK_DOWN.0 as u32)
        {
            if widget.kind == Kind::Combo {
                self.popup = widget.id;
                self.popup_selected = widget.selected.max(0);
                self.popup_top = (self.popup_selected - 3).max(0);
                self.popup_layout();
            } else {
                self.activate(
                    widget.id,
                    if widget.kind == Kind::List {
                        LBN_DBLCLK
                    } else {
                        BN_CLICKED
                    },
                );
            }
            self.repaint();
        }
    }

    fn character(&mut self, unit: u16) {
        let Some(widget) = self.control(self.focused).cloned() else {
            return;
        };
        if !widget.enabled || widget.kind != Kind::Edit {
            return;
        }
        if unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0 {
            return;
        }
        let mut text = widget.text.clone();
        if unit == 0x8 {
            self.pending_high_surrogate = None;
            if widget.select_all {
                text.clear();
            } else {
                text.pop();
            }
        } else if let Some(ch) = decode_char(unit, &mut self.pending_high_surrogate) {
            if ch < ' ' {
                return;
            }
            if widget.select_all {
                text.clear();
            }
            if utf16_len(&text) + ch.len_utf16() > widget.limit {
                return;
            }
            text.push(ch);
        } else {
            return;
        }
        if let Some(edit) = self.control_mut(widget.id) {
            edit.text = text;
            edit.select_all = false;
        }
        if widget.id == SEARCH_BOX {
            self.refresh_library();
        }
        self.repaint();
    }

    fn wheel(&mut self, w: WPARAM, l: LPARAM) {
        if self.setup_modal_open || self.update_modal_open {
            return;
        }
        let mut point = POINT {
            x: lo_word(l),
            y: hi_word(l),
        };
        unsafe {
            let _ = ScreenToClient(self.window, &mut point);
        }
        let x = point.x as f32 * 96.0 / self.dpi as f32;
        let y = point.y as f32 * 96.0 / self.dpi as f32;
        let raw = ((w.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
        let mut delta = raw / WHEEL_DELTA as i32;
        if delta == 0 && raw != 0 {
            delta = if raw > 0 { 1 } else { -1 };
        }
        if self.popup != 0 {
            self.popup_top -= delta;
            self.popup_layout();
            self.repaint();
            return;
        }
        let id = self.hit(x, y);
        if let Some(widget) = self.control(id) {
            if widget.kind == Kind::List {
                let rows = ((widget.rect.h / list_row_height(id)) as i32).max(1);
                let top = (widget.top - delta).clamp(0, (widget.items.len() as i32 - rows).max(0));
                if let Some(list) = self.control_mut(id) {
                    list.top = top;
                }
                if id == LIBRARY_LIST {
                    self.still_dirty = true;
                    self.job("status", false);
                } else if id == LST_WGT_CATALOG || id == LST_WGT_ACTIVE {
                    self.ensure_wgt_previews();
                }
                self.repaint();
                return;
            }
        }
        let right = self.scene.right.contains(x, y);
        if !right && !self.scene.center.contains(x, y) {
            return;
        }
        let step = raw * 48 / WHEEL_DELTA as i32;
        let step = if step == 0 && raw != 0 {
            if raw > 0 {
                12
            } else {
                -12
            }
        } else {
            step
        };
        if right {
            self.right_scroll[self.page as usize] -= step;
        } else {
            self.center_scroll[self.page as usize] -= step;
        }
        self.scroll_panes();
    }

    fn focus_visible(&mut self) {
        let Some(widget) = self.control(self.focused).cloned() else {
            return;
        };
        if widget.pane == Pane::Shell {
            return;
        }
        let viewport = self.viewport(widget.pane);
        let scroll = if widget.pane == Pane::Center {
            &mut self.center_scroll[self.page as usize]
        } else {
            &mut self.right_scroll[self.page as usize]
        };
        if widget.rect.y < *scroll as f32 {
            *scroll = widget.rect.y as i32 - 8;
        } else if widget.rect.bottom() > *scroll as f32 + viewport.h {
            *scroll = (widget.rect.bottom() - viewport.h) as i32 + 8;
        }
        self.scroll_panes();
    }

    fn position_blocked_text(&self) -> Option<String> {
        if text(&self.last_status, "blocker", "") == "wallpaper-position" {
            return Some(text(&self.last_status, "blocker_text", ""));
        }
        if let Some(rows) = self.last_status.get("outputs").and_then(Json::as_array) {
            for row in rows {
                if text(row, "blocker", "") == "wallpaper-position" {
                    return Some(text(row, "blocker_text", ""));
                }
            }
        }
        None
    }

    fn open_external(&mut self, url: &str) {
        if !build::safe_link(url) {
            self.selection_error = "Official HTTPS link is not configured".into();
            return;
        }
        let operation = to_wide("open");
        let file = to_wide(url);
        let result = unsafe {
            ShellExecuteW(
                Some(self.window),
                PCWSTR(operation.as_ptr()),
                PCWSTR(file.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        if result.0 as isize <= 32 {
            self.selection_error = "Open default browser".into();
        }
    }

    fn current_modifiers(&self) -> (bool, bool, bool, bool) {
        unsafe {
            let ctrl = GetKeyState(VK_CONTROL.0 as i32) < 0
                || GetKeyState(VK_LCONTROL.0 as i32) < 0
                || GetKeyState(VK_RCONTROL.0 as i32) < 0;
            let alt = GetKeyState(VK_MENU.0 as i32) < 0
                || GetKeyState(VK_LMENU.0 as i32) < 0
                || GetKeyState(VK_RMENU.0 as i32) < 0;
            let shift = GetKeyState(VK_SHIFT.0 as i32) < 0
                || GetKeyState(VK_LSHIFT.0 as i32) < 0
                || GetKeyState(VK_RSHIFT.0 as i32) < 0;
            let win = GetKeyState(VK_LWIN.0 as i32) < 0 || GetKeyState(VK_RWIN.0 as i32) < 0;
            (ctrl, alt, shift, win)
        }
    }

    fn stop_top_bar_hotkey_recording(&mut self, notify_runtime: bool) {
        if !self.recording_top_bar_hotkey {
            return;
        }
        self.recording_top_bar_hotkey = false;
        self.set_controls();
        self.repaint();
        if notify_runtime {
            self.job("top-bar-capture-off", false);
        }
    }

    fn handle_top_bar_record_key(&mut self, vk: u32) {
        if vk == VK_ESCAPE.0 as u32 {
            self.stop_top_bar_hotkey_recording(true);
            return;
        }
        let is_modifier_only = [
            VK_SHIFT.0,
            VK_LSHIFT.0,
            VK_RSHIFT.0,
            VK_CONTROL.0,
            VK_LCONTROL.0,
            VK_RCONTROL.0,
            VK_MENU.0,
            VK_LMENU.0,
            VK_RMENU.0,
            VK_LWIN.0,
            VK_RWIN.0,
        ]
        .iter()
        .any(|&m| u32::from(m) == vk);
        if is_modifier_only {
            self.set(
                LBL_TOPBAR_POS_HINT,
                "Hold Ctrl/Alt/Shift/Win + press a key (Esc cancels)",
            );
            return;
        }
        let (ctrl, alt, shift, win) = self.current_modifiers();
        if !(ctrl || alt || shift || win) {
            self.set(
                LBL_TOPBAR_POS_HINT,
                "Add Ctrl, Alt, Shift, or Win to avoid hijacking typing",
            );
            self.repaint();
            return;
        }
        if let Some(binding) = hotkey_from_vk(ctrl, alt, shift, win, vk) {
            if let Some(parsed) = parse_hotkey_binding(&binding.canonical()) {
                self.recording_top_bar_hotkey = false;
                self.top_bar.hotkey = parsed.canonical();
                self.save_top_bar();
                self.set_controls();
                self.enabled();
                self.repaint();
                self.job("top-bar-config", false);
                return;
            }
        }
        self.set(LBL_TOPBAR_POS_HINT, "Unsupported key combination (Esc cancels)");
        self.repaint();
    }

    fn product_action(&mut self, id: i32, _notification: u32) -> bool {
        if (FIT_FILL..=FIT_STRETCH).contains(&id) || id == FIT_CENTER {
            self.fit = match id {
                FIT_FILL => "fill",
                FIT_FIT => "fit",
                FIT_STRETCH => "stretch",
                _ => "center",
            }
            .into();
            self.save();
            if self.running {
                self.job("fit", false);
            }
            self.repaint();
            return true;
        }
        if (FPS_CAP_NATIVE..=FPS_CAP_120).contains(&id) {
            self.settings.fps_cap = match id {
                FPS_CAP_30 => 30,
                FPS_CAP_60 => 60,
                FPS_CAP_120 => 120,
                _ => 0,
            };
            self.save();
            if self.running {
                self.job("settings", false);
            }
            self.repaint();
            return true;
        }
        if (TRANSITION_OFF..=TRANSITION_1000).contains(&id) {
            self.settings.behavior.transition_ms = match id {
                TRANSITION_OFF => 0,
                TRANSITION_300 => 300,
                TRANSITION_1000 => 1000,
                _ => 500,
            };
            self.save();
            if self.running {
                self.job("settings", false);
            }
            self.repaint();
            return true;
        }
        if id == AUDIO_MUTE || id == AUDIO_AUTO_OTHER || id == AUDIO_AUTO_FS {
            match id {
                AUDIO_MUTE => self.settings.audio.muted = !self.settings.audio.muted,
                AUDIO_AUTO_OTHER => {
                    self.settings.audio.auto_mute_other_audio =
                        !self.settings.audio.auto_mute_other_audio;
                }
                _ => {
                    self.settings.audio.auto_mute_fullscreen =
                        !self.settings.audio.auto_mute_fullscreen;
                }
            }
            self.set_controls();
            self.save();
            self.enabled();
            if self.running {
                self.job("live", false);
            }
            return true;
        }
        if (FILTER_ALL..=FILTER_PINNED).contains(&id) {
            self.library_filter = id - FILTER_ALL;
            self.refresh_library();
            self.repaint();
            return true;
        }
        if id == UPDATE_BUTTON {
            if self.available_update.is_some() {
                self.popup = 0;
                self.update_modal_open = true;
                self.update_modal_hover = 0;
                self.update_modal_pressed = 0;
            }
            return true;
        }
        if id == BTN_FOOTER_AUTO_OPT {
            self.toggle_auto_optimize();
            return true;
        }
        if (BTN_DESKTOP_THEME_BASE..BTN_DESKTOP_THEME_BASE + DESKTOP_THEMES.len() as i32)
            .contains(&id)
        {
            let idx = (id - BTN_DESKTOP_THEME_BASE) as usize;
            if let Some(&(theme_id, _)) = DESKTOP_THEMES.get(idx) {
                if apply_desktop_theme(
                    theme_id,
                    &mut self.taskbar,
                    &mut self.start_menu,
                    &mut self.shell_panels,
                    &mut self.explorer,
                    &mut self.top_bar,
                ) {
                    self.save_taskbar();
                    self.save_start_menu();
                    self.save_shell_panels();
                    self.save_explorer();
                    self.save_top_bar();
                    self.set_controls();
                    self.enabled();
                    self.repaint_now();
                    self.job("taskbar-config", false);
                    self.job("start-menu-config", false);
                    self.job("shell-panels-config", false);
                    self.job("explorer-config", false);
                    self.job("top-bar-config", false);
                }
            }
            return true;
        }
        if id == CHK_TB_ENABLED {
            self.taskbar.enabled = !self.taskbar.enabled;
            self.taskbar.tint_rgb = 0;
            self.taskbar.use_accent_color = false;
            self.taskbar.start_menu_style = "same".into();
            self.save_taskbar();
            self.set_controls();
            self.enabled();
            self.job(
                if self.taskbar.enabled {
                    "taskbar-config"
                } else {
                    "taskbar-restore"
                },
                false,
            );
            return true;
        }
        if id == BTN_TB_RESTORE {
            self.taskbar = TaskbarSettings {
                enabled: false,
                ..TaskbarSettings::default()
            };
            self.save_taskbar();
            self.set_controls();
            self.enabled();
            self.job("taskbar-restore", false);
            return true;
        }
        if let Some(idx) = tb_style_index(id) {
            if let Some(&(style_id, _)) = UI_TASKBAR_STYLES.get(idx) {
                self.taskbar.style = style_id.into();
                self.taskbar.opacity = 0;
                self.taskbar.corner_radius = 0;
                self.taskbar.tint_rgb = 0;
                self.taskbar.use_accent_color = false;
                self.taskbar.start_menu_style = "same".into();
                self.save_taskbar();
                self.set_controls();
                self.enabled();
                self.job("taskbar-config", false);
            }
            return true;
        }
        if matches!(
            id,
            CHK_TB_FLOATING
                | CHK_TB_HIDE_BORDER
                | CHK_TB_MAXIMIZED
                | CHK_TB_ADAPTIVE_FROST
                | CHK_TB_COMPACT
                | CHK_TB_TRAY_MENUS
        ) {
            self.taskbar.tint_rgb = 0;
            self.taskbar.use_accent_color = false;
            self.taskbar.start_menu_style = "same".into();
            match id {
                CHK_TB_FLOATING => self.taskbar.floating = !self.taskbar.floating,
                CHK_TB_HIDE_BORDER => self.taskbar.hide_border = !self.taskbar.hide_border,
                CHK_TB_MAXIMIZED => {
                    self.taskbar.maximized_style = if self.taskbar.maximized_style == "same" {
                        "opaque".into()
                    } else {
                        "same".into()
                    };
                }
                CHK_TB_ADAPTIVE_FROST => {
                    self.taskbar.adaptive_frost = !self.taskbar.adaptive_frost;
                }
                CHK_TB_COMPACT => {
                    self.taskbar.compact_height = !self.taskbar.compact_height;
                }
                CHK_TB_TRAY_MENUS => {
                    self.taskbar.style_tray_menus = !self.taskbar.style_tray_menus;
                }
                _ => {}
            }
            self.save_taskbar();
            self.set_controls();
            self.enabled();
            self.job("taskbar-config", false);
            return true;
        }
        if id == BTN_ADD_WEB_URL {
            self.web_url_input.clear();
            if let Some(clip) = clipboard_text(self.window) {
                let cleaned = clean_pasted_text(&clip, 1024).trim().to_string();
                if parse_web_source(&cleaned).is_ok() {
                    self.web_url_input = cleaned;
                }
            }
            self.web_url_hover = 0;
            self.web_url_pressed = 0;
            self.web_url_modal_open = true;
            self.trigger_web_modal_preview();
            self.repaint();
            return true;
        }
        if id == BTN_TOPBAR_SUBTAB_STYLE || id == BTN_TOPBAR_SUBTAB_BEHAVIOR {
            if self.recording_top_bar_hotkey {
                self.stop_top_bar_hotkey_recording(true);
            }
            self.desktop_tab = if id == BTN_TOPBAR_SUBTAB_BEHAVIOR {
                DESKTOP_TAB_TOP_BAR_BEHAVIOR
            } else {
                DESKTOP_TAB_TOP_BAR
            };
            self.place();
            self.set_controls();
            self.repaint();
            return true;
        }
        if (BTN_TOPBAR_TRIGGER_BASE..BTN_TOPBAR_TRIGGER_BASE + TOP_BAR_TRIGGERS.len() as i32)
            .contains(&id)
        {
            if let Some(&(tr, _)) = TOP_BAR_TRIGGERS.get((id - BTN_TOPBAR_TRIGGER_BASE) as usize) {
                self.top_bar.trigger_mode = tr.into();
                self.save_top_bar();
                self.set_controls();
                self.enabled();
                self.job("top-bar-config", false);
            }
            return true;
        }
        if id == BTN_TOPBAR_HOTKEY {
            if self.recording_top_bar_hotkey {
                self.stop_top_bar_hotkey_recording(true);
            } else {
                self.recording_top_bar_hotkey = true;
                self.set_controls();
                self.repaint();
                self.job("top-bar-capture-on", false);
            }
            return true;
        }
        if id == BTN_TOPBAR_HOTKEY_CLEAR {
            self.recording_top_bar_hotkey = false;
            self.top_bar.hotkey.clear();
            self.save_top_bar();
            self.set_controls();
            self.enabled();
            self.job("top-bar-config", false);
            return true;
        }
        if (BTN_TOPBAR_POS_BASE..BTN_TOPBAR_POS_BASE + TOP_BAR_POSITIONS.len() as i32)
            .contains(&id)
        {
            if let Some(&(pos, _)) = TOP_BAR_POSITIONS.get((id - BTN_TOPBAR_POS_BASE) as usize) {
                self.top_bar.position = pos.into();
                self.save_top_bar();
                self.set_controls();
                self.enabled();
                self.job("top-bar-config", false);
            }
            return true;
        }
        if (BTN_TOPBAR_MOVEPOS_BASE..BTN_TOPBAR_MOVEPOS_BASE + TOP_BAR_POSITIONS.len() as i32)
            .contains(&id)
        {
            if let Some(&(pos, _)) = TOP_BAR_POSITIONS.get((id - BTN_TOPBAR_MOVEPOS_BASE) as usize)
            {
                self.top_bar.reposition_position = pos.into();
                self.save_top_bar();
                self.set_controls();
                self.enabled();
                self.job("top-bar-config", false);
            }
            return true;
        }
        if id == CHK_TOPBAR_ENABLED {
            self.top_bar.enabled = !self.top_bar.enabled;
            self.save_top_bar();
            self.set_controls();
            self.enabled();
            self.job(
                if self.top_bar.enabled {
                    "top-bar-config"
                } else {
                    "top-bar-restore"
                },
                false,
            );
            return true;
        }
        if id == BTN_TOPBAR_RESTORE {
            self.top_bar = TopBarSettings {
                enabled: false,
                ..TopBarSettings::default()
            };
            self.save_top_bar();
            self.set_controls();
            self.enabled();
            self.job("top-bar-restore", false);
            return true;
        }
        if let Some(idx) = TOPBAR_MODE_IDS.iter().position(|&mid| mid == id) {
            if let Some(&(m, _)) = TOP_BAR_MODES.get(idx) {
                self.top_bar.mode = m.into();
                self.save_top_bar();
                self.set_controls();
                self.enabled();
                self.job("top-bar-config", false);
            }
            return true;
        }
        if let Some(idx) = TOPBAR_SURFACE_IDS.iter().position(|&sid| sid == id) {
            if let Some(&(s, _)) = TOP_BAR_SURFACES.get(idx) {
                self.top_bar.surface = s.into();
                self.save_top_bar();
                self.set_controls();
                self.enabled();
                self.job("top-bar-config", false);
            }
            return true;
        }
        if id == BTN_TOPBAR_GLOW_CUSTOM {
            if let Some(rgb) = self.choose_custom_glow_color() {
                self.top_bar.glow_theme = "custom".into();
                self.top_bar.glow_rgb = rgb;
                self.save_top_bar();
                self.set_controls();
                self.enabled();
                self.job("top-bar-config", false);
            }
            return true;
        }
        if (BTN_TOPBAR_SCALE_BASE..BTN_TOPBAR_SCALE_BASE + TOP_BAR_SCALES.len() as i32)
            .contains(&id)
        {
            if let Some(&sc) = TOP_BAR_SCALES.get((id - BTN_TOPBAR_SCALE_BASE) as usize) {
                self.top_bar.scale_pct = sc;
                self.save_top_bar();
                self.set_controls();
                self.enabled();
                self.job("top-bar-config", false);
            }
            return true;
        }
        if id == BTN_TOPBAR_GLOW_BASE {
            self.top_bar.glow_theme = "auto".into();
            self.save_top_bar();
            self.set_controls();
            self.enabled();
            self.job("top-bar-config", false);
            return true;
        }
        if matches!(
            id,
            CHK_TOPBAR_MEDIA
                | CHK_TOPBAR_MEDIA_PLAYING
                | CHK_TOPBAR_BRIGHTNESS
                | CHK_TOPBAR_VOLUME
                | CHK_TOPBAR_CLOCK
                | CHK_TOPBAR_CLOCK_24H
                | CHK_TOPBAR_FOCUS
                | CHK_TOPBAR_BATTERY
                | CHK_TOPBAR_NOTIFS
                | CHK_TOPBAR_QUICK
                | CHK_TOPBAR_SHELF
                | CHK_TOPBAR_MINIMAL
                | CHK_TOPBAR_ALL_MONS
                | CHK_TOPBAR_HIDE_FS
        ) {
            match id {
                CHK_TOPBAR_MEDIA => self.top_bar.show_media = !self.top_bar.show_media,
                CHK_TOPBAR_MEDIA_PLAYING => {
                    self.top_bar.media_only_when_playing = !self.top_bar.media_only_when_playing;
                }
                CHK_TOPBAR_BRIGHTNESS => {
                    self.top_bar.show_brightness = !self.top_bar.show_brightness;
                }
                CHK_TOPBAR_VOLUME => self.top_bar.show_volume = !self.top_bar.show_volume,
                CHK_TOPBAR_CLOCK => self.top_bar.show_clock = !self.top_bar.show_clock,
                CHK_TOPBAR_CLOCK_24H => self.top_bar.clock_24h = !self.top_bar.clock_24h,
                CHK_TOPBAR_FOCUS => {
                    self.top_bar.show_focus = !self.top_bar.show_focus;
                }
                CHK_TOPBAR_BATTERY => self.top_bar.show_battery = !self.top_bar.show_battery,
                CHK_TOPBAR_NOTIFS => {
                    self.top_bar.show_notifications = !self.top_bar.show_notifications;
                }
                CHK_TOPBAR_QUICK => {
                    self.top_bar.show_quick_actions = !self.top_bar.show_quick_actions;
                }
                CHK_TOPBAR_SHELF => self.top_bar.show_shelf = !self.top_bar.show_shelf,
                CHK_TOPBAR_MINIMAL => self.top_bar.minimal_notch = !self.top_bar.minimal_notch,
                CHK_TOPBAR_ALL_MONS => self.top_bar.all_monitors = !self.top_bar.all_monitors,
                CHK_TOPBAR_HIDE_FS => {
                    self.top_bar.hide_in_fullscreen = !self.top_bar.hide_in_fullscreen;
                }
                _ => {}
            }
            self.save_top_bar();
            self.set_controls();
            self.enabled();
            self.job("top-bar-config", false);
            return true;
        }
        if id == CHK_SM_ENABLED {
            self.start_menu.enabled = !self.start_menu.enabled;
            self.save_start_menu();
            self.set_controls();
            self.enabled();
            self.job(
                if self.start_menu.enabled {
                    "start-menu-config"
                } else {
                    "start-menu-restore"
                },
                false,
            );
            return true;
        }
        if id == BTN_SM_RESTORE {
            self.start_menu = StartMenuSettings {
                enabled: false,
                ..StartMenuSettings::default()
            };
            self.save_start_menu();
            self.set_controls();
            self.enabled();
            self.job("start-menu-restore", false);
            return true;
        }
        if let Some(idx) = sm_style_index(id) {
            if let Some(&(style_id, _)) = START_MENU_THEMES.get(idx) {
                self.start_menu.style = style_id.into();
                self.start_menu.opacity = 0;
                self.save_start_menu();
                self.set_controls();
                self.enabled();
                self.job("start-menu-config", false);
            }
            return true;
        }
        if id == BTN_SM_MINIMAL_PRESET {
            self.start_menu.size = "compact".into();
            self.start_menu.hide_recommended = true;
            self.start_menu.hide_all_apps = true;
            self.start_menu.hide_search = false;
            self.start_menu.hide_footer = false;
            self.save_start_menu();
            self.set_controls();
            self.enabled();
            self.job("start-menu-config", false);
            return true;
        }
        if (BTN_SM_SIZE_BASE..BTN_SM_SIZE_BASE + START_MENU_SIZES.len() as i32).contains(&id) {
            let idx = (id - BTN_SM_SIZE_BASE) as usize;
            if let Some(&(size_id, _)) = START_MENU_SIZES.get(idx) {
                self.start_menu.size = size_id.into();
                self.save_start_menu();
                self.set_controls();
                self.enabled();
                self.job("start-menu-config", false);
            }
            return true;
        }
        if matches!(
            id,
            CHK_SM_HIDE_REC
                | CHK_SM_HIDE_ALL
                | CHK_SM_HIDE_SEARCH
                | CHK_SM_HIDE_FOOTER
                | CHK_SM_PINNED_CARDS
                | CHK_SM_HIDE_HEADERS
        ) {
            match id {
                CHK_SM_HIDE_REC => {
                    self.start_menu.hide_recommended = !self.start_menu.hide_recommended;
                }
                CHK_SM_HIDE_ALL => {
                    self.start_menu.hide_all_apps = !self.start_menu.hide_all_apps;
                }
                CHK_SM_HIDE_SEARCH => {
                    self.start_menu.hide_search = !self.start_menu.hide_search;
                }
                CHK_SM_HIDE_FOOTER => {
                    self.start_menu.hide_footer = !self.start_menu.hide_footer;
                }
                CHK_SM_PINNED_CARDS => {
                    self.start_menu.pinned_cards = !self.start_menu.pinned_cards;
                }
                CHK_SM_HIDE_HEADERS => {
                    self.start_menu.hide_headers = !self.start_menu.hide_headers;
                }
                _ => {}
            }
            self.save_start_menu();
            self.set_controls();
            self.enabled();
            self.job("start-menu-config", false);
            return true;
        }
        if id == CHK_PNL_ENABLED {
            self.shell_panels.enabled = !self.shell_panels.enabled;
            self.save_shell_panels();
            self.set_controls();
            self.enabled();
            self.job(
                if self.shell_panels.enabled {
                    "shell-panels-config"
                } else {
                    "shell-panels-restore"
                },
                false,
            );
            return true;
        }
        if id == BTN_PNL_RESTORE {
            self.shell_panels = ShellPanelsSettings {
                enabled: false,
                ..ShellPanelsSettings::default()
            };
            self.save_shell_panels();
            self.set_controls();
            self.enabled();
            self.job("shell-panels-restore", false);
            return true;
        }
        if (BTN_PNL_STYLE_BASE..BTN_PNL_STYLE_BASE + SHELL_PANEL_THEMES.len() as i32)
            .contains(&id)
        {
            let idx = (id - BTN_PNL_STYLE_BASE) as usize;
            if let Some(&(s, _)) = SHELL_PANEL_THEMES.get(idx) {
                self.shell_panels.style = s.into();
                self.save_shell_panels();
                self.set_controls();
                self.enabled();
                self.job("shell-panels-config", false);
            }
            return true;
        }
        if (BTN_PNL_TILE_BASE..BTN_PNL_TILE_BASE + SHELL_PANEL_TILE_SHAPES.len() as i32)
            .contains(&id)
        {
            let idx = (id - BTN_PNL_TILE_BASE) as usize;
            if let Some(&(s, _)) = SHELL_PANEL_TILE_SHAPES.get(idx) {
                self.shell_panels.tile_shape = s.into();
                self.save_shell_panels();
                self.set_controls();
                self.enabled();
                self.job("shell-panels-config", false);
            }
            return true;
        }
        if matches!(
            id,
            CHK_PNL_NOTIFS
                | CHK_PNL_CC
                | CHK_PNL_TOASTS
                | CHK_PNL_HIDE_FOCUS
                | CHK_PNL_HIDE_SCROLL
                | CHK_PNL_HIDE_PIPS
        ) {
            match id {
                CHK_PNL_NOTIFS => {
                    self.shell_panels.style_notifications = !self.shell_panels.style_notifications;
                }
                CHK_PNL_CC => {
                    self.shell_panels.style_control_center =
                        !self.shell_panels.style_control_center;
                }
                CHK_PNL_TOASTS => {
                    self.shell_panels.style_toasts = !self.shell_panels.style_toasts;
                }
                CHK_PNL_HIDE_FOCUS => {
                    self.shell_panels.hide_focus_section = !self.shell_panels.hide_focus_section;
                }
                CHK_PNL_HIDE_SCROLL => {
                    self.shell_panels.hide_scrollbars = !self.shell_panels.hide_scrollbars;
                }
                CHK_PNL_HIDE_PIPS => {
                    self.shell_panels.hide_pipspager = !self.shell_panels.hide_pipspager;
                }
                _ => {}
            }
            self.save_shell_panels();
            self.set_controls();
            self.enabled();
            self.job("shell-panels-config", false);
            return true;
        }
        if id == CHK_EXP_ENABLED {
            self.explorer.enabled = !self.explorer.enabled;
            self.save_explorer();
            self.set_controls();
            self.enabled();
            self.job(
                if self.explorer.enabled {
                    "explorer-config"
                } else {
                    "explorer-restore"
                },
                false,
            );
            return true;
        }
        if id == BTN_EXP_RESTORE {
            self.explorer = ExplorerSettings {
                enabled: false,
                ..ExplorerSettings::default()
            };
            self.save_explorer();
            self.set_controls();
            self.enabled();
            self.job("explorer-restore", false);
            return true;
        }
        if (BTN_EXP_DRIVE_BASE..BTN_EXP_DRIVE_BASE + EXPLORER_DRIVE_SHAPES.len() as i32)
            .contains(&id)
        {
            let idx = (id - BTN_EXP_DRIVE_BASE) as usize;
            if let Some(&(s, _)) = EXPLORER_DRIVE_SHAPES.get(idx) {
                self.explorer.drive_shape = s.into();
                self.save_explorer();
                self.set_controls();
                self.enabled();
                self.job("explorer-config", false);
            }
            return true;
        }
        if (BTN_EXP_ICON_BASE..BTN_EXP_ICON_BASE + EXPLORER_ICON_STYLES.len() as i32).contains(&id)
        {
            let idx = (id - BTN_EXP_ICON_BASE) as usize;
            if let Some(&(s, _)) = EXPLORER_ICON_STYLES.get(idx) {
                self.explorer.icon_style = s.into();
                self.save_explorer();
                self.set_controls();
                self.enabled();
                self.job("explorer-config", false);
            }
            return true;
        }
        if matches!(id, CHK_EXP_SCROLL | CHK_EXP_DIVIDERS | CHK_EXP_COMPACT_TABS) {
            match id {
                CHK_EXP_SCROLL => {
                    self.explorer.clean_scrollbars = !self.explorer.clean_scrollbars;
                }
                CHK_EXP_DIVIDERS => {
                    self.explorer.hide_command_dividers = !self.explorer.hide_command_dividers;
                }
                CHK_EXP_COMPACT_TABS => {
                    self.explorer.compact_tabs = !self.explorer.compact_tabs;
                }
                _ => {}
            }
            self.save_explorer();
            self.set_controls();
            self.enabled();
            self.job("explorer-config", false);
            return true;
        }
        if id == CHK_WGT_ENABLED {
            self.widgets.enabled = !self.widgets.enabled;
            self.save_widgets();
            self.set_controls();
            self.enabled();
            self.job("widgets-config", false);
            return true;
        }
        if id == BTN_WGT_LOCK_ALL {
            self.widgets.global_locked = !self.widgets.global_locked;
            self.save_widgets();
            self.set_controls();
            self.enabled();
            if self.widgets.any_active() {
                self.job("widgets-config", false);
            }
            return true;
        }
        if id == BTN_WGT_CAT_ALL {
            self.wgt_category_filter = -1;
            self.wgt_inspect_catalog = true;
            if let Some(w) = self.control_mut(LST_WGT_CATALOG) {
                w.selected = 0;
                w.top = 0;
            }
            self.set_controls();
            self.enabled();
            return true;
        }
        if let Some(idx) = wgt_cat_index(id) {
            self.wgt_category_filter = if self.wgt_category_filter == idx { -1 } else { idx };
            self.wgt_inspect_catalog = true;
            if let Some(w) = self.control_mut(LST_WGT_CATALOG) {
                w.selected = 0;
                w.top = 0;
            }
            self.set_controls();
            self.enabled();
            return true;
        }
        if id == BTN_WGT_ADD {
            self.add_selected_catalog_widget();
            return true;
        }
        if id == BTN_WGT_CONFIGURE {
            if self.selected_widget_index().is_some() {
                self.wgt_configuring = !self.wgt_configuring;
                self.wgt_inspect_catalog = false;
                self.place();
                self.set_controls();
                self.enabled();
                self.repaint_now();
            }
            return true;
        }
        if id == BTN_WGT_TOGGLE_VIS {
            if let Some(idx) = self.selected_widget_index() {
                self.wgt_inspect_catalog = false;
                self.widgets.widgets[idx].enabled = !self.widgets.widgets[idx].enabled;
                self.save_widgets();
                self.set_controls();
                self.enabled();
                self.job("widgets-config", false);
            }
            return true;
        }
        if id == BTN_WGT_REMOVE {
            if let Some(idx) = self.selected_widget_index() {
                self.widgets.widgets.remove(idx);
                self.wgt_loaded_uid.clear();
                let next_sel = if self.widgets.widgets.is_empty() {
                    -1
                } else {
                    idx.min(self.widgets.widgets.len() - 1) as i32
                };
                if let Some(w) = self.control_mut(LST_WGT_ACTIVE) {
                    w.selected = next_sel;
                }
                if self.widgets.widgets.is_empty() || self.wgt_configuring {
                    if self.widgets.widgets.is_empty() {
                        self.wgt_configuring = false;
                    }
                    self.place();
                }
                self.save_widgets();
                self.set_controls();
                self.enabled();
                self.job("widgets-config", false);
            }
            return true;
        }
        if id == BTN_WGT_CLEAR_ALL {
            self.widgets.widgets.clear();
            self.widgets.enabled = false;
            self.wgt_configuring = false;
            self.wgt_loaded_uid.clear();
            if let Some(w) = self.control_mut(LST_WGT_ACTIVE) {
                w.selected = -1;
                w.top = 0;
            }
            self.place();
            self.save_widgets();
            self.set_controls();
            self.enabled();
            self.job("widgets-config", false);
            return true;
        }
        if id == CHK_WGT_LOCK_ONE {
            if let Some(idx) = self.selected_widget_index() {
                self.widgets.widgets[idx].locked = !self.widgets.widgets[idx].locked;
                self.save_widgets();
                self.set_controls();
                self.enabled();
                if self.widgets.any_active() {
                    self.job("widgets-config", false);
                }
            }
            return true;
        }
        if id == CHK_WGT_AUTO_SNAP {
            if let Some(idx) = self.selected_widget_index() {
                self.widgets.widgets[idx].auto_snap = !self.widgets.widgets[idx].auto_snap;
                self.save_widgets();
                self.set_controls();
                self.enabled();
                if self.widgets.any_active() {
                    self.job("widgets-config", false);
                }
            }
            return true;
        }
        if id == BTN_WGT_SNAP_CENTER {
            if let Some(idx) = self.selected_widget_index() {
                self.wgt_inspect_catalog = false;
                let (wl, wt, ww, wh) = self.primary_work_area_dip();
                let (sw, sh) = self.widgets.widgets[idx].scaled_size();
                let (nx, ny) = snap_position("center", i32::from(sw), i32::from(sh), wl, wt, ww, wh);
                self.widgets.widgets[idx].x = nx;
                self.widgets.widgets[idx].y = ny;
                self.save_widgets();
                self.set_controls();
                self.enabled();
                if self.widgets.any_active() {
                    self.job("widgets-config", false);
                }
            }
            return true;
        }
        if (BTN_WGT_SURF_BASE..BTN_WGT_SURF_BASE + WGT_UI_SURFACES.len() as i32).contains(&id) {
            let sidx = (id - BTN_WGT_SURF_BASE) as usize;
            if let Some(&(surface_id, _)) = WGT_UI_SURFACES.get(sidx) {
                if let Some(idx) = self.selected_widget_index() {
                    if !is_borderless_clock_widget(&self.widgets.widgets[idx].kind) {
                        self.wgt_inspect_catalog = false;
                        let w = &mut self.widgets.widgets[idx];
                        w.surface = surface_id.into();
                        if surface_id == "clear" && w.opacity_pct == 85 {
                            w.opacity_pct = 0;
                        } else if matches!(surface_id, "glass" | "nothing") && w.opacity_pct == 0 {
                            w.opacity_pct = 85;
                        } else if surface_id == "auto" {
                            if let Some(entry) = find_catalog(&w.kind) {
                                w.opacity_pct = if entry.default_surface == "clear" { 0 } else { 85 };
                            }
                        }
                        self.save_widgets();
                        self.set_controls();
                        self.enabled();
                        if self.widgets.any_active() {
                            self.job("widgets-config", false);
                        }
                    }
                }
            }
            return true;
        }
        if matches!(
            id,
            BTN_WGT_COLOR_ALL | BTN_WGT_COLOR_DAY | BTN_WGT_COLOR_DATE | BTN_WGT_COLOR_TIME
        ) {
            if let Some(idx) = self.selected_widget_index() {
                let w = &self.widgets.widgets[idx];
                let seed = match id {
                    BTN_WGT_COLOR_DAY => w.day_rgb.or(w.color_rgb),
                    BTN_WGT_COLOR_DATE => w.date_rgb.or(w.color_rgb),
                    BTN_WGT_COLOR_TIME => w.time_rgb.or(w.color_rgb),
                    _ => w.color_rgb,
                }
                .unwrap_or(0xF5F5F7);
                if let Some(rgb) = self.pick_custom_color(seed) {
                    let w = &mut self.widgets.widgets[idx];
                    match id {
                        BTN_WGT_COLOR_DAY => w.day_rgb = Some(rgb),
                        BTN_WGT_COLOR_DATE => w.date_rgb = Some(rgb),
                        BTN_WGT_COLOR_TIME => w.time_rgb = Some(rgb),
                        _ => w.color_rgb = Some(rgb),
                    }
                    self.wgt_inspect_catalog = false;
                    self.save_widgets();
                    self.set_controls();
                    self.enabled();
                    if self.widgets.any_active() {
                        self.job("widgets-config", false);
                    }
                }
            }
            return true;
        }
        if id == BTN_WGT_COLOR_RESET {
            if let Some(idx) = self.selected_widget_index() {
                let w = &mut self.widgets.widgets[idx];
                w.color_rgb = None;
                w.day_rgb = None;
                w.date_rgb = None;
                w.time_rgb = None;
                self.wgt_inspect_catalog = false;
                self.save_widgets();
                self.set_controls();
                self.enabled();
                if self.widgets.any_active() {
                    self.job("widgets-config", false);
                }
            }
            return true;
        }
        if id == BTN_WGT_PARAM_SAVE {
            self.edit_commit(EDT_WGT_PARAM);
            return true;
        }
        if id == BTN_WGT_PARAM_BROWSE {
            if let Some(idx) = self.selected_widget_index() {
                self.wgt_inspect_catalog = false;
                let kind = self.widgets.widgets[idx].kind.clone();
                if krack_core::widgets::is_clock_format_widget(&kind) {
                    if let Some(w) = self.widgets.widgets.get_mut(idx) {
                        let next_12h = !krack_core::widgets::parse_is_12h_param(&w.param);
                        w.param = if next_12h { "12h" } else { "24h" }.into();
                        self.wgt_loaded_uid.clear();
                        self.save_widgets();
                        self.set_controls();
                        self.enabled();
                        if self.widgets.any_active() {
                            self.job("widgets-config", false);
                        }
                    }
                }
            }
            return true;
        }
        if id == BTN_WGT_PARAM_RESET {
            if let Some(idx) = self.selected_widget_index() {
                self.wgt_inspect_catalog = false;
                let default_param = find_catalog(&self.widgets.widgets[idx].kind)
                    .map(|e| e.default_param)
                    .unwrap_or("");
                self.widgets.widgets[idx].param = default_param.into();
                self.wgt_loaded_uid.clear();
                self.save_widgets();
                self.set_controls();
                self.enabled();
                if self.widgets.any_active() {
                    self.job("widgets-config", false);
                }
            }
            return true;
        }
        if id == BTN_WGT_SAVE_PRESET || id == BTN_WGT_LINK_PRESET {
            let preset_name = if !self.path.is_empty() {
                paths::file_name(&self.path)
            } else {
                "Default".into()
            };
            let store_path = self.directory.join("widget-presets.json");
            let mut store = fileio::read_json(&store_path, fileio::MESSAGE_LIMIT)
                .ok()
                .and_then(|v| WidgetPresetStore::parse(&v).ok())
                .unwrap_or_default();
            if id == BTN_WGT_SAVE_PRESET {
                store.save_preset(&preset_name, self.widgets.widgets.clone());
                let _ = fileio::write_json(&store_path, &store.json());
                if let Some(idx) = self.library.find(&self.path) {
                    self.library.entries[idx].set("widget_preset", preset_name.clone());
                    let _ = self.library.save();
                }
                self.set(
                    LBL_WGT_STATUS,
                    &format!("Saved & linked preset '{preset_name}'"),
                );
            } else if let Some(idx) = self.library.find(&self.path) {
                let current_link = text(&self.library.entries[idx], "widget_preset", "");
                if current_link.is_empty() {
                    if store.find(&preset_name).is_none() && !self.widgets.widgets.is_empty() {
                        store.save_preset(&preset_name, self.widgets.widgets.clone());
                        let _ = fileio::write_json(&store_path, &store.json());
                    }
                    self.library.entries[idx].set("widget_preset", preset_name.clone());
                    self.set(LBL_WGT_STATUS, &format!("Linked preset '{preset_name}'"));
                } else {
                    self.library.entries[idx].set("widget_preset", "");
                    self.set(LBL_WGT_STATUS, "Unlinked wallpaper widget preset");
                }
                let _ = self.library.save();
            }
            self.repaint();
            return true;
        }
        if id == AUTO_OPTIMIZE_TOGGLE {
            self.toggle_auto_optimize();
            return true;
        }
        if id == CHK_REPLACE_UNCOMPRESSED {
            self.replace_uncompressed_on_optimize = !self.replace_uncompressed_on_optimize;
            self.save();
            self.set_controls();
            self.repaint();
            return true;
        }
        if id == BTN_REMOVE_DUPLICATES {
            let prev_path = self.path.clone();
            let redirect = self
                .library
                .entries
                .iter()
                .find(|e| text(e, "original_path", "") == prev_path && !text(e, "path", "").is_empty())
                .map(|e| text(e, "path", ""));
            let removed = deduplicate_optimized_entries(&mut self.library.entries);
            if removed > 0 {
                if let Some(new_p) = redirect {
                    self.path = new_p;
                    self.save();
                }
                let _ = self.library.save();
                self.refresh_library();
                self.set(
                    STATUS_DETAIL,
                    &format!(
                        "Removed {removed} uncompressed duplicate{} from Library (original files on disk untouched)",
                        if removed == 1 { "" } else { "s" }
                    ),
                );
            } else {
                self.set(STATUS_DETAIL, "No uncompressed duplicate entries found in Library");
            }
            self.enabled();
            self.repaint();
            return true;
        }
        if id == HOTKEYS_TOGGLE {
            self.settings.behavior.hotkeys = !self.settings.behavior.hotkeys;
            self.set_controls();
            self.save();
            if self.running {
                self.job("settings", false);
            }
            self.repaint();
            return true;
        }
        if id == PAUSE_APPS_SAVE {
            self.commit_pause_apps();
            return true;
        }
        if id == PAUSE_APPS_CYCLE {
            const PRESETS: [&str; 4] = [
                "",
                "obs64.exe, blender.exe, premiere.exe",
                "obs64.exe, blender.exe, premiere.exe, davinciresolve.exe, afterfx.exe",
                "code.exe, devenv.exe, obs64.exe",
            ];
            let current = format_pause_apps_csv(&self.settings.behavior.pause_apps);
            let idx = PRESETS
                .iter()
                .position(|&p| p.eq_ignore_ascii_case(&current))
                .map(|i| (i + 1) % PRESETS.len())
                .unwrap_or(1);
            self.settings.behavior.pause_apps = parse_pause_apps_csv(PRESETS[idx]);
            let next_csv = format_pause_apps_csv(&self.settings.behavior.pause_apps);
            if let Some(widget) = self.control_mut(PAUSE_APPS_EDIT) {
                widget.text = next_csv;
                widget.select_all = false;
            }
            self.set_controls();
            self.save();
            if self.running {
                self.job("settings", false);
            }
            self.repaint();
            return true;
        }
        if id == SET_DAY_WALLPAPER || id == SET_NIGHT_WALLPAPER {
            if self.path.is_empty() || !Path::new(&self.path).is_file() {
                self.selection_error = "Select a wallpaper from the library first.".into();
                self.repaint();
                return true;
            }
            let mut poster = text(&self.preview, "poster", "");
            if poster.is_empty() {
                poster = self
                    .selected_library()
                    .map(|idx| text(&self.library.entries[idx], "poster", ""))
                    .unwrap_or_default();
            }
            if poster.is_empty() && krack_core::config::infer_media_kind(&self.path) != "video" {
                poster = self.path.clone();
            }
            if id == SET_DAY_WALLPAPER {
                self.settings.behavior.day_path = self.path.clone();
                self.settings.behavior.day_poster = poster;
            } else {
                self.settings.behavior.night_path = self.path.clone();
                self.settings.behavior.night_poster = poster;
            }
            self.set_controls();
            self.enabled();
            self.save();
            if self.running {
                self.job("settings", false);
            }
            self.repaint();
            return true;
        }
        if id == CLEAR_DAY_WALLPAPER || id == CLEAR_NIGHT_WALLPAPER {
            if id == CLEAR_DAY_WALLPAPER {
                self.settings.behavior.day_path.clear();
                self.settings.behavior.day_poster.clear();
            } else {
                self.settings.behavior.night_path.clear();
                self.settings.behavior.night_poster.clear();
            }
            self.set_controls();
            self.enabled();
            self.save();
            if self.running {
                self.job("settings", false);
            }
            self.repaint();
            return true;
        }
        if id == REFRESH_STATUS {
            self.job("status", true);
            return true;
        }
        if id == STARTUP_BUTTON {
            let target = !self.startup_enabled;
            self.pending_startup_target = Some(target);
            self.job("startup-toggle", false);
            return true;
        }
        if id == FAVORITE_BUTTON || id == PIN_BUTTON {
            if let Some(index) = self.selected_library() {
                let key = if id == FAVORITE_BUTTON {
                    "favorite"
                } else {
                    "pinned"
                };
                let value = flag(&self.library.entries[index], key);
                self.library.entries[index].set(key, !value);
                let _ = self.library.save();
                self.refresh_library();
            }
            return true;
        }
        if id == LIBRARY_UP || id == LIBRARY_DOWN {
            if let Some(index) = self.selected_library() {
                let target = index as i32 + if id == LIBRARY_UP { -1 } else { 1 };
                if target >= 0 && (target as usize) < self.library.entries.len() {
                    self.library.entries.swap(index, target as usize);
                    if let Some(widget) = self.control_mut(SORT_COMBO) {
                        widget.selected = 0;
                    }
                    let _ = self.library.save();
                    self.refresh_library();
                    self.sync_library_autorotate_playlist();
                }
            }
            return true;
        }
        if id == BTN_LIB_SHUFFLE {
            self.lib_rotate_shuffle = !self.lib_rotate_shuffle;
            self.sync_library_autorotate_playlist();
            self.set_controls();
            if self.running && self.lib_rotate_seconds > 0 {
                self.job("playlist", false);
            }
            self.repaint();
            return true;
        }
        if id == BTN_LIB_NEXT {
            self.sync_library_autorotate_playlist();
            if self.running && self.lib_rotate_seconds > 0 {
                self.job("next", false);
            } else if !self.library_view.is_empty() {
                let cur_view = self
                    .selected_library()
                    .and_then(|lib_idx| self.library_view.iter().position(|&v| v == lib_idx))
                    .unwrap_or(self.library_view.len().saturating_sub(1));
                let next_view = (cur_view + 1) % self.library_view.len();
                let next_lib = self.library_view[next_view];
                self.select_library(next_lib, true);
            }
            return true;
        }
        let optimizer = self.optimizer_state();
        if id == CANCEL_CONVERSION {
            if optimizer.cancel {
                self.cancel.store(true, Ordering::Relaxed);
                self.set(OPTIMIZATION_INFO, "Cancelling offline conversion…");
            }
            return true;
        }
        if id == RELINK_SOURCE {
            if optimizer.relink && optimizer.original >= 0 {
                let index = optimizer.original as usize;
                self.relinking = text(&self.library.entries[index], "path", "");
                self.relink_selection = self.path.clone();
                self.choose();
            }
            return true;
        }
        if id == PLAY_ORIGINAL || id == PLAY_PREPARED {
            let target = if id == PLAY_ORIGINAL {
                optimizer.play_original.then_some(optimizer.original)
            } else {
                optimizer.play_prepared.then_some(optimizer.prepared)
            };
            if let Some(target) = target.filter(|index| *index >= 0) {
                // Remember the choice with the wallpaper so every later Apply honors it.
                if let Ok(original) = usize::try_from(optimizer.original) {
                    self.library.entries[original].set(KEEP_ORIGINAL, id == PLAY_ORIGINAL);
                    let _ = self.library.save();
                }
                self.select_library(target as usize, true);
            }
            return true;
        }
        if id == REMOVE_PREPARED {
            if !optimizer.remove || optimizer.original < 0 {
                return true;
            }
            let index = optimizer.original as usize;
            let original = text(&self.library.entries[index], "path", "");
            let copy = text(&self.library.entries[index], "prepared_path", "");
            let prepared_root = std::fs::canonicalize(self.directory.join("Prepared")).ok();
            let target = std::fs::canonicalize(&copy).ok();
            if let (Some(prepared), Some(target)) = (prepared_root, target) {
                if target.parent() == Some(prepared.as_path()) {
                    if let Err(error) = std::fs::remove_file(&target) {
                        self.set(
                            OPTIMIZATION_INFO,
                            &format!("Prepared copy could not be removed: {error}"),
                        );
                        return true;
                    }
                    if let Some(entry) = self.library.find(&copy) {
                        self.library.remove(entry);
                    }
                    let restored = unlink_prepared_copy(&mut self.library.entries, &original);
                    let _ = self.library.save();
                    self.refresh_library();
                    if self.path == copy {
                        if let Some(index) = restored {
                            self.select_library(index, false);
                        }
                    }
                    self.set(
                        OPTIMIZATION_INFO,
                        "Prepared copy removed. Original file and library entry retained.",
                    );
                }
            }
            return true;
        }
        if id == OPTIMIZE_BUTTON {
            if optimizer.analyze {
                let original = text(&self.preview, "original_path", "");
                if !original.is_empty() {
                    if let Some(index) = self.library.find(&original) {
                        self.select_library(index, false);
                    }
                }
                self.job("analyze", false);
            }
            return true;
        }
        if id == CONVERT_BUTTON {
            if optimizer.convert {
                self.job("convert", false);
            }
            return true;
        }
        false
    }

    fn add_selected_catalog_widget(&mut self) {
        if self.widgets.widgets.len() >= MAX_WIDGETS {
            return;
        }
        let cat_sel = self
            .control(LST_WGT_CATALOG)
            .map(|w| w.selected)
            .unwrap_or(-1);
        if cat_sel < 0 {
            return;
        }
        let Some(ei) = self.wgt_catalog_view.get(cat_sel as usize).copied() else {
            return;
        };
        let Some(entry) = WIDGET_CATALOG.get(ei) else {
            return;
        };
        let uid = self.widgets.next_uid(entry.slug);
        let (wl, wt, ww, wh) = self.primary_work_area_dip();
        let (sx, sy) = self.widgets.suggest_position(
            i32::from(entry.default_w),
            i32::from(entry.default_h),
            ww,
            wh,
        );
        let inst = WidgetInstance::from_catalog(entry, uid, wl + sx, wt + sy);
        self.widgets.widgets.push(inst);
        self.widgets.enabled = true;
        self.wgt_loaded_uid.clear();
        self.wgt_inspect_catalog = false;
        let next_sel = self.widgets.widgets.len() as i32 - 1;
        if let Some(w) = self.control_mut(LST_WGT_ACTIVE) {
            w.selected = next_sel;
        }
        self.save_widgets();
        self.set_controls();
        self.enabled();
        self.job("widgets-config", false);
    }

    fn ensure_shell_preview_icons(&mut self) {
        if self.shell_preview_loaded {
            return;
        }
        self.shell_preview_loaded = true;
        let old = std::mem::take(&mut self.shell_preview_icons);
        for (_, opt) in old {
            if let Some(still) = opt {
                self.canvas.remove_image(still.id);
            }
        }
        let sys = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let browser = krack_win::shell_icons::default_browser_exe();
        let terminal = krack_win::shell_icons::terminal_exe_path();
        let self_exe = std::env::current_exe()
            .ok()
            .map(|p| p.to_string_lossy().to_string());
        let candidates: [(&str, Option<String>); 8] = [
            ("Files", Some(format!(r"{sys}\explorer.exe"))),
            ("Browser", browser),
            ("Terminal", (!terminal.is_empty()).then_some(terminal)),
            (
                "Settings",
                Some(format!(r"{sys}\ImmersiveControlPanel\SystemSettings.exe")),
            ),
            ("Notepad", Some(format!(r"{sys}\System32\notepad.exe"))),
            ("KRACK", self_exe),
            ("TaskMgr", Some(format!(r"{sys}\System32\Taskmgr.exe"))),
            ("Calc", Some(format!(r"{sys}\System32\calc.exe"))),
        ];
        let mut out: Vec<(String, Option<Arc<Still>>)> = Vec::with_capacity(candidates.len());
        for (label, target) in candidates {
            let icon = target
                .as_deref()
                .and_then(krack_win::shell_icons::extract_shell_icon)
                .map(Arc::new);
            out.push((label.to_string(), icon));
        }
        self.shell_preview_icons = out;
    }

    fn trigger_web_modal_preview(&mut self) {
        let Ok(src) = parse_web_source(&self.web_url_input) else {
            self.web_modal_preview_gen = self.web_modal_preview_gen.wrapping_add(1);
            self.web_modal_preview_key.clear();
            self.web_modal_preview_loading = false;
            self.web_modal_preview_still = None;
            self.web_modal_preview_title.clear();
            self.web_modal_preview_poster.clear();
            return;
        };
        if self.web_modal_preview_key == src.raw_url
            && (self.web_modal_preview_loading || self.web_modal_preview_still.is_some())
        {
            return;
        }
        self.web_modal_preview_gen = self.web_modal_preview_gen.wrapping_add(1);
        let gen = self.web_modal_preview_gen;
        let key = src.raw_url.clone();
        self.web_modal_preview_key = key.clone();
        self.web_modal_preview_loading = true;
        self.web_modal_preview_still = None;
        self.web_modal_preview_title = src.title.clone();
        self.web_modal_preview_poster.clear();
        let rx = self.web_modal_preview_rx.clone();
        let hwnd_raw = self.window.0 as isize;
        let lib_dir = self.library.directory.clone();
        std::thread::spawn(move || {
            let _com = JobApartment::new();
            let cache_png = lib_dir.join(format!("{}.png", guid_string()));
            let (title, poster, still) = match media_jobs::make_web_preview(&key, &cache_png) {
                Ok(meta) => {
                    let t = text(&meta, "name", "");
                    let p = text(&meta, "poster", "");
                    let s = if !p.is_empty() {
                        imaging::read_still(Path::new(&p), 640, 360).ok().map(Arc::new)
                    } else {
                        None
                    };
                    (t, p, s)
                }
                Err(_) => (String::new(), String::new(), None),
            };
            if let Ok(mut guard) = rx.lock() {
                *guard = Some((gen, key, title, poster, still));
            }
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(hwnd_raw as *mut _)),
                    WEB_MODAL_PREVIEW_MSG,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
    }

    fn submit_web_url_modal(&mut self, apply_now: bool) {
        let Ok(src) = parse_web_source(&self.web_url_input) else {
            return;
        };
        let mut entry = Json::object();
        let reused_preview = self.web_modal_preview_key == src.raw_url
            && !self.web_modal_preview_poster.is_empty()
            && Path::new(&self.web_modal_preview_poster).is_file();
        let title = if reused_preview && !self.web_modal_preview_title.is_empty() {
            self.web_modal_preview_title.clone()
        } else {
            src.title.clone()
        };
        entry
            .set("path", src.raw_url.clone())
            .set("name", title)
            .set("kind", "web");
        if reused_preview {
            entry
                .set("poster", self.web_modal_preview_poster.clone())
                .set("width", 1920.0)
                .set("height", 1080.0)
                .set("fps", 60.0)
                .set("codec", if src.is_youtube { "YouTube" } else { "Web" })
                .set("compatibility", "WebView2")
                .set("preview_available", true)
                .set("revision", "web-v1")
                .set("compatibility_version", 7);
        }
        if let Err(err) = self.library.upsert(entry) {
            self.selection_error = err.to_string();
            self.web_url_modal_open = false;
            self.repaint();
            return;
        }
        let _ = self.library.save();
        self.web_url_modal_open = false;
        self.web_url_hover = 0;
        self.web_url_pressed = 0;
        self.selection_error.clear();
        self.refresh_library();
        if let Some(idx) = self.library.find(&src.raw_url) {
            self.select_library(idx, apply_now);
        }
        self.set_controls();
        self.enabled();
        self.repaint();
    }

    fn choose_local_html_for_modal(&mut self) {
        let mut buffer = vec![0u16; 32768];
        let filter: Vec<u16> = "HTML wallpapers (*.html;*.htm)\0*.html;*.htm\0All files\0*.*\0\0"
            .encode_utf16()
            .collect();
        let title = to_wide("Choose a local HTML wallpaper");
        let default_ext = to_wide("html");
        let mut dialog = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.window,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            lpstrFile: windows::core::PWSTR(buffer.as_mut_ptr()),
            nMaxFile: buffer.len() as u32,
            lpstrTitle: PCWSTR(title.as_ptr()),
            lpstrDefExt: PCWSTR(default_ext.as_ptr()),
            Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_EXPLORER,
            ..Default::default()
        };
        if unsafe { GetOpenFileNameW(&mut dialog) }.as_bool() {
            let end = buffer.iter().position(|u| *u == 0).unwrap_or(0);
            let path = String::from_utf16_lossy(&buffer[..end]);
            if !path.is_empty() {
                self.web_url_input = path;
                self.trigger_web_modal_preview();
                self.repaint();
            }
        }
    }

    fn save_playlists(&mut self) {
        let mut array = Json::array();
        for playlist in &self.playlists {
            array.push(playlist.json());
        }
        let _ = fileio::write_json(&self.directory.join("playlists.json"), &array);
    }

    fn choose(&mut self) {
        let mut buffer = vec![0u16; 32768];
        let filter: Vec<u16> =
            "Media files (Video, GIF, Image)\0*.mp4;*.m4v;*.mov;*.wmv;*.avi;*.mkv;*.webm;*.gif;*.png;*.jpg;*.jpeg;*.bmp;*.webp\0Video files\0*.mp4;*.m4v;*.mov;*.wmv;*.avi;*.mkv;*.webm\0GIF & Images\0*.gif;*.png;*.jpg;*.jpeg;*.bmp;*.webp\0All files\0*.*\0\0"
                .encode_utf16()
                .collect();
        let title = to_wide(if self.relinking.is_empty() {
            "Choose a local wallpaper media file"
        } else {
            "Relink the missing wallpaper"
        });
        let default_ext = to_wide("mp4");
        let mut dialog = OPENFILENAMEW {
            lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.window,
            lpstrFilter: PCWSTR(filter.as_ptr()),
            lpstrFile: windows::core::PWSTR(buffer.as_mut_ptr()),
            nMaxFile: buffer.len() as u32,
            lpstrTitle: PCWSTR(title.as_ptr()),
            lpstrDefExt: PCWSTR(default_ext.as_ptr()),
            Flags: OFN_ALLOWMULTISELECT | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_EXPLORER,
            ..Default::default()
        };
        let accepted = unsafe { GetOpenFileNameW(&mut dialog) }.as_bool();
        if !accepted {
            self.relinking.clear();
            self.relink_selection.clear();
            return;
        }
        let first_end = buffer.iter().position(|unit| *unit == 0).unwrap_or(0);
        let first = String::from_utf16_lossy(&buffer[..first_end]);
        let mut paths = Vec::new();
        let rest = &buffer[first_end + 1..];
        if rest.first().copied().unwrap_or(0) != 0 {
            let mut start = 0;
            for (index, unit) in rest.iter().enumerate() {
                if *unit == 0 {
                    if index == start {
                        break;
                    }
                    let name = String::from_utf16_lossy(&rest[start..index]);
                    paths.push(Path::new(&first).join(name).to_string_lossy().to_string());
                    start = index + 1;
                }
            }
        } else {
            paths.push(first);
        }
        if paths.is_empty() {
            return;
        }
        let additions = paths
            .iter()
            .filter(|path| self.library.find(path).is_none())
            .count();
        if self.relinking.is_empty() && self.library.entries.len() + additions > LIMIT {
            self.selection_error =
                "Library limit is 64 items; remove items before adding more".into();
            return;
        }
        self.import_queue = paths;
        let first = self.import_queue.remove(0);
        self.path = first.clone();
        let cached = self.library.find(&first);
        if let Some(index) = cached {
            if self.library.fresh(&self.library.entries[index])
                && number(&self.library.entries[index], "compatibility_version") == 7.0
                && self.relinking.is_empty()
            {
                self.select_library(index, false);
                return;
            }
        }
        self.preview = Json::Null;
        if self.relinking.is_empty() {
            self.save();
        }
        self.job("preview", false);
    }

    fn handle_drop_files(&mut self, hdrop: HDROP) {
        if self.setup_modal_open {
            unsafe {
                DragFinish(hdrop);
            }
            return;
        }
        let supported_media = |candidate: &Path| {
            let ext = candidate
                .extension()
                .and_then(|value| value.to_str())
                .map(|value| value.to_ascii_lowercase())
                .unwrap_or_default();
            matches!(
                ext.as_str(),
                "mp4"
                    | "m4v"
                    | "mov"
                    | "wmv"
                    | "avi"
                    | "mkv"
                    | "webm"
                    | "gif"
                    | "png"
                    | "jpg"
                    | "jpeg"
                    | "bmp"
                    | "webp"
                    | "tif"
                    | "tiff"
            )
        };
        let count = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
        let mut paths = Vec::new();
        for index in 0..count {
            let len = unsafe { DragQueryFileW(hdrop, index, None) };
            if len == 0 {
                continue;
            }
            let mut buffer = vec![0u16; len as usize + 1];
            let copied = unsafe { DragQueryFileW(hdrop, index, Some(&mut buffer)) };
            if copied == 0 {
                continue;
            }
            let raw = String::from_utf16_lossy(&buffer[..copied as usize]);
            let candidate = Path::new(&raw);
            if candidate.is_dir() {
                if let Ok(entries) = std::fs::read_dir(candidate) {
                    for entry in entries.flatten().take(LIMIT) {
                        let child = entry.path();
                        if child.is_file() && supported_media(&child) {
                            paths.push(child.to_string_lossy().to_string());
                            if paths.len() >= LIMIT {
                                break;
                            }
                        }
                    }
                }
                continue;
            }
            if candidate.is_file() && supported_media(candidate) {
                paths.push(raw);
                if paths.len() >= LIMIT {
                    break;
                }
            }
        }
        unsafe {
            DragFinish(hdrop);
        }
        if paths.is_empty() {
            self.selection_error =
                "Drop a supported video (.mp4, .mkv, .webm), GIF, or image file.".into();
            self.repaint();
            return;
        }
        let additions = paths
            .iter()
            .filter(|path| self.library.find(path).is_none())
            .count();
        if self.library.entries.len() + additions > LIMIT {
            self.selection_error =
                "Library limit is 64 items; remove items before adding more".into();
            self.repaint();
            return;
        }
        self.import_queue = paths;
        let first = self.import_queue.remove(0);
        self.path = first.clone();
        if let Some(index) = self.library.find(&first) {
            if self.library.fresh(&self.library.entries[index])
                && number(&self.library.entries[index], "compatibility_version") == 7.0
            {
                self.select_library(index, false);
                return;
            }
        }
        self.preview = Json::Null;
        self.save();
        self.job("preview", false);
    }

    fn flush_desktop_debounce(&mut self) {
        if !self.window.0.is_null() {
            unsafe {
                let _ = KillTimer(Some(self.window), TIMER_DESKTOP_DEBOUNCE);
            }
        }
        if std::mem::take(&mut self.tb_pending) {
            self.save_taskbar();
            self.job("taskbar-config", false);
        }
        if std::mem::take(&mut self.top_bar_pending) {
            self.save_top_bar();
            self.job("top-bar-config", false);
        }
        if std::mem::take(&mut self.sm_pending) {
            self.save_start_menu();
            self.job("start-menu-config", false);
        }
        if std::mem::take(&mut self.panels_pending) {
            self.save_shell_panels();
            self.job("shell-panels-config", false);
        }
        if std::mem::take(&mut self.explorer_pending) {
            self.save_explorer();
            self.job("explorer-config", false);
        }
        if std::mem::take(&mut self.widgets_pending) {
            self.save_widgets();
            self.job("widgets-config", false);
        }
    }

    fn finish_worker(&mut self, wait: Duration) {
        let Some(worker) = self.worker.take() else {
            return;
        };
        let deadline = Instant::now() + wait;
        while !worker.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        if worker.is_finished() {
            let _ = worker.join();
        }
    }

    fn job(&mut self, action: &str, map: bool) {
        if self.closing {
            return;
        }
        if self.busy {
            if map {
                self.mapping_dirty = true;
            }
            match action {
                "status" => {
                    self.queued_status = true;
                }
                "startup-query" => {}
                "startup-toggle" => {
                    let target = self
                        .pending_startup_target
                        .take()
                        .unwrap_or(!self.startup_enabled);
                    self.queued_startup_target = Some(target);
                    self.enabled();
                }
                "taskbar-config" => {
                    self.queued_taskbar_action = Some("taskbar-config");
                }
                "taskbar-restore" => {
                    self.queued_taskbar_action = Some("taskbar-restore");
                }
                "top-bar-config" => {
                    self.queued_top_bar_action = Some("top-bar-config");
                }
                "top-bar-restore" => {
                    self.queued_top_bar_action = Some("top-bar-restore");
                }
                "top-bar-capture-on" => {
                    self.queued_top_bar_action = Some("top-bar-capture-on");
                }
                "top-bar-capture-off" => {
                    self.queued_top_bar_action = Some("top-bar-capture-off");
                }
                "start-menu-config" => {
                    self.queued_start_menu_action = Some("start-menu-config");
                }
                "start-menu-restore" => {
                    self.queued_start_menu_action = Some("start-menu-restore");
                }
                "shell-panels-config" => {
                    self.queued_shell_panels_action = Some("shell-panels-config");
                }
                "shell-panels-restore" => {
                    self.queued_shell_panels_action = Some("shell-panels-restore");
                }
                "explorer-config" => {
                    self.queued_explorer_action = Some("explorer-config");
                }
                "explorer-restore" => {
                    self.queued_explorer_action = Some("explorer-restore");
                }
                "widgets-config" => {
                    self.queued_widgets_action = Some("widgets-config");
                }
                "widgets-restore" => {
                    self.queued_widgets_action = Some("widgets-restore");
                }
                _ => {
                    let interrupting_preview = matches!(
                        action,
                        "preview" | "apply" | "apply-playlist"
                    ) && matches!(
                        self.active_job.as_str(),
                        "preview" | "preview-still"
                    );
                    if interrupting_preview {
                        self.cancel.store(true, Ordering::Relaxed);
                        self.pending_action = action.to_string();
                    } else if matches!(action, "apply" | "apply-playlist")
                        || action == "settings"
                        || (self.pending_action != "settings"
                            && !matches!(self.pending_action.as_str(), "apply" | "apply-playlist")
                            && (action == "live"
                                || matches!(
                                    self.active_job.as_str(),
                                    "status"
                                        | "startup-query"
                                        | "repair-preview"
                                        | "preview"
                                        | "preview-still"
                                        | "live"
                                        | "taskbar-config"
                                        | "taskbar-restore"
                                        | "start-menu-config"
                                        | "start-menu-restore"
                                        | "shell-panels-config"
                                        | "shell-panels-restore"
                                        | "explorer-config"
                                        | "explorer-restore"
                                        | "widgets-config"
                                        | "widgets-restore"
                                )))
                    {
                        self.pending_action = action.to_string();
                    }
                }
            }
            return;
        }
        if action == "status" {
            self.last_ui_refresh_poll = Some(Instant::now());
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        self.busy = true;
        self.active_job = action.into();
        self.enabled();
        let map = map || self.mapping_dirty;
        if map {
            self.mapping_dirty = false;
        }
        if action == "apply" && !self.auto_optimize_wallpapers {
            self.resolve_original_if_prepared();
        }
        let is_already_prepared = !text(&self.preview, "original_path", "").is_empty();
        let auto_optimize = matches!(action, "apply" | "apply-playlist")
            && auto_optimizes_on_apply_with_pref(
                &self.library.entries,
                &self.path,
                &self.settings.behavior.adaptive_mode,
                self.auto_optimize_wallpapers,
            )
            && !is_already_prepared;
        let (existing_prepared_path, existing_prepared_poster) = if auto_optimize {
            let prepared_path = text(&self.preview, "prepared_path", "");
            let prepared_rev = text(&self.preview, "prepared_revision", "");
            if !prepared_path.is_empty() {
                if let Some(idx) = self.library.find(&prepared_path) {
                    let entry = &self.library.entries[idx];
                    let entry_preset = text(entry, "optimizer_preset", "");
                    if self.library.fresh(entry)
                        && (prepared_rev.is_empty()
                            || text(entry, "revision", "") == prepared_rev)
                        && (entry_preset == "efficient"
                            || (entry_preset.is_empty() && number(entry, "fps") <= 30.5))
                    {
                        (prepared_path, text(entry, "poster", ""))
                    } else {
                        (String::new(), String::new())
                    }
                } else {
                    (String::new(), String::new())
                }
            } else {
                (String::new(), String::new())
            }
        } else {
            (String::new(), String::new())
        };
        if !matches!(action, "status" | "startup-query" | "repair-preview") {
            self.selection_error.clear();
            if !matches!(
                action,
                "live"
                    | "taskbar-config"
                    | "taskbar-restore"
                    | "top-bar-config"
                    | "top-bar-restore"
                    | "top-bar-capture-on"
                    | "top-bar-capture-off"
                    | "start-menu-config"
                    | "start-menu-restore"
                    | "shell-panels-config"
                    | "shell-panels-restore"
                    | "explorer-config"
                    | "explorer-restore"
                    | "widgets-config"
                    | "widgets-restore"
            ) {
                let title = if action == "preview" {
                    "Reading video…"
                } else if action == "startup-toggle" {
                    "Updating Windows startup…"
                } else if auto_optimize
                    && media_jobs::media_kind_for_path(Path::new(&self.path)) == "video"
                {
                    "Analyzing & applying wallpaper…"
                } else {
                    "Updating wallpaper…"
                };
                self.set(STATUS_TITLE, title);
                self.set(STATUS_DETAIL, "This should only take a moment.");
            }
        }
        let identity = self.identity.clone();
        let repair_path = if action == "repair-preview" {
            std::mem::take(&mut self.repair_target)
        } else {
            String::new()
        };
        let stills = if matches!(action, "status" | "preview-still") {
            let list = self.pending_stills();
            self.still_dirty = false;
            list
        } else {
            Vec::new()
        };
        let startup_target = if action == "startup-toggle" {
            self.pending_startup_target.take()
        } else {
            None
        };
        let context = JobContext {
            path: self.path.clone(),
            repair_path,
            poster: text(&self.preview, "poster", ""),
            output: self.apply_output(),
            identity: self.apply_identity(),
            fit: self.fit.clone(),
            rotation: self.rotation,
            monitor_mode: self.monitor_mode.clone(),
            settings: self.settings.clone(),
            metadata: self.preview.clone(),
            plan: self.optimization.clone(),
            playlist_id: if self.lib_rotate_seconds > 0 {
                LIB_ROTATE_ID.into()
            } else {
                String::new()
            },
            map,
            preset: self.optimizer_choice.clone(),
            choice: self.fit.clone(),
            fix_fit: std::mem::take(&mut self.fix_fit_pending),
            auto_optimize,
            existing_prepared_path,
            existing_prepared_poster,
            display: self.analysis_display(),
            stills,
            taskbar: self.taskbar.clone(),
            top_bar: self.top_bar.clone(),
            start_menu: self.start_menu.clone(),
            shell_panels: self.shell_panels.clone(),
            explorer: self.explorer.clone(),
            widgets: self.widgets.clone(),
            startup_target,
            cancellation: self.cancel.clone(),
        };
        let serial = {
            self.conversion_serial = self.conversion_serial.wrapping_add(1);
            self.conversion_serial
        };
        self.cancel.store(false, Ordering::Relaxed);
        let result = self.result.clone();
        let window = self.window.0 as isize;
        let directory = self.directory.clone();
        let action_owned = action.to_string();
        let worker = std::thread::spawn(move || {
            let outcome = run_job(
                &action_owned,
                &context,
                &identity,
                &directory,
                window,
                serial,
            );
            *result.lock().unwrap() = Some(outcome);
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(window as *mut core::ffi::c_void)),
                    COMPLETED_MESSAGE,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        });
        self.worker = Some(worker);
    }

    fn apply_output(&self) -> String {
        if self.selected_output == PRIMARY_TARGET {
            PRIMARY_TARGET.to_string()
        } else {
            self.selected_output.clone()
        }
    }

    fn apply_identity(&self) -> String {
        let key = if self.selected_output.is_empty() {
            PRIMARY_TARGET.to_string()
        } else {
            self.selected_output.clone()
        };
        if let Some(mapping) = resolve_target(
            &key,
            self.drafts
                .get(&key)
                .map(|draft| draft.identity.as_str())
                .unwrap_or(""),
            &self.outputs,
            true,
        ) {
            return mapping.stable_identity.clone();
        }
        self.drafts
            .get(&key)
            .map(|draft| draft.identity.clone())
            .unwrap_or_default()
    }

    fn analysis_display(&self) -> Option<OutputMapping> {
        if let Some(mapping) = resolve_target(
            &self.apply_output(),
            &self.apply_identity(),
            &self.outputs,
            true,
        ) {
            return Some(mapping.clone());
        }
        self.outputs
            .iter()
            .find(|mapping| mapping.primary)
            .cloned()
            .or_else(|| {
                if self.outputs.len() == 1 {
                    Some(self.outputs[0].clone())
                } else {
                    None
                }
            })
    }

    fn pending_stills(&self) -> Vec<(String, bool)> {
        let mut paths = Vec::new();
        if !self.still_dirty {
            return paths;
        }
        let main = text(&self.preview, "poster", "");
        if !main.is_empty() && Path::new(&main).is_file() && self.preview_path != main {
            paths.push((main.clone(), true));
        }
        let first = self
            .control(LIBRARY_LIST)
            .map(|widget| widget.top.max(0) as usize)
            .unwrap_or(0);
        for index in first..(first + 16).min(self.library_view.len()) {
            let poster = text(
                &self.library.entries[self.library_view[index]],
                "poster",
                "",
            );
            if poster.is_empty() || poster == main || self.library_bitmaps.contains_key(&poster) {
                continue;
            }
            if !paths.iter().any(|(path, _)| path == &poster) {
                paths.push((poster, false));
            }
        }
        paths
    }

    fn complete(&mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        let Some(result) = self.result.lock().unwrap().take() else {
            self.busy = false;
            self.enabled();
            return;
        };
        self.busy = false;
        self.cancel.store(false, Ordering::Relaxed);
        if result.mapped {
            self.map_outputs(result.outputs.clone());
        }
        if let Some(enabled) = result.startup_enabled {
            self.startup_enabled = enabled;
        }
        if !result.stills.is_empty() {
            let main = text(&self.preview, "poster", "");
            for (path, still) in &result.stills {
                if *path == main && still.width > 320 {
                    // Never pin 1280x720 hero previews inside the compact library_bitmaps cache.
                    self.preview_bitmap = Some(still.clone());
                    self.thumbnail = Some(still.clone());
                    self.preview_path = path.clone();
                } else {
                    self.library_bitmaps.insert(path.clone(), still.clone());
                    if *path == main {
                        self.preview_bitmap = Some(still.clone());
                        self.thumbnail = Some(still.clone());
                        self.preview_path = path.clone();
                    }
                }
            }
            // Bound in-memory 160x90 library thumbnails to 24 entries nearest the scroll window.
            if self.library_bitmaps.len() > 24 {
                let first = self
                    .control(LIBRARY_LIST)
                    .map(|widget| widget.top.max(0) as usize)
                    .unwrap_or(0);
                let mut keep = std::collections::HashSet::new();
                for idx in first.saturating_sub(4)..(first + 20).min(self.library_view.len()) {
                    let poster = text(
                        &self.library.entries[self.library_view[idx]],
                        "poster",
                        "",
                    );
                    if !poster.is_empty() {
                        keep.insert(poster);
                    }
                }
                while self.library_bitmaps.len() > 24 {
                    let victim = self
                        .library_bitmaps
                        .keys()
                        .find(|k| !keep.contains(*k))
                        .cloned()
                        .or_else(|| self.library_bitmaps.keys().next().cloned());
                    if let Some(k) = victim {
                        self.library_bitmaps.remove(&k);
                    } else {
                        break;
                    }
                }
            }
            self.canvas.prune_images(|id| {
                self.thumbnail.as_ref().is_some_and(|still| still.id == id)
                    || self
                        .wgt_preview_still
                        .as_ref()
                        .is_some_and(|still| still.id == id)
                    || self.wgt_thumbs.values().any(|still| still.id == id)
                    || self.library_bitmaps.values().any(|still| still.id == id)
            });
        }
        if !result.error.is_empty() {
            if result.repair_preview.is_object() {
                let poster = text(&result.repair_preview, "poster", "");
                if !poster.is_empty() {
                    let _ = std::fs::remove_file(poster);
                }
            }
            if result.action == "repair-preview" {
                self.enabled();
                self.pump_repair_queue();
                return;
            }
            let message = format_control_error(result.error.clone());
            if result.preview.is_object() {
                let poster = text(&result.preview, "poster", "");
                if !poster.is_empty() {
                    let _ = std::fs::remove_file(poster);
                }
            }
            self.selection_error = message.clone();
            if result.action == "preview" {
                self.preview = Json::Null;
                self.preview_bitmap = None;
                self.thumbnail = None;
            }
            self.set(STATUS_TITLE, "Could not complete this action");
            self.set(STATUS_DETAIL, &message);
            if !self.relinking.is_empty() {
                if !self.relink_selection.is_empty() {
                    self.path = self.relink_selection.clone();
                }
                self.relinking.clear();
                self.relink_selection.clear();
            }
            if result.action == "startup-toggle" {
                self.queued_startup_target = None;
            }
            self.enabled();
            if !self.import_queue.is_empty() {
                self.path = self.import_queue.remove(0);
                self.preview = Json::Null;
                self.save();
                self.job("preview", false);
            } else if !self.dispatch_next_queued_desktop_job() {
                if let Some(target) = self.queued_startup_target.take() {
                    self.pending_startup_target = Some(target);
                    self.job("startup-toggle", false);
                } else if std::mem::take(&mut self.queued_status) {
                    self.job("status", false);
                }
            }
            return;
        }
        if is_desktop_tool_action(&result.action) {
            self.selection_error.clear();
        }
        if matches!(
            result.action.as_str(),
            "analyze" | "apply" | "apply-playlist"
        ) && result.plan.is_object()
        {
            self.optimization = result.plan.clone();
            let description = format_optimization_summary(&self.optimization);
            self.set(OPTIMIZATION_INFO, &description);
        }
        if result.action == "convert" && result.preview.is_object() {
            if let Some(entry) = self.library.find(&self.path) {
                let copy = text(&result.preview, "path", "");
                let revision = text(&result.preview, "revision", "");
                self.library.entries[entry].set("prepared_path", copy);
                self.library.entries[entry].set("prepared_revision", revision);
                self.library.entries[entry].set(KEEP_ORIGINAL, false);
                if self.replace_uncompressed_on_optimize {
                    deduplicate_optimized_entries(&mut self.library.entries);
                }
                let _ = self.library.save();
            }
            self.path = text(&result.preview, "path", "");
            self.save();
        }
        if matches!(result.action.as_str(), "apply" | "apply-playlist") {
            if result.prepared_preview.is_object() {
                let mut item = result.prepared_preview.clone();
                item.remove("error");
                if !result.applied_source_path.is_empty() {
                    if let Some(entry) = self.library.find(&result.applied_source_path) {
                        if flag(&self.library.entries[entry], "favorite") {
                            item.set("favorite", true);
                        }
                        if flag(&self.library.entries[entry], "pinned") {
                            item.set("pinned", true);
                        }
                    }
                }
                let _ = self.library.upsert(item.clone());
                if !result.applied_source_path.is_empty() {
                    if let Some(entry) = self.library.find(&result.applied_source_path) {
                        let rev = text(&result.prepared_preview, "revision", "");
                        self.library.entries[entry]
                            .set("prepared_path", result.applied_path.clone());
                        self.library.entries[entry].set("prepared_revision", rev);
                    }
                }
                if self.replace_uncompressed_on_optimize
                    && deduplicate_optimized_entries(&mut self.library.entries) > 0
                {
                    let _ = self.library.save();
                }
                self.path = result.applied_path.clone();
                self.preview = item;
                self.still_dirty = true;
            } else if !result.applied_path.is_empty() {
                self.path = result.applied_path.clone();
                if let Some(idx) = self.library.find(&result.applied_path) {
                    self.preview = self.library.entries[idx].clone();
                }
                self.still_dirty = true;
            }
        }
        if result.action == "preview" && !self.relinking.is_empty() && result.preview.is_object() {
            let mut replacement = result.preview.clone();
            let missing = self.relinking.clone();
            if self.library.relink(&missing, &mut replacement).is_ok() {
                for playlist in &mut self.playlists {
                    for item in &mut playlist.items {
                        if *item == missing {
                            *item = self.path.clone();
                        }
                    }
                }
                self.save_playlists();
                for draft in self.drafts.values_mut() {
                    if draft.path == missing {
                        draft.path = self.path.clone();
                        draft.poster = text(&replacement, "poster", "");
                    }
                }
            }
            self.relinking.clear();
            self.relink_selection.clear();
            self.save();
        }
        if result.preview.is_object() {
            self.preview = result.preview.clone();
            let mut item = result.preview.clone();
            item.remove("error");
            let _ = self.library.upsert(item);
            self.refresh_library();
            self.sync_library_autorotate_playlist();
            let poster = text(&self.preview, "poster", "");
            if !poster.is_empty() {
                if let Some(still) = self.library_bitmaps.get(&poster).cloned() {
                    self.preview_bitmap = Some(still.clone());
                    self.thumbnail = Some(still);
                    self.preview_path = poster;
                }
            }
            self.load_thumbnail();
        }
        if result.repair_preview.is_object() {
            let mut item = result.repair_preview.clone();
            item.remove("error");
            let repaired_path = text(&item, "path", "");
            let _ = self.library.upsert(item.clone());
            self.refresh_library();
            self.still_dirty = false;
            if repaired_path == self.path && !self.preview.is_object() {
                self.preview = item;
                self.load_thumbnail();
            }
        }
        if !result.reply.is_null() {
            self.display_status(&result.reply);
            self.sync_update_badge();
        }
        if matches!(
            result.action.as_str(),
            "apply" | "playlist" | "next" | "previous" | "apply-playlist"
        ) {
            self.library.refresh_recent();
            self.library.last_used = self.current_asset.clone();
            let _ = self.library.save();
            self.refresh_library();
            self.save();
        }
        self.enabled();
        if (result.action == "apply" || result.action == "settings") && result.error.is_empty() {
            unsafe {
                let _ = SetTimer(Some(self.window), 3, 250, None);
            }
        }
        if result.action == "apply-playlist" {
            self.job("playlist", false);
            return;
        }
        if !self.pending_action.is_empty() {
            let next = std::mem::take(&mut self.pending_action);
            self.job(&next, false);
            return;
        }
        if self.dispatch_next_queued_desktop_job() {
            return;
        }
        if let Some(target) = self.queued_startup_target.take() {
            self.pending_startup_target = Some(target);
            self.job("startup-toggle", false);
            return;
        }
        if std::mem::take(&mut self.queued_status) {
            self.job("status", false);
            return;
        }
        if self.close_requested {
            unsafe {
                let _ = PostMessageW(Some(self.window), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            return;
        }
        if self.mapping_dirty {
            self.job("status", true);
            return;
        }
        if !self.pending_selection.is_empty() {
            let selected = std::mem::take(&mut self.pending_selection);
            let apply_now = std::mem::take(&mut self.pending_selection_apply);
            if let Some(index) = self.library.find(&selected) {
                self.select_library(index, apply_now);
            }
            return;
        }
        if (result.action == "preview" || result.action == "apply") && !self.import_queue.is_empty()
        {
            self.path = self.import_queue.remove(0);
            self.preview = Json::Null;
            self.save();
            self.job("preview", false);
            return;
        }
        if self.still_dirty && !self.busy {
            self.job("preview-still", false);
            return;
        }
        if !self.busy {
            self.pump_repair_queue();
        }
    }

    fn pump_repair_queue(&mut self) {
        if self.busy || self.closing {
            return;
        }
        while let Some(next_path) = self.repair_queue.first().cloned() {
            self.repair_queue.remove(0);
            if !Path::new(&next_path).is_file() {
                continue;
            }
            let needs_repair = self
                .library
                .find(&next_path)
                .is_some_and(|i| !self.library.fresh(&self.library.entries[i]));
            if needs_repair {
                self.repair_target = next_path;
                self.job("repair-preview", false);
                return;
            }
        }
    }

    fn display_status(&mut self, status: &Json) {
        self.last_status = status.clone();
        let mut active = if status.contains("configuration") {
            status
                .get("configuration")
                .map(|value| text(value, "path", ""))
                .unwrap_or_default()
        } else {
            String::new()
        };
        let state = text(status, "state", "not-running");
        if state == "not-running" || state == "stopped" {
            active.clear();
        }
        if !self.selected_output.is_empty() {
            if let Some(outputs) = status.get("outputs").and_then(Json::as_array) {
                let total = outputs.len();
                for row in outputs {
                    if selected_output_row_in(row, &self.selected_output, total) {
                        if let Some(assignment) = row.get("assignment") {
                            active = text(assignment, "path", "");
                        }
                    }
                }
            }
        }
        if self.current_asset != active {
            self.current_asset = active;
            self.library.refresh_recent();
            self.repaint();
        }
        self.running = state != "not-running" && state != "stopped";
        self.paused_now = (number(status, "gates") as u32 & 1) != 0;
        let mut title = if self.running {
            "Starting wallpaper".to_string()
        } else {
            "Stopped · static wallpaper".to_string()
        };
        let mut details = String::new();
        self.playback_active = false;
        let mut selected_status = false;
        if self.running {
            if let Some(outputs) = status.get("outputs").and_then(Json::as_array) {
                let total = outputs.len();
                for row in outputs {
                    let mask = number(row, "gates") as u32;
                    let value = output_status(row, mask, flag(status, "restoring"));
                    let selected = selected_output_row_in(row, &self.selected_output, total);
                    if selected {
                        self.playback_active |= value == "Playing" || value == "Reducing activity";
                        if !selected_status || value != "Playing" {
                            title = value.to_string();
                            selected_status = true;
                        }
                    }
                    if !details.is_empty() {
                        details.push('\n');
                    }
                    details.push_str(&format!("Display · {}", value));
                    if !flag(row, "dynamic") && !text(row, "fallback_reason", "").is_empty() {
                        details.push_str(&format!(" · {}", text(row, "fallback_reason", "")));
                    }
                    if value != "Playing"
                        && value != "Reducing activity"
                        && !text(row, "blocker_text", "").is_empty()
                        && selected
                    {
                        details = text(row, "blocker_text", "");
                    }
                }
            }
            if !selected_status {
                if !text(status, "blocker_text", "").is_empty() {
                    details = text(status, "blocker_text", "");
                } else if !text(status, "error", "").is_empty() {
                    details = text(status, "error", "");
                }
                title = if state == "waiting-desktop" {
                    "Waiting for desktop".into()
                } else if state == "suspended-system" {
                    "Suspended: system".into()
                } else {
                    "Static fallback / display unavailable".into()
                };
                if details.is_empty() {
                    details = "Waiting for an available display and desktop.".into();
                }
            }
        } else {
            let compatibility = text(&self.preview, "compatibility_reason", "");
            details = if compatibility.is_empty() {
                "Select a wallpaper and click Apply.".to_string()
            } else {
                compatibility
            };
        }
        if details == format!("Display · {title}") {
            details = if self.playback_active {
                format!(
                    "{} display{} · {}",
                    self.outputs.len().max(1),
                    if self.outputs.len() <= 1 { "" } else { "s" },
                    self.monitor_mode
                )
            } else if title == "Suspended: display" {
                "Waiting for active display or desktop".into()
            } else {
                self.monitor_mode.clone()
            };
        }
        let last_exit = status
            .get("last_exit")
            .filter(|value| value.get("commit").and_then(Json::as_str) == Some(build::COMMIT));
        if !self.running {
            if let Some(last_exit) = last_exit {
                details = "KRACK stopped after a terminal media failure".to_string();
                let reason = text(last_exit, "reason", "");
                if !reason.is_empty() {
                    details.push_str(": ");
                    details.push_str(&reason);
                }
            }
        }
        if let Some(restore) = status.get("static_restore") {
            if number(restore, "pending") > 0.0 {
                details = "Some displays could not be restored. Reconnect displays and retry Stop."
                    .into();
            } else {
                details =
                    "Previous static wallpaper restored. Changes made in Windows were preserved."
                        .into();
            }
        }
        if !self.selection_error.is_empty() {
            title = "Error".into();
            details = self.selection_error.clone();
        }
        if let Some(tb) = status.get("taskbar") {
            let note = text(tb, "status_note", "");
            let tap = text(tb, "tap_status", "");
            self.taskbar_status_text = if !self.taskbar.enabled {
                "Default Windows taskbar".into()
            } else if !note.is_empty() {
                note
            } else if !tap.is_empty() {
                tap
            } else {
                "Custom taskbar active".into()
            };
        } else {
            self.taskbar_status_text = if self.taskbar.enabled {
                "Custom taskbar active".into()
            } else {
                "Default Windows taskbar".into()
            };
        }
        if let Some(bar_st) = status.get("top_bar") {
            let note = text(bar_st, "status_note", "");
            self.top_bar_status_text = if !self.top_bar.enabled {
                "Dynamic Island off".into()
            } else if !note.is_empty() {
                note
            } else {
                "Dynamic Island active".into()
            };
        } else {
            self.top_bar_status_text = if self.top_bar.enabled {
                "Dynamic Island active".into()
            } else {
                "Dynamic Island off".into()
            };
        }
        if !start_menu_supported() {
            self.start_menu_status_text = WIN10_START_MENU_NOTE.into();
        } else if let Some(sm) = status.get("start_menu") {
            let note = text(sm, "status_note", "");
            let tap = text(sm, "tap_status", "");
            self.start_menu_status_text = if !self.start_menu.enabled {
                "Default Windows Start Menu".into()
            } else if !note.is_empty() {
                note
            } else if !tap.is_empty() {
                tap
            } else {
                "Custom Start Menu active".into()
            };
        } else {
            self.start_menu_status_text = if self.start_menu.enabled {
                "Custom Start Menu active".into()
            } else {
                "Default Windows Start Menu".into()
            };
        }
        if let Some(sp) = status.get("shell_panels") {
            let note = text(sp, "status_note", "");
            self.shell_panels_status_text = if !self.shell_panels.enabled {
                "Default Windows Panels".into()
            } else if !note.is_empty() {
                note
            } else {
                "Custom Panels active".into()
            };
        }
        if let Some(ex) = status.get("explorer") {
            let note = text(ex, "status_note", "");
            self.explorer_status_text = if !self.explorer.enabled {
                "Default Windows File Explorer".into()
            } else if !note.is_empty() {
                note
            } else {
                "Custom Explorer active".into()
            };
        }
        if let Some(wg) = status.get("widgets") {
            let vis = number(wg, "visible_count") as u64;
            let on = flag(wg, "enabled") && self.widgets.any_active();
            self.widgets_status_text = if !on {
                if self.widgets.widgets.is_empty() {
                    "Desktop Widgets off".into()
                } else {
                    format!("Desktop Widgets off · {} saved", self.widgets.widgets.len())
                }
            } else if self.widgets.global_locked {
                format!("{vis} live · All locked in place")
            } else {
                format!("{vis} live · Drag on desktop to move")
            };
        } else {
            self.widgets_status_text = if self.widgets.any_active() {
                format!("{} widgets configured", self.widgets.widgets.len())
            } else {
                "Desktop Widgets off".into()
            };
        }
        if !self.widgets_pending
            && !matches!(
                self.active_job.as_str(),
                "widgets-config" | "widgets-restore"
            )
        {
            let w_path = self.directory.join("widgets.json");
            if w_path.is_file() {
                if let Ok(disk) = fileio::read_json(&w_path, fileio::MESSAGE_LIMIT)
                    .and_then(|v| WidgetsSettings::parse(&v))
                {
                    let mut moved = false;
                    let mut param_changed = false;
                    for cur in &mut self.widgets.widgets {
                        if let Some(dw) = disk.widgets.iter().find(|d| d.uid == cur.uid) {
                            let editing_param =
                                self.focused == EDT_WGT_PARAM && self.wgt_loaded_uid == cur.uid;
                            if cur.x != dw.x
                                || cur.y != dw.y
                                || cur.monitor != dw.monitor
                                || cur.scale_pct != dw.scale_pct
                                || cur.locked != dw.locked
                                || (!editing_param && cur.param != dw.param)
                            {
                                cur.x = dw.x;
                                cur.y = dw.y;
                                cur.monitor = dw.monitor.clone();
                                cur.scale_pct = dw.scale_pct;
                                cur.locked = dw.locked;
                                if !editing_param && cur.param != dw.param {
                                    cur.param = dw.param.clone();
                                    param_changed = true;
                                }
                                moved = true;
                            }
                        }
                    }
                    if param_changed {
                        self.wgt_loaded_uid.clear();
                    }
                    if moved {
                        self.set_controls();
                    }
                }
            }
        }
        let tb_status = self.taskbar_status_text.clone();
        let top_bar_status = self.top_bar_status_text.clone();
        let sm_status = self.start_menu_status_text.clone();
        let pnl_status = self.shell_panels_status_text.clone();
        let exp_status = self.explorer_status_text.clone();
        let wgt_status = self.widgets_status_text.clone();
        self.set(LBL_TB_STATUS, &tb_status);
        self.set(LBL_TOPBAR_STATUS, &top_bar_status);
        self.set(LBL_SM_STATUS, &sm_status);
        self.set(LBL_PNL_STATUS, &pnl_status);
        self.set(LBL_EXP_STATUS, &exp_status);
        self.set(LBL_WGT_STATUS, &wgt_status);
        self.set(STATUS_TITLE, &title);
        self.set(STATUS_DETAIL, &details);
        self.set(
            PAUSE_BUTTON,
            if self.paused_now { "Resume" } else { "Pause" },
        );
        self.enabled();
        self.repaint();
    }

    fn dispatch_next_queued_desktop_job(&mut self) -> bool {
        if let Some(next_tb) = self.queued_taskbar_action.take() {
            self.job(next_tb, false);
            return true;
        }
        if let Some(next_bar) = self.queued_top_bar_action.take() {
            self.job(next_bar, false);
            return true;
        }
        if let Some(next_sm) = self.queued_start_menu_action.take() {
            self.job(next_sm, false);
            return true;
        }
        if let Some(next_pnl) = self.queued_shell_panels_action.take() {
            self.job(next_pnl, false);
            return true;
        }
        if let Some(next_exp) = self.queued_explorer_action.take() {
            self.job(next_exp, false);
            return true;
        }
        if let Some(next_wgt) = self.queued_widgets_action.take() {
            self.job(next_wgt, false);
            return true;
        }
        false
    }
}

fn is_desktop_tool_action(action: &str) -> bool {
    matches!(
        action,
        "taskbar-config"
            | "taskbar-restore"
            | "top-bar-config"
            | "top-bar-restore"
            | "top-bar-capture-on"
            | "top-bar-capture-off"
            | "start-menu-config"
            | "start-menu-restore"
            | "shell-panels-config"
            | "shell-panels-restore"
            | "explorer-config"
            | "explorer-restore"
            | "widgets-config"
            | "widgets-restore"
    )
}

fn load_playlists() -> Result<Vec<Playlist>> {
    let file = paths::data_directory()?.join("playlists.json");
    if !file.is_file() {
        return Ok(Vec::new());
    }
    let value = fileio::read_json(&file, 512 * 1024)?;
    let array = value
        .as_array()
        .ok_or_else(|| Error::new("Playlist limit"))?;
    if array.len() > 16 {
        return Err(Error::new("Playlist limit"));
    }
    let mut lists = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    for item in array {
        let playlist = Playlist::parse(item)?;
        if !ids.insert(playlist.id.clone()) {
            return Err(Error::new("Duplicate playlist ID"));
        }
        lists.push(playlist);
    }
    Ok(lists)
}

fn resolve_analysis_display(context: &JobContext) -> (u32, u32, u64, f64, &str) {
    let display = context.display.as_ref();
    let mut width = display
        .map(|mapping| (mapping.bounds.right - mapping.bounds.left) as u32)
        .unwrap_or(0);
    let mut height = display
        .map(|mapping| (mapping.bounds.bottom - mapping.bounds.top) as u32)
        .unwrap_or(0);
    if width == 0 || height == 0 {
        width = 1920;
        height = 1080;
    }
    let refresh = display
        .filter(|mapping| mapping.refresh_denominator != 0)
        .map(|mapping| f64::from(mapping.refresh_numerator) / f64::from(mapping.refresh_denominator))
        .unwrap_or(60.0);
    let adapter = display.map(|mapping| mapping.adapter).unwrap_or(0);
    let monitor = display.map(|mapping| mapping.monitor.as_str()).unwrap_or("");
    (width, height, adapter, refresh, monitor)
}

fn format_optimization_summary(plan: &Json) -> String {
    let mut description = format!(
        "Original / {}×{} · {:.2} FPS · {:.1} Mbps · {} MiB\nCopy / {}×{} · {:.2} FPS · {:.1} Mbps · ~{} MiB\n{}",
        number(plan, "source_width") as i64,
        number(plan, "source_height") as i64,
        number(plan, "source_fps"),
        number(plan, "source_bitrate") / 1_000_000.0,
        (number(plan, "bytes") / 1_048_576.0) as i64,
        number(plan, "width") as i64,
        number(plan, "height") as i64,
        number(plan, "fps"),
        number(plan, "bitrate") / 1_000_000.0,
        (number(plan, "estimated_bytes") / 1_048_576.0) as i64,
        text(plan, "expected_benefit", "")
    );
    if number(plan, "attached_displays") > 0.0 {
        description += &format!(
            "\nSized for {} × {} at {:.0} Hz, fit '{}'",
            number(plan, "monitor_width") as i64,
            number(plan, "monitor_height") as i64,
            number(plan, "monitor_refresh"),
            text(plan, "monitor_fit", "fill")
        );
    }
    description
}

fn startup_status_after_job<FQuery>(action: &str, mapped: bool, query: FQuery) -> Option<bool>
where
    FQuery: FnOnce() -> bool,
{
    if action == "startup-toggle" || action == "startup-query" || (action == "status" && mapped) {
        Some(query())
    } else {
        None
    }
}

fn apply_startup_toggle<FPath, FConfig>(
    enable: bool,
    resolve_runtime: FPath,
    configure: FConfig,
) -> Result<()>
where
    FPath: FnOnce() -> Result<PathBuf>,
    FConfig: FnOnce(bool, &Path) -> Result<()>,
{
    if enable {
        let runtime = resolve_runtime()?;
        configure(true, &runtime)
    } else {
        configure(false, Path::new(""))
    }
}

fn fnv1a_thumb_hash(poster_path: &str, size: u64, modified: u64) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in poster_path.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    for b in size.to_le_bytes().into_iter().chain(modified.to_le_bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn load_or_cache_library_thumb(directory: &Path, poster_path: &str) -> Option<imaging::Still> {
    let src = Path::new(poster_path);
    if !src.is_file() {
        return None;
    }
    let facts = fileio::file_facts(src).ok()?;
    let thumbs_dir = directory.join("thumbs");
    let thumb_path = thumbs_dir.join(format!(
        "{:016x}.png",
        fnv1a_thumb_hash(poster_path, facts.size, facts.modified)
    ));
    if thumb_path.is_file() {
        if let Ok(still) = imaging::read_still(&thumb_path, 160, 90) {
            return Some(still);
        }
    }
    let still = imaging::read_still(src, 160, 90).ok()?;
    if std::fs::create_dir_all(&thumbs_dir).is_ok() {
        let tmp = thumbs_dir.join(format!(
            "{:016x}.tmp",
            fnv1a_thumb_hash(poster_path, facts.size, facts.modified)
        ));
        if imaging::save_png_from_bgra(&still.pixels, still.width, still.height, &tmp, 160, 90)
            .is_ok()
        {
            let _ = std::fs::remove_file(&thumb_path);
            let _ = std::fs::rename(&tmp, &thumb_path);
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    Some(still)
}

fn run_job(
    action: &str,
    context: &JobContext,
    identity: &krack_win::ipc::Identity,
    directory: &Path,
    window: isize,
    serial: u32,
) -> JobResult {
    let mut result = JobResult {
        action: action.into(),
        error: String::new(),
        preview: Json::Null,
        repair_preview: Json::Null,
        prepared_preview: Json::Null,
        applied_path: String::new(),
        applied_source_path: String::new(),
        reply: Json::Null,
        plan: Json::Null,
        outputs: Vec::new(),
        mapped: false,
        startup_enabled: None,
        stills: Vec::new(),
    };
    let status_value = |identity: &krack_win::ipc::Identity| {
        status(identity).unwrap_or_else(|_| {
            let mut value = Json::object();
            value.set("state", "not-running");
            value
        })
    };
    let outcome = (|| -> Result<()> {
        let _apartment = JobApartment::new()?;
        if context.map {
            let topology = krack_win::desktop::inspect_topology(false);
            result.outputs = if !topology.outputs.is_empty() {
                topology.outputs
            } else {
                krack_win::mapping::inspect_output_mapping(&topology)
            };
            result.mapped = true;
        }
        match action {
            "status" | "preview-still" => {
                for (path, main) in &context.stills {
                    let loaded = if *main {
                        imaging::read_still(Path::new(path), 1280, 720).ok()
                    } else {
                        load_or_cache_library_thumb(directory, path)
                    };
                    if let Some(still) = loaded {
                        result.stills.push((path.clone(), Arc::new(still)));
                    }
                }
                result.startup_enabled =
                    startup_status_after_job(action, context.map, media_jobs::query_startup_status);
                result.reply = status_value(identity);
            }
            "startup-query" => {
                result.startup_enabled =
                    startup_status_after_job(action, context.map, media_jobs::query_startup_status);
            }
            "startup-toggle" => {
                let enable = context
                    .startup_target
                    .unwrap_or_else(|| !media_jobs::query_startup_status());
                let toggle_res = apply_startup_toggle(enable, runtime_executable, |en, path| {
                    startup_task::configure_startup_task(en, path)
                });
                result.startup_enabled =
                    startup_status_after_job(action, context.map, media_jobs::query_startup_status);
                toggle_res?;
                result.reply = status_value(identity);
            }
            "preview" => {
                let cache = directory.join("Library");
                std::fs::create_dir_all(&cache)
                    .map_err(|error| Error::new(format!("preview cache: {error}")))?;
                let image = cache.join(format!("{}.png", guid_string()));
                let preview = media_jobs::make_preview(Path::new(&context.path), &image)?;
                let still_path = text(&preview, "poster", "");
                if let Ok(still) = imaging::read_still(Path::new(&still_path), 1280, 720) {
                    result.stills.push((still_path.clone(), Arc::new(still)));
                }
                result.preview = preview;
                result.reply = status_value(identity);
            }
            "repair-preview" => {
                let repair_is_web = !context.repair_path.is_empty()
                    && media_jobs::media_kind_for_path(Path::new(&context.repair_path)) == "web";
                let repair_exists = !context.repair_path.is_empty()
                    && (repair_is_web && {
                        let low = context.repair_path.to_ascii_lowercase();
                        low.starts_with("https://") || low.starts_with("http://")
                    } || Path::new(&context.repair_path).is_file());
                if repair_exists {
                    let cache = directory.join("Library");
                    std::fs::create_dir_all(&cache)
                        .map_err(|error| Error::new(format!("preview cache: {error}")))?;
                    let image = cache.join(format!("{}.png", guid_string()));
                    let preview =
                        media_jobs::make_preview(Path::new(&context.repair_path), &image)?;
                    let still_path = text(&preview, "poster", "");
                    if let Some(still) = load_or_cache_library_thumb(directory, &still_path) {
                        result.stills.push((still_path.clone(), Arc::new(still)));
                    }
                    result.repair_preview = preview;
                }
            }
            "apply" | "apply-playlist" => {
                let kind = media_jobs::media_kind_for_path(Path::new(&context.path));
                let metadata = &context.metadata;
                if kind != "web" && metadata.is_object() {
                    let facts = fileio::file_facts(Path::new(&context.path))?;
                    if number(metadata, "bytes") != facts.size as f64
                        || text(metadata, "revision", "") != facts.modified.to_string()
                    {
                        return Err(Error::new("Video changed; choose it again before applying"));
                    }
                }
                let mut target_path = context.path.clone();
                let mut target_poster = context.poster.clone();
                let mut new_prepared_preview: Option<Json> = None;
                let mut reused_prepared = false;
                if kind == "video" && context.auto_optimize {
                    let (mon_w, mon_h, adapter, mon_hz, target_mon) =
                        resolve_analysis_display(context);
                    if let Ok(plan) = media_jobs::optimization_plan(
                        Path::new(&context.path),
                        mon_w,
                        mon_h,
                        "efficient",
                        adapter,
                        mon_hz,
                        &context.fit,
                        target_mon,
                        context.outputs_len(),
                    ) {
                        result.plan = plan.clone();
                        if plan.bool_field("conversion_useful") == Some(true)
                            && plan.bool_field("target_device_supported") == Some(true)
                        {
                            if !context.existing_prepared_path.is_empty()
                                && Path::new(&context.existing_prepared_path).is_file()
                            {
                                target_path = context.existing_prepared_path.clone();
                                if !context.existing_prepared_poster.is_empty() {
                                    target_poster = context.existing_prepared_poster.clone();
                                }
                                reused_prepared = true;
                            } else {
                                let prepared = directory.join("Prepared");
                                if std::fs::create_dir_all(&prepared).is_ok() {
                                    let stem = Path::new(&context.path)
                                        .file_stem()
                                        .map(|value| value.to_string_lossy().to_string())
                                        .unwrap_or_default();
                                    let copy_path =
                                        prepared.join(format!("{stem}-lite-{}.mp4", guid_string()));
                                    let poster_path = prepared.join(format!("{}.png", guid_string()));
                                    let window_value = window;
                                    match media_jobs::optimize_copy_with_lock(
                                        Path::new(&context.path),
                                        &copy_path,
                                        &plan,
                                        |percent| unsafe {
                                            let _ = PostMessageW(
                                                Some(HWND(window_value as *mut core::ffi::c_void)),
                                                PROGRESS_MESSAGE,
                                                WPARAM(serial as usize),
                                                LPARAM(percent as isize),
                                            );
                                        },
                                        &context.cancellation,
                                        false,
                                    ) {
                                        Ok(_) => {
                                            if let Ok(mut preview) =
                                                media_jobs::make_preview(&copy_path, &poster_path)
                                            {
                                                preview.set("original_path", context.path.clone());
                                                preview.set("optimizer_preset", "efficient");
                                                target_path =
                                                    copy_path.to_string_lossy().to_string();
                                                target_poster =
                                                    poster_path.to_string_lossy().to_string();
                                                new_prepared_preview = Some(preview);
                                            } else {
                                                let _ = std::fs::remove_file(&copy_path);
                                                let _ = std::fs::remove_file(&poster_path);
                                            }
                                        }
                                        Err(_) => {
                                            let _ = std::fs::remove_file(&copy_path);
                                            if context.cancellation.load(Ordering::Relaxed) {
                                                return Err(Error::new("Cancelled"));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let (cli_flag, ipc_verb) = match kind {
                    "gif" => ("--set-gif", "set-gif"),
                    "image" => ("--set-image", "set-image"),
                    "web" => ("--set-web", "set-web"),
                    _ => ("--set-video", "set-video"),
                };
                let current = status_value(identity);
                let apply_outcome: Result<()> = if text(&current, "state", "not-running")
                    == "not-running"
                {
                    let engine = runtime_executable()?;
                    let settings_file = directory.join("launch-settings.json");
                    fileio::write_json(&settings_file, &context.settings.json())?;
                    let mut command = std::process::Command::new(&engine);
                    command
                        .arg(cli_flag)
                        .arg(&target_path)
                        .arg("--fit")
                        .arg(&context.fit)
                        .arg("--monitor-mode")
                        .arg(&context.monitor_mode);
                    if kind != "image" && !target_poster.is_empty() && Path::new(&target_poster).is_file() {
                        command.arg("--poster").arg(&target_poster);
                    }
                    if !context.output.is_empty() {
                        command.arg("--output").arg(&context.output);
                    }
                    if !context.identity.is_empty() {
                        command.arg("--identity").arg(&context.identity);
                    }
                    if context.fix_fit {
                        command.arg("--fix-fit");
                    }
                    command.arg("--settings-file").arg(&settings_file);
                    use std::os::windows::process::CommandExt;
                    command
                        .creation_flags(0x08000000)
                        .spawn()
                        .map_err(|error| {
                            Error::new(format!("Launch KRACK runtime: {error}"))
                        })?;
                    for _ in 0..400 {
                        std::thread::sleep(Duration::from_millis(10));
                        let current = status_value(identity);
                        if text(&current, "state", "not-running") != "not-running" {
                            break;
                        }
                    }
                    let current = status_value(identity);
                    if text(&current, "product", "") != "KRACK" {
                        return Err(Error::new("Packaged runtime did not become ready"));
                    }
                    for _ in 0..200 {
                        let polled = status_value(identity);
                        if text(&polled, "state", "not-running") != "video-starting" {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    result.reply = status_value(identity);
                    Ok(())
                } else {
                    if context.fix_fit {
                        let mut fix = Command::default();
                        fix.verb = "fix-fit".into();
                        let reply = send_command(identity, &fix)?;
                        if reply.bool_field("ok") == Some(false) {
                            return Err(Error::new(text(
                                &reply,
                                "error",
                                "Wallpaper fit change failed",
                            )));
                        }
                    }
                    let mut command = Command::default();
                    command.verb = ipc_verb.into();
                    command.path = target_path.clone();
                    if kind != "image" {
                        command.poster = target_poster.clone();
                    }
                    command.fit = context.fit.clone();
                    command.rotation = context.rotation;
                    command.monitor_mode = context.monitor_mode.clone();
                    command.output = context.output.clone();
                    command.identity = context.identity.clone();
                    command.settings = context.settings.clone();
                    let reply = send_command(identity, &command)?;
                    if reply.bool_field("ok") == Some(false) {
                        Err(Error::new(text(&reply, "error", "Runtime command failed")))
                    } else {
                        result.reply = status_value(identity);
                        Ok(())
                    }
                };
                if let Err(err) = apply_outcome {
                    if new_prepared_preview.is_some() {
                        let _ = std::fs::remove_file(&target_path);
                        let _ = std::fs::remove_file(&target_poster);
                    }
                    return Err(err);
                }
                if let Some(preview) = new_prepared_preview {
                    result.prepared_preview = preview;
                    result.applied_path = target_path;
                    result.applied_source_path = context.path.clone();
                } else if reused_prepared {
                    result.applied_path = target_path;
                    result.applied_source_path = context.path.clone();
                }
            }
            "rotation" => {
                let current = status_value(identity);
                if text(&current, "state", "not-running") != "not-running" {
                    let mut command = Command::default();
                    command.verb = "rotation".into();
                    command.rotation = context.rotation;
                    command.output = context.output.clone();
                    command.identity = context.identity.clone();
                    let reply = send_command(identity, &command)?;
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Live rotation update rejected",
                        )));
                    }
                    result.reply = status_value(identity);
                } else {
                    result.reply = current;
                }
            }
            "fit" => {
                let current = status_value(identity);
                if text(&current, "state", "not-running") != "not-running" {
                    let mut command = Command::default();
                    command.verb = "fit".into();
                    command.fit = context.fit.clone();
                    command.output = context.output.clone();
                    command.identity = context.identity.clone();
                    let reply = send_command(identity, &command)?;
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Live framing update rejected",
                        )));
                    }
                    result.reply = status_value(identity);
                } else {
                    result.reply = current;
                }
            }
            "monitor-mode" => {
                let current = status_value(identity);
                if text(&current, "state", "not-running") != "not-running" {
                    let mut command = Command::default();
                    command.verb = "monitor-mode".into();
                    command.monitor_mode = context.monitor_mode.clone();
                    let reply = send_command(identity, &command)?;
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Monitor mode update rejected",
                        )));
                    }
                    result.reply = status_value(identity);
                } else {
                    result.reply = current;
                }
            }
            "settings" | "live" => {
                let current = status_value(identity);
                if text(&current, "state", "not-running") != "not-running" {
                    let mut command = Command::default();
                    command.verb = "settings".into();
                    command.output = context.output.clone();
                    command.identity = context.identity.clone();
                    command.settings = context.settings.clone();
                    let reply = send_command(identity, &command)?;
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Live output settings rejected",
                        )));
                    }
                    result.reply = status_value(identity);
                } else {
                    result.reply = current;
                }
            }
            "pause" | "resume" | "restore" | "stop" => {
                let current = status_value(identity);
                if text(&current, "state", "not-running") != "not-running" {
                    let mut command = Command::default();
                    command.verb = action.into();
                    let reply = send_command(identity, &command)?;
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(&reply, "error", "Runtime command failed")));
                    }
                    if action == "restore" || action == "stop" {
                        for _ in 0..60 {
                            if !krack_win::ipc::pipe_present(identity) {
                                break;
                            }
                            std::thread::sleep(Duration::from_millis(25));
                        }
                    }
                    result.reply = status_value(identity);
                } else {
                    result.reply = current;
                }
            }
            "playlist" | "next" | "previous" => {
                let current = status_value(identity);
                if text(&current, "state", "not-running") != "not-running" {
                    let mut command = Command::default();
                    command.verb = action.into();
                    command.output = context.output.clone();
                    command.identity = context.identity.clone();
                    if action == "playlist" {
                        command.playlist = context.playlist_id.clone();
                    }
                    let reply = send_command(identity, &command)?;
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(&reply, "error", "Runtime command failed")));
                    }
                    result.reply = status_value(identity);
                } else {
                    return Err(Error::new("Apply a wallpaper before starting auto-rotate"));
                }
            }
            "analyze" => {
                let (width, height, adapter, refresh, target_monitor) =
                    resolve_analysis_display(context);
                result.plan = media_jobs::optimization_plan(
                    Path::new(&context.path),
                    width,
                    height,
                    &context.preset,
                    adapter,
                    refresh,
                    &context.choice,
                    target_monitor,
                    context.outputs_len(),
                )?;
                result.reply = status_value(identity);
            }
            "convert" => {
                if !context.plan.is_object() {
                    return Err(Error::new("Analyze this source before conversion"));
                }
                let prepared = directory.join("Prepared");
                std::fs::create_dir_all(&prepared)
                    .map_err(|error| Error::new(format!("Prepared directory: {error}")))?;
                let stem = Path::new(&context.path)
                    .file_stem()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_default();
                let copy = prepared.join(format!("{stem}-lite-{}.mp4", guid_string()));
                let window_value = window;
                result.preview = {
                    let copy_path = copy.clone();
                    let info = media_jobs::optimize_copy_with_lock(
                        Path::new(&context.path),
                        &copy_path,
                        &context.plan,
                        |percent| unsafe {
                            let _ = PostMessageW(
                                Some(HWND(window_value as *mut core::ffi::c_void)),
                                PROGRESS_MESSAGE,
                                WPARAM(serial as usize),
                                LPARAM(percent as isize),
                            );
                        },
                        &context.cancellation,
                        false,
                    )?;
                    let mut preview = media_jobs::make_preview(
                        &copy_path,
                        &prepared.join(format!("{}.png", guid_string())),
                    )?;
                    let _ = info;
                    preview.set("original_path", context.path.clone());
                    preview.set("optimizer_preset", context.preset.clone());
                    preview
                };
                result.plan = context.plan.clone();
                result.reply = status_value(identity);
            }
            "taskbar-config" => {
                fileio::write_json(&directory.join("taskbar.json"), &context.taskbar.json())?;
                let mut command = Command::default();
                command.verb = "taskbar-config".into();
                command.payload = context.taskbar.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Taskbar update failed",
                        )));
                    }
                    result.reply = reply;
                } else if context.taskbar.enabled {
                    let engine = runtime_executable()?;
                    use std::os::windows::process::CommandExt;
                    std::process::Command::new(&engine)
                        .arg("--start")
                        .creation_flags(0x08000000)
                        .spawn()
                        .map_err(|error| Error::new(format!("Launch desktop runtime: {error}")))?;
                    for _ in 0..200 {
                        std::thread::sleep(Duration::from_millis(10));
                        let current = status_value(identity);
                        if text(&current, "state", "not-running") != "not-running" {
                            break;
                        }
                    }
                    result.reply = status_value(identity);
                } else {
                    krack_win::taskbar::TaskbarController::new().restore();
                    result.reply = status_value(identity);
                }
            }
            "taskbar-restore" => {
                let mut disabled = context.taskbar.clone();
                disabled.enabled = false;
                fileio::write_json(&directory.join("taskbar.json"), &disabled.json())?;
                let mut command = Command::default();
                command.verb = "taskbar-restore".into();
                command.payload = disabled.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Taskbar restore failed",
                        )));
                    }
                    result.reply = reply;
                } else {
                    krack_win::taskbar::TaskbarController::new().restore();
                    result.reply = status_value(identity);
                }
            }
            "top-bar-config" => {
                fileio::write_json(&directory.join("top-bar.json"), &context.top_bar.json())?;
                let mut command = Command::default();
                command.verb = "top-bar-config".into();
                command.payload = context.top_bar.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(&reply, "error", "Top Bar update failed")));
                    }
                    result.reply = reply;
                } else if context.top_bar.enabled {
                    let engine = runtime_executable()?;
                    use std::os::windows::process::CommandExt;
                    std::process::Command::new(&engine)
                        .arg("--start")
                        .creation_flags(0x08000000)
                        .spawn()
                        .map_err(|error| Error::new(format!("Launch desktop runtime: {error}")))?;
                    for _ in 0..200 {
                        std::thread::sleep(Duration::from_millis(10));
                        let current = status_value(identity);
                        if text(&current, "state", "not-running") != "not-running" {
                            break;
                        }
                    }
                    result.reply = status_value(identity);
                } else {
                    result.reply = status_value(identity);
                }
            }
            "top-bar-restore" => {
                let mut disabled = context.top_bar.clone();
                disabled.enabled = false;
                fileio::write_json(&directory.join("top-bar.json"), &disabled.json())?;
                let mut command = Command::default();
                command.verb = "top-bar-restore".into();
                command.payload = disabled.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Top Bar restore failed",
                        )));
                    }
                    result.reply = reply;
                } else {
                    result.reply = status_value(identity);
                }
            }
            "top-bar-capture-on" | "top-bar-capture-off" => {
                let mut payload = Json::object();
                payload.set("capturing", action == "top-bar-capture-on");
                let mut command = Command::default();
                command.verb = "top-bar-capture".into();
                command.payload = payload;
                if let Ok(reply) = send_command(identity, &command) {
                    result.reply = reply;
                } else {
                    result.reply = status_value(identity);
                }
            }
            "start-menu-config" => {
                fileio::write_json(&directory.join("start-menu.json"), &context.start_menu.json())?;
                let mut command = Command::default();
                command.verb = "start-menu-config".into();
                command.payload = context.start_menu.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Start Menu update failed",
                        )));
                    }
                    result.reply = reply;
                } else if context.start_menu.enabled {
                    let engine = runtime_executable()?;
                    use std::os::windows::process::CommandExt;
                    std::process::Command::new(&engine)
                        .arg("--start")
                        .creation_flags(0x08000000)
                        .spawn()
                        .map_err(|error| Error::new(format!("Launch desktop runtime: {error}")))?;
                    for _ in 0..200 {
                        std::thread::sleep(Duration::from_millis(10));
                        let current = status_value(identity);
                        if text(&current, "state", "not-running") != "not-running" {
                            break;
                        }
                    }
                    result.reply = status_value(identity);
                } else {
                    krack_win::start_menu::StartMenuController::new().restore();
                    result.reply = status_value(identity);
                }
            }
            "start-menu-restore" => {
                let mut disabled = context.start_menu.clone();
                disabled.enabled = false;
                fileio::write_json(&directory.join("start-menu.json"), &disabled.json())?;
                let mut command = Command::default();
                command.verb = "start-menu-restore".into();
                command.payload = disabled.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Start Menu restore failed",
                        )));
                    }
                    result.reply = reply;
                } else {
                    krack_win::start_menu::StartMenuController::new().restore();
                    result.reply = status_value(identity);
                }
            }
            "shell-panels-config" => {
                fileio::write_json(
                    &directory.join("shell-panels.json"),
                    &context.shell_panels.json(),
                )?;
                let mut command = Command::default();
                command.verb = "shell-panels-config".into();
                command.payload = context.shell_panels.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(&reply, "error", "Panels update failed")));
                    }
                    result.reply = reply;
                } else if context.shell_panels.enabled {
                    let engine = runtime_executable()?;
                    use std::os::windows::process::CommandExt;
                    std::process::Command::new(&engine)
                        .arg("--start")
                        .creation_flags(0x08000000)
                        .spawn()
                        .map_err(|error| Error::new(format!("Launch desktop runtime: {error}")))?;
                    for _ in 0..200 {
                        std::thread::sleep(Duration::from_millis(10));
                        let current = status_value(identity);
                        if text(&current, "state", "not-running") != "not-running" {
                            break;
                        }
                    }
                    result.reply = status_value(identity);
                } else {
                    krack_win::shell_panels::ShellPanelsController::new().restore();
                    result.reply = status_value(identity);
                }
            }
            "shell-panels-restore" => {
                let mut disabled = context.shell_panels.clone();
                disabled.enabled = false;
                fileio::write_json(&directory.join("shell-panels.json"), &disabled.json())?;
                let mut command = Command::default();
                command.verb = "shell-panels-restore".into();
                command.payload = disabled.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(&reply, "error", "Panels restore failed")));
                    }
                    result.reply = reply;
                } else {
                    krack_win::shell_panels::ShellPanelsController::new().restore();
                    result.reply = status_value(identity);
                }
            }
            "explorer-config" => {
                fileio::write_json(&directory.join("explorer.json"), &context.explorer.json())?;
                let mut command = Command::default();
                command.verb = "explorer-config".into();
                command.payload = context.explorer.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(&reply, "error", "Explorer update failed")));
                    }
                    result.reply = reply;
                } else if context.explorer.enabled {
                    let engine = runtime_executable()?;
                    use std::os::windows::process::CommandExt;
                    std::process::Command::new(&engine)
                        .arg("--start")
                        .creation_flags(0x08000000)
                        .spawn()
                        .map_err(|error| Error::new(format!("Launch desktop runtime: {error}")))?;
                    for _ in 0..200 {
                        std::thread::sleep(Duration::from_millis(10));
                        let current = status_value(identity);
                        if text(&current, "state", "not-running") != "not-running" {
                            break;
                        }
                    }
                    result.reply = status_value(identity);
                } else {
                    krack_win::explorer::ExplorerController::new().restore();
                    result.reply = status_value(identity);
                }
            }
            "explorer-restore" => {
                let mut disabled = context.explorer.clone();
                disabled.enabled = false;
                fileio::write_json(&directory.join("explorer.json"), &disabled.json())?;
                let mut command = Command::default();
                command.verb = "explorer-restore".into();
                command.payload = disabled.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Explorer restore failed",
                        )));
                    }
                    result.reply = reply;
                } else {
                    krack_win::explorer::ExplorerController::new().restore();
                    result.reply = status_value(identity);
                }
            }
            "widgets-config" => {
                fileio::write_json(&directory.join("widgets.json"), &context.widgets.json())?;
                let mut command = Command::default();
                command.verb = "widgets-config".into();
                command.payload = context.widgets.json();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Desktop Widgets update failed",
                        )));
                    }
                    result.reply = reply;
                } else if context.widgets.any_active() {
                    let engine = runtime_executable()?;
                    use std::os::windows::process::CommandExt;
                    std::process::Command::new(&engine)
                        .arg("--start")
                        .creation_flags(0x08000000)
                        .spawn()
                        .map_err(|error| Error::new(format!("Launch desktop runtime: {error}")))?;
                    for _ in 0..200 {
                        std::thread::sleep(Duration::from_millis(10));
                        let current = status_value(identity);
                        if text(&current, "state", "not-running") != "not-running" {
                            break;
                        }
                    }
                    result.reply = status_value(identity);
                } else {
                    result.reply = status_value(identity);
                }
            }
            "widgets-restore" => {
                let mut disabled = context.widgets.clone();
                disabled.enabled = false;
                fileio::write_json(&directory.join("widgets.json"), &disabled.json())?;
                let mut command = Command::default();
                command.verb = "widgets-restore".into();
                if let Ok(reply) = send_command(identity, &command) {
                    if reply.bool_field("ok") == Some(false) {
                        return Err(Error::new(text(
                            &reply,
                            "error",
                            "Desktop Widgets restore failed",
                        )));
                    }
                    result.reply = reply;
                } else {
                    result.reply = status_value(identity);
                }
            }
            _ => return Err(Error::new("unknown UI action")),
        }
        Ok(())
    })();
    if let Err(error) = outcome {
        result.error = error.to_string();
    }
    result
}

impl JobContext {
    fn outputs_len(&self) -> u32 {
        if self.display.is_some() {
            1
        } else {
            0
        }
    }
}

impl App {
    fn prepare_capture(&mut self, page: i32, tab: i32, size: Option<(i32, i32)>) {
        self.static_capture_glow = true;
        if let Some((w, h)) = size {
            self.size_window_to(None, w, h);
        }
        self.page = page.clamp(0, 4);
        self.inspector_tab = tab.clamp(0, 1);
        if self.page == PAGE_DESKTOP {
            self.desktop_tab = if tab == DESKTOP_TAB_TOP_BAR_BEHAVIOR {
                DESKTOP_TAB_TOP_BAR_BEHAVIOR
            } else {
                tab.clamp(0, 8)
            };
        }
        if std::env::var_os("KRACK_UPDATE_URL").is_some() {
            self.available_update = updates::check_for_update(true);
            if self.available_update.is_some()
                && std::env::var_os("KRACK_CAPTURE_UPDATE_MODAL").is_some()
            {
                self.update_modal_open = true;
            }
        }
        self.place();
    }

    fn capture_window(&mut self, path: &Path) -> Result<()> {
        let mut rect = RECT::default();
        unsafe {
            let _ = GetClientRect(self.window, &mut rect);
        }
        let width = (rect.right - rect.left).max(1);
        let height = (rect.bottom - rect.top).max(1);
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = std::mem::size_of_val(&info.bmiHeader) as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB.0;
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let bitmap = unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) }
            .map_err(|_| Error::new("Create screenshot surface"))?;
        let dc = unsafe { CreateCompatibleDC(None) };
        if dc.0.is_null() {
            return Err(Error::new("Create screenshot context"));
        }
        let old = unsafe { SelectObject(dc, HGDIOBJ(bitmap.0)) };
        self.paint(Some(dc));
        unsafe {
            SelectObject(dc, old);
        }
        let length = (width as usize) * (height as usize) * 4;
        if bits.is_null() {
            return Err(Error::new("Screenshot pixels"));
        }
        let mut pixels = unsafe { std::slice::from_raw_parts(bits as *const u8, length) }.to_vec();
        for alpha in pixels.iter_mut().skip(3).step_by(4) {
            *alpha = 255;
        }
        unsafe {
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
            let _ = DeleteDC(dc);
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| Error::new(format!("Screenshot folder: {error}")))?;
        }
        imaging::save_png_from_bgra(
            &pixels,
            width as u32,
            height as u32,
            path,
            width as u32,
            height as u32,
        )?;
        Ok(())
    }
}

fn runtime_executable() -> Result<PathBuf> {
    let directory = executable()?
        .parent()
        .map(|value| value.to_path_buf())
        .ok_or_else(|| Error::new("Runtime location"))?;
    for name in ["KRACK.Runtime.exe", "KRACKRuntime.exe"] {
        let candidate = directory.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(Error::new(
        "KRACK.Runtime.exe is missing next to the control app",
    ))
}

#[cfg(test)]
mod unicode_tests {
    use super::{clean_pasted_text, decode_char};

    #[test]
    fn surrogate_pairs_become_one_scalar() {
        let mut pending = None;
        assert_eq!(decode_char(0xD83D, &mut pending), None);
        assert_eq!(decode_char(0xDE00, &mut pending), Some('😀'));
        assert_eq!(pending, None);
    }

    #[test]
    fn lone_low_surrogate_is_rejected() {
        let mut pending = None;
        assert_eq!(decode_char(0xDE00, &mut pending), None);
        assert_eq!(decode_char(0x4E2D, &mut pending), Some('中'));
    }

    #[test]
    fn pasted_text_is_single_line_and_bounded() {
        assert_eq!(clean_pasted_text("one\r\ntwo", 20), "one two");
        assert_eq!(clean_pasted_text("abcdef", 4), "abcd");
    }
}

#[cfg(test)]
mod output_selection_tests {
    use super::{selected_output_row, PRIMARY_TARGET};
    use krack_core::Json;

    #[test]
    fn primary_target_matches_the_primary_runtime_row() {
        let mut row = Json::object();
        row.set("primary", true)
            .set("monitor", r"\?\display#one")
            .set("target", r"\?\display#one");
        assert!(selected_output_row(&row, PRIMARY_TARGET));
    }

    #[test]
    fn concrete_monitor_and_empty_selection_still_match() {
        let mut row = Json::object();
        row.set("primary", false)
            .set("monitor", r"\?\display#two")
            .set("target", r"\?\display#two");
        assert!(selected_output_row(&row, r"\?\display#two"));
        assert!(selected_output_row(&row, ""));
        assert!(!selected_output_row(&row, r"\?\display#one"));
        let unflagged_single = Json::parse(r#"{"primary":false,"monitor":"DISPLAY1","target":"DISPLAY1"}"#).unwrap();
        assert!(super::selected_output_row_in(&unflagged_single, PRIMARY_TARGET, 1));
        assert!(!super::selected_output_row_in(&unflagged_single, PRIMARY_TARGET, 2));
    }
}

#[cfg(test)]
mod wiring_tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_placed_control_is_registered_and_wired() {
        let specs = control_specs();
        let by_id: std::collections::BTreeMap<i32, Kind> = specs
            .iter()
            .map(|(kind, _, id)| (*id, *kind))
            .collect();

        let handled_buttons: HashSet<i32> = [
            TAB_WALLPAPER,
            TAB_TOOLS,
            TAB_DESKTOP,
            INSPECTOR_PLAYBACK,
            INSPECTOR_ADJUST,
            SPEED_RESET,
            BROWSE,
            APPLY,
            PAUSE_BUTTON,
            STOP_BUTTON,
            REMOVE_ITEM,
            FAVORITE_BUTTON,
            PIN_BUTTON,
            LIBRARY_UP,
            LIBRARY_DOWN,
            BTN_LIB_SHUFFLE,
            BTN_LIB_NEXT,
            REFRESH_STATUS,
            FILTER_ALL,
            FILTER_FAVORITES,
            FILTER_PINNED,
            FIT_FILL,
            FIT_FIT,
            FIT_STRETCH,
            FIT_CENTER,
            FPS_CAP_NATIVE,
            FPS_CAP_30,
            FPS_CAP_60,
            FPS_CAP_120,
            TRANSITION_OFF,
            TRANSITION_300,
            TRANSITION_500,
            TRANSITION_1000,
            AUDIO_MUTE,
            AUDIO_AUTO_OTHER,
            AUDIO_AUTO_FS,
            STARTUP_BUTTON,
            HOTKEYS_TOGGLE,
            PAUSE_APPS_SAVE,
            PAUSE_APPS_CYCLE,
            SET_DAY_WALLPAPER,
            CLEAR_DAY_WALLPAPER,
            SET_NIGHT_WALLPAPER,
            CLEAR_NIGHT_WALLPAPER,
            OPTIMIZE_BUTTON,
            AUTO_OPTIMIZE_TOGGLE,
            CONVERT_BUTTON,
            CANCEL_CONVERSION,
            PLAY_ORIGINAL,
            PLAY_PREPARED,
            REMOVE_PREPARED,
            RELINK_SOURCE,
            UPDATE_BUTTON,
            BTN_FOOTER_AUTO_OPT,
            CHK_TB_ENABLED,
            BTN_TB_RESTORE,
            BTN_TB_STYLE_BASE,
            BTN_TB_STYLE_BLUR,
            BTN_TB_STYLE_ACRYLIC,
            BTN_TB_STYLE_OPAQUE,
            BTN_TB_STYLE_BASE + 1,
            BTN_TB_STYLE_BASE + 2,
            BTN_TB_STYLE_ISLANDS,
            BTN_TB_STYLE_SHELF,
            BTN_TB_STYLE_NOTCH,
            CHK_TB_FLOATING,
            CHK_TB_HIDE_BORDER,
            CHK_TB_MAXIMIZED,
            CHK_TB_ADAPTIVE_FROST,
            CHK_TB_COMPACT,
            CHK_TB_TRAY_MENUS,
            BTN_DESKTOP_TAB_TB,
            BTN_DESKTOP_TAB_TOP_BAR,
            CHK_REPLACE_UNCOMPRESSED,
            BTN_REMOVE_DUPLICATES,
            BTN_ADD_WEB_URL,
            BTN_DESKTOP_TAB_SM,
            BTN_DESKTOP_TAB_PANELS,
            BTN_DESKTOP_TAB_EXPLORER,
            BTN_DESKTOP_THEME_BASE,
            BTN_DESKTOP_THEME_BASE + 1,
            BTN_DESKTOP_THEME_BASE + 2,
            BTN_DESKTOP_THEME_BASE + 3,
            BTN_DESKTOP_THEME_BASE + 4,
            BTN_PREFS_TAB_GENERAL,
            BTN_PREFS_TAB_AUTOMATION,
            BTN_PREF_PROF_ADAPTIVE,
            BTN_PREF_PROF_ECO,
            BTN_PREF_PROF_CINEMA,
            BTN_TOPBAR_PREVIEW_MODE,
            CHK_TOPBAR_ENABLED,
            BTN_TOPBAR_RESTORE,
            BTN_TOPBAR_MODE_BASE,
            BTN_TOPBAR_MODE_BASE + 1,
            BTN_TOPBAR_MODE_SPLIT,
            BTN_TOPBAR_MODE_ORB,
            BTN_TOPBAR_MODE_BASE + 2,
            BTN_TOPBAR_SURFACE_BASE,
            BTN_TOPBAR_SURFACE_BASE + 1,
            BTN_TOPBAR_SURFACE_BASE + 2,
            BTN_TOPBAR_SURFACE_BASE + 3,
            BTN_TOPBAR_SURFACE_FRAME,
            BTN_TOPBAR_GLOW_CUSTOM,
            BTN_TOPBAR_SCALE_BASE,
            BTN_TOPBAR_SCALE_BASE + 1,
            BTN_TOPBAR_SCALE_BASE + 2,
            BTN_TOPBAR_SCALE_BASE + 3,
            BTN_TOPBAR_GLOW_BASE,
            CHK_TOPBAR_SHELF,
            CHK_TOPBAR_MINIMAL,
            CHK_TOPBAR_MEDIA,
            CHK_TOPBAR_MEDIA_PLAYING,
            CHK_TOPBAR_BRIGHTNESS,
            CHK_TOPBAR_VOLUME,
            CHK_TOPBAR_CLOCK,
            CHK_TOPBAR_CLOCK_24H,
            CHK_TOPBAR_FOCUS,
            CHK_TOPBAR_BATTERY,
            CHK_TOPBAR_NOTIFS,
            CHK_TOPBAR_QUICK,
            CHK_TOPBAR_ALL_MONS,
            CHK_TOPBAR_HIDE_FS,
            BTN_TOPBAR_SUBTAB_STYLE,
            BTN_TOPBAR_SUBTAB_BEHAVIOR,
            BTN_TOPBAR_TRIGGER_BASE,
            BTN_TOPBAR_TRIGGER_BASE + 1,
            BTN_TOPBAR_TRIGGER_BASE + 2,
            BTN_TOPBAR_TRIGGER_BASE + 3,
            BTN_TOPBAR_HOTKEY,
            BTN_TOPBAR_HOTKEY_CLEAR,
            BTN_TOPBAR_POS_BASE,
            BTN_TOPBAR_POS_BASE + 1,
            BTN_TOPBAR_POS_BASE + 2,
            BTN_TOPBAR_POS_BASE + 3,
            BTN_TOPBAR_POS_BASE + 4,
            BTN_TOPBAR_POS_BASE + 5,
            BTN_TOPBAR_MOVEPOS_BASE,
            BTN_TOPBAR_MOVEPOS_BASE + 1,
            BTN_TOPBAR_MOVEPOS_BASE + 2,
            BTN_TOPBAR_MOVEPOS_BASE + 3,
            BTN_TOPBAR_MOVEPOS_BASE + 4,
            BTN_TOPBAR_MOVEPOS_BASE + 5,
            CHK_SM_ENABLED,
            BTN_SM_RESTORE,
            BTN_SM_STYLE_BASE,
            BTN_SM_STYLE_BASE + 1,
            BTN_SM_STYLE_BASE + 2,
            BTN_SM_STYLE_FLOATING,
            BTN_SM_STYLE_FRAME,
            BTN_SM_STYLE_OBSIDIAN,
            BTN_SM_SIZE_BASE,
            BTN_SM_SIZE_BASE + 1,
            BTN_SM_SIZE_BASE + 2,
            BTN_SM_MINIMAL_PRESET,
            CHK_SM_HIDE_REC,
            CHK_SM_HIDE_ALL,
            CHK_SM_HIDE_SEARCH,
            CHK_SM_HIDE_FOOTER,
            CHK_SM_PINNED_CARDS,
            CHK_SM_HIDE_HEADERS,
            CHK_PNL_ENABLED,
            BTN_PNL_RESTORE,
            BTN_PNL_STYLE_BASE,
            BTN_PNL_STYLE_BASE + 1,
            BTN_PNL_STYLE_BASE + 2,
            BTN_PNL_TILE_BASE,
            BTN_PNL_TILE_BASE + 1,
            BTN_PNL_TILE_BASE + 2,
            CHK_PNL_NOTIFS,
            CHK_PNL_CC,
            CHK_PNL_TOASTS,
            CHK_PNL_HIDE_FOCUS,
            CHK_PNL_HIDE_SCROLL,
            CHK_PNL_HIDE_PIPS,
            CHK_EXP_ENABLED,
            BTN_EXP_RESTORE,
            BTN_EXP_DRIVE_BASE,
            BTN_EXP_DRIVE_BASE + 1,
            BTN_EXP_DRIVE_BASE + 2,
            BTN_EXP_DRIVE_BASE + 3,
            BTN_EXP_DRIVE_BASE + 4,
            BTN_EXP_ICON_BASE,
            BTN_EXP_ICON_BASE + 1,
            CHK_EXP_SCROLL,
            CHK_EXP_DIVIDERS,
            CHK_EXP_COMPACT_TABS,
            TAB_WIDGETS,
            CHK_WGT_ENABLED,
            BTN_WGT_LOCK_ALL,
            BTN_WGT_CAT_ALL,
            BTN_WGT_CAT_BASE,
            BTN_WGT_CAT_BASE + 1,
            BTN_WGT_CAT_BASE + 2,
            BTN_WGT_ADD,
            BTN_WGT_CONFIGURE,
            BTN_WGT_TOGGLE_VIS,
            BTN_WGT_REMOVE,
            BTN_WGT_CLEAR_ALL,
            BTN_WGT_SAVE_PRESET,
            BTN_WGT_LINK_PRESET,
            CHK_WGT_LOCK_ONE,
            CHK_WGT_AUTO_SNAP,
            BTN_WGT_SNAP_CENTER,
            BTN_WGT_SURF_BASE,
            BTN_WGT_SURF_BASE + 1,
            BTN_WGT_SURF_BASE + 2,
            BTN_WGT_SURF_BASE + 3,
            BTN_WGT_COLOR_ALL,
            BTN_WGT_COLOR_DAY,
            BTN_WGT_COLOR_DATE,
            BTN_WGT_COLOR_TIME,
            BTN_WGT_COLOR_RESET,
            BTN_WGT_PARAM_SAVE,
            BTN_WGT_PARAM_BROWSE,
            BTN_WGT_PARAM_RESET,
        ]
        .into_iter()
        .collect();

        let handled_combos: HashSet<i32> = [
            OUTPUT_COMBO,
            MONITOR_MODE_COMBO,
            SORT_COMBO,
            CMB_LIB_AUTOROTATE,
            PRESET_COMBO,
            FULLSCREEN_COMBO,
            FOCUS_COMBO,
            COVERED_COMBO,
            POWER_COMBO,
            OPTIMIZER_PRESET,
            HOTKEY_SCHEME_COMBO,
            AUTO_SWITCH_MODE,
            AUTO_SWITCH_HOURS,
            AUTO_SWITCH_NIGHT_HOUR,
            CMB_WGT_TEXT_MODE,
            CMB_WGT_SNAP,
            CMB_WGT_VISIBILITY,
        ]
        .into_iter()
        .collect();

        let handled_edits: HashSet<i32> = [
            SEARCH_BOX,
            SPEED_VALUE,
            PAUSE_APPS_EDIT,
            EDT_TOPBAR_HIDE_APPS,
            EDT_TOPBAR_MOVE_APPS,
            EDT_WGT_PARAM,
        ]
        .into_iter()
        .collect();

        let handled_sliders: HashSet<i32> = [
            SPEED_SLIDER,
            AUDIO_VOLUME,
            SLD_TB_OPACITY,
            SLD_TB_RIM,
            SLD_TB_RADIUS,
            SLD_TOPBAR_OPACITY,
            SLD_TOPBAR_HEIGHT,
            SLD_TOPBAR_DELAY,
            SLD_SM_OPACITY,
            SLD_SM_BLUR,
            SLD_SM_RADIUS,
            SLD_SM_FLOAT_GAP,
            SLD_PNL_OPACITY,
            SLD_PNL_BLUR,
            SLD_PNL_RADIUS,
            SLD_EXP_BLUR,
            SLD_EXP_OPACITY,
            SLD_EXP_RADIUS,
            SLD_WGT_SCALE,
            SLD_WGT_OPACITY,
        ]
        .into_iter()
        .collect();

        let handled_lists: HashSet<i32> = [LIBRARY_LIST, LST_WGT_CATALOG, LST_WGT_ACTIVE]
            .into_iter()
            .collect();

        for page in [
            layout::PAGE_WALLPAPER,
            layout::PAGE_PREFERENCES,
            layout::PAGE_DESKTOP,
            layout::PAGE_WIDGETS,
        ] {
            let tabs = if page == layout::PAGE_WALLPAPER {
                &[layout::INSPECTOR_TAB_PLAYBACK, layout::INSPECTOR_TAB_ADJUST][..]
            } else if page == layout::PAGE_DESKTOP {
                &[
                    layout::DESKTOP_TAB_TASKBAR,
                    layout::DESKTOP_TAB_TOP_BAR,
                    layout::DESKTOP_TAB_TOP_BAR_BEHAVIOR,
                    layout::DESKTOP_TAB_START_MENU,
                    layout::DESKTOP_TAB_SHELL_PANELS,
                    layout::DESKTOP_TAB_EXPLORER,
                ][..]
            } else if page == layout::PAGE_PREFERENCES {
                &[
                    layout::PREFS_TAB_GENERAL,
                    layout::PREFS_TAB_AUTOMATION,
                ][..]
            } else {
                &[
                    layout::WGT_VIEW_PREVIEW,
                    layout::WGT_VIEW_CONFIG,
                    layout::WGT_VIEW_CONFIG_BORDERLESS,
                ][..]
            };
            for &tab in tabs {
                let scene = layout::layout(1580.0, 900.0, page, tab);
                for placement in scene.controls {
                    let kind = by_id.get(&placement.id).copied().unwrap_or_else(|| {
                        panic!("Placed control {} is not registered in control_specs()", placement.id)
                    });
                    match kind {
                        Kind::Label => {}
                        Kind::Button => assert!(
                            handled_buttons.contains(&placement.id),
                            "Placed button {} has no click handler",
                            placement.id
                        ),
                        Kind::Combo => assert!(
                            handled_combos.contains(&placement.id),
                            "Placed combo {} has no selection handler",
                            placement.id
                        ),
                        Kind::Edit => assert!(
                            handled_edits.contains(&placement.id),
                            "Placed edit {} has no input/commit handler",
                            placement.id
                        ),
                        Kind::Slider => assert!(
                            handled_sliders.contains(&placement.id),
                            "Placed slider {} has no slide handler",
                            placement.id
                        ),
                        Kind::List => assert!(
                            handled_lists.contains(&placement.id),
                            "Placed list {} has no list handler",
                            placement.id
                        ),
                    }
                }
            }
        }
    }

    #[test]
    fn clamp_list_scroll_restores_upper_wallpapers_after_minimize() {
        // Simulates minimize shrinking viewport to 1 visible row with item 3 selected
        // (`top = 3`), then restoring the window to 5 visible rows with 4 items.
        let top_while_minimized = clamp_list_scroll(0, 3, 4, 1);
        assert_eq!(top_while_minimized, 3);
        let top_after_restore = clamp_list_scroll(top_while_minimized, 3, 4, 5);
        assert_eq!(top_after_restore, 0);
    }

    #[test]
    fn original_source_candidate_resolves_prepared_copy() {
        let mut orig = Json::object();
        orig.set("path", r"C:\Walls\4k.mp4");
        orig.set("kind", "video");

        let mut prepared = Json::object();
        prepared.set("path", r"C:\App\Prepared\4k-lite-123.mp4");
        prepared.set("original_path", r"C:\Walls\4k.mp4");

        let entries = vec![orig.clone(), prepared.clone()];
        assert_eq!(
            super::original_source_candidate(&entries, r"C:\App\Prepared\4k-lite-123.mp4", &prepared),
            Some((Some(0), r"C:\Walls\4k.mp4".to_string()))
        );

        // Even if the user previously forced a manual copy (keep_original = false on original),
        // explicitly turning Auto-Optimize OFF must still resolve back to original_path.
        let mut orig_manual = orig;
        orig_manual.set(krack_core::optimizer::KEEP_ORIGINAL, false);
        let entries_manual = vec![orig_manual, prepared.clone()];
        assert_eq!(
            super::original_source_candidate(
                &entries_manual,
                r"C:\App\Prepared\4k-lite-123.mp4",
                &prepared
            ),
            Some((Some(0), r"C:\Walls\4k.mp4".to_string()))
        );

        assert_eq!(
            super::original_source_candidate(&entries, r"C:\Walls\4k.mp4", &entries[0]),
            None
        );
    }

    #[test]
    fn clamp_list_scroll_tracks_selection_and_bounds() {
        // Clamps above max_top when list shrinks, and scrolls selection into view.
        assert_eq!(clamp_list_scroll(10, 1, 10, 4), 1);
        assert_eq!(clamp_list_scroll(0, 7, 10, 4), 4);
        assert_eq!(clamp_list_scroll(4, -1, 0, 5), 0);
        assert_eq!(clamp_list_scroll(5, -1, 6, 4), 2);
    }
}

#[cfg(test)]
mod startup_toggle_tests {
    use super::{apply_startup_toggle, startup_status_after_job};
    use krack_core::Error;
    use std::path::{Path, PathBuf};

    #[test]
    fn startup_status_updates_after_toggle_and_query_without_map() {
        assert_eq!(
            startup_status_after_job("startup-toggle", false, || true),
            Some(true)
        );
        assert_eq!(
            startup_status_after_job("startup-toggle", false, || false),
            Some(false)
        );
        assert_eq!(
            startup_status_after_job("startup-query", false, || true),
            Some(true)
        );
        assert_eq!(
            startup_status_after_job("status", true, || false),
            Some(false)
        );
        assert_eq!(startup_status_after_job("status", false, || true), None);
        assert_eq!(startup_status_after_job("settings", false, || true), None);
    }

    #[test]
    fn apply_startup_toggle_disables_without_requiring_runtime_exe() {
        let mut called = None;
        let res = apply_startup_toggle(
            false,
            || Err(Error::new("runtime missing")),
            |enable, path| {
                called = Some((enable, path.to_path_buf()));
                Ok(())
            },
        );
        assert!(res.is_ok());
        assert_eq!(called, Some((false, PathBuf::new())));
    }

    #[test]
    fn apply_startup_toggle_enables_with_resolved_runtime_and_propagates_errors() {
        let expected = PathBuf::from(r"C:\Program Files\KRACK\KRACK.Runtime.exe");
        let mut seen = None;
        let ok_res = apply_startup_toggle(
            true,
            || Ok(expected.clone()),
            |enable, path| {
                seen = Some((enable, path.to_path_buf()));
                Ok(())
            },
        );
        assert!(ok_res.is_ok());
        assert_eq!(seen, Some((true, expected)));

        let err_res = apply_startup_toggle(
            true,
            || Err(Error::new("missing runtime")),
            |_, _: &Path| Ok(()),
        );
        assert!(err_res.is_err());
    }

    #[test]
    fn stage_buttons_stay_enabled_during_wallpaper_apply_and_preview() {
        assert!(super::App::is_ui_available_for_job(true, "apply"));
        assert!(super::App::is_ui_available_for_job(true, "apply-playlist"));
        assert!(super::App::is_ui_available_for_job(true, "preview"));
        assert!(super::App::is_ui_available_for_job(true, "preview-still"));
        assert!(super::App::is_ui_available_for_job(false, "convert"));
        assert!(!super::App::is_ui_available_for_job(true, "convert"));
    }

    #[test]
    fn slide_spring_converges_cleanly_and_maps_all_sections() {
        assert_eq!(super::page_to_rail_slot(super::layout::PAGE_WALLPAPER), 0.0);
        assert_eq!(super::page_to_rail_slot(super::layout::PAGE_DESKTOP), 1.0);
        assert_eq!(super::page_to_rail_slot(super::layout::PAGE_WIDGETS), 2.0);
        assert_eq!(super::page_to_rail_slot(super::layout::PAGE_PREFERENCES), 3.0);
        assert_eq!(super::desktop_tab_to_slot(super::layout::DESKTOP_TAB_TOP_BAR_BEHAVIOR), 4.0);
        assert_eq!(super::prefs_tab_to_slot(super::layout::PREFS_TAB_AUTOMATION), 1.0);

        let mut pos = 0.0f32;
        for _ in 0..30 {
            let next = super::step_slide_slot(pos, 3.0, 1.0 / 60.0);
            assert!(next >= pos && next <= 3.0);
            pos = next;
        }
        assert_eq!(pos, 3.0);
    }
}
