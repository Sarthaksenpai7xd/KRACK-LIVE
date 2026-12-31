//! Obsidian Atelier 4.0 — Frameless Studio Edition renderer.
//! Strict monochrome UI chrome (`R == G == B` for all `PALETTE` entries),
//! zero unnecessary boxes around words/controls, and photorealistic live previews for
//! Taskbar, Start Menu, Dynamic Island, Lock Screen, App Wheel (real shell
//! icons), and Desktop Widgets.

use crate::canvas::Canvas;
use crate::layout::{
    Rect, Scene, BTN_DESKTOP_TAB_EXPLORER, BTN_DESKTOP_TAB_PANELS, BTN_DESKTOP_THEME_BASE,
    BTN_LIB_SHUFFLE, BTN_PNL_STYLE_BASE, BTN_PREFS_TAB_AUTOMATION, BTN_PREFS_TAB_GENERAL,
    BTN_PREF_PROF_ADAPTIVE, BTN_PREF_PROF_CINEMA, BTN_PREF_PROF_ECO, BTN_PREF_THEME_DARK,
    BTN_PREF_THEME_WHITE, BTN_TOPBAR_PREVIEW_MODE, BTN_WGT_COLOR_ALL, BTN_WGT_COLOR_DATE,
    BTN_WGT_COLOR_DAY, BTN_WGT_COLOR_RESET, BTN_WGT_COLOR_TIME, BTN_WGT_CONFIGURE,
    DESKTOP_TAB_EXPLORER, DESKTOP_TAB_SHELL_PANELS, DESKTOP_TAB_START_MENU, DESKTOP_TAB_TOP_BAR,
    DESKTOP_TAB_TOP_BAR_BEHAVIOR, INSPECTOR_TAB_ADJUST, LIBRARY_ROW_HEIGHT, PAGE_DESKTOP,
    PAGE_PREFERENCES, PAGE_WALLPAPER, PAGE_WIDGETS, PREFS_TAB_AUTOMATION,
};
use krack_core::desktop_theme::DESKTOP_THEMES;
use krack_core::speed::speed_fraction;
use krack_win::imaging::Still;
use std::f32::consts::PI;
use std::sync::Arc;

#[derive(Clone)]
pub struct View {
    pub page: i32,
    pub inspector_tab: i32,
    pub prefs_tab: i32,
    pub library_count: i32,
    pub library_total: i32,
    pub busy: bool,
    pub fit: String,
    pub error: String,
    pub preview: Option<Arc<Still>>,
    pub filename: String,
    pub resolution: String,
    pub rate: String,
    pub duration: String,
    pub size: String,
    pub codec: String,
    pub compatibility: String,
    pub has_meta: bool,
    pub telemetry: String,
    pub automation_summary: String,
    pub update_version: String,
    pub update_glow: f32,
    pub taskbar_style: String,
    pub widget_preview: Option<Arc<Still>>,
    pub widget_preview_summary: String,
    pub widget_preview_name: String,
    pub widget_scale_pct: u16,
    pub widget_enabled: bool,
    pub widget_active_surface: String,
    pub widget_configure: bool,
    pub widget_is_borderless: bool,
    pub widget_coords: String,

    // Footer Auto-Optimize indicator & inline performance guidance
    pub auto_optimize_wallpapers: bool,
    pub adaptive_mode: String,
    pub is_high_load_source: bool,

    // Preview animation clock & interactive cursor torchlight
    pub anim_time: f32,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub cursor_active: bool,

    // Live Desktop preview state (real-time wired from App)
    pub tb_enabled: bool,
    pub tb_opacity: u8,
    pub tb_radius: u8,
    pub tb_floating: bool,
    pub tb_compact: bool,
    pub tb_rim: u8,
    pub tb_hide_border: bool,
    pub tb_adaptive_frost: bool,
    pub tb_solid_maximized: bool,

    pub sm_enabled: bool,
    pub sm_style: String,
    pub sm_opacity: u8,
    pub sm_radius: u8,
    pub sm_float_gap: u8,
    pub sm_size: String,
    pub sm_hide_rec: bool,
    pub sm_hide_all_apps: bool,
    pub sm_hide_search: bool,
    pub sm_hide_footer: bool,
    pub sm_blur: u8,
    pub sm_pinned_cards: bool,
    pub sm_hide_headers: bool,
    pub sm_username: String,

    pub shell_preview_icons: Vec<(String, Option<Arc<Still>>)>,

    pub top_bar_enabled: bool,
    pub top_bar_mode: String,
    pub top_bar_surface: String,
    pub top_bar_opacity: u8,
    pub top_bar_scale: u8,
    pub top_bar_glow_rgb: u32,
    pub top_bar_position: String,
    pub top_bar_custom_x_pct: u8,
    pub top_bar_custom_y_pct: u8,
    pub top_bar_preview_expanded: bool,
    pub top_bar_show_media: bool,
    pub top_bar_show_brightness: bool,
    pub top_bar_show_volume: bool,
    pub top_bar_show_shelf: bool,
    pub top_bar_show_focus: bool,
    pub top_bar_show_notifs: bool,
    pub top_bar_show_quick: bool,
    pub top_bar_show_battery: bool,

    pub pnl_enabled: bool,
    pub pnl_style: String,
    pub pnl_cc_style: String,
    pub pnl_opacity: u8,
    pub pnl_blur: u8,
    pub pnl_radius: u8,
    pub pnl_tile_shape: String,
    pub pnl_hide_focus: bool,

    pub exp_enabled: bool,
    pub exp_blur: u8,
    pub exp_opacity: u8,
    pub exp_radius: u8,
    pub exp_drive_shape: String,
    pub exp_icon_style: String,
    pub exp_compact_tabs: bool,
    pub dark_theme: bool,
    pub nav_slide_slot: Option<f32>,
    pub desktop_tab_slide_slot: Option<f32>,
    pub prefs_tab_slide_slot: Option<f32>,
    pub inspector_tab_slide_slot: Option<f32>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            page: 0,
            inspector_tab: 0,
            prefs_tab: 0,
            library_count: 0,
            library_total: 0,
            busy: false,
            fit: "fill".into(),
            error: String::new(),
            preview: None,
            filename: String::new(),
            resolution: String::new(),
            rate: String::new(),
            duration: String::new(),
            size: String::new(),
            codec: String::new(),
            compatibility: String::new(),
            has_meta: false,
            telemetry: String::new(),
            automation_summary: String::new(),
            update_version: String::new(),
            update_glow: 0.85,
            taskbar_style: "shelf".into(),
            widget_preview: None,
            widget_preview_summary: String::new(),
            widget_preview_name: String::new(),
            widget_scale_pct: 100,
            widget_enabled: false,
            widget_active_surface: "clear".into(),
            widget_configure: false,
            widget_is_borderless: false,
            widget_coords: String::new(),
            auto_optimize_wallpapers: true,
            adaptive_mode: "balanced".into(),
            is_high_load_source: false,
            anim_time: 0.0,
            cursor_x: 0.0,
            cursor_y: 0.0,
            cursor_active: false,
            tb_enabled: true,
            tb_opacity: 35,
            tb_radius: 14,
            tb_floating: true,
            tb_compact: false,
            tb_rim: 45,
            tb_hide_border: true,
            tb_adaptive_frost: true,
            tb_solid_maximized: false,
            sm_enabled: true,
            sm_style: "bento".into(),
            sm_opacity: 42,
            sm_radius: 14,
            sm_float_gap: 0,
            sm_size: "compact".into(),
            sm_hide_rec: false,
            sm_hide_all_apps: true,
            sm_hide_search: false,
            sm_hide_footer: false,
            sm_blur: 16,
            sm_pinned_cards: false,
            sm_hide_headers: false,
            sm_username: "User".into(),
            shell_preview_icons: Vec::new(),
            top_bar_enabled: true,
            top_bar_mode: "notch".into(),
            top_bar_surface: "glass".into(),
            top_bar_opacity: 76,
            top_bar_scale: 115,
            top_bar_glow_rgb: 0xE6E6EA,
            top_bar_position: "top-center".into(),
            top_bar_custom_x_pct: 50,
            top_bar_custom_y_pct: 0,
            top_bar_preview_expanded: true,
            top_bar_show_media: true,
            top_bar_show_brightness: true,
            top_bar_show_volume: true,
            top_bar_show_shelf: true,
            top_bar_show_focus: true,
            top_bar_show_notifs: true,
            top_bar_show_quick: true,
            top_bar_show_battery: true,
            pnl_enabled: true,
            pnl_style: "glass".into(),
            pnl_cc_style: "match".into(),
            pnl_opacity: 24,
            pnl_blur: 22,
            pnl_radius: 18,
            pnl_tile_shape: "rounded".into(),
            pnl_hide_focus: false,
            exp_enabled: true,
            exp_blur: 16,
            exp_opacity: 14,
            exp_radius: 10,
            exp_drive_shape: "pill".into(),
            exp_icon_style: "pill".into(),
            exp_compact_tabs: false,
            dark_theme: true,
            nav_slide_slot: None,
            desktop_tab_slide_slot: None,
            prefs_tab_slide_slot: None,
            inspector_tab_slide_slot: None,
        }
    }
}

#[derive(Default)]
pub struct Component {
    pub label: String,
    pub id: i32,
    pub enabled: bool,
    pub selected: bool,
    pub hover: bool,
    pub pressed: bool,
    pub focus: bool,
    pub primary: bool,
    pub toggle: bool,
    pub dark: bool,
    pub skip_selected_bg: bool,
    pub value: i32,
    pub low: i32,
    pub high: i32,
    pub image: Option<Arc<Still>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UiPalette {
    pub dark: bool,
    pub bg: u32,
    pub panel: u32,
    pub raised: u32,
    pub text: u32,
    pub text2: u32,
    pub border: u32,
    pub faint: u32,
    pub inv_text: u32,
    pub selected_fill: u32,
    pub selected_border: u32,
    pub selected_text: u32,
}

const fn invert_rgb(c: u32) -> u32 {
    0x00FF_FFFF ^ (c & 0x00FF_FFFF)
}

pub(crate) const DARK_PALETTE: UiPalette = UiPalette {
    dark: true,
    bg: 0x0B0B0B,
    panel: 0x161616,
    raised: 0x242424,
    text: 0xF2F2F2,
    text2: 0x8A8A8A,
    border: 0x2E2E2E,
    faint: 0x565656,
    inv_text: 0x0B0B0B,
    selected_fill: 0x242424,
    selected_border: 0xDCDCDC,
    selected_text: 0xFFFFFF,
};

pub(crate) const WHITE_PALETTE: UiPalette = UiPalette {
    dark: false,
    bg: invert_rgb(DARK_PALETTE.bg),
    panel: invert_rgb(DARK_PALETTE.panel),
    raised: invert_rgb(DARK_PALETTE.raised),
    text: invert_rgb(DARK_PALETTE.text),
    text2: invert_rgb(DARK_PALETTE.text2),
    border: invert_rgb(DARK_PALETTE.border),
    faint: invert_rgb(DARK_PALETTE.faint),
    inv_text: invert_rgb(DARK_PALETTE.inv_text),
    selected_fill: invert_rgb(DARK_PALETTE.selected_fill),
    selected_border: invert_rgb(DARK_PALETTE.selected_border),
    selected_text: invert_rgb(DARK_PALETTE.selected_text),
};

#[inline]
pub(crate) const fn ui_palette(dark: bool) -> UiPalette {
    if dark {
        DARK_PALETTE
    } else {
        WHITE_PALETTE
    }
}

/// Shared selected-state token reused by nav buttons, tabs, segments, tiles, lists, and CTAs.
pub(crate) fn draw_selected_state(
    c: &mut Canvas,
    r: Rect,
    pal: &UiPalette,
    radius: f32,
    focused: bool,
) {
    c.fill(r, pal.selected_fill, radius);
    c.border_rgba(
        r,
        pal.selected_border,
        if focused { 1.0 } else { 0.88 },
        1.1,
        radius,
    );
}

// Legacy monochrome aliases used inside simulated desktop preview stages.
pub(crate) const PURE_BLACK: u32 = 0x0B0B0B;
pub(crate) const SURFACE: u32 = 0x161616;
pub(crate) const WHITE: u32 = 0xF2F2F2;
pub(crate) const INK_DARK: u32 = 0x0B0B0B;

#[cfg(test)]
const PALETTE: &[(&str, u32)] = &[
    ("DARK_BG", DARK_PALETTE.bg),
    ("DARK_PANEL", DARK_PALETTE.panel),
    ("DARK_RAISED", DARK_PALETTE.raised),
    ("DARK_TEXT", DARK_PALETTE.text),
    ("DARK_TEXT2", DARK_PALETTE.text2),
    ("DARK_BORDER", DARK_PALETTE.border),
    ("DARK_SEL_FILL", DARK_PALETTE.selected_fill),
    ("DARK_SEL_BORDER", DARK_PALETTE.selected_border),
    ("DARK_SEL_TEXT", DARK_PALETTE.selected_text),
    ("WHITE_BG", WHITE_PALETTE.bg),
    ("WHITE_PANEL", WHITE_PALETTE.panel),
    ("WHITE_RAISED", WHITE_PALETTE.raised),
    ("WHITE_TEXT", WHITE_PALETTE.text),
    ("WHITE_TEXT2", WHITE_PALETTE.text2),
    ("WHITE_BORDER", WHITE_PALETTE.border),
    ("WHITE_SEL_FILL", WHITE_PALETTE.selected_fill),
    ("WHITE_SEL_BORDER", WHITE_PALETTE.selected_border),
    ("WHITE_SEL_TEXT", WHITE_PALETTE.selected_text),
];

fn whisper_divider_pal(c: &mut Canvas, x1: f32, y: f32, x2: f32, pal: &UiPalette) {
    c.line(x1, y, x2, y, pal.border, 1.0);
}

fn eyebrow_pal(c: &mut Canvas, value: &str, r: Rect, pal: &UiPalette) {
    c.label(value, r, 9.5, pal.text2, true, false);
}

fn chevron(c: &mut Canvas, x: f32, y: f32, color: u32) {
    c.line(x, y, x + 4.0, y + 4.0, color, 1.3);
    c.line(x + 4.0, y + 4.0, x + 8.0, y, color, 1.3);
}

fn plus_icon(c: &mut Canvas, x: f32, y: f32, size: f32, color: u32) {
    c.line(x, y + size / 2.0, x + size, y + size / 2.0, color, 1.5);
    c.line(x + size / 2.0, y, x + size / 2.0, y + size, color, 1.5);
}

fn close_icon(c: &mut Canvas, cx: f32, cy: f32, r: f32, color: u32) {
    c.line(cx - r, cy - r, cx + r, cy + r, color, 1.4);
    c.line(cx + r, cy - r, cx - r, cy + r, color, 1.4);
}

fn refresh_icon(c: &mut Canvas, cx: f32, cy: f32, r: f32, color: u32) {
    let start = -PI * 0.65;
    let end = PI * 0.92;
    let steps = 14;
    let mut px = 0.0;
    let mut py = 0.0;
    for i in 0..=steps {
        let a = start + (end - start) * (i as f32 / steps as f32);
        let x = cx + a.cos() * r;
        let y = cy + a.sin() * r;
        if i > 0 {
            c.line(px, py, x, y, color, 1.5);
        }
        px = x;
        py = y;
    }
    let tip_x = cx + start.cos() * r;
    let tip_y = cy + start.sin() * r;
    c.line(tip_x, tip_y, tip_x - 3.8, tip_y - 1.2, color, 1.5);
    c.line(tip_x, tip_y, tip_x - 0.8, tip_y + 3.8, color, 1.5);
}

fn play_icon(c: &mut Canvas, x: f32, y: f32, size: f32, color: u32) {
    c.line(x, y, x, y + size, color, 1.7);
    c.line(x, y, x + size * 0.82, y + size / 2.0, color, 1.7);
    c.line(x + size * 0.82, y + size / 2.0, x, y + size, color, 1.7);
}

fn film_icon(c: &mut Canvas, cx: f32, cy: f32, size: f32, color: u32) {
    let frame = Rect::new(cx - size / 2.0, cy - size * 0.34, size, size * 0.68);
    c.border(frame, color, 1.2, 4.0);
    play_icon(
        c,
        frame.x + frame.w * 0.40,
        frame.y + frame.h * 0.32,
        frame.h * 0.36,
        color,
    );
}

fn star_icon(c: &mut Canvas, cx: f32, cy: f32, r: f32, color: u32) {
    let mut px = 0.0;
    let mut py = 0.0;
    for index in 0..=10 {
        let angle = -PI / 2.0 + index as f32 * PI / 5.0;
        let radius = if index % 2 != 0 { r * 0.42 } else { r };
        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius;
        if index > 0 {
            c.line(px, py, x, y, color, 1.2);
        }
        px = x;
        py = y;
    }
}

fn pin_icon(c: &mut Canvas, cx: f32, cy: f32, r: f32, color: u32) {
    c.dot(cx, cy - r * 0.45, r * 0.46, color);
    c.line(cx, cy - r * 0.05, cx, cy + r * 0.55, color, 1.3);
    c.line(cx - r * 0.40, cy + r * 0.62, cx + r * 0.40, cy + r * 0.62, color, 1.3);
}

fn nav_icon(c: &mut Canvas, kind: i32, cx: f32, cy: f32, size: f32, color: u32) {
    let x = (cx - size * 0.5).round();
    let y = (cy - size * 0.5).round();
    let cx = cx.round();
    let cy = cy.round();
    let sw = 1.75;
    match kind {
        // Studio: rounded frame + centered crisp play triangle
        0 => {
            c.border(Rect::new(x, y + 2.0, size, size - 4.0), color, sw, 3.0);
            c.line(cx - 2.0, cy - 3.0, cx - 2.0, cy + 3.0, color, sw);
            c.line(cx - 2.0, cy - 3.0, cx + 3.5, cy, color, sw);
            c.line(cx + 3.5, cy, cx - 2.0, cy + 3.0, color, sw);
        }
        // Desktop: sleek wide monitor + subtle taskbar + stand
        3 => {
            c.border(Rect::new(x, y + 1.0, size, size - 6.0), color, sw, 3.0);
            c.line(cx - 4.0, (y + size - 7.5).round() + 0.5, cx + 4.0, (y + size - 7.5).round() + 0.5, color, 1.5);
            c.line(cx, y + size - 5.0, cx, y + size - 2.0, color, sw);
            c.line(cx - 5.0, y + size - 1.5, cx + 5.0, y + size - 1.5, color, sw);
        }
        // Widgets: precision 3-tile bento silhouette
        4 => {
            c.border(Rect::new(x + 1.0, y + 1.0, 7.0, 7.0), color, sw, 2.0);
            c.border(Rect::new(x + 10.0, y + 1.0, 7.0, 7.0), color, sw, 2.0);
            c.dot(x + 13.5, y + 4.5, 1.6, color);
            c.border(Rect::new(x + 1.0, y + 10.0, 16.0, 7.0), color, sw, 2.0);
        }
        // Prefs: three snapped equalizer rails with solid knobs
        _ => {
            let y1 = y + 3.5;
            let y2 = y + 9.5;
            let y3 = y + 15.5;
            c.line(x + 1.0, y1, x + size - 1.0, y1, color, sw);
            c.line(x + 1.0, y2, x + size - 1.0, y2, color, sw);
            c.line(x + 1.0, y3, x + size - 1.0, y3, color, sw);
            c.dot(x + 5.5, y1, 2.3, color);
            c.dot(x + 12.5, y2, 2.3, color);
            c.dot(x + 8.0, y3, 2.3, color);
        }
    }
}

fn fit_glyph(c: &mut Canvas, r: Rect, label: &str, selected: bool, color: u32, pal: &UiPalette) {
    let w = 28.0_f32.min(r.w - 12.0);
    let h = w * 0.52;
    let x = r.x + (r.w - w) / 2.0;
    let y = r.y + 6.0;
    let ink = if selected { pal.selected_text } else { color };
    c.border(
        Rect::new(x, y, w, h),
        if selected { pal.selected_border } else { pal.border },
        1.0,
        2.0,
    );
    match label {
        "Fill" => c.fill(Rect::new(x + 2.2, y + 2.2, w - 4.4, h - 4.4), ink, 1.0),
        "Fit" => c.fill(Rect::new(x + 5.5, y + 3.5, w - 11.0, h - 7.0), ink, 1.0),
        "Center" => c.fill(
            Rect::new(x + w * 0.27, y + h * 0.27, w * 0.46, h * 0.46),
            ink,
            1.0,
        ),
        _ => c.fill(Rect::new(x + 2.0, y + 3.0, w - 4.0, h - 6.0), ink, 1.0),
    }
}

fn taskbar_style_glyph(c: &mut Canvas, r: Rect, id: i32, selected: bool, color: u32, pal: &UiPalette) {
    let fw = 46.0_f32.min(r.w - 16.0);
    let compact = r.h < 47.0;
    let fh = if compact { 16.5 } else { 20.0 };
    let fx = r.x + (r.w - fw) / 2.0;
    let fy = if compact { r.y + 4.5 } else { r.y + 6.0 };
    let ink = if selected { pal.selected_text } else { color };
    c.fill(Rect::new(fx, fy, fw, fh), pal.bg, 4.0);
    c.border(
        Rect::new(fx, fy, fw, fh),
        if selected { pal.selected_border } else { pal.border },
        1.0,
        4.0,
    );
    match id {
        402 => {
            let iy = fy + fh - 5.0;
            for i in 0..4 {
                c.fill(Rect::new(fx + 9.0 + i as f32 * 8.0, iy, 4.2, 2.5), ink, 0.8);
            }
        }
        919 => {
            // Blur: soft translucent full bar along the bottom edge
            let by = fy + fh - 6.5;
            c.fill_rgba(Rect::new(fx + 2.0, by, fw - 4.0, 5.5), ink, 0.14, 2.0);
            c.line_rgba(fx + 3.0, by, fx + fw - 3.0, by, ink, 0.42, 0.7);
            for i in 0..4 {
                c.fill(Rect::new(fx + 9.0 + i as f32 * 8.0, by + 1.8, 4.0, 2.0), ink, 0.75);
            }
        }
        920 => {
            // Acrylic: frosted dense translucent strip with bright specular rim
            let by = fy + fh - 6.5;
            c.fill_rgba(Rect::new(fx + 2.0, by, fw - 4.0, 5.5), ink, 0.28, 2.0);
            c.line_rgba(fx + 3.0, by, fx + fw - 3.0, by, ink, 0.78, 0.9);
            for i in 0..4 {
                c.fill(Rect::new(fx + 9.0 + i as f32 * 8.0, by + 1.8, 4.0, 2.0), ink, 0.90);
            }
        }
        921 => {
            // Obsidian: solid crisp monochrome strip
            let by = fy + fh - 6.5;
            c.fill(Rect::new(fx + 2.0, by, fw - 4.0, 5.5), pal.raised, 1.8);
            c.border_rgba(Rect::new(fx + 2.0, by, fw - 4.0, 5.5), ink, 0.80, 0.8, 1.8);
            for i in 0..4 {
                c.fill(Rect::new(fx + 9.0 + i as f32 * 8.0, by + 1.8, 4.0, 2.0), ink, 0.92);
            }
        }
        403 => {
            let pw = 34.0;
            let px = fx + (fw - pw) / 2.0;
            let py = fy + fh - 8.2;
            c.fill(Rect::new(px, py, pw, 6.0), pal.raised, 3.0);
            c.border_rgba(Rect::new(px, py, pw, 6.0), ink, 0.85, 0.9, 3.0);
            for i in 0..3 {
                c.fill(Rect::new(px + 4.0 + i as f32 * 5.0, py + 2.0, 3.0, 2.0), ink, 0.7);
            }
            c.fill(Rect::new(px + 22.0, py + 2.2, 7.5, 1.6), pal.text2, 0.7);
        }
        404 => {
            let iy = fy + fh - 7.5;
            for i in 0..3 {
                let tx = fx + 8.0 + i as f32 * 6.8;
                c.fill(Rect::new(tx, iy, 4.8, 4.8), pal.raised, 1.2);
                c.border_rgba(Rect::new(tx, iy, 4.8, 4.8), ink, 0.85, 0.8, 1.2);
            }
            for (tx, tw) in [(fx + fw - 14.5, 4.8), (fx + fw - 8.4, 5.4)] {
                c.fill(Rect::new(tx, iy, tw, 4.8), pal.raised, 1.2);
                c.border_rgba(Rect::new(tx, iy, tw, 4.8), ink, 0.85, 0.8, 1.2);
            }
        }
        620 => {
            c.fill(Rect::new(fx + 6.0, fy + fh - 7.5, 19.0, 5.5), pal.raised, 2.7);
            c.border_rgba(Rect::new(fx + 6.0, fy + fh - 7.5, 19.0, 5.5), ink, 0.88, 0.9, 2.7);
            c.fill(Rect::new(fx + fw - 16.0, fy + fh - 7.5, 11.5, 5.5), pal.raised, 2.7);
            c.border_rgba(Rect::new(fx + fw - 16.0, fy + fh - 7.5, 11.5, 5.5), ink, 0.88, 0.9, 2.7);
        }
        621 => {
            c.fill(Rect::new(fx + 7.5, fy + fh - 6.5, 18.0, 6.0), pal.raised, 2.4);
            c.line(fx + 8.5, fy + fh - 6.5, fx + 24.5, fy + fh - 6.5, ink, 1.0);
            c.fill(Rect::new(fx + fw - 14.0, fy + fh - 6.5, 12.0, 6.0), pal.raised, 2.4);
            c.line(fx + fw - 13.0, fy + fh - 6.5, fx + fw - 3.0, fy + fh - 6.5, ink, 1.0);
        }
        _ => {
            let nw = 22.0;
            let nx = fx + (fw - nw) / 2.0;
            c.fill(Rect::new(nx, fy + fh - 7.0, nw, 6.5), pal.bg, 2.6);
            c.border_rgba(Rect::new(nx, fy + fh - 7.0, nw, 6.5), ink, 0.88, 0.9, 2.6);
        }
    }
}

fn start_menu_style_glyph(c: &mut Canvas, r: Rect, id: i32, selected: bool, color: u32, pal: &UiPalette) {
    let fw = 48.0_f32.min(r.w - 16.0);
    let fh = 20.0;
    let fx = r.x + (r.w - fw) / 2.0;
    let fy = r.y + 6.0;
    let ink = if selected { pal.selected_text } else { color };
    c.fill(Rect::new(fx, fy, fw, fh), pal.bg, 4.0);
    c.border(
        Rect::new(fx, fy, fw, fh),
        if selected { pal.selected_border } else { pal.border },
        1.0,
        4.0,
    );
    let (pw, py, ph) = match id {
        465 => (26.0, fy + 2.2, fh - 4.4),
        628 => (24.0, fy + 4.8, fh - 5.2),
        630 => (20.0, fy + 2.8, fh - 5.2),
        _ => (24.0, fy + 2.6, fh - 5.2),
    };
    let px = fx + (fw - pw) / 2.0;
    match id {
        465 => {
            c.fill(Rect::new(px, py, pw, ph), pal.panel, 3.6);
            c.border_rgba(Rect::new(px, py, pw, ph), ink, 0.88, 0.9, 3.6);
        }
        466 => {
            c.fill(Rect::new(px, py, pw, ph), pal.text2, 2.8);
        }
        467 => {
            c.border_rgba(Rect::new(px, py, pw, ph), ink, 0.55, 0.9, 3.0);
        }
        628 => {
            c.fill(Rect::new(px, py, pw, ph), pal.raised, 2.2);
            c.line(px + 2.0, py, px + pw - 2.0, py, ink, 1.3);
        }
        629 => {
            c.border(Rect::new(px, py, pw, ph), ink, 1.15, 1.2);
        }
        _ => {
            c.fill(Rect::new(px, py, pw, ph), pal.bg, 2.2);
            c.border_rgba(Rect::new(px, py, pw, ph), ink, 0.85, 0.9, 2.2);
        }
    }
    let dot_ink = if id == 466 { pal.inv_text } else { ink };
    let sx = px + (pw - 13.6) / 2.0;
    let sy = py + (ph - 6.6) / 2.0;
    for row in 0..2 {
        for col in 0..3 {
            c.fill(Rect::new(sx + col as f32 * 5.2, sy + row as f32 * 4.0, 3.2, 2.4), dot_ink, 0.7);
        }
    }
}

/// Vector app icons for realistic miniature Windows 11 Taskbar & Start Menu previews.
fn mini_win_logo(c: &mut Canvas, cx: f32, cy: f32, size: f32, rgb: u32, alpha: f32) {
    let half = (size - 1.4) * 0.5;
    let x = cx - size * 0.5;
    let y = cy - size * 0.5;
    c.fill_rgba(Rect::new(x, y, half, half), rgb, alpha, 0.9);
    c.fill_rgba(Rect::new(x + half + 1.4, y, half, half), rgb, alpha, 0.9);
    c.fill_rgba(Rect::new(x, y + half + 1.4, half, half), rgb, alpha, 0.9);
    c.fill_rgba(Rect::new(x + half + 1.4, y + half + 1.4, half, half), rgb, alpha, 0.9);
}

fn mini_search_icon(c: &mut Canvas, cx: f32, cy: f32, r: f32, rgb: u32, alpha: f32) {
    c.circle_rgba(cx - 0.8, cy - 0.8, r, rgb, alpha, 1.15);
    c.line_rgba(cx + r * 0.45, cy + r * 0.45, cx + r * 1.35, cy + r * 1.35, rgb, alpha, 1.2);
}

fn mini_vector_app_icon(c: &mut Canvas, kind: usize, cx: f32, cy: f32, s: f32, rgb: u32, alpha: f32) {
    let h = s * 0.5;
    match kind % 12 {
        0 => {
            // Globe / Browser
            c.circle_rgba(cx, cy, h, rgb, alpha, 1.2);
            c.line_rgba(cx - h, cy, cx + h, cy, rgb, alpha * 0.72, 0.9);
            c.line_rgba(cx, cy - h, cx, cy + h, rgb, alpha * 0.72, 0.9);
        }
        1 => {
            // Folder / Files
            c.fill_rgba(Rect::new(cx - h, cy - h * 0.85, h * 0.9, 2.4), rgb, alpha, 0.8);
            c.border_rgba(Rect::new(cx - h, cy - h * 0.45, s, s * 0.72), rgb, alpha, 1.15, 2.0);
        }
        2 => {
            // Code brackets <>
            c.line_rgba(cx - h * 0.25, cy - h * 0.6, cx - h * 0.85, cy, rgb, alpha, 1.25);
            c.line_rgba(cx - h * 0.85, cy, cx - h * 0.25, cy + h * 0.6, rgb, alpha, 1.25);
            c.line_rgba(cx + h * 0.25, cy - h * 0.6, cx + h * 0.85, cy, rgb, alpha, 1.25);
            c.line_rgba(cx + h * 0.85, cy, cx + h * 0.25, cy + h * 0.6, rgb, alpha, 1.25);
        }
        3 => {
            // Terminal >_
            c.border_rgba(Rect::new(cx - h, cy - h * 0.8, s, s * 0.82), rgb, alpha * 0.7, 1.0, 2.0);
            c.line_rgba(cx - h * 0.55, cy - 2.2, cx - 1.2, cy + 0.2, rgb, alpha, 1.15);
            c.line_rgba(cx - 1.2, cy + 0.2, cx - h * 0.55, cy + 2.6, rgb, alpha, 1.15);
            c.line_rgba(cx + 0.4, cy + 2.6, cx + h * 0.55, cy + 2.6, rgb, alpha, 1.15);
        }
        4 => {
            // Music note
            c.dot_rgba(cx - 2.2, cy + 3.0, 2.0, rgb, alpha);
            c.line_rgba(cx - 0.5, cy + 2.8, cx - 0.5, cy - 4.2, rgb, alpha, 1.25);
            c.line_rgba(cx - 0.5, cy - 4.2, cx + 3.6, cy - 3.0, rgb, alpha, 1.25);
            c.line_rgba(cx + 3.6, cy - 3.0, cx + 3.6, cy + 2.0, rgb, alpha, 1.2);
            c.dot_rgba(cx + 1.9, cy + 2.2, 1.9, rgb, alpha);
        }
        5 => {
            // Photos landscape
            c.border_rgba(Rect::new(cx - h, cy - h * 0.75, s, s * 0.78), rgb, alpha, 1.1, 2.0);
            c.dot_rgba(cx - h * 0.35, cy - h * 0.25, 1.1, rgb, alpha);
            c.line_rgba(cx - h + 1.8, cy + h * 0.45, cx + 0.5, cy - 0.4, rgb, alpha, 1.0);
            c.line_rgba(cx + 0.5, cy - 0.4, cx + h - 1.8, cy + h * 0.45, rgb, alpha, 1.0);
        }
        6 => {
            // Notes lines
            c.border_rgba(Rect::new(cx - h * 0.85, cy - h, s * 0.82, s), rgb, alpha * 0.85, 1.05, 1.8);
            for k in 0..3 {
                let ly = cy - 2.6 + k as f32 * 2.6;
                c.line_rgba(cx - 3.2, ly, cx + 3.2, ly, rgb, alpha, 0.9);
            }
        }
        7 => {
            // Settings gear
            c.circle_rgba(cx, cy, h * 0.68, rgb, alpha, 1.3);
            c.dot_rgba(cx, cy, 1.6, rgb, alpha);
        }
        8 => {
            // Mail envelope
            c.border_rgba(Rect::new(cx - h, cy - h * 0.65, s, s * 0.68), rgb, alpha, 1.1, 1.6);
            c.line_rgba(cx - h, cy - h * 0.65, cx, cy + 0.5, rgb, alpha, 1.0);
            c.line_rgba(cx + h, cy - h * 0.65, cx, cy + 0.5, rgb, alpha, 1.0);
        }
        9 => {
            // Calendar
            c.border_rgba(Rect::new(cx - h, cy - h * 0.72, s, s * 0.80), rgb, alpha, 1.1, 1.8);
            c.fill_rgba(Rect::new(cx - h, cy - h * 0.72, s, 2.8), rgb, alpha * 0.85, 1.0);
        }
        10 => {
            // Store bag
            c.border_rgba(Rect::new(cx - h * 0.8, cy - h * 0.35, s * 0.8, s * 0.72), rgb, alpha, 1.1, 1.6);
            c.circle_rgba(cx, cy - h * 0.55, 2.4, rgb, alpha, 1.0);
        }
        _ => {
            // Diamond / App emblem
            c.line_rgba(cx, cy - h, cx + h, cy, rgb, alpha, 1.25);
            c.line_rgba(cx + h, cy, cx, cy + h, rgb, alpha, 1.25);
            c.line_rgba(cx, cy + h, cx - h, cy, rgb, alpha, 1.25);
            c.line_rgba(cx - h, cy, cx, cy - h, rgb, alpha, 1.25);
        }
    }
}

fn mini_tray_cluster(c: &mut Canvas, right_x: f32, cy: f32, rgb: u32, alpha: f32, time_str: &str) {
    c.label_rgba(time_str, Rect::new(right_x - 36.0, cy - 8.0, 32.0, 16.0), 8.2, rgb, alpha, true, true);
    // Battery glyph
    let bx = right_x - 51.0;
    c.border_rgba(Rect::new(bx, cy - 3.2, 11.0, 6.4), rgb, alpha * 0.85, 0.9, 1.4);
    c.fill_rgba(Rect::new(bx + 1.8, cy - 1.6, 6.2, 3.2), rgb, alpha, 0.6);
    c.fill_rgba(Rect::new(bx + 11.4, cy - 1.5, 1.2, 3.0), rgb, alpha * 0.75, 0.5);
    // Speaker glyph
    let sx = right_x - 63.0;
    c.fill_rgba(Rect::new(sx, cy - 2.2, 2.8, 4.4), rgb, alpha, 0.5);
    c.line_rgba(sx + 2.8, cy - 2.0, sx + 5.2, cy - 3.6, rgb, alpha, 1.0);
    c.line_rgba(sx + 2.8, cy + 2.0, sx + 5.2, cy + 3.6, rgb, alpha, 1.0);
    c.line_rgba(sx + 5.2, cy - 3.6, sx + 5.2, cy + 3.6, rgb, alpha, 1.0);
    // Wi-Fi arcs (stacked dots/lines)
    let wx = right_x - 74.0;
    c.dot_rgba(wx, cy + 2.6, 1.0, rgb, alpha);
    c.line_rgba(wx - 2.4, cy + 0.5, wx + 2.4, cy + 0.5, rgb, alpha * 0.85, 1.0);
    c.line_rgba(wx - 4.0, cy - 2.0, wx + 4.0, cy - 2.0, rgb, alpha * 0.75, 1.0);
}

#[allow(clippy::too_many_arguments)]
fn draw_shell_icon(
    c: &mut Canvas,
    icons: &[(String, Option<Arc<Still>>)],
    idx: usize,
    cx: f32,
    cy: f32,
    size: f32,
    fallback_rgb: u32,
    fallback_alpha: f32,
) {
    if let Some((_, Some(still))) = icons.get(idx) {
        let half = size * 0.5;
        c.image_fit_alpha(still, Rect::new(cx - half, cy - half, size, size), "fit", fallback_alpha.clamp(0.25, 1.0));
    } else {
        mini_vector_app_icon(c, idx, cx, cy, (size * 0.72).max(8.0), fallback_rgb, fallback_alpha);
    }
}

#[allow(clippy::too_many_arguments)]
fn fill_flat_bottom_panel(
    c: &mut Canvas,
    rect: Rect,
    rgb: u32,
    alpha: f32,
    top_radius: f32,
    border_rgb: u32,
    border_alpha: f32,
    border_w: f32,
) {
    let r = top_radius.clamp(0.0, (rect.w * 0.5).min(rect.h));
    c.clip(rect);
    let ext = Rect::new(rect.x, rect.y, rect.w, rect.h + r);
    c.fill_rgba(ext, rgb, alpha, r);
    if border_alpha > 0.001 && border_w > 0.0 {
        c.border_rgba(ext, border_rgb, border_alpha, border_w, r);
    }
    c.unclip();
}

fn draw_stage_spec_badge(c: &mut Canvas, stage: Rect, text: &str) {
    let bw = (text.len() as f32 * 5.1 + 20.0).clamp(96.0, stage.w - 24.0);
    let badge = Rect::new(stage.x + 12.0, stage.y + 10.0, bw, 20.0);
    c.fill_rgba(badge, PURE_BLACK, 0.56, 10.0);
    c.border_rgba(badge, WHITE, 0.14, 0.8, 10.0);
    c.label_rgba(
        text,
        Rect::new(badge.x + 8.0, badge.y, badge.w - 16.0, badge.h),
        8.0,
        WHITE,
        0.84,
        true,
        false,
    );
}

fn normalize_tb_style_id(raw: &str) -> &'static str {
    match raw {
        "clear" => "clear",
        "blur" => "blur",
        "acrylic" => "acrylic",
        "opaque" => "opaque",
        "dock" | "pill" | "rail" | "prism" | "unified" => "dock",
        "tiles" | "frame" | "nothing" => "tiles",
        "islands" | "smooth" => "islands",
        "shelf" => "shelf",
        "notch" => "notch",
        _ => "clear",
    }
}

fn tb_style_display_name(id: &str) -> &'static str {
    match id {
        "clear" => "Clear",
        "blur" => "Blur",
        "acrylic" => "Acrylic",
        "opaque" => "Obsidian",
        "dock" => "Unified",
        "tiles" => "Tiles",
        "islands" => "Smooth",
        "shelf" => "Shelf",
        "notch" => "Notch",
        _ => "Clear",
    }
}

fn sm_style_display_name(id: &str) -> &'static str {
    match id {
        "bento" | "floating" | "prism" => "Bento",
        "glass" | "frosted" => "Frosted",
        "clear" | "crystal" => "Crystal",
        "docked" => "Docked",
        "frame" | "nothing" => "Wireframe",
        "obsidian" => "Obsidian",
        _ => "Bento",
    }
}

fn sm_size_display_name(id: &str) -> &'static str {
    match id {
        "standard" | "full" => "Standard",
        "wide" => "Wide",
        _ => "Compact",
    }
}

fn mini_taskbar_strip(c: &mut Canvas, bar: Rect, alpha: f32, radius: f32) {
    c.fill_rgba(bar, PURE_BLACK, alpha, radius);
    c.border_rgba(bar, WHITE, 0.14, 0.9, radius);
    c.catchlight_bar(bar, 0.12, 0.24);
    let cy = bar.y + bar.h * 0.5;
    let cx = bar.x + bar.w * 0.5;
    mini_win_logo(c, cx - 44.0, cy, 9.5, WHITE, 0.90);
    for i in 0..4 {
        mini_vector_app_icon(c, i, cx - 20.0 + i as f32 * 20.0, cy, 9.5, WHITE, if i == 1 { 0.95 } else { 0.48 });
    }
    mini_tray_cluster(c, bar.right() - 4.0, cy, WHITE, 0.78, "00:15");
}

fn mini_taskbar_strip_styled(c: &mut Canvas, stage: Rect, v: &View, tb_y: f32, tb_h: f32) {
    let icons = &v.shell_preview_icons;
    let cx = stage.x + stage.w * 0.5;
    let ay = tb_y + tb_h * 0.5;
    if !v.tb_enabled {
        let bar = Rect::new(stage.x, tb_y, stage.w, tb_h);
        c.fill_rgba(bar, 0x101010, 0.88, 0.0);
        c.line_rgba(bar.x, bar.y, bar.right(), bar.y, WHITE, 0.14, 1.0);
        mini_win_logo(c, cx - 56.0, ay, 9.5, WHITE, 0.92);
        for i in 0..4 {
            draw_shell_icon(c, icons, i, cx - 30.0 + i as f32 * 20.0, ay, 13.0, WHITE, if i == 1 { 0.98 } else { 0.80 });
        }
        mini_tray_cluster(c, bar.right() - 8.0, ay, WHITE, 0.82, "00:15");
        return;
    }
    let style = normalize_tb_style_id(&v.taskbar_style);
    let op = (f32::from(v.tb_opacity.min(100)) / 100.0).clamp(0.0, 1.0);
    let rim_a = (f32::from(v.tb_rim.min(100)) / 100.0).clamp(0.0, 1.0);
    let rad = if v.tb_radius == 0 {
        if style == "clear" { if v.tb_floating { 10.0 } else { 0.0 } } else { 11.0 }
    } else {
        (f32::from(v.tb_radius.min(24)) * 0.52).min(tb_h * 0.5)
    };
    let frost_rgb = if v.tb_adaptive_frost { 0x1F1F1F } else { 0x0F0F0F };
    match style {
        "dock" => {
            let bw = (stage.w * 0.68).min(300.0);
            let bar = Rect::new(cx - bw * 0.5, tb_y - 3.0, bw, tb_h);
            c.fill_rgba(bar, frost_rgb, 0.36 + op * 0.44, rad);
            c.border_rgba(bar, WHITE, (0.18 + rim_a * 0.44).min(0.82), 0.9, rad);
            if rim_a > 0.05 { c.catchlight_bar(bar, 0.14, rim_a * 0.48); }
            mini_win_logo(c, bar.x + 18.0, bar.y + tb_h * 0.5, 9.0, WHITE, 0.94);
            for i in 0..4 {
                draw_shell_icon(c, icons, i, bar.x + 42.0 + i as f32 * 20.0, bar.y + tb_h * 0.5, 13.0, WHITE, if i == 1 { 0.98 } else { 0.85 });
            }
            c.line_rgba(bar.right() - 82.0, bar.y + 6.0, bar.right() - 82.0, bar.bottom() - 6.0, WHITE, 0.18, 0.8);
            mini_tray_cluster(c, bar.right() - 6.0, bar.y + tb_h * 0.5, WHITE, 0.84, "00:15");
        }
        "islands" | "shelf" => {
            let cw = (stage.w * 0.44).min(200.0);
            let tw = 86.0;
            let app_r = Rect::new(cx - cw * 0.5 - 12.0, if style == "shelf" { tb_y + 1.0 } else { tb_y - 3.0 }, cw, tb_h);
            let tray_r = Rect::new(stage.right() - tw - 10.0, app_r.y, tw, tb_h);
            let a = if style == "shelf" { 0.36 + op * 0.42 } else { 0.24 + op * 0.42 };
            if style == "shelf" {
                fill_flat_bottom_panel(c, app_r, frost_rgb, a, rad, WHITE, (0.20 + rim_a * 0.45).min(0.82), 0.9);
                fill_flat_bottom_panel(c, tray_r, frost_rgb, a, rad, WHITE, (0.20 + rim_a * 0.45).min(0.82), 0.9);
                if rim_a > 0.05 {
                    c.line_rgba(app_r.x + rad * 0.5, app_r.y + 0.8, app_r.right() - rad * 0.5, app_r.y + 0.8, WHITE, (0.26 + rim_a * 0.55).min(0.92), 1.1);
                    c.line_rgba(tray_r.x + rad * 0.5, tray_r.y + 0.8, tray_r.right() - rad * 0.5, tray_r.y + 0.8, WHITE, (0.26 + rim_a * 0.55).min(0.92), 1.1);
                }
            } else {
                c.fill_rgba(app_r, frost_rgb, a, rad);
                c.border_rgba(app_r, WHITE, (0.18 + rim_a * 0.45).min(0.82), 0.9, rad);
                c.fill_rgba(tray_r, frost_rgb, a, rad);
                c.border_rgba(tray_r, WHITE, (0.18 + rim_a * 0.45).min(0.82), 0.9, rad);
            }
            let sy = app_r.y + tb_h * 0.5;
            mini_win_logo(c, app_r.x + 16.0, sy, 9.0, WHITE, 0.94);
            for i in 0..4 {
                let ix = app_r.x + 40.0 + i as f32 * 22.0;
                if ix < app_r.right() - 10.0 {
                    draw_shell_icon(c, icons, i, ix, sy, 13.0, WHITE, if i == 1 { 0.98 } else { 0.85 });
                }
            }
            mini_tray_cluster(c, tray_r.right() - 4.0, sy, WHITE, 0.84, "00:15");
        }
        "tiles" => {
            let sy = tb_y + tb_h * 0.5;
            let start_r = Rect::new(cx - 72.0, sy - 10.0, 20.0, 20.0);
            c.fill_rgba(start_r, frost_rgb, 0.30 + op * 0.40, 5.0);
            c.border_rgba(start_r, WHITE, (0.16 + rim_a * 0.40).min(0.75), 0.8, 5.0);
            mini_win_logo(c, start_r.x + 10.0, sy, 9.0, WHITE, 0.94);
            for i in 0..4 {
                let tr = Rect::new(cx - 46.0 + i as f32 * 25.0, sy - 10.0, 20.0, 20.0);
                c.fill_rgba(tr, frost_rgb, 0.30 + op * 0.40, 5.0);
                c.border_rgba(tr, WHITE, (0.16 + rim_a * 0.40).min(0.75), 0.8, 5.0);
                draw_shell_icon(c, icons, i, tr.x + 10.0, sy, 12.5, WHITE, 0.92);
            }
            let tray_r = Rect::new(stage.right() - 88.0, sy - 10.0, 80.0, 20.0);
            c.fill_rgba(tray_r, frost_rgb, 0.30 + op * 0.40, 5.0);
            c.border_rgba(tray_r, WHITE, (0.16 + rim_a * 0.40).min(0.75), 0.8, 5.0);
            mini_tray_cluster(c, tray_r.right() - 3.0, sy, WHITE, 0.84, "00:15");
        }
        "notch" => {
            let bw = (stage.w * 0.62).min(268.0);
            let bar = Rect::new(cx - bw * 0.5, tb_y + 1.0, bw, tb_h);
            // Outward concave bottom bezel flare tabs mimicking the sculpted hardware notch.
            let ear = 8.0;
            c.fill_rgba(Rect::new(bar.x - ear, bar.bottom() - 4.0, ear + 4.0, 4.0), 0x050505, 0.86 + op * 0.12, 2.0);
            c.fill_rgba(Rect::new(bar.right() - 4.0, bar.bottom() - 4.0, ear + 4.0, 4.0), 0x050505, 0.86 + op * 0.12, 2.0);
            fill_flat_bottom_panel(c, bar, 0x050505, 0.88 + op * 0.10, rad, WHITE, (0.18 + rim_a * 0.42).min(0.72), 1.0);
            let sy = bar.y + tb_h * 0.5;
            mini_win_logo(c, bar.x + 18.0, sy, 9.0, WHITE, 0.94);
            for i in 0..4 {
                draw_shell_icon(c, icons, i, bar.x + 42.0 + i as f32 * 20.0, sy, 13.0, WHITE, if i == 1 { 0.98 } else { 0.85 });
            }
            mini_tray_cluster(c, bar.right() - 6.0, sy, WHITE, 0.84, "00:15");
        }
        "blur" | "acrylic" | "opaque" => {
            let is_opaque = style == "opaque";
            let is_acrylic = style == "acrylic";
            let floating = !is_opaque && v.tb_floating;
            let bar = if floating {
                Rect::new(stage.x + 12.0, tb_y - 3.0, stage.w - 24.0, tb_h)
            } else {
                Rect::new(stage.x, tb_y, stage.w, tb_h)
            };
            let fill_a = if is_opaque {
                0.94
            } else if is_acrylic {
                0.38 + op * 0.44
            } else {
                0.18 + op * 0.36
            };
            c.fill_rgba(
                bar,
                if is_opaque { 0x101012 } else { frost_rgb },
                fill_a,
                if floating { rad } else { 0.0 },
            );
            if !v.tb_hide_border || is_acrylic || is_opaque {
                if floating {
                    c.border_rgba(bar, WHITE, (0.14 + rim_a * 0.36).min(0.65), 0.8, rad);
                } else {
                    c.line_rgba(bar.x, bar.y, bar.right(), bar.y, WHITE, 0.22 + rim_a * 0.22, 0.9);
                }
            }
            let sy = bar.y + tb_h * 0.5;
            mini_win_logo(c, cx - 56.0, sy, 9.0, WHITE, 0.95);
            for i in 0..4 {
                draw_shell_icon(c, icons, i, cx - 30.0 + i as f32 * 20.0, sy, 13.0, WHITE, if i == 1 { 0.98 } else { 0.86 });
            }
            mini_tray_cluster(c, bar.right() - 8.0, sy, WHITE, 0.86, "00:15");
        }
        _ => {
            let bar = if v.tb_floating {
                Rect::new(stage.x + 12.0, tb_y - 3.0, stage.w - 24.0, tb_h)
            } else {
                Rect::new(stage.x, tb_y, stage.w, tb_h)
            };
            if op > 0.01 {
                c.fill_rgba(bar, frost_rgb, op * 0.42, if v.tb_floating { rad } else { 0.0 });
            }
            if v.tb_floating && !v.tb_hide_border {
                c.border_rgba(bar, WHITE, (0.12 + rim_a * 0.25).min(0.55), 0.8, rad);
            } else if !v.tb_hide_border {
                c.line_rgba(bar.x, bar.y, bar.right(), bar.y, WHITE, 0.18, 0.8);
            }
            let sy = bar.y + tb_h * 0.5;
            mini_win_logo(c, cx - 56.0, sy, 9.0, WHITE, 0.94);
            for i in 0..4 {
                draw_shell_icon(c, icons, i, cx - 30.0 + i as f32 * 20.0, sy, 13.0, WHITE, if i == 1 { 0.98 } else { 0.85 });
            }
            mini_tray_cluster(c, bar.right() - 8.0, sy, WHITE, 0.84, "00:15");
        }
    }
}

fn draw_taskbar_preview(c: &mut Canvas, stage: Rect, v: &View) {
    let cx = stage.x + stage.w * 0.5;
    let icons = &v.shell_preview_icons;
    let style = normalize_tb_style_id(&v.taskbar_style);
    let op = (f32::from(v.tb_opacity.min(100)) / 100.0).clamp(0.0, 1.0);
    let rim_a = (f32::from(v.tb_rim.min(100)) / 100.0).clamp(0.0, 1.0);
    let bar_h: f32 = if v.tb_compact { 30.0 } else { 40.0 };
    let is_bottom_anchored = matches!(style, "shelf" | "notch");
    let rad = if v.tb_radius == 0 {
        match style {
            "clear" => if v.tb_floating { 12.0 } else { 0.0 },
            "dock" => bar_h * 0.5,
            "tiles" => 8.0,
            "islands" => (bar_h * 0.44).min(16.0),
            "shelf" => 13.0,
            "notch" => 12.0,
            _ => 0.0,
        }
    } else {
        (f32::from(v.tb_radius.min(24)) * 0.65).min(bar_h * 0.5)
    };
    let margin_b = if is_bottom_anchored {
        0.0
    } else if style == "dock" || style == "islands" || (style == "clear" && v.tb_floating) {
        12.0
    } else {
        0.0
    };
    let by = stage.bottom() - margin_b - bar_h;
    let ay = by + bar_h * 0.5;
    let icon_sz = if v.tb_compact { 15.0 } else { 18.0 };

    if !v.tb_enabled {
        let bar = Rect::new(stage.x, stage.bottom() - bar_h, stage.w, bar_h);
        let ny = bar.y + bar.h * 0.5;
        c.fill_rgba(bar, 0x101010, 0.90, 0.0);
        c.line_rgba(bar.x, bar.y, bar.right(), bar.y, WHITE, 0.16, 1.0);
        mini_win_logo(c, cx - 104.0, ny, 11.0, WHITE, 0.92);
        let sbox = Rect::new(cx - 88.0, ny - 9.0, 56.0, 18.0);
        c.fill_rgba(sbox, WHITE, 0.11, 9.0);
        mini_search_icon(c, sbox.x + 9.0, ny, 2.5, WHITE, 0.72);
        c.label_rgba("Search", Rect::new(sbox.x + 16.0, sbox.y, 36.0, 18.0), 7.4, WHITE, 0.68, false, false);
        for i in 0..5 {
            let ix = cx - 14.0 + i as f32 * 26.0;
            draw_shell_icon(c, icons, i, ix, ny, icon_sz, WHITE, 0.88);
            if i == 1 {
                c.fill(Rect::new(ix - 4.5, bar.bottom() - 4.5, 9.0, 2.0), WHITE, 1.0);
            }
        }
        mini_tray_cluster(c, bar.right() - 8.0, ny, WHITE, 0.84, "00:15");
        draw_stage_spec_badge(c, stage, "Native Windows Taskbar");
        return;
    }

    let frost_rgb = if v.tb_adaptive_frost { 0x1E1E1E } else { 0x0E0E0E };
    let border_a = (0.14 + rim_a * 0.56).min(0.88);
    let catch_a = (rim_a * 0.72).clamp(0.0, 0.85);
    let sheen_a = if v.tb_adaptive_frost { 0.16 } else { 0.06 };

    match style {
        "dock" => {
            // Unified Dock: ONE centered floating rounded capsule enclosing apps + divider + tray
            let bw = (stage.w - 28.0).min(388.0);
            let bar = Rect::new(cx - bw * 0.5, by, bw, bar_h);
            c.fill_rgba(Rect::new(bar.x, bar.y + 4.0, bar.w, bar.h), PURE_BLACK, 0.42, rad);
            c.fill_rgba(bar, frost_rgb, 0.46 + op * 0.40, rad);
            if v.tb_adaptive_frost {
                c.fill_vertical(bar, rad, (WHITE, sheen_a), (WHITE, 0.01));
            }
            if rim_a > 0.01 {
                c.border_rgba(bar, WHITE, border_a, 1.0, rad);
                c.catchlight_bar(bar, 0.14, catch_a);
            }
            let start_x = bar.x + 18.0;
            mini_win_logo(c, start_x, ay, 11.0, WHITE, 0.96);
            let sbox = Rect::new(start_x + 14.0, ay - 9.0, 52.0, 18.0);
            c.fill_rgba(sbox, WHITE, 0.12, 9.0);
            mini_search_icon(c, sbox.x + 9.0, ay, 2.5, WHITE, 0.76);
            c.label_rgba("Search", Rect::new(sbox.x + 15.0, sbox.y, 34.0, 18.0), 7.2, WHITE, 0.72, false, false);
            for i in 0..5 {
                let ix = sbox.right() + 18.0 + i as f32 * 28.0;
                if ix < bar.right() - 102.0 {
                    if i == 1 {
                        c.fill_rgba(Rect::new(ix - 12.0, by + 4.0, 24.0, bar_h - 8.0), WHITE, 0.10, 6.0);
                        c.fill(Rect::new(ix - 5.0, bar.bottom() - 4.5, 10.0, 2.0), WHITE, 1.0);
                    }
                    draw_shell_icon(c, icons, i, ix, ay, icon_sz, WHITE, 0.96);
                }
            }
            let div_x = bar.right() - 90.0;
            c.line_rgba(div_x, by + 8.0, div_x, bar.bottom() - 8.0, WHITE, 0.20, 1.0);
            mini_tray_cluster(c, bar.right() - 8.0, ay, WHITE, 0.88, "00:15");
        }
        "tiles" => {
            // Tiles: fully transparent bar backdrop with separate rounded glass cards per icon & tray chip
            let tile_h = (bar_h - 8.0).max(20.0);
            let tile_y = by + (bar_h - tile_h) * 0.5;
            let tr = rad.min(tile_h * 0.44);
            let tile_a = 0.26 + op * 0.44;
            let total_apps_w = 28.0 + 58.0 + 5.0 * 32.0;
            let mut tx = (cx - total_apps_w * 0.5 - 38.0).max(stage.x + 12.0);
            let start_t = Rect::new(tx, tile_y, 26.0, tile_h);
            c.fill_rgba(start_t, frost_rgb, tile_a, tr);
            if rim_a > 0.01 { c.border_rgba(start_t, WHITE, border_a, 0.95, tr); }
            mini_win_logo(c, start_t.x + 13.0, ay, 10.5, WHITE, 0.96);
            tx = start_t.right() + 5.0;

            let sbox = Rect::new(tx, tile_y, 54.0, tile_h);
            c.fill_rgba(sbox, frost_rgb, tile_a, tr);
            if rim_a > 0.01 { c.border_rgba(sbox, WHITE, border_a, 0.95, tr); }
            mini_search_icon(c, sbox.x + 10.0, ay, 2.6, WHITE, 0.78);
            c.label_rgba("Search", Rect::new(sbox.x + 16.0, sbox.y, 34.0, tile_h), 7.2, WHITE, 0.74, false, false);
            tx = sbox.right() + 5.0;

            for i in 0..5 {
                if tx + 27.0 > stage.right() - 108.0 { break; }
                let card = Rect::new(tx, tile_y, 27.0, tile_h);
                c.fill_rgba(card, if i == 1 { 0x262626 } else { frost_rgb }, (tile_a + if i == 1 { 0.14 } else { 0.0 }).min(0.90), tr);
                if v.tb_adaptive_frost {
                    c.fill_vertical(card, tr, (WHITE, sheen_a * 0.8), (WHITE, 0.0));
                }
                if rim_a > 0.01 {
                    c.border_rgba(card, WHITE, if i == 1 { (border_a + 0.18).min(0.95) } else { border_a }, 0.95, tr);
                }
                draw_shell_icon(c, icons, i, card.x + card.w * 0.5, ay, icon_sz - 1.5, WHITE, 0.96);
                if i == 1 {
                    c.fill(Rect::new(card.x + 8.5, card.bottom() - 3.5, 10.0, 2.0), WHITE, 1.0);
                }
                tx += 32.0;
            }
            let status_chip = Rect::new(stage.right() - 100.0, tile_y, 48.0, tile_h);
            let clock_chip = Rect::new(stage.right() - 47.0, tile_y, 36.0, tile_h);
            for chip in [status_chip, clock_chip] {
                c.fill_rgba(chip, frost_rgb, tile_a, tr);
                if rim_a > 0.01 { c.border_rgba(chip, WHITE, border_a, 0.95, tr); }
            }
            // Compact glyphs in status chip
            c.dot_rgba(status_chip.x + 11.0, ay + 2.2, 1.1, WHITE, 0.85);
            c.line_rgba(status_chip.x + 8.0, ay - 1.2, status_chip.x + 14.0, ay - 1.2, WHITE, 0.78, 1.0);
            c.fill_rgba(Rect::new(status_chip.x + 20.0, ay - 2.2, 3.0, 4.4), WHITE, 0.86, 0.5);
            c.border_rgba(Rect::new(status_chip.x + 29.0, ay - 3.2, 11.0, 6.4), WHITE, 0.82, 0.9, 1.4);
            c.fill_rgba(Rect::new(status_chip.x + 31.0, ay - 1.5, 6.0, 3.0), WHITE, 0.90, 0.5);
            c.label_rgba("00:15", clock_chip, 8.0, WHITE, 0.90, true, true);
        }
        "islands" => {
            // Smooth: cohesive centered row of floating glass micro-islands with 3D shadows & luminous rims.
            let pill_h = (bar_h * 0.88).clamp(24.0, 34.0);
            let py = stage.bottom() - margin_b - pill_h;
            let pa = py + pill_h * 0.5;
            let pr = pill_h * 0.5;
            let gap = 6.0;
            let cpu_w = 58.0;
            let ram_w = 50.0;
            let dock_w = (stage.w * 0.36).clamp(112.0, 148.0);
            let tray_w = 62.0;
            let stor_w = 52.0;
            let total_w = cpu_w + ram_w + dock_w + tray_w + stor_w + gap * 4.0;
            let sx = (cx - total_w * 0.5).max(stage.x + 8.0);
            let cpu_r = Rect::new(sx, py, cpu_w, pill_h);
            let ram_r = Rect::new(cpu_r.right() + gap, py, ram_w, pill_h);
            let app_r = Rect::new(ram_r.right() + gap, py, dock_w, pill_h);
            let tray_r = Rect::new(app_r.right() + gap, py, tray_w, pill_h);
            let stor_r = Rect::new(tray_r.right() + gap, py, stor_w, pill_h);
            let a = 0.56 + op * 0.30;
            for r in [cpu_r, ram_r, app_r, tray_r, stor_r] {
                if r.right() > stage.right() - 4.0 {
                    continue;
                }
                c.fill_rgba(Rect::new(r.x - 2.0, r.y + 3.0, r.w + 4.0, r.h + 2.0), PURE_BLACK, 0.34, pr + 2.0);
                c.fill_rgba(Rect::new(r.x, r.y + 1.5, r.w, r.h), PURE_BLACK, 0.30, pr);
                c.fill_rgba(r, 0x101010, a, pr);
                c.fill_vertical(r, pr, (WHITE, 0.09), (WHITE, 0.0));
                if rim_a > 0.01 {
                    c.border_rgba(r, WHITE, (0.18 + rim_a * 0.36).min(0.62), 1.0, pr);
                    c.catchlight_bar(r, 0.14, (rim_a * 0.55).min(0.55));
                }
            }
            // CPU mini pill
            c.label_rgba("41%", Rect::new(cpu_r.x + 5.0, py, 22.0, pill_h), 7.2, WHITE, 0.94, true, false);
            c.line_rgba(cpu_r.x + 28.0, pa + 2.0, cpu_r.x + 34.0, pa - 3.0, WHITE, 0.88, 1.2);
            c.line_rgba(cpu_r.x + 34.0, pa - 3.0, cpu_r.x + 41.0, pa + 1.0, WHITE, 0.88, 1.2);
            c.line_rgba(cpu_r.x + 41.0, pa + 1.0, cpu_r.x + 49.0, pa - 2.0, WHITE, 0.88, 1.2);
            // RAM ring pill
            c.circle_rgba(ram_r.x + 12.0, pa, 6.2, WHITE, 0.18, 1.6);
            c.label_rgba("74%", Rect::new(ram_r.x + 22.0, py, ram_r.w - 26.0, pill_h), 7.2, WHITE, 0.94, true, false);
            // App dock pill
            mini_win_logo(c, app_r.x + 14.0, pa, 9.0, WHITE, 0.96);
            let slots = 5;
            for i in 0..slots {
                let ix = app_r.x + 34.0 + i as f32 * ((app_r.w - 48.0) / slots as f32);
                if ix < app_r.right() - 10.0 {
                    draw_shell_icon(c, icons, i, ix, pa, (icon_sz - 2.0).max(12.0), WHITE, 0.96);
                    if i == 1 {
                        c.fill(Rect::new(ix - 5.0, app_r.bottom() - 4.0, 10.0, 2.0), WHITE, 1.0);
                    }
                }
            }
            // Tray pill
            mini_tray_cluster(c, tray_r.right() - 6.0, pa, WHITE, 0.88, "16:29");
            // Storage ring pill
            if stor_r.right() <= stage.right() - 4.0 {
                c.circle_rgba(stor_r.x + 12.0, pa, 6.2, WHITE, 0.18, 1.6);
                c.label_rgba("296G", Rect::new(stor_r.x + 22.0, py, stor_r.w - 26.0, pill_h), 6.9, WHITE, 0.90, true, false);
            }
        }
        "shelf" => {
            // Shelf: TWO bottom-anchored glass docks flush to bottom with bright top crown catchlight
            let cw = (stage.w * 0.58).min(262.0);
            let tw = 92.0;
            let app_r = Rect::new((cx - cw * 0.5 - 32.0).max(stage.x + 10.0), by, cw, bar_h);
            let tray_r = Rect::new(stage.right() - tw - 10.0, by, tw, bar_h);
            let a = 0.34 + op * 0.42;
            for r in [app_r, tray_r] {
                fill_flat_bottom_panel(c, r, frost_rgb, a, rad, WHITE, if rim_a > 0.01 { border_a } else { 0.0 }, 1.0);
                if v.tb_adaptive_frost {
                    c.clip(r);
                    c.fill_vertical(Rect::new(r.x, r.y, r.w, r.h + rad), rad, (WHITE, sheen_a), (WHITE, 0.0));
                    c.unclip();
                }
                if rim_a > 0.01 {
                    let inset = (rad * 0.55).min(10.0);
                    c.line_rgba(r.x + inset, r.y + 1.0, r.right() - inset, r.y + 1.0, WHITE, (0.28 + rim_a * 0.62).min(0.95), 1.5);
                }
            }
            mini_win_logo(c, app_r.x + 18.0, ay, 10.5, WHITE, 0.96);
            let sbox = Rect::new(app_r.x + 32.0, ay - 8.5, 48.0, 17.0);
            c.fill_rgba(sbox, WHITE, 0.12, 8.5);
            mini_search_icon(c, sbox.x + 8.5, ay, 2.5, WHITE, 0.78);
            c.label_rgba("Search", Rect::new(sbox.x + 14.5, sbox.y, 30.0, 17.0), 7.0, WHITE, 0.72, false, false);
            for i in 0..5 {
                let ix = app_r.x + 97.0 + i as f32 * 28.0;
                if ix < app_r.right() - 14.0 {
                    if i == 1 { c.fill(Rect::new(ix - 4.5, app_r.bottom() - 4.0, 9.0, 2.0), WHITE, 1.0); }
                    draw_shell_icon(c, icons, i, ix, ay, icon_sz, WHITE, 0.96);
                }
            }
            mini_tray_cluster(c, tray_r.right() - 6.0, ay, WHITE, 0.88, "00:15");
        }
        "notch" => {
            // Notch: sleek bottom-anchored dark OLED monolith with concave outward bottom flares
            let bw = (stage.w * 0.68).min(312.0);
            let bar = Rect::new(cx - bw * 0.5, by, bw, bar_h);
            let ear = 11.0;
            // Subtle bottom bezel flare wings sloping outward flush to screen bottom.
            for (fx, flip) in [(bar.x - ear, -1.0f32), (bar.right(), 1.0f32)] {
                let steps = 5;
                for s in 0..steps {
                    let frac = (s + 1) as f32 / steps as f32;
                    let h_step = (frac * frac * 9.0).max(2.0);
                    let w_step = (ear / steps as f32) + 1.5;
                    let sx = if flip < 0.0 {
                        bar.x - (steps - s) as f32 * (ear / steps as f32)
                    } else {
                        fx + s as f32 * (ear / steps as f32) - 0.5
                    };
                    c.fill_rgba(
                        Rect::new(sx, bar.bottom() - h_step, w_step, h_step),
                        0x050505,
                        0.90 + op * 0.08,
                        0.0,
                    );
                }
            }
            fill_flat_bottom_panel(
                c,
                bar,
                0x050505,
                0.90 + op * 0.08,
                rad,
                WHITE,
                if rim_a > 0.01 { (0.20 + rim_a * 0.42).min(0.72) } else { 0.0 },
                1.0,
            );
            if rim_a > 0.01 {
                let inset = (rad * 0.55).min(10.0);
                c.line_rgba(bar.x + inset, bar.y + 1.0, bar.right() - inset, bar.y + 1.0, WHITE, (0.26 + rim_a * 0.48).min(0.78), 1.2);
            }
            mini_win_logo(c, bar.x + 20.0, ay, 10.5, WHITE, 0.96);
            for i in 0..5 {
                let ix = bar.x + 50.0 + i as f32 * 29.0;
                if ix < bar.right() - 92.0 {
                    if i == 1 { c.fill(Rect::new(ix - 4.5, bar.bottom() - 4.0, 9.0, 2.0), WHITE, 1.0); }
                    draw_shell_icon(c, icons, i, ix, ay, icon_sz, WHITE, 0.96);
                }
            }
            mini_tray_cluster(c, bar.right() - 8.0, ay, WHITE, 0.88, "00:15");
        }
        "blur" | "acrylic" | "opaque" => {
            // TranslucentTB-inspired full-bar modes: Blur, Acrylic, and solid Obsidian.
            let is_opaque = style == "opaque";
            let is_acrylic = style == "acrylic";
            let bar = if !is_opaque && v.tb_floating {
                Rect::new(stage.x + 12.0, by, stage.w - 24.0, bar_h)
            } else {
                Rect::new(stage.x, by, stage.w, bar_h)
            };
            let br = if !is_opaque && v.tb_floating { rad } else { 0.0 };
            let fill_rgb = if is_opaque { 0x101012 } else { frost_rgb };
            let fill_a = if is_opaque {
                0.94
            } else if is_acrylic {
                0.42 + op * 0.42
            } else {
                0.20 + op * 0.38
            };
            c.fill_rgba(bar, fill_rgb, fill_a, br);
            if is_acrylic {
                c.fill_vertical(bar, br, (WHITE, sheen_a * 0.85), (WHITE, 0.01));
            }
            if !is_opaque && v.tb_floating && !v.tb_hide_border {
                c.border_rgba(bar, WHITE, (0.14 + rim_a * 0.36).min(0.62), 0.95, br);
                c.catchlight_bar(bar, 0.14, rim_a * 0.44);
            } else if !v.tb_hide_border || is_acrylic || is_opaque {
                c.line_rgba(bar.x, bar.y + 0.5, bar.right(), bar.y + 0.5, WHITE, 0.24 + rim_a * 0.26, 1.0);
            }
            mini_win_logo(c, cx - 102.0, ay, 11.0, WHITE, 0.96);
            let sbox = Rect::new(cx - 86.0, ay - 9.0, 54.0, 18.0);
            c.fill_rgba(sbox, WHITE, 0.12, 9.0);
            mini_search_icon(c, sbox.x + 9.0, ay, 2.5, WHITE, 0.78);
            c.label_rgba("Search", Rect::new(sbox.x + 15.0, sbox.y, 35.0, 18.0), 7.2, WHITE, 0.74, false, false);
            for i in 0..5 {
                let ix = cx - 14.0 + i as f32 * 28.0;
                if i == 1 { c.fill(Rect::new(ix - 4.5, bar.bottom() - 4.5, 9.0, 2.0), WHITE, 1.0); }
                draw_shell_icon(c, icons, i, ix, ay, icon_sz, WHITE, 0.96);
            }
            mini_tray_cluster(c, bar.right() - 8.0, ay, WHITE, 0.88, "00:15");
        }
        _ => {
            // Clear: transparent crystal bar (optional floating capsule & optional top line)
            let bar = if v.tb_floating {
                Rect::new(stage.x + 12.0, by, stage.w - 24.0, bar_h)
            } else {
                Rect::new(stage.x, by, stage.w, bar_h)
            };
            let clear_r = if v.tb_floating { rad } else { 0.0 };
            if op > 0.005 {
                c.fill_rgba(bar, frost_rgb, (op * 0.42).min(0.45), clear_r);
            }
            if v.tb_floating && !v.tb_hide_border {
                c.border_rgba(bar, WHITE, (0.10 + rim_a * 0.32).min(0.55), 0.9, clear_r);
                c.catchlight_bar(bar, 0.14, rim_a * 0.36);
            } else if !v.tb_hide_border {
                c.line_rgba(bar.x, bar.y + 0.5, bar.right(), bar.y + 0.5, WHITE, 0.22 + rim_a * 0.25, 1.0);
            }
            mini_win_logo(c, cx - 102.0, ay, 11.0, WHITE, 0.96);
            let sbox = Rect::new(cx - 86.0, ay - 9.0, 54.0, 18.0);
            c.fill_rgba(sbox, WHITE, 0.12, 9.0);
            mini_search_icon(c, sbox.x + 9.0, ay, 2.5, WHITE, 0.78);
            c.label_rgba("Search", Rect::new(sbox.x + 15.0, sbox.y, 35.0, 18.0), 7.2, WHITE, 0.74, false, false);
            for i in 0..5 {
                let ix = cx - 14.0 + i as f32 * 28.0;
                if i == 1 { c.fill(Rect::new(ix - 4.5, bar.bottom() - 4.5, 9.0, 2.0), WHITE, 1.0); }
                draw_shell_icon(c, icons, i, ix, ay, icon_sz, WHITE, 0.96);
            }
            mini_tray_cluster(c, bar.right() - 8.0, ay, WHITE, 0.88, "00:15");
        }
    }

    let mut badge = format!(
        "{}  ·  {}%  ·  {}{}",
        tb_style_display_name(style),
        v.tb_opacity,
        if v.tb_compact { "Compact" } else { "Standard" },
        if v.tb_solid_maximized { "  ·  Solid on Max" } else { "" }
    );
    if v.tb_radius > 0 && (style != "clear" || v.tb_floating) {
        badge.push_str(&format!("  ·  {}px", v.tb_radius));
    }
    draw_stage_spec_badge(c, stage, &badge);
}

fn draw_start_menu_preview(c: &mut Canvas, stage: Rect, v: &View) {
    let cx = stage.x + stage.w * 0.5;
    let icons = &v.shell_preview_icons;
    let op = (f32::from(v.sm_opacity.min(100)) / 100.0).clamp(0.0, 1.0);
    let style_id = match v.sm_style.as_str() {
        "glass" | "frosted" => "glass",
        "clear" | "crystal" => "clear",
        "docked" => "docked",
        "frame" | "nothing" => "frame",
        "obsidian" => "obsidian",
        _ => "bento",
    };
    let size_id = match v.sm_size.as_str() {
        "standard" | "full" => "standard",
        "wide" => "wide",
        _ => "compact",
    };
    let is_frosted = style_id == "glass";
    let is_bento = style_id == "bento";
    let is_docked = style_id == "docked";
    let is_frame = style_id == "frame";
    let is_obsidian = style_id == "obsidian";
    let is_clear = style_id == "clear";

    let raw_r = f32::from(v.sm_radius.min(28)) * 0.58;
    let r = if is_frame {
        3.0
    } else if is_bento {
        raw_r.max(13.0)
    } else {
        raw_r.max(2.0)
    };
    let gap = if is_docked {
        0.0
    } else {
        (f32::from(v.sm_float_gap.min(24)) * 0.80).clamp(0.0, 20.0)
    };
    let tb_h = if v.tb_compact { 24.0 } else { 28.0 };
    let tb_y = stage.bottom() - tb_h - 4.0;
    let max_h = (tb_y - stage.y - 36.0 - gap).max(120.0);

    let (w_frac, h_pref, cols): (f32, f32, usize) = if is_obsidian {
        match size_id {
            "wide" => (0.74, 218.0, 6),
            "standard" => (0.62, 206.0, 5),
            _ => (0.52, 188.0, 4),
        }
    } else if is_bento {
        match size_id {
            "wide" => (0.84, 224.0, 6),
            "standard" => (0.74, 212.0, 5),
            _ => (0.62, 196.0, 4),
        }
    } else {
        match size_id {
            "wide" => (0.82, 220.0, 6),
            "standard" => (0.70, 208.0, 5),
            _ => (0.58, 190.0, 4),
        }
    };
    let pw = (stage.w * w_frac).min(stage.w - 28.0);
    let ph = h_pref.min(max_h);
    let px = cx - pw * 0.5;
    let py = if is_docked {
        (tb_y - ph + 1.0).max(stage.y + 34.0)
    } else {
        (tb_y - 8.0 - gap - ph).max(stage.y + 34.0)
    };
    let card = Rect::new(px, py, pw, ph);

    let blur_f = (f32::from(v.sm_blur.min(40)) / 40.0).clamp(0.0, 1.0);
    let (base_rgb, fill_a, border_a, border_w, ink) = if !v.sm_enabled {
        (0x141414, 0.88, 0.22, 1.0, WHITE)
    } else if is_frosted {
        // Creamy bokeh frosted glass with high-contrast dark ink
        (0xE6E6E6, (0.34 + op * 0.36 + blur_f * 0.14).clamp(0.32, 0.86), 0.72, 1.0, INK_DARK)
    } else if is_clear {
        // Crystal ultra-translucent glass showing wallpaper cleanly through
        (0x161616, (0.08 + op * 0.26 + blur_f * 0.08).clamp(0.08, 0.44), 0.46, 0.9, WHITE)
    } else if is_obsidian {
        // Matte pitch-black OLED monolith
        (0x060606, 0.96, 0.18, 1.0, WHITE)
    } else if is_frame {
        // Crisp sharp white wireframe
        (0x0C0C0C, 0.26 + op * 0.34 + blur_f * 0.08, 0.92, 1.8, WHITE)
    } else if is_docked {
        // Bottom-docked flat base glass with bright top crown
        (0x101010, (0.42 + op * 0.34 + blur_f * 0.12).clamp(0.40, 0.88), 0.26, 1.0, WHITE)
    } else {
        // Bento floating glass panel
        (0x111111, (0.46 + op * 0.32 + blur_f * 0.10).clamp(0.44, 0.88), 0.26, 1.0, WHITE)
    };

    if !is_docked {
        c.fill_rgba(Rect::new(px + 2.0, py + 6.0, pw, ph), PURE_BLACK, 0.46, r);
    }
    if is_docked {
        fill_flat_bottom_panel(c, card, base_rgb, fill_a, r, WHITE, border_a, border_w);
        let inset = (r * 0.55).min(12.0);
        c.line_rgba(px + inset, py + 1.2, card.right() - inset, py + 1.2, WHITE, 0.86, 1.8);
    } else {
        c.fill_rgba(card, base_rgb, fill_a, r);
        c.border_rgba(card, WHITE, border_a, border_w, r);
        if is_frosted {
            c.fill_vertical(card, r, (WHITE, 0.26), (WHITE, 0.02));
        }
        if !is_frame && !is_obsidian {
            c.catchlight_bar(card, 0.14, if is_frosted { 0.85 } else if is_clear { 0.55 } else { 0.36 });
        }
    }

    let mut cur_y = py + 10.0;
    if !v.sm_hide_search {
        let sb = Rect::new(px + 12.0, cur_y, pw - 24.0, 19.0);
        let sb_rad = if is_frame { 2.0 } else { 9.5 };
        c.fill_rgba(sb, ink, if is_frosted { 0.12 } else { 0.09 }, sb_rad);
        if is_frame || is_bento {
            c.border_rgba(sb, ink, if is_frame { 0.45 } else { 0.16 }, 0.8, sb_rad);
        }
        mini_search_icon(c, sb.x + 10.0, sb.y + 9.5, 2.8, ink, 0.68);
        c.label_rgba(
            "Search apps, settings, files",
            Rect::new(sb.x + 20.0, sb.y, sb.w - 28.0, sb.h),
            7.8,
            ink,
            0.66,
            false,
            false,
        );
        cur_y += 26.0;
    }

    let footer_h = if v.sm_hide_footer { 0.0 } else { 24.0 };
    let rec_reserve = if v.sm_hide_rec { 0.0 } else { 42.0 };
    let pinned_avail_h = (card.bottom() - footer_h - rec_reserve - cur_y - 6.0).max(56.0);
    let pinned_card = Rect::new(px + 10.0, cur_y, pw - 20.0, pinned_avail_h);
    let show_cards = (is_bento || v.sm_pinned_cards) && v.sm_enabled;
    let hide_hdrs = v.sm_hide_headers && v.sm_enabled;
    if show_cards {
        c.fill_rgba(pinned_card, WHITE, 0.05, 10.0);
        c.border_rgba(pinned_card, WHITE, 0.11, 0.8, 10.0);
    }

    if !hide_hdrs {
        c.label_rgba("Pinned", Rect::new(px + 16.0, cur_y + 4.0, 60.0, 12.0), 7.8, ink, 0.90, true, false);
    }
    if !v.sm_hide_all_apps {
        let all_r = Rect::new(card.right() - 48.0, cur_y + 3.0, 34.0, 13.0);
        if show_cards {
            c.fill_rgba(all_r, WHITE, 0.09, 6.5);
        }
        c.label_rgba("All ›", all_r, 7.2, ink, 0.72, false, true);
    }
    cur_y += if !hide_hdrs || !v.sm_hide_all_apps { 18.0 } else { 6.0 };

    let default_names = [
        "Files", "Browser", "Terminal", "Settings",
        "Notepad", "KRACK", "TaskMgr", "Calc",
        "App 9", "App 10", "App 11", "App 12",
    ];
    let inner_h = (pinned_card.bottom() - cur_y - 4.0).max(30.0);
    let want_rows = if v.sm_hide_rec { 3 } else { 2 };
    let total_rows = if inner_h >= 84.0 { want_rows } else { want_rows.min(2) };
    let cell_w = (pw - 28.0) / cols as f32;
    let cell_h = (inner_h / total_rows as f32).clamp(24.0, 34.0);
    for r_i in 0..total_rows {
        for c_i in 0..cols {
            let idx = r_i * cols + c_i;
            if idx >= 12 { break; }
            let icx = px + 14.0 + cell_w * (c_i as f32 + 0.5);
            let icy = cur_y + r_i as f32 * cell_h + 9.0;
            if icy + 12.0 > card.bottom() - footer_h - rec_reserve { break; }
            draw_shell_icon(c, icons, idx, icx, icy, 15.5, ink, 0.96);
            let raw_lbl = icons
                .get(idx)
                .map(|(lbl, _)| lbl.as_str())
                .unwrap_or(default_names[idx]);
            let short_lbl: String = raw_lbl.chars().take(9).collect();
            c.label_rgba(
                &short_lbl,
                Rect::new(px + 14.0 + c_i as f32 * cell_w, icy + 9.0, cell_w, 10.0),
                6.4,
                ink,
                0.76,
                false,
                true,
            );
        }
    }

    let rec_y = pinned_card.bottom() + 6.0;
    if !v.sm_hide_rec && rec_y + 32.0 <= card.bottom() - footer_h {
        let rec_box = Rect::new(px + 10.0, rec_y, pw - 20.0, (card.bottom() - footer_h - rec_y - 4.0).min(36.0));
        if show_cards {
            c.fill_rgba(rec_box, WHITE, 0.05, 9.0);
            c.border_rgba(rec_box, WHITE, 0.11, 0.8, 9.0);
        } else {
            c.line_rgba(px + 14.0, rec_y - 2.0, card.right() - 14.0, rec_y - 2.0, ink, 0.14, 0.9);
        }
        if !hide_hdrs {
            c.label_rgba("Recommended", Rect::new(px + 16.0, rec_y + 2.0, 80.0, 11.0), 7.2, ink, 0.82, true, false);
        }
        let rec_docs = ["Setup Guide.md", "Wallpaper.mp4"];
        for (k, doc) in rec_docs.iter().enumerate() {
            let rx = px + 16.0 + k as f32 * ((pw - 32.0) * 0.52);
            let ry = rec_y + 15.0;
            draw_shell_icon(c, icons, k + 4, rx + 7.0, ry + 7.0, 12.0, ink, 0.88);
            c.label_rgba(doc, Rect::new(rx + 18.0, ry, pw * 0.36, 14.0), 6.8, ink, 0.78, false, false);
        }
    }

    if !v.sm_hide_footer {
        let fy = card.bottom() - footer_h;
        if is_docked {
            c.fill_rgba(Rect::new(px + 1.0, fy, pw - 2.0, footer_h - 1.0), ink, if is_frosted { 0.08 } else { 0.05 }, 0.0);
        } else {
            c.fill_rgba(Rect::new(px + 1.0, fy, pw - 2.0, footer_h - 1.0), ink, if is_frosted { 0.08 } else { 0.05 }, r.min(9.0));
        }
        c.line_rgba(px + 10.0, fy, card.right() - 10.0, fy, ink, 0.12, 0.8);
        c.dot_rgba(px + 19.0, fy + footer_h * 0.5, 5.8, ink, 0.24);
        c.dot_rgba(px + 19.0, fy + footer_h * 0.5, 2.6, ink, 0.88);
        let user_lbl = if v.sm_username.trim().is_empty() { "User" } else { v.sm_username.trim() };
        c.label_rgba(user_lbl, Rect::new(px + 30.0, fy, (pw - 70.0).max(40.0), footer_h), 7.6, ink, 0.86, true, false);
        mini_power_icon(c, card.right() - 19.0, fy + footer_h * 0.5, 4.0, ink, 0.86);
    }

    mini_taskbar_strip_styled(c, stage, v, tb_y, tb_h);
    let badge = if !v.sm_enabled {
        "Native Windows Start Menu".to_string()
    } else {
        format!(
            "{}  ·  {}  ·  {}%  ·  Blur {}px{}",
            sm_style_display_name(style_id),
            sm_size_display_name(size_id),
            v.sm_opacity,
            v.sm_blur,
            if !is_frame && v.sm_radius > 0 {
                format!("  ·  {}px", v.sm_radius)
            } else {
                String::new()
            }
        )
    };
    draw_stage_spec_badge(c, stage, &badge);
}

fn mini_power_icon(c: &mut Canvas, cx: f32, cy: f32, r: f32, rgb: u32, alpha: f32) {
    c.circle_rgba(cx, cy + 0.5, r, rgb, alpha, 1.25);
    c.line_rgba(cx, cy - r - 1.2, cx, cy, rgb, alpha, 1.25);
}

fn switch_control(c: &mut Canvas, r: Rect, on: bool, enabled: bool, pal: &UiPalette) {
    let track_w = 36.0;
    let track_h = 20.0;
    let track = Rect::new(
        r.x + r.w - track_w - 4.0,
        r.y + (r.h - track_h) / 2.0,
        track_w,
        track_h,
    );
    if on && enabled {
        draw_selected_state(c, track, pal, track_h * 0.5, false);
    } else {
        c.fill(track, pal.panel, track_h * 0.5);
        c.border(track, pal.border, 1.0, track_h * 0.5);
    }
    let kx = track.x
        + if on {
            track_w - track_h * 0.5
        } else {
            track_h * 0.5
        };
    c.dot(
        kx,
        track.y + track_h * 0.5,
        6.2,
        if !enabled {
            pal.faint
        } else if on {
            pal.selected_text
        } else {
            pal.text2
        },
    );
}

pub fn telemetry_pill_w(telemetry: &str, update_version: &str, s: &Scene, header_right: f32) -> f32 {
    if telemetry.is_empty() {
        0.0
    } else {
        let pills_w = if update_version.is_empty() {
            0.0
        } else {
            update_pill_w(update_version) + 10.0
        };
        let max_room = (header_right - s.center.x - pills_w - 210.0).max(0.0);
        if max_room < 110.0 {
            0.0
        } else {
            (telemetry.len() as f32 * 5.6 + 26.0).clamp(112.0, max_room)
        }
    }
}

pub fn update_pill_w(version_short: &str) -> f32 {
    (version_short.len() as f32 * 6.8 + 84.0).clamp(108.0, 148.0)
}

pub fn shell(c: &mut Canvas, s: &Scene, v: &View) {
    let pal = ui_palette(v.dark_theme);
    // 1. Flat monochrome workspace background (#0B0B0B Dark / #F4F4F4 White)
    c.fill(Rect::new(0.0, 0.0, s.width, s.height), pal.bg, 0.0);

    // Top bar uses exact workspace background color with zero accent
    c.fill(Rect::new(s.rail.right(), 0.0, s.width - s.rail.w, 56.0), pal.bg, 0.0);

    // 2. Left Navigation Rail (#161616 / #E9E9E9) with 1px divider
    c.fill(s.rail, pal.panel, 0.0);
    c.line(s.rail.right(), 0.0, s.rail.right(), s.height, pal.border, 1.0);
    if let Some(slot) = v.nav_slide_slot {
        let nav_x = ((s.rail.w - 52.0) * 0.5).max(4.0);
        let nav_y = 20.0 + slot.clamp(0.0, 3.0) * 58.0;
        draw_selected_state(c, Rect::new(nav_x, nav_y, 52.0, 50.0), &pal, 12.0, false);
        c.fill(
            Rect::new((nav_x - 6.0).max(2.0), nav_y + 12.0, 2.5, 26.0),
            pal.selected_border,
            1.2,
        );
    }
    c.label(
        &krack_core::build::short_version(),
        Rect::new(0.0, s.height - 28.0, s.rail.w, 18.0),
        9.5,
        pal.text2,
        false,
        true,
    );

    // 4. Context-aware Library Drawer (ONLY on Studio)
    if s.has_library {
        let lib_x = s.rail.right();
        let lib_w = s.sidebar.w - lib_x;
        c.fill(Rect::new(lib_x, 0.0, lib_w, s.height), pal.panel, 0.0);
        c.line(s.sidebar.right(), 0.0, s.sidebar.right(), s.height, pal.border, 1.0);
        c.label(
            "Library",
            Rect::new(lib_x + 16.0, s.library_title_y, lib_w - 68.0, 20.0),
            12.0,
            pal.text,
            true,
            false,
        );
        c.label(
            &v.library_count.to_string(),
            Rect::new(s.sidebar.right() - 48.0, s.library_title_y, 34.0, 20.0),
            10.0,
            pal.text2,
            false,
            true,
        );
        whisper_divider_pal(c, lib_x + 14.0, s.search_y + 70.0, s.sidebar.right() - 14.0, &pal);

        if v.library_count == 0 {
            let empty = Rect::new(lib_x + 14.0, s.list_y, lib_w - 28.0, s.list_h);
            let (head, sub) = if v.library_total > 0 {
                ("No matches", "Clear search or filter")
            } else {
                ("Empty library", "Drop a file or click Add")
            };
            let mid = empty.y + empty.h * 0.5;
            film_icon(c, empty.x + empty.w / 2.0, mid - 18.0, 26.0, pal.faint);
            c.label(head, Rect::new(empty.x + 8.0, mid + 4.0, empty.w - 16.0, 18.0), 11.5, pal.text, false, true);
            c.label(sub, Rect::new(empty.x + 8.0, mid + 22.0, empty.w - 16.0, 16.0), 9.5, pal.text2, false, true);
        }
    }

    // 5. Monochrome Workspace Top Header
    let (title, subtitle) = match v.page {
        PAGE_WALLPAPER => ("Studio", "Library, preview & playback"),
        PAGE_DESKTOP => ("Desktop", "Taskbar, Start, Panels & Island"),
        PAGE_WIDGETS => ("Widgets", "Minimal clocks, stats & GitHub heatmap"),
        _ => ("Preferences", "Profiles, auto-pause, hotkeys & rules"),
    };
    let header_right = s.right.right();
    let pill_w = telemetry_pill_w(&v.telemetry, &v.update_version, s, header_right);
    let reserve_right = if v.update_version.is_empty() {
        0.0
    } else {
        update_pill_w(&v.update_version) + 10.0
    } + if pill_w > 0.0 { pill_w + 10.0 } else { 0.0 };
    let title_w = (header_right - s.center.x - reserve_right).max(110.0);
    c.label(title, Rect::new(s.center.x, 8.0, title_w, 28.0), 21.0, pal.text, true, false);
    c.label(
        subtitle,
        Rect::new(
            s.center.x,
            34.0,
            (title_w + 80.0).min(header_right - s.center.x - reserve_right + 12.0).max(120.0),
            16.0,
        ),
        10.5,
        pal.text2,
        false,
        false,
    );

    // Status pill: muted grey fill/border/text with zero accent
    if pill_w > 0.0 {
        let pill = Rect::new(header_right - pill_w, 15.0, pill_w, 28.0);
        c.fill(pill, pal.panel, 14.0);
        c.border(pill, pal.border, 1.0, 14.0);
        c.dot(pill.x + 12.0, pill.y + pill.h * 0.5, 2.6, pal.text2);
        c.label(
            &v.telemetry,
            Rect::new(pill.x + 21.0, pill.y + 1.0, pill.w - 30.0, pill.h - 2.0),
            9.5,
            pal.text2,
            false,
            false,
        );
    }

    // 6. Tab strips container background (#161616 / #E9E9E9) + divider + sliding active pill
    if v.page == PAGE_DESKTOP && s.desktop_tabs_bar.w > 10.0 {
        c.fill(s.desktop_tabs_bar, pal.panel, 10.0);
        c.border(s.desktop_tabs_bar, pal.border, 1.0, 10.0);
        if let Some(slot) = v.desktop_tab_slide_slot {
            let tab_w = (s.desktop_tabs_bar.w - 24.0) / 5.0;
            let x = s.desktop_tabs_bar.x + 4.0 + slot.clamp(0.0, 4.0) * (tab_w + 4.0);
            draw_selected_state(
                c,
                Rect::new(x, s.desktop_tabs_bar.y + 3.0, tab_w, 28.0),
                &pal,
                8.0,
                false,
            );
        }
    } else if v.page == PAGE_PREFERENCES && s.prefs_tabs_bar.w > 10.0 {
        c.fill(s.prefs_tabs_bar, pal.panel, 10.0);
        c.border(s.prefs_tabs_bar, pal.border, 1.0, 10.0);
        if let Some(slot) = v.prefs_tab_slide_slot {
            let pt_w = (s.prefs_tabs_bar.w - 4.0) / 2.0;
            let x = s.prefs_tabs_bar.x + slot.clamp(0.0, 1.0) * (pt_w + 4.0);
            draw_selected_state(
                c,
                Rect::new(x, s.prefs_tabs_bar.y + 2.0, pt_w, 28.0),
                &pal,
                8.0,
                false,
            );
        }
    }

    // 7. Panel surfaces (#161616 / #E9E9E9) for inspector & preferences cards
    let right_box = Rect::new(s.right.x, s.right.y, s.right.w, s.right.h);
    c.fill(right_box, pal.panel, 14.0);
    c.border(right_box, pal.border, 1.0, 14.0);
    if v.page == PAGE_PREFERENCES {
        let center_box = Rect::new(s.center.x, s.center.y, s.center.w, s.center.h);
        c.fill(center_box, pal.panel, 14.0);
        c.border(center_box, pal.border, 1.0, 14.0);
    }
}

fn draw_checkmark(c: &mut Canvas, r: Rect, rgb: u32, alpha: f32, width: f32) {
    let x1 = r.x + r.w * 0.24;
    let y1 = r.y + r.h * 0.52;
    let x2 = r.x + r.w * 0.44;
    let y2 = r.y + r.h * 0.72;
    let x3 = r.x + r.w * 0.78;
    let y3 = r.y + r.h * 0.30;
    c.line_rgba(x1, y1, x2, y2, rgb, alpha, width);
    c.line_rgba(x2, y2, x3, y3, rgb, alpha, width);
}

pub fn auto_opt_footer_pill(
    c: &mut Canvas,
    r: Rect,
    v: &Component,
    on: bool,
    cinema_override: bool,
) {
    let pal = ui_palette(v.dark);
    let hover = v.enabled && (v.hover || v.pressed);
    let dim = if v.enabled { 1.0 } else { 0.45 };
    if on && !cinema_override {
        draw_selected_state(c, r, &pal, 10.0, v.focus);
    } else if hover {
        c.fill(r, pal.raised, 10.0);
        c.border(r, pal.border, 1.0, 10.0);
    } else {
        c.fill(r, pal.panel, 10.0);
        c.border(r, pal.border, 1.0, 10.0);
    }
    if v.focus && !(on && !cinema_override) {
        c.border(r, pal.selected_border, 1.2, 10.0);
    }

    let box_sz = 18.0;
    let cb = Rect::new(r.x + 10.0, r.y + (r.h - box_sz) * 0.5, box_sz, box_sz);
    if on && !cinema_override {
        c.fill(cb, pal.selected_text, 5.0);
        draw_checkmark(c, cb, pal.inv_text, 1.0 * dim, 2.0);
    } else if on && cinema_override {
        c.fill(cb, pal.raised, 5.0);
        c.border(cb, pal.text2, 1.0, 5.0);
        c.dot(cb.x + cb.w * 0.5, cb.y + cb.h * 0.5, 2.8, pal.text2);
    } else {
        c.fill(cb, pal.bg, 5.0);
        c.border(cb, pal.text2, 1.0, 5.0);
    }

    let tx = cb.right() + 9.0;
    let tw = (r.right() - tx - 8.0).max(60.0);
    c.label(
        "Auto-Optimize",
        Rect::new(tx, r.y + 4.0, tw, 15.0),
        10.6,
        if on { pal.selected_text } else { pal.text },
        true,
        false,
    );
    let sub = if on && cinema_override {
        "Cinema · raw"
    } else if on {
        "1080p · 30 FPS"
    } else {
        "Original file"
    };
    c.label(
        sub,
        Rect::new(tx, r.y + 18.5, tw, 13.0),
        8.6,
        pal.text2,
        false,
        false,
    );
}

pub fn update_pill(c: &mut Canvas, r: Rect, v: &Component, _glow: f32) {
    let pal = ui_palette(v.dark);
    let hover = v.hover || v.pressed;
    c.fill(r, if hover { pal.raised } else { pal.panel }, 14.0);
    c.border(r, if hover { pal.selected_border } else { pal.border }, 1.1, 14.0);
    c.dot(r.x + 13.0, r.y + r.h * 0.5, 2.7, pal.text2);
    let text = if v.label.is_empty() {
        "Update ↗".to_string()
    } else {
        format!("Update {} ↗", v.label)
    };
    c.label(&text, Rect::new(r.x + 21.0, r.y, r.w - 27.0, r.h), 10.5, pal.text, true, true);
}

fn draw_stage_backdrop(c: &mut Canvas, stage: Rect, still: Option<&Arc<Still>>, dim: f32) {
    c.fill_rgba(Rect::new(stage.x, stage.y + 5.0, stage.w, stage.h), PURE_BLACK, 0.50, 16.0);
    c.fill_vertical(stage, 16.0, (0x121212, 0.96), (0x060606, 0.98));
    c.clip(stage);
    if let Some(img) = still {
        c.image_fit_alpha(img, stage, "fill", 1.0 - dim);
        c.fill_vertical(stage, 0.0, (PURE_BLACK, dim * 0.72), (PURE_BLACK, (dim + 0.18).min(0.82)));
    } else {
        c.fill_radial_light(
            stage,
            stage.x + stage.w * 0.5,
            stage.y + stage.h * 0.22,
            stage.w * 0.58,
            stage.h * 0.48,
            (WHITE, 0.14),
            (WHITE, 0.04),
            (WHITE, 0.0),
        );
        let horizon = stage.y + stage.h * 0.72;
        c.fill_vertical(
            Rect::new(stage.x, horizon, stage.w, stage.bottom() - horizon),
            0.0,
            (0x161616, 0.90),
            (0x050505, 0.96),
        );
        c.line_rgba(stage.x, horizon, stage.right(), horizon, WHITE, 0.12, 1.0);
    }
}

/// Photorealistic interactive previews inside `scene.desktop_preview` on all 5 Desktop tabs.
fn desktop_live_preview(c: &mut Canvas, stage: Rect, v: &View) {
    draw_stage_backdrop(c, stage, v.preview.as_ref(), 0.28);

    match v.inspector_tab {
        DESKTOP_TAB_START_MENU => draw_start_menu_preview(c, stage, v),
        DESKTOP_TAB_SHELL_PANELS => draw_shell_panels_preview(c, stage, v),
        DESKTOP_TAB_EXPLORER => draw_explorer_preview(c, stage, v),
        DESKTOP_TAB_TOP_BAR | DESKTOP_TAB_TOP_BAR_BEHAVIOR => {
            // Photorealistic previews for ALL 6 distinct Island Types & Anchor Positions
            let sc = (f32::from(v.top_bar_scale.clamp(80, 130)) / 100.0).clamp(0.8, 1.3);
            let mode = v.top_bar_mode.as_str();
            let pos = v.top_bar_position.as_str();
            let is_bottom = matches!(pos, "bottom-left" | "bottom-center" | "bottom-right")
                || (pos == "custom" && v.top_bar_custom_y_pct >= 50);
            let is_notch = mode == "notch" && !is_bottom && pos != "custom";
            let is_edge = mode == "auto-reveal";
            let is_split = mode == "split";
            let is_orb = mode == "orb";
            let op = (f32::from(v.top_bar_opacity.min(100)) / 100.0).clamp(0.15, 1.0);
            let bg_rgb = match v.top_bar_surface.as_str() {
                "obsidian" => PURE_BLACK,
                "clear" => 0x161616,
                _ => 0x181818,
            };
            let bg_a = match v.top_bar_surface.as_str() {
                "obsidian" => 0.96,
                "clear" => 0.28 + 0.26 * op,
                _ => 0.52 + 0.40 * op,
            };
            let rim_a = if v.top_bar_surface == "frame" { 0.80 } else { 0.24 };
            let nw = if is_orb {
                (76.0 * sc).min(stage.w - 40.0)
            } else if is_edge {
                54.0
            } else if is_split {
                (224.0 * sc).min(stage.w - 36.0)
            } else {
                (204.0 * sc).min(stage.w - 36.0)
            };
            let nh = if is_edge {
                4.0
            } else {
                (34.0 * sc).min(46.0)
            };
            let cx = stage.x + stage.w * 0.5;
            let min_x = stage.x + 12.0;
            let max_x = (stage.right() - nw - 12.0).max(min_x);
            let nx = match pos {
                "top-left" | "bottom-left" => min_x,
                "top-right" | "bottom-right" => max_x,
                "custom" => min_x + (max_x - min_x) * (f32::from(v.top_bar_custom_x_pct.min(100)) / 100.0),
                _ => cx - nw * 0.5,
            };
            let ny = if pos == "custom" {
                let top_y = stage.y + 8.0;
                let bot_y = (stage.bottom() - nh - 28.0).max(top_y);
                top_y + (bot_y - top_y) * (f32::from(v.top_bar_custom_y_pct.min(100)) / 100.0)
            } else if is_bottom {
                stage.bottom() - nh - if is_edge { 26.0 } else { 30.0 }
            } else if is_notch {
                stage.y
            } else if is_edge {
                stage.y + 5.0
            } else {
                stage.y + 10.0
            };
            let nr = if is_notch { 14.0 } else { nh * 0.5 };
            let notch = Rect::new(nx, ny, nw, nh);
            if v.top_bar_enabled {
                if is_split {
                    let gap = 16.0;
                    let pw = (nw - gap) * 0.5;
                    let left_p = Rect::new(nx, ny, pw, nh);
                    let right_p = Rect::new(nx + pw + gap, ny, pw, nh);
                    for pr in [left_p, right_p] {
                        c.fill_rgba(pr, bg_rgb, bg_a, nr);
                        c.border_rgba(pr, WHITE, rim_a, 1.0, nr);
                        c.catchlight_bar(pr, 0.16, 0.30);
                    }
                    for b in 0..3 {
                        let h = 4.0 + 6.5 * ((v.anim_time * (3.4 + b as f32 * 0.7) + b as f32).sin().abs());
                        c.fill_rgba(Rect::new(left_p.x + pw * 0.5 - 7.0 + b as f32 * 5.0, ny + nh * 0.5 - h * 0.5, 2.4, h), WHITE, 0.85, 1.2);
                    }
                    c.label("00:15", Rect::new(right_p.x + 8.0, ny, right_p.w - 30.0, nh), 10.2, WHITE, true, true);
                    c.circle_rgba(right_p.right() - 16.0, ny + nh * 0.5, 5.2, WHITE, 0.78, 1.6);
                } else if is_edge {
                    c.fill_rgba(notch, WHITE, 0.45, 2.0);
                    c.label_rgba("Hover top center to glide open", Rect::new(stage.x + 20.0, ny + 10.0, stage.w - 40.0, 14.0), 8.2, WHITE, 0.46, false, true);
                } else {
                    c.fill_rgba(notch, bg_rgb, bg_a, nr);
                    c.border_rgba(notch, WHITE, rim_a, 1.0, nr);
                    c.catchlight_bar(notch, 0.16, 0.30);
                    if is_orb {
                        c.label("00:15", Rect::new(nx + 6.0, ny, nw - 12.0, nh), 9.6, WHITE, true, true);
                    } else {
                        c.label("00:15", Rect::new(nx + 14.0, ny, 52.0, nh), 10.2, WHITE, true, false);
                        let eq_x = notch.right() - if v.top_bar_show_battery { 66.0 } else { 36.0 };
                        for b in 0..5 {
                            let h = 4.0 + 7.5 * ((v.anim_time * (3.6 + b as f32 * 0.7) + b as f32 * 1.1).sin().abs());
                            c.fill_rgba(Rect::new(eq_x + b as f32 * 4.2, ny + nh * 0.5 - h * 0.5, 2.2, h), WHITE, 0.85, 1.1);
                        }
                        if v.top_bar_show_battery {
                            c.label_rgba("84%", Rect::new(notch.right() - 40.0, ny, 32.0, nh), 9.0, WHITE, 0.76, false, true);
                        }
                    }
                    c.fill_radial_light(
                        Rect::new(nx - 28.0, notch.bottom() - 4.0, nw + 56.0, 30.0),
                        cx,
                        notch.bottom(),
                        nw * 0.50,
                        20.0,
                        (v.top_bar_glow_rgb, 0.28),
                        (v.top_bar_glow_rgb, 0.08),
                        (v.top_bar_glow_rgb, 0.0),
                    );
                }
            }

            if v.top_bar_preview_expanded {
                let hw = (stage.w * 0.78).min(326.0);
                let hh = 132.0;
                let hx_min = stage.x + 12.0;
                let hx_max = (stage.right() - hw - 12.0).max(hx_min);
                let hx = (nx + nw * 0.5 - hw * 0.5).clamp(hx_min, hx_max);
                let hy = if is_bottom {
                    (ny - hh - 12.0).max(stage.y + 8.0)
                } else {
                    (ny + nh + 16.0).min((stage.bottom() - hh - 26.0).max(stage.y + 8.0))
                };
                let hub = Rect::new(hx, hy, hw, hh);
                c.fill_rgba(Rect::new(hub.x + 2.0, hub.y + 6.0, hub.w, hub.h), PURE_BLACK, 0.45, 18.0);
                c.fill_rgba(hub, 0x0D0D0D, if v.top_bar_enabled { 0.88 } else { 0.28 }, 18.0);
                c.border_rgba(hub, WHITE, 0.16, 1.0, 18.0);
                c.catchlight_bar(hub, 0.16, 0.36);

                if v.top_bar_show_media {
                    let art = Rect::new(hub.x + 14.0, hub.y + 14.0, 56.0, 56.0);
                    c.fill_rgba(art, WHITE, 0.10, 10.0);
                    if let Some(still) = &v.preview {
                        c.image_fit_alpha(still, art, "fill", 0.94);
                    }
                    c.border_rgba(art, WHITE, 0.16, 1.0, 10.0);
                    c.label("Obsidian Nocturne", Rect::new(art.right() + 12.0, hub.y + 16.0, hub.w - 150.0, 18.0), 11.2, WHITE, true, false);
                    c.label_rgba("Live Audio · 24-bit", Rect::new(art.right() + 12.0, hub.y + 34.0, hub.w - 150.0, 14.0), 8.8, WHITE, 0.52, false, false);
                    // Playback transport glyphs on right
                    let tx = hub.right() - 62.0;
                    c.label("‹", Rect::new(tx, hub.y + 20.0, 14.0, 22.0), 14.0, WHITE, true, true);
                    c.fill(Rect::new(tx + 18.0, hub.y + 21.0, 20.0, 20.0), WHITE, 10.0);
                    c.label("❚❚", Rect::new(tx + 18.0, hub.y + 21.0, 20.0, 20.0), 7.5, INK_DARK, true, true);
                    c.label("›", Rect::new(tx + 42.0, hub.y + 20.0, 14.0, 22.0), 14.0, WHITE, true, true);

                    // Animated progress bar
                    let frac = (v.anim_time * 0.08).fract();
                    let pb_y = hub.y + 62.0;
                    c.line_rgba(art.right() + 12.0, pb_y, hub.right() - 16.0, pb_y, WHITE, 0.16, 2.5);
                    let pw = (hub.right() - 16.0) - (art.right() + 12.0);
                    c.line_rgba(art.right() + 12.0, pb_y, art.right() + 12.0 + pw * frac, pb_y, WHITE, 0.94, 2.5);
                }

                // Live enabled module chips along bottom of hub
                let mut chips = Vec::new();
                if v.top_bar_show_brightness { chips.push("Bright"); }
                if v.top_bar_show_volume { chips.push("Volume"); }
                if v.top_bar_show_shelf { chips.push("Shelf"); }
                if v.top_bar_show_focus { chips.push("Focus"); }
                if v.top_bar_show_notifs { chips.push("Notifs"); }
                if v.top_bar_show_quick { chips.push("Quick"); }
                let row_y = hub.bottom() - 36.0;
                c.line_rgba(hub.x + 14.0, row_y - 8.0, hub.right() - 14.0, row_y - 8.0, WHITE, 0.08, 1.0);
                let count = chips.len().max(1) as f32;
                let cw = (hub.w - 28.0 - (count - 1.0) * 6.0) / count;
                for (i, label) in chips.iter().enumerate() {
                    let cr = Rect::new(hub.x + 14.0 + i as f32 * (cw + 6.0), row_y, cw, 22.0);
                    c.fill_rgba(cr, WHITE, 0.08, 7.0);
                    c.label_rgba(label, cr, 8.2, WHITE, 0.85, false, true);
                }
            }
        }
        _ => draw_taskbar_preview(c, stage, v),
    }

    c.unclip();
    c.border_rgba(stage, WHITE, 0.12, 1.0, 16.0);
    c.catchlight_bar(stage, 0.14, 0.34);
}

fn draw_shell_panels_preview(c: &mut Canvas, stage: Rect, v: &View) {
    let pad = 16.0;
    let gap = 14.0;
    let col_w = ((stage.w - pad * 2.0 - gap) * 0.5).max(110.0);
    let op = (f32::from(v.pnl_opacity.min(100)) / 100.0).clamp(0.0, 1.0);
    let blur = (f32::from(v.pnl_blur.min(40)) / 40.0).clamp(0.0, 1.0);
    let rad = f32::from(v.pnl_radius.clamp(2, 24)).min(20.0);
    let is_frosted = v.pnl_style == "frosted";
    let is_obsidian = v.pnl_style == "obsidian";
    let (panel_rgb, glass_a, rim_a, frost_top) = if is_obsidian {
        (0x070708, (0.58 + op * 0.34).clamp(0.58, 0.94), 0.18, 0.02)
    } else if is_frosted {
        (0x1C1E22, (0.28 + blur * 0.24 + op * 0.38).clamp(0.28, 0.86), 0.32, 0.14)
    } else {
        (SURFACE, (0.08 + blur * 0.22 + op * 0.44).clamp(0.08, 0.78), 0.26, 0.09)
    };
    let tile_r: f32 = match v.pnl_tile_shape.as_str() {
        "pill" => 12.0,
        "sharp" => 2.0,
        _ => 8.0,
    };
    let alpha_mul = if v.pnl_enabled { 1.0 } else { 0.35 };

    // Left: Notification Center + Calendar
    let nh = (stage.h - pad * 2.0).max(140.0);
    let notif = Rect::new(stage.x + pad, stage.y + pad, col_w, nh * 0.56);
    c.fill_rgba(notif, panel_rgb, glass_a * alpha_mul, rad);
    if blur > 0.02 || is_frosted {
        c.fill_vertical(notif, rad, (WHITE, frost_top * alpha_mul), (WHITE, 0.01 * alpha_mul));
    }
    c.border_rgba(notif, WHITE, rim_a * alpha_mul, 1.0, rad);
    c.catchlight_bar(notif, 0.14 * alpha_mul, 0.28 * alpha_mul);
    c.label_rgba("NOTIFICATIONS", Rect::new(notif.x + 12.0, notif.y + 8.0, notif.w - 24.0, 14.0), 8.2, WHITE, 0.62 * alpha_mul, true, false);
    for i in 0..2 {
        let card = Rect::new(notif.x + 10.0, notif.y + 26.0 + i as f32 * 34.0, notif.w - 20.0, 28.0);
        c.fill_rgba(card, WHITE, if is_obsidian { 0.05 } else { 0.08 } * alpha_mul, tile_r.min(10.0));
        c.border_rgba(card, WHITE, 0.14 * alpha_mul, 1.0, tile_r.min(10.0));
        c.label_rgba(if i == 0 { "KRACK · Ready" } else { "System · All smooth" }, Rect::new(card.x + 8.0, card.y, card.w - 16.0, card.h), 8.4, WHITE, 0.85 * alpha_mul, false, false);
    }

    let cal = Rect::new(stage.x + pad, notif.bottom() + 8.0, col_w, (stage.bottom() - pad - notif.bottom() - 8.0).max(52.0));
    c.fill_rgba(cal, panel_rgb, glass_a * alpha_mul, rad);
    if blur > 0.02 || is_frosted {
        c.fill_vertical(cal, rad, (WHITE, (frost_top * 0.88) * alpha_mul), (WHITE, 0.01 * alpha_mul));
    }
    c.border_rgba(cal, WHITE, rim_a * alpha_mul, 1.0, rad);
    c.label_rgba("December 2026", Rect::new(cal.x + 12.0, cal.y + 8.0, cal.w - 24.0, 16.0), 9.0, WHITE, 0.88 * alpha_mul, true, false);
    if !v.pnl_hide_focus && cal.h > 44.0 {
        c.label_rgba("Focus · 30 min", Rect::new(cal.x + 12.0, cal.bottom() - 20.0, cal.w - 24.0, 14.0), 8.0, WHITE, 0.56 * alpha_mul, false, false);
    }

    // Right: Quick Settings / Control Center
    let cc = Rect::new(stage.x + pad + col_w + gap, stage.y + pad, col_w, nh);
    c.fill_rgba(cc, panel_rgb, glass_a * alpha_mul, rad);
    if blur > 0.02 || is_frosted {
        c.fill_vertical(cc, rad, (WHITE, frost_top * alpha_mul), (WHITE, 0.01 * alpha_mul));
    }
    c.border_rgba(cc, WHITE, rim_a * alpha_mul, 1.0, rad);
    c.catchlight_bar(cc, 0.14 * alpha_mul, 0.28 * alpha_mul);
    let tw = (cc.w - 28.0) * 0.5;
    let th = 32.0;
    for (idx, lbl) in ["Wi-Fi", "Bluetooth", "Access.", "Night"].into_iter().enumerate() {
        let r_i = (idx / 2) as f32;
        let c_i = (idx % 2) as f32;
        let tile = Rect::new(cc.x + 10.0 + c_i * (tw + 8.0), cc.y + 12.0 + r_i * (th + 8.0), tw, th);
        let active = idx < 2;
        c.fill_rgba(tile, WHITE, if active { 0.86 } else { 0.10 } * alpha_mul, tile_r);
        c.border_rgba(tile, WHITE, if active { 0.90 } else { 0.22 } * alpha_mul, 1.0, tile_r);
        c.label_rgba(lbl, tile, 8.6, if active { INK_DARK } else { WHITE }, (if active { 0.96 } else { 0.82 }) * alpha_mul, active, true);
    }
    let sl_y = cc.y + 106.0;
    for (i, frac) in [0.76f32, 0.54f32].into_iter().enumerate() {
        let sy = sl_y + i as f32 * 24.0;
        let track = Rect::new(cc.x + 14.0, sy, cc.w - 28.0, 5.0);
        c.fill_rgba(track, WHITE, 0.18 * alpha_mul, 2.5);
        c.fill_rgba(Rect::new(track.x, track.y, track.w * frac, 5.0), WHITE, 0.88 * alpha_mul, 2.5);
        c.circle_rgba(track.x + track.w * frac, sy + 2.5, 5.5, WHITE, 0.95 * alpha_mul, 1.2);
    }
    let footer_lbl = if is_obsidian {
        "Obsidian OLED"
    } else if is_frosted {
        "Frosted"
    } else {
        "Glass"
    };
    c.label_rgba(
        footer_lbl,
        Rect::new(cc.x + 10.0, cc.bottom() - 22.0, cc.w - 20.0, 14.0),
        7.8,
        WHITE,
        0.54 * alpha_mul,
        false,
        true,
    );
}

fn draw_explorer_preview(c: &mut Canvas, stage: Rect, v: &View) {
    let pad = 16.0;
    let win = Rect::new(stage.x + pad, stage.y + pad, stage.w - pad * 2.0, stage.h - pad * 2.0);
    let op = (f32::from(v.exp_opacity.min(100)) / 100.0).clamp(0.0, 1.0);
    let blur = (f32::from(v.exp_blur.min(40)) / 40.0).clamp(0.0, 1.0);
    let rad = f32::from(v.exp_radius.clamp(0, 18)).min(16.0);
    let am = if v.exp_enabled { 1.0 } else { 0.35 };
    let bg_a = 0.08 + blur * 0.24 + op * 0.42;
    c.fill_rgba(win, 0x161616, bg_a * am, rad);
    if blur > 0.02 {
        c.fill_vertical(win, rad, (WHITE, 0.08 * blur * am), (WHITE, 0.01 * blur * am));
    }
    c.border_rgba(win, WHITE, 0.24 * am, 1.0, rad);
    c.catchlight_bar(win, 0.14 * am, 0.32 * am);

    let tab_h = if v.exp_compact_tabs { 20.0 } else { 25.0 };
    let tab = Rect::new(win.x + 12.0, win.y + 8.0, 96.0, tab_h);
    c.fill_rgba(tab, WHITE, 0.12 * am, 7.0);
    c.label_rgba("This PC", tab, 8.6, WHITE, 0.90 * am, false, true);
    let addr = Rect::new(win.x + 12.0, tab.bottom() + 6.0, win.w - 24.0, 22.0);
    c.fill_rgba(addr, WHITE, 0.08 * am, rad.min(10.0));
    c.border_rgba(addr, WHITE, 0.18 * am, 1.0, rad.min(10.0));
    c.label_rgba("  This PC  ›  Devices & Drives", addr, 8.4, WHITE, 0.78 * am, false, false);

    let body_y = addr.bottom() + 10.0;
    let nav_w = (win.w * 0.26).clamp(70.0, 96.0);
    for (i, item) in ["Home", "Desktop", "This PC", "D: Data"].into_iter().enumerate() {
        let nr = Rect::new(win.x + 10.0, body_y + i as f32 * 20.0, nav_w, 17.0);
        if i == 2 {
            c.fill_rgba(nr, WHITE, 0.14 * am, 5.0);
        }
        c.label_rgba(item, Rect::new(nr.x + 8.0, nr.y, nr.w - 8.0, nr.h), 8.2, WHITE, (if i == 2 { 0.96 } else { 0.62 }) * am, i == 2, false);
    }

    let gx = win.x + nav_w + 20.0;
    let gw = (win.right() - 12.0 - gx).max(110.0);
    let is_pill = v.exp_icon_style != "native";
    for (i, (label, frac, cap)) in [("Local Disk (C:)", 0.68f32, "184 GB free"), ("Data Vault (D:)", 0.36f32, "612 GB free")].into_iter().enumerate() {
        let card = Rect::new(gx, body_y + i as f32 * 48.0, gw, 40.0);
        if is_pill {
            c.fill_rgba(card, WHITE, 0.08 * am, 12.0);
            c.border_rgba(card, WHITE, 0.18 * am, 1.0, 12.0);
        }
        let badge = Rect::new(card.x + 8.0, card.y + 8.0, 24.0, 24.0);
        if is_pill {
            c.fill_rgba(badge, WHITE, 0.14 * am, 12.0);
            c.border_rgba(badge, WHITE, 0.30 * am, 1.0, 12.0);
        }
        c.label_rgba(if i == 0 { "C:" } else { "D:" }, badge, 8.2, WHITE, 0.92 * am, true, true);
        let tx = badge.right() + 8.0;
        let tw = (card.right() - 10.0 - tx).max(40.0);
        c.label_rgba(label, Rect::new(tx, card.y + 5.0, tw, 13.0), 8.4, WHITE, 0.90 * am, false, false);
        let by = card.y + 20.0;
        match v.exp_drive_shape.as_str() {
            "segmented" => {
                let segs = 10;
                let sw = (tw - (segs - 1) as f32 * 2.5) / segs as f32;
                let filled = (segs as f32 * frac).round() as i32;
                for s in 0..segs {
                    let sr = Rect::new(tx + s as f32 * (sw + 2.5), by, sw, 6.0);
                    c.fill_rgba(sr, WHITE, (if s < filled { 0.88 } else { 0.16 }) * am, 1.5);
                }
            }
            "minimal" => {
                c.fill_rgba(Rect::new(tx, by + 2.0, tw, 2.5), WHITE, 0.18 * am, 1.2);
                c.fill_rgba(Rect::new(tx, by + 2.0, tw * frac, 2.5), WHITE, 0.90 * am, 1.2);
            }
            "angled" => {
                c.fill_rgba(Rect::new(tx, by, tw, 6.0), WHITE, 0.16 * am, 1.0);
                c.fill_rgba(Rect::new(tx, by, tw * frac, 6.0), WHITE, 0.88 * am, 1.0);
                c.line_rgba(tx + tw * frac - 2.0, by + 6.0, tx + tw * frac + 2.0, by, WHITE, 0.96 * am, 1.5);
            }
            "native" => {
                c.fill_rgba(Rect::new(tx, by, tw, 6.0), WHITE, 0.20 * am, 0.0);
                c.fill_rgba(Rect::new(tx, by, tw * frac, 6.0), WHITE, 0.78 * am, 0.0);
            }
            _ => {
                c.fill_rgba(Rect::new(tx, by, tw, 7.0), WHITE, 0.16 * am, 3.5);
                c.fill_rgba(Rect::new(tx, by, tw * frac, 7.0), WHITE, 0.90 * am, 3.5);
            }
        }
        c.label_rgba(cap, Rect::new(tx, card.y + 27.0, tw, 11.0), 7.2, WHITE, 0.56 * am, false, false);
    }
    let badge_txt = if v.exp_blur == 0 {
        format!("Crystal · Clear · Tint {}%", v.exp_opacity)
    } else {
        format!("Crystal · Blur {}px · Tint {}%", v.exp_blur, v.exp_opacity)
    };
    draw_stage_spec_badge(c, stage, &badge_txt);
}

pub fn content(c: &mut Canvas, s: &Scene, v: &View, right: bool) {
    let pal = ui_palette(v.dark_theme);
    let w = if right { s.right.w } else { s.center.w };
    let card_w = w - 2.0;
    let panel_h = (if right { s.right.h } else { s.center.h }) - 4.0;

    if right && v.page == PAGE_WALLPAPER {
        let pad = 16.0;
        let iw = card_w - 2.0 * pad;
        if let Some(slot) = v.inspector_tab_slide_slot {
            let tab_w = (iw - 8.0) / 2.0;
            let x = pad + 2.0 + slot.clamp(0.0, 1.0) * (tab_w + 4.0);
            draw_selected_state(c, Rect::new(x, 14.0, tab_w, 28.0), &pal, 8.0, false);
        }
        whisper_divider_pal(c, pad, 48.0, pad + iw, &pal);

        if v.inspector_tab == INSPECTOR_TAB_ADJUST {
            c.label("Audio Studio", Rect::new(pad, 58.0, iw, 20.0), 12.5, pal.text, true, false);
            eyebrow_pal(c, "PLAYBACK AUDIO", Rect::new(pad, 82.0, iw, 12.0), &pal);
            eyebrow_pal(c, "VOLUME", Rect::new(pad, 148.0, iw - 60.0, 12.0), &pal);
            c.label("0%", Rect::new(pad + 2.0, 196.0, 32.0, 13.0), 9.5, pal.text2, false, false);
            c.label("50%", Rect::new(pad + iw / 2.0 - 16.0, 196.0, 32.0, 13.0), 9.5, pal.text2, false, true);
            c.label("100%", Rect::new(pad + iw - 36.0, 196.0, 36.0, 13.0), 9.5, pal.text2, false, true);
            whisper_divider_pal(c, pad, 220.0, pad + iw, &pal);
            eyebrow_pal(c, "AUTOMATIC MUTE", Rect::new(pad, 232.0, iw, 12.0), &pal);
        } else {
            c.label("Display", Rect::new(pad, 56.0, iw, 18.0), 12.5, pal.text, true, false);
            eyebrow_pal(c, "TARGET", Rect::new(pad, 76.0, iw, 12.0), &pal);
            eyebrow_pal(c, "MONITOR MODE", Rect::new(pad, 126.0, iw, 12.0), &pal);
            eyebrow_pal(c, "FRAMING", Rect::new(pad, 176.0, iw, 12.0), &pal);
            whisper_divider_pal(c, pad, 240.0, pad + iw, &pal);
            c.label("Motion", Rect::new(pad, 248.0, iw, 18.0), 12.5, pal.text, true, false);
            eyebrow_pal(c, "SPEED", Rect::new(pad, 274.0, iw - 116.0, 12.0), &pal);
            c.label("0.1×", Rect::new(pad + 4.0, 324.0, 40.0, 13.0), 9.5, pal.text2, false, false);
            c.label("1×", Rect::new(pad + iw / 2.0 - 16.0, 324.0, 32.0, 13.0), 9.5, pal.text2, false, true);
            c.label("4×", Rect::new(pad + iw - 34.0, 324.0, 28.0, 13.0), 9.5, pal.text2, false, true);
            eyebrow_pal(c, "FRAME RATE CAP", Rect::new(pad, 348.0, iw, 12.0), &pal);
            eyebrow_pal(c, "CROSSFADE", Rect::new(pad, 408.0, iw, 12.0), &pal);
        }
    } else if !right && v.page == PAGE_WALLPAPER {
        let image = s.preview;
        c.fill(image, pal.panel, 16.0);
        c.clip(image);
        if let Some(preview) = &v.preview {
            c.image_fit(preview, image, &v.fit);
        } else if krack_core::web_wallpaper::is_web_source_path(&v.filename)
            || v.filename.starts_with("YouTube ·")
            || v.filename.to_ascii_lowercase().ends_with(".html")
            || v.filename.to_ascii_lowercase().ends_with(".htm")
        {
            let emblem_x = image.x + image.w * 0.5;
            let emblem_y = image.y + image.h * 0.40;
            c.circle_rgba(emblem_x, emblem_y, 28.0, pal.text, 0.35, 1.2);
            c.label("▶", Rect::new(emblem_x - 20.0, emblem_y - 20.0, 42.0, 40.0), 18.0, pal.text, true, true);
            c.label(&v.filename, Rect::new(image.x + 28.0, image.y + image.h * 0.56, image.w - 56.0, 24.0), 15.0, pal.text, true, true);
            c.label(
                "LIVE WEB WALLPAPER  ·  EDGE WEBVIEW2",
                Rect::new(image.x + 20.0, image.y + image.h * 0.56 + 24.0, image.w - 40.0, 18.0),
                9.5,
                pal.text2,
                true,
                true,
            );
        } else {
            let no_selection = (v.filename == "No file selected"
                || v.filename == "No wallpaper selected"
                || v.filename.is_empty())
                && v.error.is_empty();
            film_icon(c, image.x + image.w / 2.0, image.y + image.h * 0.48, 42.0, pal.faint);
            if !no_selection {
                let loading = v.busy && v.error.is_empty();
                c.label(
                    if loading { "Loading preview…" } else { "Wallpaper unavailable" },
                    Rect::new(image.x + 20.0, image.y + image.h * 0.58, image.w - 40.0, 24.0),
                    15.0,
                    pal.text,
                    false,
                    true,
                );
                let detail = if loading {
                    "Inspecting media..."
                } else if v.error.is_empty() {
                    "Missing or unsupported file."
                } else {
                    &v.error
                };
                c.label(
                    detail,
                    Rect::new(image.x + 20.0, image.y + image.h * 0.58 + 24.0, image.w - 40.0, 24.0),
                    10.5,
                    pal.text2,
                    false,
                    true,
                );
            }
        }
        c.unclip();
        c.border(image, pal.border, 1.0, 16.0);

        let ix = s.information.x + 4.0;
        let iw = s.information.w - 8.0;
        c.label(&v.filename, Rect::new(ix, s.information.y + 4.0, iw, 19.0), 13.5, pal.text, true, false);
        let spec_line = if v.has_meta {
            format!(
                "{}   ·   {}   ·   {}   ·   {}   ·   {}",
                v.resolution, v.rate, v.duration, v.size, v.codec
            )
        } else if !v.error.is_empty() {
            v.error.clone()
        } else {
            "—".into()
        };
        c.label(&spec_line, Rect::new(ix, s.information.y + 24.0, iw, 17.0), 10.2, pal.text2, false, false);
        whisper_divider_pal(c, s.information.x, s.information.bottom() + 26.0, s.information.right(), &pal);
    } else if right && v.page == PAGE_DESKTOP {
        let pad = 22.0;
        let riw = card_w - 2.0 * pad;

        match v.inspector_tab {
            DESKTOP_TAB_TOP_BAR => {
                eyebrow_pal(c, "MODE", Rect::new(pad, 33.0, riw, 11.0), &pal);
                eyebrow_pal(c, "SURFACE", Rect::new(pad, 95.0, riw, 11.0), &pal);
                eyebrow_pal(c, "SCALE", Rect::new(pad, 133.0, riw, 11.0), &pal);
                eyebrow_pal(c, "AMBIENT GLOW", Rect::new(pad, 171.0, riw, 11.0), &pal);
                whisper_divider_pal(c, pad, 243.0, pad + riw, &pal);
                eyebrow_pal(c, "MODULES & DISPLAY", Rect::new(pad, 247.0, riw, 11.0), &pal);
            }
            DESKTOP_TAB_TOP_BAR_BEHAVIOR => {
                eyebrow_pal(c, "OPEN TRIGGER", Rect::new(pad, 35.0, riw, 11.0), &pal);
                eyebrow_pal(c, "GLOBAL HOTKEY", Rect::new(pad, 118.0, riw, 11.0), &pal);
                whisper_divider_pal(c, pad, 166.0, pad + riw, &pal);
                eyebrow_pal(c, "DEFAULT POSITION", Rect::new(pad, 172.0, riw, 11.0), &pal);
                whisper_divider_pal(c, pad, 264.0, pad + riw, &pal);
                eyebrow_pal(c, "HIDE ON APPS (COMMA-SEPARATED)", Rect::new(pad, 270.0, riw, 11.0), &pal);
                eyebrow_pal(c, "MOVE ON APPS (COMMA-SEPARATED)", Rect::new(pad, 318.0, riw, 11.0), &pal);
                eyebrow_pal(c, "MOVE TARGET POSITION", Rect::new(pad, 365.0, riw, 11.0), &pal);
            }
            DESKTOP_TAB_START_MENU => {
                eyebrow_pal(c, "START MENU FINISH (WINDOWS 11)", Rect::new(pad, 14.0, riw, 12.0), &pal);
                whisper_divider_pal(c, pad, 196.0, pad + riw, &pal);
                eyebrow_pal(c, "SIZE & LAYOUT", Rect::new(pad, 200.0, riw, 11.0), &pal);
                whisper_divider_pal(c, pad, 348.0, pad + riw, &pal);
            }
            DESKTOP_TAB_SHELL_PANELS => {
                eyebrow_pal(c, "PANEL FINISH", Rect::new(pad, 10.0, riw, 11.0), &pal);
                eyebrow_pal(c, "BLUR & TINT", Rect::new(pad, 58.0, riw, 11.0), &pal);
                eyebrow_pal(c, "QUICK SETTINGS TILE SHAPE", Rect::new(pad, 172.0, riw, 11.0), &pal);
                whisper_divider_pal(c, pad, 218.0, pad + riw, &pal);
                eyebrow_pal(c, "SURFACES & VISIBILITY", Rect::new(pad, 222.0, riw, 11.0), &pal);
            }
            DESKTOP_TAB_EXPLORER => {
                eyebrow_pal(c, "CRYSTAL BACKDROP & BLUR", Rect::new(pad, 10.0, riw, 11.0), &pal);
                eyebrow_pal(c, "DRIVE STORAGE BAR SHAPE", Rect::new(pad, 118.0, riw, 11.0), &pal);
                eyebrow_pal(c, "ICON & CARD FRAMING", Rect::new(pad, 168.0, riw, 11.0), &pal);
                whisper_divider_pal(c, pad, 224.0, pad + riw, &pal);
                eyebrow_pal(c, "EXPLORER CHROME", Rect::new(pad, 230.0, riw, 11.0), &pal);
            }
            _ => {
                eyebrow_pal(c, "TASKBAR GLASS STYLE", Rect::new(pad, 12.0, riw, 12.0), &pal);
                whisper_divider_pal(c, pad, 222.0, pad + riw, &pal);
                eyebrow_pal(c, "BEHAVIOR", Rect::new(pad, 224.0, riw, 12.0), &pal);
                whisper_divider_pal(c, pad, 333.0, pad + riw, &pal);
            }
        }
    } else if !right && v.page == PAGE_DESKTOP {
        desktop_live_preview(c, s.desktop_preview, v);
        {
            let guide = match v.inspector_tab {
                DESKTOP_TAB_START_MENU => {
                    "Applies translucent frosted glass directly to the Windows 11 Start Menu. Safe on Windows 10 (automatically skipped)."
                }
                DESKTOP_TAB_SHELL_PANELS => {
                    "Styles Notification Center, Calendar, Toasts, and Quick Settings (Wi-Fi / Bluetooth / Brightness / Volume) with Liquid Glass."
                }
                DESKTOP_TAB_EXPLORER => {
                    "Crystal glass File Explorer with adjustable live blur, tint, Pill framing, custom drive bars, and floating scrollbars — fully restorable anytime."
                }
                DESKTOP_TAB_TOP_BAR | DESKTOP_TAB_TOP_BAR_BEHAVIOR => {
                    "A sleek macOS-style Living Notch or Dynamic Island. Use Trigger & Placement to tune hover delay, hotkey, hide/move apps, or Alt+drag."
                }
                _ => {
                    "Sculpts your Windows taskbar, system tray, and right-click menus into clear, blur, acrylic, obsidian, unified, tiles, smooth, shelf, or notch glass."
                }
            };
            let py = s.desktop_preview.bottom() + 18.0;
            eyebrow_pal(c, "ONE-CLICK THEME", Rect::new(16.0, py + 58.0, card_w - 32.0, 12.0), &pal);
            let gy = py + 106.0;
            if gy + 24.0 <= panel_h {
                whisper_divider_pal(c, 16.0, gy - 4.0, card_w - 16.0, &pal);
                c.label(guide, Rect::new(16.0, gy + 2.0, card_w - 32.0, 34.0), 10.0, pal.text2, false, false);
            }
        }
    } else if !right && v.page == PAGE_WIDGETS {
        let stage = s.widget_preview_stage;
        draw_stage_backdrop(c, stage, v.preview.as_ref(), 0.22);
        let bar_h = 26.0;
        let bar_y = stage.bottom() - bar_h - 6.0;
        if let Some(still) = &v.widget_preview {
            let sc = (f32::from(v.widget_scale_pct.clamp(60, 180)) / 100.0).clamp(0.6, 1.8);
            let avail_h = (bar_y - stage.y - 46.0).max(60.0);
            let target_w = (stage.w * 0.56 * sc).min(stage.w - 40.0);
            let target_h = (avail_h * (0.68 + (sc - 1.0) * 0.35)).clamp(48.0, avail_h);
            let slot = Rect::new(
                stage.x + (stage.w - target_w) * 0.5,
                stage.y + 28.0 + (avail_h - target_h) * 0.5,
                target_w,
                target_h,
            );
            c.image_fit(still, slot, "fit");
        } else {
            c.label_rgba("Pick any widget below to preview live on your desktop", stage, 12.0, WHITE, 0.52, false, true);
        }
        mini_taskbar_strip(c, Rect::new(stage.x + 12.0, bar_y, stage.w - 24.0, bar_h), 0.68, 9.0);

        let badge_txt = if v.widget_preview_name.is_empty() {
            "LIVE DESKTOP STAGE".to_string()
        } else {
            format!(
                "{}  ·  {}%  ·  {}{}",
                v.widget_preview_name,
                v.widget_scale_pct,
                v.widget_active_surface,
                if v.widget_enabled { " · LIVE" } else { "" }
            )
        };
        let bw = (badge_txt.len() as f32 * 5.2 + 22.0).clamp(130.0, stage.w - 24.0);
        let badge = Rect::new(stage.x + 12.0, stage.y + 10.0, bw, 20.0);
        c.fill_rgba(badge, PURE_BLACK, 0.56, 10.0);
        c.label_rgba(&badge_txt, Rect::new(badge.x + 8.0, badge.y, badge.w - 16.0, badge.h), 8.2, WHITE, 0.84, true, false);
        c.unclip();
        c.border(stage, pal.border, 1.0, 16.0);
    } else if right && v.page == PAGE_WIDGETS {
        let rpad = 16.0;
        let riw = card_w - 2.0 * rpad;
        let rthird = (riw - 12.0) / 3.0;
        eyebrow_pal(c, "ACTIVE ON DESKTOP", Rect::new(rpad, 2.0, riw, 12.0), &pal);
        whisper_divider_pal(c, rpad, 166.0, rpad + riw, &pal);
        if !v.widget_configure {
            let card_y = 178.0;
            let card_h = (panel_h - card_y - 10.0).max(160.0);
            let card = Rect::new(rpad, card_y, riw, card_h);
            c.fill(card, pal.raised, 12.0);
            c.border(card, pal.border, 1.0, 12.0);
            if let Some(still) = &v.widget_preview {
                let stage_r = Rect::new(card.x + 10.0, card.y + 10.0, card.w - 20.0, (card.h - 68.0).max(80.0));
                draw_stage_backdrop(c, stage_r, v.preview.as_ref(), 0.20);
                let pad_r = Rect::new(stage_r.x + 16.0, stage_r.y + 14.0, stage_r.w - 32.0, stage_r.h - 28.0);
                c.image_fit(still, pad_r, "fit");
                c.unclip();
                c.border(stage_r, pal.border, 1.0, 10.0);
            }
            let title = if v.widget_preview_name.is_empty() {
                "Select a Widget".to_string()
            } else {
                format!("{}  ·  {}%", v.widget_preview_name, v.widget_scale_pct)
            };
            c.label(
                &title,
                Rect::new(card.x + 14.0, card.bottom() - 52.0, card.w - 28.0, 18.0),
                12.5,
                pal.text,
                true,
                false,
            );
            let sub = if !v.widget_coords.is_empty() {
                format!("{}   ·   Scroll wheel on desktop to scale", v.widget_coords)
            } else if !v.widget_preview_summary.is_empty() {
                v.widget_preview_summary.clone()
            } else {
                "Select an active widget and click Configure".into()
            };
            c.label(
                &sub,
                Rect::new(card.x + 14.0, card.bottom() - 30.0, card.w - 28.0, 16.0),
                9.8,
                pal.text2,
                false,
                false,
            );
        } else if v.widget_is_borderless {
            eyebrow_pal(c, "CLOCK & ELEMENT COLORS (BORDERLESS)", Rect::new(rpad, 222.0, riw, 12.0), &pal);
            eyebrow_pal(c, "TEXT INK", Rect::new(rpad, 293.0, rthird, 12.0), &pal);
            eyebrow_pal(c, "SNAP", Rect::new(rpad + rthird + 6.0, 293.0, rthird, 12.0), &pal);
            eyebrow_pal(c, "VISIBILITY", Rect::new(rpad + (rthird + 6.0) * 2.0, 293.0, rthird, 12.0), &pal);
        } else {
            eyebrow_pal(c, "SURFACE", Rect::new(rpad, 222.0, riw, 12.0), &pal);
            eyebrow_pal(c, "WHOLE TINT COLOR", Rect::new(rpad, 262.0, riw, 12.0), &pal);
            eyebrow_pal(c, "TEXT INK", Rect::new(rpad, 301.0, rthird, 12.0), &pal);
            eyebrow_pal(c, "SNAP", Rect::new(rpad + rthird + 6.0, 301.0, rthird, 12.0), &pal);
            eyebrow_pal(c, "VISIBILITY", Rect::new(rpad + (rthird + 6.0) * 2.0, 301.0, rthird, 12.0), &pal);
        }
    } else if v.page == PAGE_PREFERENCES {
        let pad = if right { 18.0 } else { 14.0 };
        let iw = card_w - 2.0 * pad;
        match v.prefs_tab {
            PREFS_TAB_AUTOMATION => {
                if !right {
                    c.label("Per-App Pause Rules", Rect::new(pad, 6.0, iw, 20.0), 13.5, pal.text, true, false);
                    c.label("Pause live playback whenever any listed app is focused.", Rect::new(pad, 24.0, iw, 16.0), 10.5, pal.text2, false, false);
                    if !v.automation_summary.is_empty() {
                        whisper_divider_pal(c, pad, 128.0, pad + iw, &pal);
                        c.label(&v.automation_summary, Rect::new(pad, 138.0, iw, 82.0), 10.5, pal.text2, false, false);
                    }
                } else {
                    c.label("Day & Night Auto-Switch", Rect::new(pad, 6.0, iw, 20.0), 13.5, pal.text, true, false);
                    eyebrow_pal(c, "SCHEDULE MODE", Rect::new(pad, 28.0, iw, 12.0), &pal);
                    let hr_w = (iw - 12.0) / 2.0;
                    eyebrow_pal(c, "DAY START", Rect::new(pad, 78.0, hr_w, 12.0), &pal);
                    eyebrow_pal(c, "NIGHT START", Rect::new(pad + hr_w + 12.0, 78.0, hr_w, 12.0), &pal);
                    eyebrow_pal(c, "DAY / LIGHT SCENE", Rect::new(pad, 132.0, iw, 12.0), &pal);
                    eyebrow_pal(c, "NIGHT / DARK SCENE", Rect::new(pad, 176.0, iw, 12.0), &pal);
                }
            }
            _ => {
                if !right {
                    let pad = 8.0;
                    let iw = card_w - 2.0 * pad;
                    c.label("Smart Performance", Rect::new(pad, 6.0, iw, 20.0), 13.5, pal.text, true, false);
                    eyebrow_pal(c, "ONE-CLICK PROFILES", Rect::new(pad, 23.0, iw, 12.0), &pal);
                    whisper_divider_pal(c, pad, 184.0, pad + iw, &pal);
                    let lbl_col = (iw * 0.44).round();
                    c.label("Theme", Rect::new(pad, 198.0, lbl_col - 10.0, 28.0), 11.5, pal.text2, false, false);
                    let rules = ["Active Preset", "Fullscreen App", "Focused App", "Covered Desktop", "Battery Saver"];
                    for (idx, name) in rules.iter().enumerate() {
                        let y = 236.0 + idx as f32 * 36.0;
                        c.label(name, Rect::new(pad, y, lbl_col - 10.0, 28.0), 11.5, pal.text2, false, false);
                    }
                } else {
                    c.label("Offline GPU Optimizer", Rect::new(pad, 6.0, iw, 20.0), 13.5, pal.text, true, false);
                    c.label("Creates a featherweight local copy; original stays untouched.", Rect::new(pad, 24.0, iw, 16.0), 10.5, pal.text2, false, false);
                }
            }
        }
    }
}

pub fn button(c: &mut Canvas, r: Rect, v: &Component) {
    let pal = ui_palette(v.dark);
    let nav = matches!(v.id, 180 | 182 | 183 | 184);
    let top_underline_tab = (460..=461).contains(&v.id)
        || v.id == BTN_DESKTOP_TAB_PANELS
        || v.id == BTN_DESKTOP_TAB_EXPLORER
        || v.id == 640
        || v.id == BTN_PREFS_TAB_GENERAL
        || v.id == BTN_PREFS_TAB_AUTOMATION;
    let profile_tile = (BTN_PREF_PROF_ADAPTIVE..=BTN_PREF_PROF_CINEMA).contains(&v.id);
    let icon_ghost = matches!(v.id, 142 | 143 | 144 | 145 | 111 | 175 | 290 | 291 | 671);
    let fit_segment = (245..=247).contains(&v.id) || v.id == 254;
    let style_preview_tile = (402..=404).contains(&v.id)
        || (620..=622).contains(&v.id)
        || (919..=921).contains(&v.id)
        || (465..=467).contains(&v.id)
        || (628..=630).contains(&v.id);
    let segmented_pill = (196..=198).contains(&v.id)
        || v.id == BTN_LIB_SHUFFLE
        || v.id == BTN_PREF_THEME_DARK
        || v.id == BTN_PREF_THEME_WHITE
        || (256..=259).contains(&v.id)
        || (270..=271).contains(&v.id)
        || (273..=276).contains(&v.id)
        || (470..=472).contains(&v.id)
        || (BTN_PNL_STYLE_BASE..=BTN_PNL_STYLE_BASE + 2).contains(&v.id)
        || (BTN_DESKTOP_THEME_BASE..BTN_DESKTOP_THEME_BASE + DESKTOP_THEMES.len() as i32).contains(&v.id)
        || (846..=852).contains(&v.id)
        || (884..=898).contains(&v.id)
        || (600..=603).contains(&v.id)
        || (644..=650).contains(&v.id)
        || v.id == 734
        || (739..=742).contains(&v.id)
        || (780..=787).contains(&v.id)
        || (792..=797).contains(&v.id)
        || (801..=806).contains(&v.id)
        || v.id == 633
        || v.id == 501
        || (503..=507).contains(&v.id)
        || v.id == 691
        || v.id == 539
        || v.id == BTN_WGT_CONFIGURE
        || v.id == BTN_WGT_COLOR_RESET
        || (518..=521).contains(&v.id);

    // 1. Left Rail Navigation
    if nav {
        let icon_color = if !v.enabled {
            pal.faint
        } else if v.selected {
            pal.selected_text
        } else if v.hover {
            pal.text
        } else {
            pal.text2
        };
        if v.selected && !v.skip_selected_bg {
            draw_selected_state(c, r, &pal, 12.0, v.focus);
        } else if !v.selected && v.hover {
            c.fill(r, pal.raised, 12.0);
        }
        if v.focus {
            c.border(r, pal.selected_border, 1.1, 12.0);
        }
        nav_icon(c, v.id - 180, r.x + r.w * 0.5, r.y + 18.5, 18.0, icon_color);
        c.label(&v.label, Rect::new(r.x + 1.0, r.y + 32.0, r.w - 2.0, 14.0), 8.8, icon_color, v.selected, true);
        return;
    }

    // 2. Tabs (Desktop & Preferences)
    if top_underline_tab {
        if v.selected && !v.skip_selected_bg {
            draw_selected_state(c, r, &pal, 8.0, v.focus);
        } else if !v.selected && v.hover && v.enabled {
            c.fill(r, pal.raised, 8.0);
        }
        if v.focus {
            c.border(r, pal.selected_border, 1.0, 8.0);
        }
        let fg = if !v.enabled {
            pal.faint
        } else if v.selected {
            pal.selected_text
        } else if v.hover {
            pal.text
        } else {
            pal.text2
        };
        c.label(&v.label, r, 11.2, fg, v.selected, true);
        return;
    }

    // 3. Profile Tiles (Preferences -> General)
    if profile_tile {
        let (title, sub) = match v.id {
            BTN_PREF_PROF_ECO => ("Eco", "Ultra-light · Half on battery"),
            BTN_PREF_PROF_CINEMA => ("Cinema", "Full fidelity · Always smooth"),
            _ => ("Adaptive", "Recommended · Auto-pause"),
        };
        if v.selected {
            draw_selected_state(c, r, &pal, 10.0, v.focus);
        } else if v.hover {
            c.fill(r, pal.raised, 10.0);
            c.border(r, pal.border, 1.0, 10.0);
        } else {
            c.fill(r, pal.bg, 10.0);
            c.border(r, pal.border, 1.0, 10.0);
        }
        let title_fg = if v.selected { pal.selected_text } else { pal.text };
        c.label(title, Rect::new(r.x + 12.0, r.y + 11.0, r.w - 24.0, 20.0), 12.5, title_fg, true, false);
        c.label(sub, Rect::new(r.x + 12.0, r.y + 32.0, r.w - 24.0, 18.0), 9.2, pal.text2, false, false);
        return;
    }

    // 4. Segmented Pills (uses shared selected-state token cleanly!)
    if segmented_pill {
        if v.selected && v.enabled && !v.skip_selected_bg {
            draw_selected_state(c, r, &pal, 8.0, v.focus);
        } else if !v.selected && v.hover && v.enabled {
            c.fill(r, pal.raised, 8.0);
        }
        if v.focus {
            c.border(r, pal.selected_border, 1.0, 8.0);
        }
        let fg = if !v.enabled {
            pal.faint
        } else if v.selected {
            pal.selected_text
        } else if v.hover {
            pal.text
        } else {
            pal.text2
        };
        c.label(&v.label, r, 10.5, fg, v.selected, true);
        return;
    }

    // 5. Swatches (Custom Glow, Widget Accent)
    if v.id == crate::layout::BTN_TOPBAR_GLOW_CUSTOM
        || matches!(
            v.id,
            BTN_WGT_COLOR_ALL | BTN_WGT_COLOR_DAY | BTN_WGT_COLOR_DATE | BTN_WGT_COLOR_TIME
        )
    {
        if v.selected {
            draw_selected_state(c, r, &pal, 8.0, v.focus);
        } else {
            c.fill(r, if v.hover { pal.raised } else { pal.bg }, 8.0);
            c.border(r, if v.focus { pal.selected_border } else { pal.border }, 1.0, 8.0);
        }
        let custom_rgb = v
            .label
            .rsplit_once('#')
            .and_then(|(_, hex)| u32::from_str_radix(hex.trim(), 16).ok())
            .unwrap_or(pal.text);
        c.dot(
            r.x + 12.0,
            r.y + r.h * 0.5,
            5.0,
            if v.enabled { custom_rgb } else { pal.faint },
        );
        let fg = if !v.enabled {
            pal.faint
        } else if v.selected {
            pal.selected_text
        } else if v.hover {
            pal.text
        } else {
            pal.text2
        };
        c.label(&v.label, Rect::new(r.x + 18.0, r.y, r.w - 22.0, r.h), 9.2, fg, v.selected, true);
        return;
    }

    // 6. Visual Preview Style Tiles & Framing (Fill/Fit/Stretch/Center)
    if fit_segment || style_preview_tile {
        let tile_r = if style_preview_tile { 11.0 } else { 8.0 };
        if v.selected {
            draw_selected_state(c, r, &pal, tile_r, v.focus);
        } else if v.hover {
            c.fill(r, pal.raised, tile_r);
            c.border(r, pal.border, 1.0, tile_r);
        } else {
            c.fill(r, pal.bg, tile_r);
            c.border(r, pal.border, 1.0, tile_r);
        }
        if v.focus && !v.selected {
            c.border(r, pal.selected_border, 1.2, tile_r);
        }
        let tint = if v.enabled { pal.text2 } else { pal.faint };
        if (402..=404).contains(&v.id) || (620..=622).contains(&v.id) || (919..=921).contains(&v.id) {
            taskbar_style_glyph(c, r, v.id, v.selected, tint, &pal);
        } else if (465..=467).contains(&v.id) || (628..=630).contains(&v.id) {
            start_menu_style_glyph(c, r, v.id, v.selected, tint, &pal);
        } else {
            fit_glyph(c, r, &v.label, v.selected, tint, &pal);
        }
        let label_y = if style_preview_tile {
            if r.h < 47.0 {
                r.y + 24.5
            } else {
                r.y + 30.0
            }
        } else {
            r.y + 21.0
        };
        c.label(
            &v.label,
            Rect::new(r.x + 2.0, label_y, r.w - 4.0, (r.bottom() - label_y - 2.0).max(13.0)),
            9.2,
            if !v.enabled {
                pal.faint
            } else if v.selected {
                pal.selected_text
            } else {
                pal.text2
            },
            v.selected,
            true,
        );
        return;
    }

    // 7. Toggle Rows
    if v.toggle {
        if v.hover || v.focus {
            c.fill(r, pal.raised, 8.0);
        }
        if v.focus {
            c.border(r, pal.selected_border, 1.0, 8.0);
        }
        c.label(
            &v.label,
            Rect::new(r.x + 4.0, r.y, r.w - 52.0, r.h),
            11.5,
            if v.enabled { pal.text } else { pal.text2 },
            false,
            false,
        );
        switch_control(c, r, v.selected, v.enabled, &pal);
        return;
    }

    // 8. Primary & Secondary Buttons (Shared monochrome selected/raised styling — never solid white block!)
    let mut fg = if v.enabled {
        if v.hover || v.selected { pal.selected_text } else { pal.text }
    } else {
        pal.faint
    };

    if v.primary {
        if v.enabled {
            c.fill(
                r,
                if v.pressed { pal.panel } else if v.hover { pal.raised } else { pal.selected_fill },
                9.0,
            );
            c.border_rgba(
                r,
                pal.selected_border,
                if v.hover || v.focus { 1.0 } else { 0.85 },
                1.15,
                9.0,
            );
            fg = pal.selected_text;
        } else {
            c.fill(r, pal.panel, 9.0);
            c.border(r, pal.border, 1.0, 9.0);
            fg = pal.faint;
        }
    } else if icon_ghost {
        if v.selected || v.pressed || v.hover {
            c.fill(r, pal.raised, 8.0);
        }
        if v.focus {
            c.border(r, pal.selected_border, 1.0, 8.0);
        }
    } else if v.id == BTN_TOPBAR_PREVIEW_MODE {
        c.fill(r, if v.hover || v.pressed { pal.raised } else { pal.panel }, 8.0);
        c.border(r, if v.focus || v.hover { pal.selected_border } else { pal.border }, 1.0, 8.0);
        fg = pal.text;
    } else if !v.enabled {
        c.fill(r, pal.panel, 8.0);
        c.border(r, pal.border, 1.0, 8.0);
    } else {
        if v.selected {
            draw_selected_state(c, r, &pal, 8.0, v.focus);
        } else {
            c.fill(r, if v.pressed || v.hover { pal.raised } else { pal.panel }, 8.0);
            c.border(r, if v.focus { pal.selected_border } else { pal.border }, 1.0, 8.0);
        }
    }

    if v.id == 100 {
        let pair_x = (r.x + 14.0).max(r.x + r.w / 2.0 - 52.0);
        plus_icon(c, pair_x, r.y + r.h / 2.0 - 5.5, 11.0, fg);
        c.label(&v.label, Rect::new(pair_x + 17.0, r.y, r.x + r.w - (pair_x + 22.0), r.h), 11.5, fg, true, false);
    } else if v.id == 175 {
        refresh_icon(c, r.x + r.w / 2.0, r.y + r.h / 2.0, 6.2, fg);
    } else if v.id == 111 {
        close_icon(c, r.x + r.w / 2.0, r.y + r.h / 2.0, 4.5, fg);
    } else if v.id == 144 || v.id == 145 {
        let up = v.id == 144;
        let cx = r.x + r.w / 2.0;
        let cy = r.y + r.h / 2.0;
        c.line(cx - 4.0, cy + if up { 2.5 } else { -2.5 }, cx, cy - if up { 2.5 } else { -2.5 }, fg, 1.4);
        c.line(cx, cy - if up { 2.5 } else { -2.5 }, cx + 4.0, cy + if up { 2.5 } else { -2.5 }, fg, 1.4);
    } else if v.id == 142 {
        star_icon(c, r.x + r.w / 2.0, r.y + r.h / 2.0 - 0.5, 6.2, if v.selected { pal.selected_text } else { fg });
    } else if v.id == 143 {
        pin_icon(c, r.x + r.w / 2.0, r.y + r.h / 2.0, 7.2, if v.selected { pal.selected_text } else { fg });
    } else {
        let inset = if r.w < 96.0 { 4.0 } else { 6.0 };
        let font_size = if v.primary { 11.5 } else if r.w < 96.0 { 10.0 } else { 11.0 };
        c.label(&v.label, Rect::new(r.x + inset, r.y, r.w - 2.0 * inset, r.h), font_size, fg, v.primary || v.selected, true);
    }
}

pub fn dropdown(c: &mut Canvas, r: Rect, v: &Component) {
    let pal = ui_palette(v.dark);
    c.fill(
        r,
        if !v.enabled {
            pal.bg
        } else if v.pressed || v.hover {
            pal.raised
        } else {
            pal.panel
        },
        8.0,
    );
    c.border(
        r,
        if v.focus || v.pressed { pal.selected_border } else { pal.border },
        1.0,
        8.0,
    );
    c.label(&v.label, Rect::new(r.x + 11.0, r.y, r.w - 28.0, r.h), 11.0, if v.enabled { pal.text } else { pal.text2 }, false, false);
    chevron(c, r.right() - 18.0, r.y + r.h / 2.0 - 2.0, if v.enabled { pal.text2 } else { pal.faint });
}

pub fn slider(c: &mut Canvas, r: Rect, v: &Component) {
    let pal = ui_palette(v.dark);
    let left = r.x + 6.0;
    let right = r.x + r.w - 6.0;
    let y = r.y + r.h / 2.0;
    let fraction = if v.id == 248 {
        speed_fraction(v.value) as f32
    } else {
        (v.value - v.low) as f32 / (v.high - v.low).max(1) as f32
    }
    .clamp(0.0, 1.0);
    let x = left + (right - left) * fraction;
    c.line(left, y, right, y, pal.border, 3.5);
    c.line(left, y, x, y, if v.enabled { pal.text } else { pal.faint }, 3.5);
    if v.focus {
        c.border(r, pal.selected_border, 1.0, 6.0);
    }
    c.dot(x, y, if v.pressed { 7.5 } else { 6.5 }, if v.enabled { pal.selected_text } else { pal.faint });
    c.dot(x, y, 2.4, pal.bg);
}

pub fn library_item(c: &mut Canvas, r: Rect, v: &Component, detail: &str, status: &str) {
    let pal = ui_palette(v.dark);
    let playing = status == "Playing";
    if v.selected {
        draw_selected_state(c, r, &pal, 10.0, v.focus);
    } else if v.hover {
        c.fill(r, pal.raised, 10.0);
    }
    if v.focus && !v.selected {
        c.border(r, pal.selected_border, 1.0, 10.0);
    }

    let thumb_h = (LIBRARY_ROW_HEIGHT - 18.0).max(40.0);
    let thumb = Rect::new(r.x + 9.0, r.y + (r.h - thumb_h) / 2.0, 56.0, thumb_h);
    c.fill(thumb, pal.bg, 7.0);
    if let Some(image) = &v.image {
        c.image(image, Rect::new(thumb.x + 1.0, thumb.y + 1.0, thumb.w - 2.0, thumb.h - 2.0), true, false);
    } else {
        film_icon(c, thumb.x + thumb.w / 2.0, thumb.y + thumb.h / 2.0, 19.0, pal.faint);
    }
    c.label(&v.label, Rect::new(r.x + 73.0, r.y + 7.0, r.w - 80.0, 18.0), 11.5, if v.selected { pal.selected_text } else { pal.text }, v.selected, false);
    c.label(detail, Rect::new(r.x + 73.0, r.y + 25.0, r.w - 80.0, 15.0), 9.2, pal.text2, false, false);
    c.dot(r.x + 77.0, r.y + r.h - 13.0, 2.2, if playing { pal.selected_text } else { pal.faint });
    c.label(status, Rect::new(r.x + 84.0, r.y + r.h - 21.0, r.w - 92.0, 15.0), 9.2, if playing { pal.text } else { pal.text2 }, false, false);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetupModalLayout {
    pub card: Rect,
    pub row_taskbar: Rect,
    pub row_start_menu: Rect,
    pub row_auto_opt: Rect,
    pub apply: Rect,
}

pub fn setup_modal_layout(win_w: f32, win_h: f32) -> SetupModalLayout {
    let card_w = (win_w - 48.0).clamp(380.0, 540.0);
    let card_h = (win_h - 48.0).clamp(320.0, 366.0);
    let x = ((win_w - card_w) * 0.5).max(16.0);
    let y = ((win_h - card_h) * 0.5).max(16.0);
    let card = Rect::new(x, y, card_w, card_h);
    let pad_x = 28.0;
    let rw = (card_w - pad_x * 2.0).max(200.0);
    let row_h = 54.0;
    let r0_y = card.y + 84.0;
    let row_taskbar = Rect::new(card.x + pad_x, r0_y, rw, row_h);
    let row_start_menu = Rect::new(card.x + pad_x, r0_y + row_h + 1.0, rw, row_h);
    let row_auto_opt = Rect::new(card.x + pad_x, r0_y + (row_h + 1.0) * 2.0, rw, row_h);
    let apply = Rect::new(card.x + pad_x, card.bottom() - 60.0, rw, 38.0);
    SetupModalLayout { card, row_taskbar, row_start_menu, row_auto_opt, apply }
}

pub fn setup_modal_hit(x: f32, y: f32, win_w: f32, win_h: f32) -> i32 {
    let m = setup_modal_layout(win_w, win_h);
    if m.apply.contains(x, y) { 4 }
    else if m.row_taskbar.contains(x, y) { 1 }
    else if m.row_start_menu.contains(x, y) { 2 }
    else if m.row_auto_opt.contains(x, y) { 3 }
    else if m.card.contains(x, y) { 0 }
    else { -1 }
}

pub struct SetupModalState {
    pub apply_taskbar: bool,
    pub apply_start_menu: bool,
    pub auto_optimize_wallpapers: bool,
    pub is_win11: bool,
    pub dark_theme: bool,
    pub hover_hit: i32,
    pub pressed_hit: i32,
}

fn draw_mono_switch(c: &mut Canvas, rx: f32, cy: f32, on: bool, enabled: bool, pal: &UiPalette) {
    let sw = 38.0;
    let sh = 20.0;
    let track = Rect::new(rx - sw, cy - sh * 0.5, sw, sh);
    if on && enabled {
        draw_selected_state(c, track, pal, sh * 0.5, false);
    } else {
        c.fill(track, pal.panel, sh * 0.5);
        c.border(track, pal.border, 1.0, sh * 0.5);
    }
    let kx = if on && enabled { track.right() - 10.0 } else { track.x + 10.0 };
    c.dot(kx, cy, 6.5, if !enabled { pal.faint } else if on { pal.selected_text } else { pal.text2 });
}

pub struct WebUrlModalLayout {
    pub card: Rect,
    pub input: Rect,
    pub paste_btn: Rect,
    pub preview: Rect,
    pub apply_btn: Rect,
    pub add_btn: Rect,
    pub local_btn: Rect,
    pub cancel_btn: Rect,
}

pub struct WebUrlModalState<'a> {
    pub text: &'a str,
    pub status_hint: &'a str,
    pub is_valid: bool,
    pub dark_theme: bool,
    pub hover_hit: i32,
    pub pressed_hit: i32,
    pub preview_loading: bool,
    pub preview_title: &'a str,
    pub preview_badge: &'a str,
    pub preview_still: Option<&'a Still>,
}

pub fn web_url_modal_layout(win_w: f32, win_h: f32) -> WebUrlModalLayout {
    let card_w = (win_w - 48.0).clamp(400.0, 560.0);
    let card_h = 398.0_f32.min(win_h - 48.0);
    let x = ((win_w - card_w) * 0.5).max(16.0);
    let y = ((win_h - card_h) * 0.5).max(16.0);
    let card = Rect::new(x, y, card_w, card_h);
    let pad = 26.0;
    let iw = card.w - pad * 2.0;
    let input = Rect::new(x + pad, y + 88.0, iw - 74.0, 36.0);
    let paste_btn = Rect::new(input.right() + 8.0, y + 88.0, 66.0, 36.0);
    let by = card.bottom() - 52.0;
    let preview_top = input.bottom() + 30.0;
    let avail_h = (by - 14.0 - preview_top).max(120.0);
    let preview_h = avail_h.min(iw * 9.0 / 16.0);
    let preview = Rect::new(x + pad, preview_top, iw, preview_h);
    let apply_btn = Rect::new(card.right() - pad - 122.0, by, 122.0, 32.0);
    let add_btn = Rect::new(apply_btn.x - 90.0, by, 82.0, 32.0);
    let local_btn = Rect::new(x + pad, by, 102.0, 32.0);
    let cancel_btn = Rect::new(local_btn.right() + 8.0, by, 72.0, 32.0);
    WebUrlModalLayout { card, input, paste_btn, preview, apply_btn, add_btn, local_btn, cancel_btn }
}

pub fn web_url_modal_hit(x: f32, y: f32, win_w: f32, win_h: f32) -> i32 {
    let m = web_url_modal_layout(win_w, win_h);
    if m.apply_btn.contains(x, y) { 1 }
    else if m.add_btn.contains(x, y) { 2 }
    else if m.paste_btn.contains(x, y) { 3 }
    else if m.local_btn.contains(x, y) { 4 }
    else if m.cancel_btn.contains(x, y) { 5 }
    else if m.input.contains(x, y) { 6 }
    else if m.card.contains(x, y) { 0 }
    else { -1 }
}

pub fn web_url_modal(c: &mut Canvas, win_w: f32, win_h: f32, state: &WebUrlModalState<'_>) {
    let pal = ui_palette(state.dark_theme);
    let m = web_url_modal_layout(win_w, win_h);
    c.offset(0.0, 0.0);
    c.fill_rgba(Rect::new(0.0, 0.0, win_w, win_h), pal.bg, 0.82, 0.0);
    c.fill(m.card, pal.panel, 18.0);
    c.border(m.card, pal.border, 1.1, 18.0);

    let px = m.card.x + 26.0;
    let cw = m.card.w - 52.0;
    eyebrow_pal(c, "WEB & YOUTUBE WALLPAPER", Rect::new(px, m.card.y + 18.0, cw, 14.0), &pal);
    c.label("Paste any URL or YouTube link", Rect::new(px, m.card.y + 34.0, cw, 26.0), 18.0, pal.text, true, false);
    c.label("Supports watch, Shorts, Live, youtu.be, HTTPS webpages, or local .html files.", Rect::new(px, m.card.y + 62.0, cw, 16.0), 10.2, pal.text2, false, false);

    // Focused input box
    c.fill(m.input, pal.bg, 9.0);
    c.border(m.input, pal.selected_border, 1.1, 9.0);
    let shown = if state.text.is_empty() {
        "https://www.youtube.com/watch?v=..."
    } else {
        state.text
    };
    let clipped = if shown.chars().count() > 54 {
        let start = shown.chars().count() - 54;
        format!("…{}", shown.chars().skip(start).collect::<String>())
    } else {
        shown.to_string()
    };
    c.label(
        &clipped,
        Rect::new(m.input.x + 12.0, m.input.y, m.input.w - 24.0, m.input.h),
        11.2,
        if state.text.is_empty() { pal.text2 } else { pal.text },
        false,
        false,
    );

    // Paste button
    c.fill(m.paste_btn, if state.hover_hit == 3 { pal.raised } else { pal.panel }, 9.0);
    c.border(m.paste_btn, pal.border, 1.0, 9.0);
    c.label("Paste", m.paste_btn, 10.5, pal.text, true, true);

    // Live validation line
    c.label(
        state.status_hint,
        Rect::new(px, m.input.bottom() + 8.0, cw, 16.0),
        10.0,
        if state.is_valid { pal.text } else { pal.text2 },
        state.is_valid,
        false,
    );

    // Live 16:9 thumbnail preview card
    let pv = m.preview;
    c.fill(pv, pal.bg, 12.0);
    if let Some(still) = state.preview_still {
        c.clip(pv);
        c.image_fit(still, pv, "fill");
        let scrim = Rect::new(pv.x, pv.bottom() - 62.0, pv.w, 62.0);
        c.fill_vertical(scrim, 0.0, (PURE_BLACK, 0.0), (PURE_BLACK, 0.88));
        c.unclip();
        if !state.preview_badge.is_empty() {
            let bw = (state.preview_badge.chars().count() as f32 * 6.4 + 18.0).clamp(64.0, 128.0);
            let badge_r = Rect::new(pv.x + 12.0, pv.y + 12.0, bw, 20.0);
            c.fill_rgba(badge_r, PURE_BLACK, 0.72, 10.0);
            c.border_rgba(badge_r, WHITE, 0.28, 0.9, 10.0);
            c.label_rgba(state.preview_badge, badge_r, 8.8, WHITE, 0.94, true, true);
        }
        if !state.preview_title.is_empty() {
            c.label_rgba(
                state.preview_title,
                Rect::new(pv.x + 14.0, pv.bottom() - 32.0, pv.w - 28.0, 22.0),
                12.2,
                WHITE,
                0.96,
                true,
                false,
            );
        }
    } else if state.preview_loading {
        let cx = pv.x + pv.w * 0.5;
        let cy = pv.y + pv.h * 0.44;
        c.circle_rgba(cx, cy, 18.0, pal.border, 1.0, 1.2);
        c.label("Fetching live preview…", Rect::new(pv.x + 16.0, cy + 24.0, pv.w - 32.0, 18.0), 10.6, pal.text2, false, true);
    } else if state.is_valid {
        let cx = pv.x + pv.w * 0.5;
        let cy = pv.y + pv.h * 0.42;
        c.circle_rgba(cx, cy, 20.0, pal.border, 1.0, 1.2);
        c.label("▶", Rect::new(cx - 12.0, cy - 12.0, 26.0, 24.0), 12.0, pal.text, true, true);
        c.label(state.preview_title, Rect::new(pv.x + 16.0, cy + 24.0, pv.w - 32.0, 18.0), 11.2, pal.text, true, true);
    } else {
        c.label("Live preview appears automatically when you paste a valid link.", pv, 10.4, pal.text2, false, true);
    }
    c.border(pv, if state.is_valid { pal.selected_border } else { pal.border }, 1.0, 12.0);

    // Bottom actions
    c.fill(m.local_btn, if state.hover_hit == 4 { pal.raised } else { pal.panel }, 9.0);
    c.border(m.local_btn, pal.border, 1.0, 9.0);
    c.label("Local .html…", m.local_btn, 10.2, pal.text, false, true);
    if state.hover_hit == 5 {
        c.fill(m.cancel_btn, pal.raised, 9.0);
    }
    c.label("Cancel", m.cancel_btn, 10.2, pal.text2, false, true);

    c.fill(m.add_btn, if !state.is_valid { pal.panel } else if state.hover_hit == 2 { pal.raised } else { pal.panel }, 9.0);
    c.border(m.add_btn, pal.border, 1.0, 9.0);
    c.label("Add Only", m.add_btn, 10.5, if state.is_valid { pal.text } else { pal.faint }, true, true);

    if state.is_valid {
        draw_selected_state(c, m.apply_btn, &pal, 9.0, state.hover_hit == 1 || state.pressed_hit == 1);
        c.label("Add & Apply", m.apply_btn, 10.8, pal.selected_text, true, true);
    } else {
        c.fill(m.apply_btn, pal.panel, 9.0);
        c.border(m.apply_btn, pal.border, 1.0, 9.0);
        c.label("Add & Apply", m.apply_btn, 10.8, pal.faint, true, true);
    }
}

pub fn setup_modal(c: &mut Canvas, win_w: f32, win_h: f32, state: &SetupModalState) {
    let pal = ui_palette(state.dark_theme);
    let m = setup_modal_layout(win_w, win_h);
    c.offset(0.0, 0.0);
    c.fill_rgba(Rect::new(0.0, 0.0, win_w, win_h), pal.bg, 0.82, 0.0);
    c.fill(m.card, pal.panel, 18.0);
    c.border(m.card, pal.border, 1.1, 18.0);

    let pad_x = m.card.x + 28.0;
    let cw = m.card.w - 56.0;
    eyebrow_pal(c, "RECOMMENDED SETUP", Rect::new(pad_x, m.card.y + 20.0, cw, 14.0), &pal);
    c.label("Choose your defaults", Rect::new(pad_x, m.card.y + 36.0, cw, 28.0), 19.0, pal.text, true, false);
    whisper_divider_pal(c, pad_x, m.row_taskbar.y - 4.0, pad_x + cw, &pal);

    let rows = [
        (1, m.row_taskbar, "Auto-apply Taskbar styling", "Transparent monochrome bar styling on Windows 10 & 11", state.apply_taskbar, true),
        (2, m.row_start_menu, "Auto-apply Start Menu styling", if state.is_win11 { "Compact frosted monochrome Start Menu on Windows 11" } else { "Windows 11 only — safely skipped on Windows 10" }, state.apply_start_menu && state.is_win11, state.is_win11),
        (3, m.row_auto_opt, "Automatic wallpaper optimization", "Optimize high-res videos on Apply; off always plays originals", state.auto_optimize_wallpapers, true),
    ];
    for (idx, rect, title, sub, on, enabled) in rows {
        if enabled && state.hover_hit == idx {
            c.fill(rect, pal.raised, 8.0);
        }
        let text_w = rect.w - 54.0;
        c.label(title, Rect::new(rect.x + 6.0, rect.y + 9.0, text_w, 18.0), 12.5, if enabled { pal.text } else { pal.faint }, true, false);
        c.label(sub, Rect::new(rect.x + 6.0, rect.y + 28.0, text_w, 16.0), 10.5, pal.text2, false, false);
        draw_mono_switch(c, rect.right() - 6.0, rect.y + rect.h * 0.5, on, enabled, &pal);
        whisper_divider_pal(c, rect.x, rect.bottom(), rect.right(), &pal);
    }

    draw_selected_state(c, m.apply, &pal, 10.0, state.hover_hit == 4 || state.pressed_hit == 4);
    c.label("Apply & Continue", m.apply, 12.5, pal.selected_text, true, true);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateInstallState {
    Idle,
    Downloading { downloaded: u64, total: u64 },
    Verifying,
    Launching,
    Error(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UpdateModalLayout {
    pub card: Rect,
    pub close: Rect,
    pub download: Rect,
    pub later: Rect,
    pub progress: Rect,
}

pub fn update_modal_layout_for(win_w: f32, win_h: f32, has_installer: bool) -> UpdateModalLayout {
    let card_w = (win_w - 48.0).clamp(380.0, 588.0);
    let card_h = (win_h - 48.0).clamp(320.0, 444.0);
    let x = ((win_w - card_w) * 0.5).max(16.0);
    let y = ((win_h - card_h) * 0.5).max(16.0);
    let card = Rect::new(x, y, card_w, card_h);
    let close = Rect::new(card.right() - 42.0, card.y + 14.0, 28.0, 28.0);
    let btn_y = card.bottom() - 54.0;
    let progress = Rect::new(card.x + 24.0, btn_y - 38.0, card_w - 48.0, 26.0);
    if has_installer {
        let dl_w = 186.0_f32.min((card_w - 64.0) * 0.54);
        let rel_w = 136.0_f32.min((card_w - 64.0) - dl_w - 10.0);
        let download = Rect::new(card.right() - 22.0 - dl_w, btn_y, dl_w, 34.0);
        let later = Rect::new(download.x - 10.0 - rel_w, btn_y, rel_w, 34.0);
        UpdateModalLayout { card, close, download, later, progress }
    } else {
        let rel_w = 176.0_f32.min(card_w - 48.0);
        let later = Rect::new(card.right() - 22.0 - rel_w, btn_y, rel_w, 34.0);
        UpdateModalLayout { card, close, download: Rect::default(), later, progress }
    }
}

pub fn update_modal_hit_for(x: f32, y: f32, win_w: f32, win_h: f32, has_installer: bool) -> i32 {
    let m = update_modal_layout_for(win_w, win_h, has_installer);
    if has_installer && m.download.contains(x, y) { 1 }
    else if m.later.contains(x, y) { 2 }
    else if m.close.contains(x, y) { 3 }
    else if m.card.contains(x, y) { 0 }
    else { -1 }
}

#[allow(clippy::too_many_arguments)]
pub fn update_modal(
    c: &mut Canvas,
    win_w: f32,
    win_h: f32,
    info: &krack_core::updates::UpdateInfo,
    install_state: &UpdateInstallState,
    dark_theme: bool,
    hover_hit: i32,
    pressed_hit: i32,
) {
    let pal = ui_palette(dark_theme);
    let has_installer = !info.installer_url.is_empty();
    let m = update_modal_layout_for(win_w, win_h, has_installer);
    let busy = matches!(
        install_state,
        UpdateInstallState::Downloading { .. }
            | UpdateInstallState::Verifying
            | UpdateInstallState::Launching
    );
    c.offset(0.0, 0.0);
    c.fill_rgba(Rect::new(0.0, 0.0, win_w, win_h), pal.bg, 0.78, 0.0);
    c.fill(m.card, pal.panel, 18.0);
    c.border(m.card, pal.border, 1.1, 18.0);

    let pad_x = m.card.x + 24.0;
    let content_w = m.card.w - 48.0;
    let short = krack_core::updates::short_version(&info.version);
    eyebrow_pal(c, "NEW RELEASE AVAILABLE", Rect::new(pad_x, m.card.y + 18.0, content_w - 40.0, 14.0), &pal);
    c.label(&format!("KRACK {short} is ready"), Rect::new(pad_x, m.card.y + 34.0, content_w - 40.0, 30.0), 19.0, pal.text, true, false);

    c.fill(m.close, if pressed_hit == 3 || hover_hit == 3 { pal.raised } else { pal.panel }, 8.0);
    c.border(m.close, pal.border, 1.0, 8.0);
    c.label("×", m.close, 15.0, if busy { pal.faint } else { pal.text }, false, true);

    let lead = if info.notes.trim().is_empty() {
        "A newer official release of KRACK is available on GitHub."
    } else {
        info.notes.trim()
    };
    c.label(lead, Rect::new(pad_x, m.card.y + 70.0, content_w, 40.0), 12.0, pal.text, false, false);

    let div_y = m.card.y + 116.0;
    whisper_divider_pal(c, pad_x, div_y, m.card.right() - 24.0, &pal);
    eyebrow_pal(c, "WHAT'S NEW & FIXED", Rect::new(pad_x, div_y + 12.0, content_w, 16.0), &pal);

    let footer_div_y = m.card.bottom() - 68.0;
    let show_strip = !has_installer || !matches!(install_state, UpdateInstallState::Idle);
    let list_bottom = if show_strip { m.progress.y - 8.0 } else { footer_div_y - 6.0 };
    let list_top = div_y + 32.0;
    let fallback_detail = ["Download the latest installer or portable build cleanly from GitHub Releases.".to_string()];
    let items: &[String] = if info.details.is_empty() { &fallback_detail } else { &info.details };
    for (idx, item) in items.iter().enumerate() {
        let row_y = list_top + idx as f32 * 25.0;
        if row_y + 22.0 > list_bottom { break; }
        c.fill(Rect::new(pad_x + 2.0, row_y + 8.0, 4.0, 4.0), if idx == 0 { pal.text } else { pal.text2 }, 2.0);
        c.label(item, Rect::new(pad_x + 14.0, row_y, content_w - 14.0, 20.0), 11.2, if idx == 0 { pal.text } else { pal.text2 }, false, false);
    }

    if !has_installer {
        c.fill(m.progress, pal.bg, 8.0);
        c.border(m.progress, pal.border, 1.0, 8.0);
        c.label(
            "No automatic installer for this device — use Go to Release to download manually.",
            Rect::new(m.progress.x + 12.0, m.progress.y, m.progress.w - 24.0, m.progress.h),
            10.2,
            pal.text2,
            false,
            true,
        );
    } else {
        match install_state {
            UpdateInstallState::Idle => {}
            UpdateInstallState::Downloading { downloaded, total } => {
                let frac = if *total > 0 { (*downloaded as f32 / *total as f32).clamp(0.0, 1.0) } else { 0.0 };
                let pct = (frac * 100.0).round() as u32;
                let dl_mb = *downloaded as f32 / (1024.0 * 1024.0);
                let txt = if *total > 0 {
                    let tot_mb = *total as f32 / (1024.0 * 1024.0);
                    format!("Downloading {} · {pct}% ({dl_mb:.1} / {tot_mb:.1} MB)", info.installer_name)
                } else {
                    format!("Downloading {} · {dl_mb:.1} MB", info.installer_name)
                };
                c.label(&txt, Rect::new(m.progress.x, m.progress.y - 2.0, m.progress.w, 16.0), 10.2, pal.text, false, false);
                let bar = Rect::new(m.progress.x, m.progress.y + 16.0, m.progress.w, 6.0);
                c.fill(bar, pal.raised, 3.0);
                if frac > 0.0 {
                    c.fill(Rect::new(bar.x, bar.y, (bar.w * frac).max(6.0), bar.h), pal.text, 3.0);
                }
            }
            UpdateInstallState::Verifying => {
                c.label("Verifying SHA-256 checksum...", m.progress, 10.5, pal.text, false, false);
            }
            UpdateInstallState::Launching => {
                c.label("Starting verified installer with saved preferences...", m.progress, 10.5, pal.selected_text, true, false);
            }
            UpdateInstallState::Error(msg) => {
                c.fill(m.progress, pal.raised, 8.0);
                c.border(m.progress, pal.selected_border, 1.0, 8.0);
                c.label(msg, Rect::new(m.progress.x + 10.0, m.progress.y, m.progress.w - 20.0, m.progress.h), 10.2, pal.text, false, false);
            }
        }
    }

    whisper_divider_pal(c, pad_x, footer_div_y, m.card.right() - 24.0, &pal);
    let hint_w = (m.later.x - pad_x - 10.0).max(0.0);
    if hint_w >= 80.0 {
        let hint_txt = if has_installer {
            "SHA-256 verified · Remembers setup choices"
        } else {
            "Opens official GitHub Release"
        };
        c.label(hint_txt, Rect::new(pad_x, m.later.y, hint_w, m.later.h), 9.8, pal.text2, false, false);
    }

    if has_installer {
        c.fill(m.later, if pressed_hit == 2 || hover_hit == 2 { pal.raised } else { pal.panel }, 8.0);
        c.border(m.later, if hover_hit == 2 { pal.selected_border } else { pal.border }, 1.0, 8.0);
        c.label("Go to Release ↗", m.later, 11.2, pal.text, false, true);

        let dl_label = match install_state {
            UpdateInstallState::Downloading { downloaded, total } if *total > 0 => {
                let pct = ((*downloaded as f64 / *total as f64).clamp(0.0, 1.0) * 100.0).round() as u32;
                format!("Downloading {pct}%")
            }
            UpdateInstallState::Downloading { .. } => "Downloading...".to_string(),
            UpdateInstallState::Verifying => "Verifying...".to_string(),
            UpdateInstallState::Launching => "Launching...".to_string(),
            UpdateInstallState::Error(_) => "Retry Install".to_string(),
            UpdateInstallState::Idle => "Download & Install".to_string(),
        };
        draw_selected_state(c, m.download, &pal, 8.0, !busy && (hover_hit == 1 || pressed_hit == 1));
        c.label(&dl_label, m.download, 11.2, if busy { pal.text2 } else { pal.selected_text }, true, true);
    } else {
        draw_selected_state(c, m.later, &pal, 8.0, hover_hit == 2 || pressed_hit == 2);
        c.label("Go to Release ↗", m.later, 11.2, pal.selected_text, true, true);
    }
}

#[cfg(test)]
mod tests {
    use super::{DARK_PALETTE, PALETTE, WHITE_PALETTE};

    #[test]
    fn palette_forbids_purple_violet_and_yellow() {
        for &(name, color) in PALETTE {
            let r = (color >> 16) & 0xFF;
            let g = (color >> 8) & 0xFF;
            let b = color & 0xFF;
            let purple_or_violet = (b > r && b - r > 18) || (r > 60 && b > 60 && g + 30 < r.min(b));
            let yellow = r > 150 && g > 120 && b < 90 && (r as i32 - g as i32).abs() < 80;
            assert!(!purple_or_violet, "{name} (0x{color:06X}) has purple/violet hue");
            assert!(!yellow, "{name} (0x{color:06X}) has yellow hue");
        }
    }

    #[test]
    fn palette_is_strictly_monochrome() {
        assert_eq!(DARK_PALETTE.bg, 0x0B0B0B);
        assert_eq!(DARK_PALETTE.panel, 0x161616);
        assert_eq!(DARK_PALETTE.raised, 0x242424);
        assert_eq!(DARK_PALETTE.text, 0xF2F2F2);
        assert_eq!(DARK_PALETTE.text2, 0x8A8A8A);
        assert_eq!(WHITE_PALETTE.bg, 0xF4F4F4);
        assert_eq!(WHITE_PALETTE.panel, 0xE9E9E9);
        assert_eq!(WHITE_PALETTE.raised, 0xDBDBDB);
        assert_eq!(WHITE_PALETTE.text, 0x0D0D0D);
        assert_eq!(WHITE_PALETTE.text2, 0x757575);
        assert_eq!(DARK_PALETTE.selected_fill, 0x242424);
        for &(name, color) in PALETTE {
            let r = (color >> 16) & 0xFF;
            let g = (color >> 8) & 0xFF;
            let b = color & 0xFF;
            let spread = r.max(g).max(b) - r.min(g).min(b);
            assert_eq!(spread, 0, "{name} (0x{color:06X}) must have zero color accent");
        }
    }

    #[test]
    fn update_modal_layout_fits_and_separates_hit_zones() {
        for &(w, h) in &[(1100.0, 660.0), (1440.0, 860.0)] {
            let m = super::update_modal_layout_for(w, h, true);
            assert!(m.card.x >= 16.0 && m.card.y >= 16.0);
            assert!(m.card.right() <= w - 16.0 && m.card.bottom() <= h - 16.0);
            assert!(m.card.contains(m.download.x + 1.0, m.download.y + 1.0));
            assert!(m.card.contains(m.later.x + 1.0, m.later.y + 1.0));
            assert!(m.card.contains(m.close.x + 1.0, m.close.y + 1.0));
            assert!(m.later.right() < m.download.x);
            assert_eq!(super::update_modal_hit_for(m.download.x + 5.0, m.download.y + 5.0, w, h, true), 1);
            assert_eq!(super::update_modal_hit_for(m.later.x + 5.0, m.later.y + 5.0, w, h, true), 2);
            assert_eq!(super::update_modal_hit_for(m.close.x + 5.0, m.close.y + 5.0, w, h, true), 3);
            assert_eq!(super::update_modal_hit_for(2.0, 2.0, w, h, true), -1);

            let mu = super::update_modal_layout_for(w, h, false);
            assert!(mu.card.contains(mu.later.x + 1.0, mu.later.y + 1.0));
            assert_eq!(super::update_modal_hit_for(mu.later.x + 5.0, mu.later.y + 5.0, w, h, false), 2);
            assert_eq!(super::update_modal_hit_for(mu.close.x + 5.0, mu.close.y + 5.0, w, h, false), 3);
            assert_eq!(super::update_modal_hit_for(mu.card.x + 5.0, mu.card.y + 5.0, w, h, false), 0);
        }
    }

    #[test]
    fn setup_modal_layout_fits_and_separates_hit_zones() {
        for &(w, h) in &[(640.0, 480.0), (1080.0, 790.0), (1440.0, 900.0)] {
            let m = super::setup_modal_layout(w, h);
            assert!(m.card.x >= 16.0 && m.card.y >= 16.0, "{w}x{h}");
            assert!(m.card.right() <= w - 16.0 && m.card.bottom() <= h - 16.0, "{w}x{h}");
            assert!(m.row_taskbar.bottom() < m.row_start_menu.y + 2.0);
            assert!(m.row_start_menu.bottom() < m.row_auto_opt.y + 2.0);
            assert!(m.row_auto_opt.bottom() < m.apply.y);
            assert_eq!(super::setup_modal_hit(m.row_taskbar.x + 8.0, m.row_taskbar.y + 8.0, w, h), 1);
            assert_eq!(super::setup_modal_hit(m.row_start_menu.x + 8.0, m.row_start_menu.y + 8.0, w, h), 2);
            assert_eq!(super::setup_modal_hit(m.row_auto_opt.x + 8.0, m.row_auto_opt.y + 8.0, w, h), 3);
            assert_eq!(super::setup_modal_hit(m.apply.x + 8.0, m.apply.y + 8.0, w, h), 4);
            assert_eq!(super::setup_modal_hit(2.0, 2.0, w, h), -1);
        }
    }

    fn hash_desktop_preview(v: &super::View) -> u64 {
        let mut dib = krack_win::widget_render::WidgetDib::new(460, 300).expect("dib");
        let mut canvas = crate::canvas::Canvas::new();
        let bounds = windows::Win32::Foundation::RECT {
            left: 0,
            top: 0,
            right: 460,
            bottom: 300,
        };
        assert!(canvas.begin(dib.dc, bounds, 96));
        super::desktop_live_preview(&mut canvas, crate::layout::Rect::new(0.0, 0.0, 460.0, 300.0), v);
        assert!(canvas.end());
        let bytes = dib.bytes_mut();
        let mut h = 0xcbf29ce484222325u64;
        for &b in bytes.iter().step_by(7) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    #[test]
    fn taskbar_preview_distinguishes_all_styles_and_controls() {
        let mut seen = std::collections::HashSet::new();
        for &(id, _label) in krack_core::taskbar::UI_TASKBAR_STYLES {
            let mut v = super::View::default();
            v.inspector_tab = crate::layout::DESKTOP_TAB_TASKBAR;
            v.taskbar_style = id.to_string();
            v.tb_opacity = 35;
            let h = hash_desktop_preview(&v);
            assert!(seen.insert(h), "taskbar style '{id}' produced duplicate preview pixels");
        }
        let mut base = super::View::default();
        base.inspector_tab = crate::layout::DESKTOP_TAB_TASKBAR;
        base.taskbar_style = "clear".into();
        base.tb_floating = false;
        base.tb_compact = false;
        base.tb_hide_border = false;
        base.tb_opacity = 10;
        let h_base = hash_desktop_preview(&base);

        let mut floating = base.clone();
        floating.tb_floating = true;
        assert_ne!(h_base, hash_desktop_preview(&floating), "tb_floating had no visual effect");

        let mut compact = base.clone();
        compact.tb_compact = true;
        assert_ne!(h_base, hash_desktop_preview(&compact), "tb_compact had no visual effect");

        let mut no_border = base.clone();
        no_border.tb_hide_border = true;
        assert_ne!(h_base, hash_desktop_preview(&no_border), "tb_hide_border had no visual effect");

        let mut solid = base.clone();
        solid.tb_opacity = 80;
        assert_ne!(h_base, hash_desktop_preview(&solid), "tb_opacity had no visual effect");

        let mut disabled = base;
        disabled.tb_enabled = false;
        assert_ne!(h_base, hash_desktop_preview(&disabled), "tb_enabled had no visual effect");
    }

    #[test]
    fn start_menu_preview_distinguishes_all_styles_sizes_and_toggles() {
        let mut seen_styles = std::collections::HashSet::new();
        for &(id, _label) in krack_core::start_menu::START_MENU_THEMES {
            let mut v = super::View::default();
            v.inspector_tab = crate::layout::DESKTOP_TAB_START_MENU;
            v.sm_style = id.to_string();
            v.sm_opacity = 40;
            v.sm_hide_all_apps = false;
            v.sm_hide_rec = false;
            v.sm_hide_search = false;
            v.sm_hide_footer = false;
            let h = hash_desktop_preview(&v);
            assert!(seen_styles.insert(h), "start menu style '{id}' produced duplicate preview pixels");
        }
        let mut seen_sizes = std::collections::HashSet::new();
        for &(id, _label) in krack_core::start_menu::START_MENU_SIZES {
            let mut v = super::View::default();
            v.inspector_tab = crate::layout::DESKTOP_TAB_START_MENU;
            v.sm_style = "bento".into();
            v.sm_size = id.to_string();
            let h = hash_desktop_preview(&v);
            assert!(seen_sizes.insert(h), "start menu size '{id}' produced duplicate preview pixels");
        }
        let mut base = super::View::default();
        base.inspector_tab = crate::layout::DESKTOP_TAB_START_MENU;
        base.sm_style = "bento".into();
        base.sm_size = "standard".into();
        base.sm_hide_all_apps = false;
        base.sm_hide_rec = false;
        base.sm_hide_search = false;
        base.sm_hide_footer = false;
        let h_base = hash_desktop_preview(&base);

        let mut no_all = base.clone();
        no_all.sm_hide_all_apps = true;
        assert_ne!(h_base, hash_desktop_preview(&no_all), "sm_hide_all_apps had no visual effect");

        let mut no_rec = base.clone();
        no_rec.sm_hide_rec = true;
        assert_ne!(h_base, hash_desktop_preview(&no_rec), "sm_hide_rec had no visual effect");

        let mut no_search = base.clone();
        no_search.sm_hide_search = true;
        assert_ne!(h_base, hash_desktop_preview(&no_search), "sm_hide_search had no visual effect");

        let mut no_footer = base.clone();
        no_footer.sm_hide_footer = true;
        assert_ne!(h_base, hash_desktop_preview(&no_footer), "sm_hide_footer had no visual effect");

        let mut no_headers = base.clone();
        no_headers.sm_hide_headers = true;
        assert_ne!(h_base, hash_desktop_preview(&no_headers), "sm_hide_headers had no visual effect");

        let mut blur_hi = base.clone();
        blur_hi.sm_blur = 40;
        assert_ne!(h_base, hash_desktop_preview(&blur_hi), "sm_blur had no visual effect");

        let mut clear_plain = base;
        clear_plain.sm_style = "clear".into();
        clear_plain.sm_pinned_cards = false;
        let h_clear = hash_desktop_preview(&clear_plain);
        clear_plain.sm_pinned_cards = true;
        assert_ne!(h_clear, hash_desktop_preview(&clear_plain), "sm_pinned_cards had no visual effect");
    }

    #[test]
    fn dark_and_white_themes_render_distinct_monochrome_chrome() {
        let dark = super::ui_palette(true);
        let white = super::ui_palette(false);
        assert_ne!(dark.bg, white.bg);
        assert_eq!(dark.bg ^ 0x00FF_FFFF, white.bg);
        assert_eq!(dark.panel ^ 0x00FF_FFFF, white.panel);
        assert_eq!(dark.raised ^ 0x00FF_FFFF, white.raised);
        assert_eq!(dark.text ^ 0x00FF_FFFF, white.text);
        assert_eq!(dark.text2 ^ 0x00FF_FFFF, white.text2);
        assert_eq!(dark.selected_fill ^ 0x00FF_FFFF, white.selected_fill);

        let render_sample = |dark_theme: bool| {
            let mut dib = krack_win::widget_render::WidgetDib::new(640, 380).expect("dib");
            let mut canvas = crate::canvas::Canvas::new();
            let bounds = windows::Win32::Foundation::RECT {
                left: 0,
                top: 0,
                right: 640,
                bottom: 380,
            };
            assert!(canvas.begin(dib.dc, bounds, 96));
            let s = crate::layout::layout(1100.0, 660.0, crate::layout::PAGE_PREFERENCES, crate::layout::PREFS_TAB_GENERAL);
            let mut v = super::View::default();
            v.page = crate::layout::PAGE_PREFERENCES;
            v.prefs_tab = crate::layout::PREFS_TAB_GENERAL;
            v.dark_theme = dark_theme;
            super::shell(&mut canvas, &s, &v);
            let btn = super::Component {
                id: crate::layout::BTN_PREF_THEME_DARK,
                label: if dark_theme { "Dark" } else { "White" }.into(),
                enabled: true,
                selected: true,
                dark: dark_theme,
                ..Default::default()
            };
            super::button(&mut canvas, crate::layout::Rect::new(200.0, 120.0, 120.0, 30.0), &btn);
            assert!(canvas.end());
            let bytes = dib.bytes_mut();
            let mut h = 0xcbf29ce484222325u64;
            for &b in bytes.iter().step_by(11) {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x100000001b3);
            }
            h
        };
        assert_ne!(render_sample(true), render_sample(false));
    }

    #[test]
    fn panels_preview_distinguishes_frosted_glass_and_obsidian() {
        let mut seen = std::collections::HashSet::new();
        for &(id, _) in krack_core::shell_panels::SHELL_PANEL_THEMES {
            let mut v = super::View::default();
            v.inspector_tab = crate::layout::DESKTOP_TAB_SHELL_PANELS;
            v.pnl_style = id.to_string();
            v.pnl_opacity = 20;
            v.pnl_blur = 20;
            let h = hash_desktop_preview(&v);
            assert!(seen.insert(h), "panel style '{id}' produced duplicate preview pixels");
        }
    }
}
