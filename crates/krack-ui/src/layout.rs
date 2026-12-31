//! Pure DIP geometry for Obsidian Atelier 4.0: no HWND, settings, IPC or library operations.

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        self.w > 0.0
            && self.h > 0.0
            && x >= self.x
            && y >= self.y
            && x < self.right()
            && y < self.bottom()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Shell,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub id: i32,
    pub pane: Pane,
    pub rect: Rect,
    pub visible: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub width: f32,
    pub height: f32,
    pub preview_height: f32,
    pub center_height: f32,
    pub right_height: f32,
    pub library_title_y: f32,
    pub search_y: f32,
    pub list_y: f32,
    pub list_h: f32,
    pub rail: Rect,
    pub has_library: bool,
    pub desktop_tabs_bar: Rect,
    pub prefs_tabs_bar: Rect,
    pub desktop_preview: Rect,
    pub widget_preview_stage: Rect,
    pub sidebar: Rect,
    pub center: Rect,
    pub right: Rect,
    pub preview: Rect,
    pub information: Rect,
    pub controls: Vec<Placement>,
}

pub const PAGE_WALLPAPER: i32 = 0;
pub const PAGE_PREFERENCES: i32 = 2;
pub const PAGE_DESKTOP: i32 = 3;
pub const PAGE_WIDGETS: i32 = 4;
pub const INSPECTOR_TAB_PLAYBACK: i32 = 0;
pub const INSPECTOR_TAB_ADJUST: i32 = 1;
pub const DESKTOP_TAB_TASKBAR: i32 = 0;
pub const DESKTOP_TAB_START_MENU: i32 = 1;
pub const DESKTOP_TAB_TOP_BAR: i32 = 3;
pub const DESKTOP_TAB_TOP_BAR_BEHAVIOR: i32 = 30;
pub const DESKTOP_TAB_SHELL_PANELS: i32 = 7;
pub const DESKTOP_TAB_EXPLORER: i32 = 8;
pub const PREFS_TAB_GENERAL: i32 = 0;
pub const PREFS_TAB_AUTOMATION: i32 = 1;
pub const UPDATE_BUTTON: i32 = 295;
pub const BTN_PREFS_TAB_GENERAL: i32 = 763;
pub const BTN_PREFS_TAB_AUTOMATION: i32 = 764;
pub const BTN_PREF_PROF_ADAPTIVE: i32 = 766;
pub const BTN_PREF_PROF_ECO: i32 = 767;
pub const BTN_PREF_PROF_CINEMA: i32 = 768;
pub const BTN_TOPBAR_PREVIEW_MODE: i32 = 771;
pub const BTN_FOOTER_AUTO_OPT: i32 = 772;
pub const BTN_TOPBAR_SUBTAB_STYLE: i32 = 782;
pub const BTN_TOPBAR_SUBTAB_BEHAVIOR: i32 = 783;
pub const BTN_TOPBAR_TRIGGER_BASE: i32 = 784;
pub const LBL_TOPBAR_DELAY: i32 = 788;
pub const SLD_TOPBAR_DELAY: i32 = 789;
pub const BTN_TOPBAR_HOTKEY: i32 = 790;
pub const BTN_TOPBAR_HOTKEY_CLEAR: i32 = 791;
pub const BTN_TOPBAR_POS_BASE: i32 = 792;
pub const LBL_TOPBAR_POS_HINT: i32 = 798;
pub const EDT_TOPBAR_HIDE_APPS: i32 = 799;
pub const EDT_TOPBAR_MOVE_APPS: i32 = 800;
pub const BTN_TOPBAR_MOVEPOS_BASE: i32 = 801;
pub const LBL_TOPBAR_APPS_TIP: i32 = 807;
pub const BTN_TOPBAR_GLOW_CUSTOM: i32 = 735;
pub const BTN_DESKTOP_TAB_PANELS: i32 = 830;
pub const CHK_PNL_ENABLED: i32 = 831;
pub const BTN_PNL_RESTORE: i32 = 832;
pub const LBL_PNL_STATUS: i32 = 833;
pub const LBL_PNL_OPACITY: i32 = 840;
pub const SLD_PNL_OPACITY: i32 = 841;
pub const LBL_PNL_BLUR: i32 = 842;
pub const SLD_PNL_BLUR: i32 = 843;
pub const LBL_PNL_RADIUS: i32 = 844;
pub const SLD_PNL_RADIUS: i32 = 845;
pub const BTN_PNL_TILE_BASE: i32 = 846;
pub const CHK_PNL_NOTIFS: i32 = 853;
pub const CHK_PNL_CC: i32 = 854;
pub const CHK_PNL_TOASTS: i32 = 855;
pub const CHK_PNL_HIDE_FOCUS: i32 = 856;
pub const CHK_PNL_HIDE_SCROLL: i32 = 857;
pub const CHK_PNL_HIDE_PIPS: i32 = 858;
pub const BTN_DESKTOP_TAB_EXPLORER: i32 = 870;
pub const CHK_EXP_ENABLED: i32 = 871;
pub const BTN_EXP_RESTORE: i32 = 872;
pub const LBL_EXP_STATUS: i32 = 873;
pub const LBL_EXP_BLUR: i32 = 874;
pub const SLD_EXP_BLUR: i32 = 875;
pub const LBL_EXP_OPACITY: i32 = 880;
pub const SLD_EXP_OPACITY: i32 = 881;
pub const LBL_EXP_RADIUS: i32 = 882;
pub const SLD_EXP_RADIUS: i32 = 883;
pub const BTN_EXP_DRIVE_BASE: i32 = 884;
pub const BTN_EXP_ICON_BASE: i32 = 894;
pub const CHK_EXP_SCROLL: i32 = 899;
pub const CHK_EXP_DIVIDERS: i32 = 900;
pub const CHK_EXP_COMPACT_TABS: i32 = 901;
pub const CHK_REPLACE_UNCOMPRESSED: i32 = 907;
pub const BTN_REMOVE_DUPLICATES: i32 = 908;
pub const CHK_WGT_AUTO_SNAP: i32 = 909;
pub const CHK_TOPBAR_FOCUS: i32 = 910;
pub const CMB_LIB_AUTOROTATE: i32 = 911;
pub const BTN_LIB_SHUFFLE: i32 = 912;
pub const BTN_LIB_NEXT: i32 = 913;
pub const BTN_PREF_THEME_DARK: i32 = 914;
pub const BTN_PREF_THEME_WHITE: i32 = 915;
pub const BTN_PNL_STYLE_BASE: i32 = 916;
pub const BTN_TB_STYLE_BLUR: i32 = 919;
pub const BTN_TB_STYLE_ACRYLIC: i32 = 920;
pub const BTN_TB_STYLE_OPAQUE: i32 = 921;
pub const CHK_TB_TRAY_MENUS: i32 = 922;
pub const LBL_SM_BLUR: i32 = 923;
pub const SLD_SM_BLUR: i32 = 924;
pub const CHK_SM_PINNED_CARDS: i32 = 925;
pub const CHK_SM_HIDE_HEADERS: i32 = 926;
pub const BTN_DESKTOP_THEME_BASE: i32 = 927;
pub const BTN_WGT_CONFIGURE: i32 = 932;
pub const BTN_WGT_COLOR_ALL: i32 = 933;
pub const BTN_WGT_COLOR_DAY: i32 = 934;
pub const BTN_WGT_COLOR_DATE: i32 = 935;
pub const BTN_WGT_COLOR_TIME: i32 = 936;
pub const BTN_WGT_COLOR_RESET: i32 = 937;
pub const WGT_VIEW_PREVIEW: i32 = 0;
pub const WGT_VIEW_CONFIG: i32 = 1;
pub const WGT_VIEW_CONFIG_BORDERLESS: i32 = 2;
pub const LIBRARY_ROW_HEIGHT: f32 = 66.0;
pub const WGT_CATALOG_ROW_HEIGHT: f32 = 54.0;
pub const WGT_ACTIVE_ROW_HEIGHT: f32 = 46.0;

pub fn layout(width: f32, height: f32, page: i32, inspector_tab: i32) -> Scene {
    let compact_w = width < 980.0;
    let rail_w = if compact_w { 66.0 } else { 74.0 };
    let margin = if compact_w { 14.0 } else { 20.0 };
    let col_gap = if compact_w { 12.0 } else { 18.0 };
    let bottom_y = height - 16.0;
    let has_library = page == PAGE_WALLPAPER;
    let lib_w = if has_library {
        (width * 0.175).clamp(if compact_w { 196.0 } else { 228.0 }, 260.0)
    } else {
        0.0
    };
    let side = rail_w + lib_w;
    let main_x = side + margin;
    let main_w = (width - side - 2.0 * margin).max(320.0);

    let content_top = if page == PAGE_DESKTOP || page == PAGE_PREFERENCES {
        104.0
    } else {
        60.0
    };
    let content_h = (bottom_y - content_top).max(200.0);

    let (cw, rw) = if page == PAGE_DESKTOP {
        let min_rw = if compact_w { 320.0 } else { 360.0 };
        let max_lw = (main_w - col_gap - min_rw).max(260.0);
        let left_w = ((main_w - col_gap) * 0.43)
            .clamp(if compact_w { 276.0 } else { 368.0 }, 540.0)
            .min(max_lw);
        (left_w, main_w - col_gap - left_w)
    } else if page == PAGE_WALLPAPER {
        let min_cw = if compact_w { 270.0 } else { 340.0 };
        let max_rw = (main_w - col_gap - min_cw).max(240.0);
        let right_w = (width * 0.24)
            .clamp(if compact_w { 268.0 } else { 306.0 }, 348.0)
            .min(max_rw);
        (main_w - col_gap - right_w, right_w)
    } else if page == PAGE_WIDGETS {
        let min_rw = if compact_w { 290.0 } else { 330.0 };
        let max_lw = (main_w - col_gap - min_rw).max(300.0);
        let left_w = ((main_w - col_gap) * 0.56)
            .clamp(if compact_w { 320.0 } else { 430.0 }, 860.0)
            .min(max_lw);
        (left_w, main_w - col_gap - left_w)
    } else if inspector_tab == PREFS_TAB_GENERAL {
        let min_rw = if compact_w { 260.0 } else { 320.0 };
        let max_lw = (main_w - col_gap - min_rw).max(290.0);
        let left_w = ((main_w - col_gap) * 0.52)
            .clamp(if compact_w { 300.0 } else { 380.0 }, 740.0)
            .min(max_lw);
        (left_w, main_w - col_gap - left_w)
    } else {
        let half = (main_w - col_gap) / 2.0;
        (half, main_w - col_gap - half)
    };

    let mut scene = Scene {
        width,
        height,
        rail: Rect::new(0.0, 0.0, rail_w, height),
        has_library,
        sidebar: Rect::new(0.0, 0.0, side, height),
        center: Rect::new(main_x, content_top, cw, content_h),
        right: Rect::new(main_x + cw + col_gap, content_top, rw, content_h),
        ..Default::default()
    };

    let mut put = |id: i32, pane: Pane, x: f32, y: f32, w: f32, h: f32| {
        scene.controls.push(Placement {
            id,
            pane,
            rect: Rect::new(x, y, w, h),
            visible: id != UPDATE_BUTTON,
        });
    };

    // Sculpted Left Icon Rail (4 vertical icon-over-label tabs)
    let nav_x = ((rail_w - 52.0) * 0.5).max(4.0);
    for (index, id) in [180, 183, 184, 182].into_iter().enumerate() {
        put(
            id,
            Pane::Shell,
            nav_x,
            20.0 + index as f32 * 58.0,
            52.0,
            50.0,
        );
    }

    // Context-aware Library Drawer (ONLY on Stage so Desktop/Widgets/Prefs breathe!)
    if has_library {
        let lib_x = rail_w + 14.0;
        let inner_lib = lib_w - 28.0;
        scene.library_title_y = 18.0;
        scene.search_y = 44.0;
        let sort_w = (inner_lib * 0.37).clamp(76.0, 94.0);
        let search_w = inner_lib - sort_w - 6.0;
        put(140, Pane::Shell, lib_x, scene.search_y, search_w, 30.0);
        put(
            141,
            Pane::Shell,
            lib_x + search_w + 6.0,
            scene.search_y,
            sort_w,
            30.0,
        );

        let filter_y = scene.search_y + 38.0;
        let filter_w = (inner_lib - 8.0) / 3.0;
        for index in 0..3 {
            put(
                196 + index,
                Pane::Shell,
                lib_x + index as f32 * (filter_w + 4.0),
                filter_y,
                filter_w,
                28.0,
            );
        }

        let list_y = filter_y + 36.0;
        let utility_y = height - 124.0;
        let list_room = (utility_y - 8.0 - list_y).max(68.0);
        let full_rows = (list_room / LIBRARY_ROW_HEIGHT) as i32;
        let list_h = if full_rows > 0 {
            full_rows as f32 * LIBRARY_ROW_HEIGHT
        } else {
            list_room
        };
        scene.list_y = list_y;
        scene.list_h = list_h;
        put(110, Pane::Shell, lib_x, list_y, inner_lib, list_h);

        let util_w = (inner_lib - 25.0) / 6.0;
        for (idx, id) in [142, 143, 144, 145, 111, 671].into_iter().enumerate() {
            put(
                id,
                Pane::Shell,
                lib_x + idx as f32 * (util_w + 5.0),
                utility_y,
                util_w,
                28.0,
            );
        }
        let rotate_y = height - 88.0;
        let next_w = 44.0_f32.min((inner_lib * 0.24).max(38.0));
        let shuf_w = 42.0_f32.min((inner_lib * 0.23).max(36.0));
        let rot_w = (inner_lib - next_w - shuf_w - 8.0).max(52.0);
        put(CMB_LIB_AUTOROTATE, Pane::Shell, lib_x, rotate_y, rot_w, 28.0);
        put(BTN_LIB_SHUFFLE, Pane::Shell, lib_x + rot_w + 4.0, rotate_y, shuf_w, 28.0);
        put(BTN_LIB_NEXT, Pane::Shell, lib_x + rot_w + shuf_w + 8.0, rotate_y, next_w, 28.0);
        put(100, Pane::Shell, lib_x, height - 52.0, inner_lib, 36.0);
    }

    // Header utility pills (exact positions synced dynamically by sync_update_badge())
    let hr = main_x + main_w;
    put(UPDATE_BUTTON, Pane::Shell, hr - 118.0, 15.0, 118.0, 28.0);

    let panel_h = (content_h - 4.0).max(200.0);
    if page == PAGE_WALLPAPER {
        let info_h = 46.0;
        let status_h = 20.0;
        let bar_h = 36.0;
        let below_h = 10.0 + info_h + 6.0 + status_h + 8.0 + bar_h;
        let preview_h = (panel_h - below_h).max(200.0);
        let inner_cw = cw - 2.0;
        scene.preview_height = preview_h;
        scene.preview = Rect::new(0.0, 0.0, inner_cw, preview_h);
        scene.information = Rect::new(0.0, preview_h + 10.0, inner_cw, info_h);

        let status_y = preview_h + 10.0 + info_h + 6.0;
        let st_w = ((inner_cw - 12.0) * 0.44).round();
        put(108, Pane::Center, 2.0, status_y, st_w, 18.0);
        put(109, Pane::Center, 10.0 + st_w, status_y, (inner_cw - 12.0 - st_w).max(80.0), 18.0);

        let bar_y = status_y + status_h + 8.0;
        let refresh_w = 34.0;
        let bar_pool = (inner_cw - refresh_w - 24.0).max(160.0);
        let apply_w = (bar_pool * 0.27).clamp(58.0, 118.0).round();
        let stop_w = (bar_pool * 0.21).clamp(48.0, 92.0).round();
        let pause_w = (bar_pool * 0.20).clamp(46.0, 88.0).round();
        let auto_opt_w = (bar_pool - apply_w - stop_w - pause_w).clamp(64.0, 152.0).round();
        let refresh_x = inner_cw - refresh_w;
        let stop_x = refresh_x - 6.0 - stop_w;
        let pause_x = stop_x - 6.0 - pause_w;
        let apply_x = pause_x - 6.0 - apply_w;
        let auto_opt_x = (apply_x - 6.0 - auto_opt_w).max(0.0);
        put(BTN_FOOTER_AUTO_OPT, Pane::Center, auto_opt_x, bar_y, auto_opt_w, bar_h);
        put(101, Pane::Center, apply_x, bar_y, apply_w, bar_h);
        put(102, Pane::Center, pause_x, bar_y, pause_w, bar_h);
        put(103, Pane::Center, stop_x, bar_y, stop_w, bar_h);
        put(175, Pane::Center, refresh_x, bar_y, refresh_w, bar_h);
        scene.center_height = content_h;

        // Clean right inspector sheet with Playback / Adjust switcher
        let pad = 16.0;
        let iw = (rw - 2.0) - 2.0 * pad;
        let tab_w = (iw - 8.0) / 2.0;
        put(270, Pane::Right, pad + 2.0, 14.0, tab_w, 28.0);
        put(271, Pane::Right, pad + 6.0 + tab_w, 14.0, tab_w, 28.0);

        if inspector_tab == INSPECTOR_TAB_ADJUST {
            put(260, Pane::Right, pad, 100.0, iw, 32.0);
            put(262, Pane::Right, pad + iw - 54.0, 146.0, 54.0, 18.0);
            put(261, Pane::Right, pad, 170.0, iw, 24.0);
            put(263, Pane::Right, pad, 250.0, iw, 30.0);
            put(264, Pane::Right, pad, 288.0, iw, 30.0);
        } else {
            put(104, Pane::Right, pad, 92.0, iw, 26.0);
            put(255, Pane::Right, pad, 142.0, iw, 26.0);
            let fit_w = (iw - 18.0) / 4.0;
            for (index, id) in [245, 246, 247, 254].into_iter().enumerate() {
                put(
                    id,
                    Pane::Right,
                    pad + index as f32 * (fit_w + 6.0),
                    192.0,
                    fit_w,
                    34.0,
                );
            }

            put(272, Pane::Right, pad + iw - 108.0, 270.0, 38.0, 22.0);
            put(249, Pane::Right, pad + iw - 64.0, 270.0, 64.0, 22.0);
            put(248, Pane::Right, pad, 298.0, iw, 24.0);
            let fps_w = (iw - 18.0) / 4.0;
            for index in 0..4 {
                put(
                    256 + index,
                    Pane::Right,
                    pad + index as f32 * (fps_w + 6.0),
                    366.0,
                    fps_w,
                    28.0,
                );
            }
            for index in 0..4 {
                put(
                    273 + index,
                    Pane::Right,
                    pad + index as f32 * (fps_w + 6.0),
                    426.0,
                    fps_w,
                    28.0,
                );
            }
        }
        scene.right_height = content_h.max(if inspector_tab == INSPECTOR_TAB_ADJUST { 334.0 } else { 468.0 });
    } else if page == PAGE_DESKTOP {
        // Full-width 5-tab segmented pill bar spanning cleanly above both columns
        scene.desktop_tabs_bar = Rect::new(main_x, 60.0, main_w, 34.0);
        let d_ids = [
            460,
            461,
            BTN_DESKTOP_TAB_PANELS,
            BTN_DESKTOP_TAB_EXPLORER,
            640,
        ];
        let tab_w = (main_w - 8.0 - 4.0 * 4.0) / 5.0;
        for (idx, id) in d_ids.into_iter().enumerate() {
            put(
                id,
                Pane::Shell,
                main_x + 4.0 + idx as f32 * (tab_w + 4.0),
                63.0,
                tab_w,
                28.0,
            );
        }

        // Left column: Live Interactive Desktop Preview + Master Toggle, One-Click Theme & Status
        let c_w = cw - 2.0;
        let preview_h = (content_h - 170.0).clamp(176.0, 304.0);
        scene.desktop_preview = Rect::new(0.0, 0.0, c_w, preview_h);
        let py = preview_h + 18.0;
        if inspector_tab == DESKTOP_TAB_TOP_BAR
            || inspector_tab == DESKTOP_TAB_TOP_BAR_BEHAVIOR
        {
            let prev_w = if c_w < 340.0 { 98.0 } else { 122.0 };
            let rst_w = if c_w < 340.0 { 58.0 } else { 72.0 };
            put(641, Pane::Center, 16.0, py, (c_w - prev_w - rst_w - 48.0).max(80.0), 28.0);
            put(
                BTN_TOPBAR_PREVIEW_MODE,
                Pane::Center,
                c_w - rst_w - prev_w - 24.0,
                py,
                prev_w,
                28.0,
            );
            put(642, Pane::Center, c_w - rst_w - 16.0, py, rst_w, 28.0);
            put(643, Pane::Center, 16.0, py + 34.0, c_w - 32.0, 20.0);
        } else {
            let (en_id, rst_id, st_id) = match inspector_tab {
                DESKTOP_TAB_START_MENU => (462, 463, 464),
                DESKTOP_TAB_SHELL_PANELS => (CHK_PNL_ENABLED, BTN_PNL_RESTORE, LBL_PNL_STATUS),
                DESKTOP_TAB_EXPLORER => (CHK_EXP_ENABLED, BTN_EXP_RESTORE, LBL_EXP_STATUS),
                _ => (400, 401, 419),
            };
            let btn_w = 92.0;
            put(en_id, Pane::Center, 16.0, py, c_w - btn_w - 40.0, 28.0);
            put(rst_id, Pane::Center, c_w - btn_w - 16.0, py, btn_w, 28.0);
            put(st_id, Pane::Center, 16.0, py + 34.0, c_w - 32.0, 20.0);
        }
        let theme_y = py + 74.0;
        let theme_w = ((c_w - 32.0 - 4.0 * 4.0) / 5.0).max(40.0);
        for idx in 0..5 {
            put(
                BTN_DESKTOP_THEME_BASE + idx,
                Pane::Center,
                16.0 + idx as f32 * (theme_w + 4.0),
                theme_y,
                theme_w,
                24.0,
            );
        }
        scene.center_height = (py + 148.0).min(content_h);

        // Right column: Clean frameless customization flow (fits 1100x660 with ZERO scroll!)
        let pad = 22.0;
        let riw = (rw - 2.0) - 2.0 * pad;
        let rhalf = (riw - 14.0) / 2.0;

        if inspector_tab == DESKTOP_TAB_TOP_BAR {
            let sub_w = (riw - 6.0) / 2.0;
            put(BTN_TOPBAR_SUBTAB_STYLE, Pane::Right, pad, 4.0, sub_w, 24.0);
            put(
                BTN_TOPBAR_SUBTAB_BEHAVIOR,
                Pane::Right,
                pad + sub_w + 6.0,
                4.0,
                sub_w,
                24.0,
            );
            let mode_w = (riw - 12.0) / 3.0;
            for (idx, id) in [644, 645, 780].into_iter().enumerate() {
                put(id, Pane::Right, pad + idx as f32 * (mode_w + 6.0), 45.0, mode_w, 21.0);
            }
            let mode_w2 = (riw - 6.0) / 2.0;
            for (idx, id) in [781, 646].into_iter().enumerate() {
                put(id, Pane::Right, pad + idx as f32 * (mode_w2 + 6.0), 69.0, mode_w2, 21.0);
            }
            let surf_w = (riw - 24.0) / 5.0;
            for (idx, id) in [647, 648, 649, 650, 734].into_iter().enumerate() {
                put(id, Pane::Right, pad + idx as f32 * (surf_w + 6.0), 107.0, surf_w, 21.0);
            }
            let scale_w = (riw - 18.0) / 4.0;
            for idx in 0..4 {
                put(739 + idx, Pane::Right, pad + idx as f32 * (scale_w + 6.0), 145.0, scale_w, 21.0);
            }
            let auto_w = ((riw - 8.0) * 0.34).round();
            put(743, Pane::Right, pad, 183.0, auto_w, 22.0);
            put(BTN_TOPBAR_GLOW_CUSTOM, Pane::Right, pad + auto_w + 8.0, 183.0, riw - auto_w - 8.0, 22.0);
            put(651, Pane::Right, pad, 208.0, riw, 13.0);
            put(652, Pane::Right, pad, 221.0, riw, 18.0);
            let rows: [(i32, i32); 6] = [
                (653, 654),
                (655, 656),
                (657, 658),
                (659, 660),
                (751, 752),
                (661, 664),
            ];
            for (r, (left_id, right_id)) in rows.into_iter().enumerate() {
                let y = 260.0 + r as f32 * 24.0;
                if left_id == 657 {
                    let fmt_w = 50.0;
                    put(left_id, Pane::Right, pad, y, rhalf - fmt_w - 4.0, 22.0);
                    put(815, Pane::Right, pad + rhalf - fmt_w, y, fmt_w, 22.0);
                } else {
                    put(left_id, Pane::Right, pad, y, rhalf, 22.0);
                }
                put(right_id, Pane::Right, pad + rhalf + 14.0, y, rhalf, 22.0);
            }
            put(662, Pane::Right, pad, 408.0, riw, 13.0);
            put(663, Pane::Right, pad, 421.0, riw, 18.0);
            put(CHK_TOPBAR_FOCUS, Pane::Right, pad, 443.0, rhalf, 22.0);
            scene.right_height = 470.0;
        } else if inspector_tab == DESKTOP_TAB_TOP_BAR_BEHAVIOR {
            let sub_w = (riw - 6.0) / 2.0;
            put(BTN_TOPBAR_SUBTAB_STYLE, Pane::Right, pad, 4.0, sub_w, 24.0);
            put(
                BTN_TOPBAR_SUBTAB_BEHAVIOR,
                Pane::Right,
                pad + sub_w + 6.0,
                4.0,
                sub_w,
                24.0,
            );
            let trig_w = (riw - 18.0) / 4.0;
            for idx in 0..4 {
                put(
                    BTN_TOPBAR_TRIGGER_BASE + idx,
                    Pane::Right,
                    pad + idx as f32 * (trig_w + 6.0),
                    48.0,
                    trig_w,
                    24.0,
                );
            }
            put(LBL_TOPBAR_DELAY, Pane::Right, pad, 78.0, riw, 13.0);
            put(SLD_TOPBAR_DELAY, Pane::Right, pad, 92.0, riw, 20.0);
            put(BTN_TOPBAR_HOTKEY, Pane::Right, pad, 132.0, riw - 86.0, 26.0);
            put(
                BTN_TOPBAR_HOTKEY_CLEAR,
                Pane::Right,
                pad + riw - 78.0,
                132.0,
                78.0,
                26.0,
            );
            let pos_w = (riw - 12.0) / 3.0;
            for idx in 0..3 {
                put(
                    BTN_TOPBAR_POS_BASE + idx,
                    Pane::Right,
                    pad + idx as f32 * (pos_w + 6.0),
                    186.0,
                    pos_w,
                    24.0,
                );
                put(
                    BTN_TOPBAR_POS_BASE + 3 + idx,
                    Pane::Right,
                    pad + idx as f32 * (pos_w + 6.0),
                    214.0,
                    pos_w,
                    24.0,
                );
            }
            put(LBL_TOPBAR_POS_HINT, Pane::Right, pad, 242.0, riw, 16.0);
            put(EDT_TOPBAR_HIDE_APPS, Pane::Right, pad, 284.0, riw, 26.0);
            put(EDT_TOPBAR_MOVE_APPS, Pane::Right, pad, 332.0, riw, 26.0);
            for idx in 0..3 {
                put(
                    BTN_TOPBAR_MOVEPOS_BASE + idx,
                    Pane::Right,
                    pad + idx as f32 * (pos_w + 6.0),
                    378.0,
                    pos_w,
                    22.0,
                );
                put(
                    BTN_TOPBAR_MOVEPOS_BASE + 3 + idx,
                    Pane::Right,
                    pad + idx as f32 * (pos_w + 6.0),
                    404.0,
                    pos_w,
                    22.0,
                );
            }
            put(LBL_TOPBAR_APPS_TIP, Pane::Right, pad, 432.0, riw, 16.0);
            scene.right_height = 458.0;
        } else if inspector_tab == DESKTOP_TAB_SHELL_PANELS {
            let sty_w = (riw - 12.0) / 3.0;
            for idx in 0..3 {
                put(
                    BTN_PNL_STYLE_BASE + idx,
                    Pane::Right,
                    pad + idx as f32 * (sty_w + 6.0),
                    26.0,
                    sty_w,
                    26.0,
                );
            }
            put(LBL_PNL_BLUR, Pane::Right, pad, 76.0, rhalf, 14.0);
            put(SLD_PNL_BLUR, Pane::Right, pad, 92.0, rhalf, 20.0);
            put(LBL_PNL_OPACITY, Pane::Right, pad + rhalf + 14.0, 76.0, rhalf, 14.0);
            put(SLD_PNL_OPACITY, Pane::Right, pad + rhalf + 14.0, 92.0, rhalf, 20.0);
            put(LBL_PNL_RADIUS, Pane::Right, pad, 124.0, riw, 14.0);
            put(SLD_PNL_RADIUS, Pane::Right, pad, 140.0, riw, 20.0);
            let tile_w = (riw - 12.0) / 3.0;
            for idx in 0..3 {
                put(
                    BTN_PNL_TILE_BASE + idx,
                    Pane::Right,
                    pad + idx as f32 * (tile_w + 6.0),
                    188.0,
                    tile_w,
                    26.0,
                );
            }
            let rows: [(i32, i32); 3] = [
                (CHK_PNL_NOTIFS, CHK_PNL_CC),
                (CHK_PNL_TOASTS, CHK_PNL_HIDE_FOCUS),
                (CHK_PNL_HIDE_SCROLL, CHK_PNL_HIDE_PIPS),
            ];
            for (r, (lid, rid)) in rows.into_iter().enumerate() {
                let y = 236.0 + r as f32 * 28.0;
                put(lid, Pane::Right, pad, y, rhalf, 24.0);
                put(rid, Pane::Right, pad + rhalf + 14.0, y, rhalf, 24.0);
            }
            scene.right_height = 330.0;
        } else if inspector_tab == DESKTOP_TAB_EXPLORER {
            put(LBL_EXP_BLUR, Pane::Right, pad, 28.0, rhalf, 14.0);
            put(SLD_EXP_BLUR, Pane::Right, pad, 44.0, rhalf, 20.0);
            put(LBL_EXP_OPACITY, Pane::Right, pad + rhalf + 14.0, 28.0, rhalf, 14.0);
            put(SLD_EXP_OPACITY, Pane::Right, pad + rhalf + 14.0, 44.0, rhalf, 20.0);
            put(LBL_EXP_RADIUS, Pane::Right, pad, 74.0, riw, 14.0);
            put(SLD_EXP_RADIUS, Pane::Right, pad, 90.0, riw, 20.0);
            let q5 = (riw - 24.0) / 5.0;
            for idx in 0..5 {
                put(
                    BTN_EXP_DRIVE_BASE + idx,
                    Pane::Right,
                    pad + idx as f32 * (q5 + 6.0),
                    132.0,
                    q5,
                    26.0,
                );
            }
            put(BTN_EXP_ICON_BASE, Pane::Right, pad, 182.0, rhalf, 28.0);
            put(
                BTN_EXP_ICON_BASE + 1,
                Pane::Right,
                pad + rhalf + 14.0,
                182.0,
                rhalf,
                28.0,
            );
            put(CHK_EXP_SCROLL, Pane::Right, pad, 246.0, rhalf, 24.0);
            put(CHK_EXP_COMPACT_TABS, Pane::Right, pad + rhalf + 14.0, 246.0, rhalf, 24.0);
            put(CHK_EXP_DIVIDERS, Pane::Right, pad, 276.0, riw, 24.0);
            scene.right_height = 320.0;
        } else if inspector_tab == DESKTOP_TAB_START_MENU {
            let sm_style_w = (riw - 16.0) / 3.0;
            for index in 0..3 {
                put(465 + index, Pane::Right, pad + index as f32 * (sm_style_w + 8.0), 34.0, sm_style_w, 48.0);
                put(628 + index, Pane::Right, pad + index as f32 * (sm_style_w + 8.0), 90.0, sm_style_w, 48.0);
            }
            put(468, Pane::Right, pad, 152.0, rhalf, 16.0);
            put(469, Pane::Right, pad, 168.0, rhalf, 22.0);
            put(LBL_SM_BLUR, Pane::Right, pad + rhalf + 14.0, 152.0, rhalf, 16.0);
            put(SLD_SM_BLUR, Pane::Right, pad + rhalf + 14.0, 168.0, rhalf, 22.0);
            let sm_size_w = (riw - 18.0) / 4.0;
            for index in 0..3 {
                put(470 + index, Pane::Right, pad + index as f32 * (sm_size_w + 6.0), 214.0, sm_size_w, 28.0);
            }
            put(633, Pane::Right, pad + 3.0 * (sm_size_w + 6.0), 214.0, sm_size_w, 28.0);
            put(473, Pane::Right, pad, 256.0, rhalf, 26.0);
            put(474, Pane::Right, pad + rhalf + 14.0, 256.0, rhalf, 26.0);
            put(475, Pane::Right, pad, 286.0, rhalf, 26.0);
            put(476, Pane::Right, pad + rhalf + 14.0, 286.0, rhalf, 26.0);
            put(CHK_SM_PINNED_CARDS, Pane::Right, pad, 316.0, rhalf, 26.0);
            put(CHK_SM_HIDE_HEADERS, Pane::Right, pad + rhalf + 14.0, 316.0, rhalf, 26.0);
            put(477, Pane::Right, pad, 358.0, rhalf, 16.0);
            put(478, Pane::Right, pad, 376.0, rhalf, 22.0);
            put(631, Pane::Right, pad + rhalf + 14.0, 358.0, rhalf, 16.0);
            put(632, Pane::Right, pad + rhalf + 14.0, 376.0, rhalf, 22.0);
            scene.right_height = 414.0;
        } else {
            // Taskbar (3x3 styles grid + translucency/behavior + corner roundness)
            let style_w = (riw - 16.0) / 3.0;
            let tb_ids = [
                402,
                BTN_TB_STYLE_BLUR,
                BTN_TB_STYLE_ACRYLIC,
                BTN_TB_STYLE_OPAQUE,
                403,
                404,
                620,
                621,
                622,
            ];
            for (index, id) in tb_ids.into_iter().enumerate() {
                let col = (index % 3) as f32;
                let row = (index / 3) as f32;
                put(
                    id,
                    Pane::Right,
                    pad + col * (style_w + 8.0),
                    30.0 + row * 49.0,
                    style_w,
                    44.0,
                );
            }
            put(407, Pane::Right, pad, 180.0, rhalf, 16.0);
            put(408, Pane::Right, pad, 196.0, rhalf, 22.0);
            put(624, Pane::Right, pad + rhalf + 14.0, 180.0, rhalf, 16.0);
            put(625, Pane::Right, pad + rhalf + 14.0, 196.0, rhalf, 22.0);
            put(416, Pane::Right, pad, 240.0, rhalf, 26.0);
            put(417, Pane::Right, pad + rhalf + 14.0, 240.0, rhalf, 26.0);
            put(420, Pane::Right, pad, 270.0, rhalf, 26.0);
            put(626, Pane::Right, pad + rhalf + 14.0, 270.0, rhalf, 26.0);
            put(627, Pane::Right, pad, 300.0, rhalf, 26.0);
            put(CHK_TB_TRAY_MENUS, Pane::Right, pad + rhalf + 14.0, 300.0, rhalf, 26.0);
            put(422, Pane::Right, pad, 342.0, riw, 16.0);
            put(423, Pane::Right, pad, 360.0, riw, 22.0);
            scene.right_height = 398.0;
        }
    } else if page == PAGE_WIDGETS {
        // Giant Live Desktop Preview + Frameless Studio Controls
        let c_w = cw - 2.0;
        let pad = 6.0;
        let iw = c_w - 2.0 * pad;
        put(500, Pane::Center, pad, 0.0, iw - 108.0, 26.0);
        put(501, Pane::Center, pad + iw - 96.0, 0.0, 96.0, 26.0);
        put(502, Pane::Center, pad, 28.0, iw, 16.0);

        let stage_h = (content_h * 0.42).clamp(184.0, 326.0);
        scene.widget_preview_stage = Rect::new(pad, 48.0, iw, stage_h);

        let cat_y = 48.0 + stage_h + 12.0;
        let cat_w = (iw - 12.0) / 4.0;
        for (idx, id) in [539, 503, 504, 505].into_iter().enumerate() {
            put(id, Pane::Center, pad + idx as f32 * (cat_w + 4.0), cat_y, cat_w, 24.0);
        }
        let list_y = cat_y + 30.0;
        let list_h = (content_h - list_y - 40.0).max(108.0);
        put(508, Pane::Center, pad, list_y, iw, list_h);

        let btn_y = content_h - 32.0;
        put(509, Pane::Center, pad, btn_y, iw, 30.0);
        scene.center_height = content_h;

        let rpad = 16.0;
        let riw = (rw - 2.0) - 2.0 * rpad;
        put(511, Pane::Right, rpad, 18.0, riw, 84.0);
        let cfg_w = ((riw - 10.0) * 0.44).round();
        let rem_w = ((riw - 10.0 - cfg_w) * 0.5).floor();
        put(BTN_WGT_CONFIGURE, Pane::Right, rpad, 108.0, cfg_w, 26.0);
        put(512, Pane::Right, rpad + cfg_w + 5.0, 108.0, rem_w, 26.0);
        put(513, Pane::Right, rpad + cfg_w + rem_w + 10.0, 108.0, riw - cfg_w - rem_w - 10.0, 26.0);
        let row2_w = (riw - 10.0) / 3.0;
        for (index, id) in [541, 542, 514].into_iter().enumerate() {
            put(id, Pane::Right, rpad + index as f32 * (row2_w + 5.0), 138.0, row2_w, 24.0);
        }

        if inspector_tab == WGT_VIEW_PREVIEW {
            scene.right_height = 172.0;
        } else {
            put(515, Pane::Right, rpad, 172.0, riw, 15.0);
            let center_w = 74.0;
            let toggle_w = ((riw - center_w - 16.0) / 2.0).floor();
            put(516, Pane::Right, rpad, 190.0, toggle_w, 24.0);
            put(CHK_WGT_AUTO_SNAP, Pane::Right, rpad + toggle_w + 8.0, 190.0, toggle_w, 24.0);
            put(517, Pane::Right, rpad + riw - center_w, 190.0, center_w, 24.0);

            let is_borderless = inspector_tab == WGT_VIEW_CONFIG_BORDERLESS;
            let rthird = (riw - 12.0) / 3.0;
            let meta_y = if is_borderless {
                let reset_w = 64.0;
                put(BTN_WGT_COLOR_ALL, Pane::Right, rpad, 235.0, riw - reset_w - 6.0, 22.0);
                put(BTN_WGT_COLOR_RESET, Pane::Right, rpad + riw - reset_w, 235.0, reset_w, 22.0);
                for (idx, id) in [BTN_WGT_COLOR_DAY, BTN_WGT_COLOR_DATE, BTN_WGT_COLOR_TIME]
                    .into_iter()
                    .enumerate()
                {
                    put(id, Pane::Right, rpad + idx as f32 * (rthird + 6.0), 262.0, rthird, 22.0);
                }
                307.0
            } else {
                let surf_w = (riw - 15.0) / 4.0;
                for index in 0..4 {
                    put(518 + index, Pane::Right, rpad + index as f32 * (surf_w + 5.0), 235.0, surf_w, 22.0);
                }
                let reset_w = 64.0;
                put(BTN_WGT_COLOR_ALL, Pane::Right, rpad, 275.0, riw - reset_w - 6.0, 22.0);
                put(BTN_WGT_COLOR_RESET, Pane::Right, rpad + riw - reset_w, 275.0, reset_w, 22.0);
                315.0
            };

            put(528, Pane::Right, rpad, meta_y, rthird, 24.0);
            put(529, Pane::Right, rpad + rthird + 6.0, meta_y, rthird, 24.0);
            put(540, Pane::Right, rpad + (rthird + 6.0) * 2.0, meta_y, rthird, 24.0);

            let scale_y = meta_y + 30.0;
            put(530, Pane::Right, rpad, scale_y, riw, 14.0);
            put(531, Pane::Right, rpad, scale_y + 15.0, riw, 18.0);

            let param_lbl_y = if !is_borderless {
                let op_y = scale_y + 37.0;
                put(532, Pane::Right, rpad, op_y, riw, 14.0);
                put(533, Pane::Right, rpad, op_y + 15.0, riw, 18.0);
                op_y + 38.0
            } else {
                scale_y + 40.0
            };
            put(534, Pane::Right, rpad, param_lbl_y, riw, 14.0);
            put(535, Pane::Right, rpad, param_lbl_y + 16.0, riw, 24.0);
            let opt_w = (riw - 12.0) / 3.0;
            for index in 0..3 {
                put(536 + index, Pane::Right, rpad + index as f32 * (opt_w + 6.0), param_lbl_y + 44.0, opt_w, 24.0);
            }
            scene.right_height = param_lbl_y + 74.0;
        }
    } else {
        let _ = PAGE_PREFERENCES;
        scene.prefs_tabs_bar = Rect::new(main_x, 60.0, 264.0_f32.min(main_w), 32.0);
        let p_ids = [
            BTN_PREFS_TAB_GENERAL,
            BTN_PREFS_TAB_AUTOMATION,
        ];
        let pt_w = (scene.prefs_tabs_bar.w - 4.0) / 2.0;
        for (idx, id) in p_ids.into_iter().enumerate() {
            put(
                id,
                Pane::Shell,
                main_x + idx as f32 * (pt_w + 4.0),
                62.0,
                pt_w,
                28.0,
            );
        }

        if inspector_tab == PREFS_TAB_AUTOMATION {
            let pad = 8.0;
            let iw = (cw - 2.0) - 2.0 * pad;
            put(287, Pane::Center, pad, 44.0, iw, 30.0);
            let btn_w = 104.0_f32.min((iw - 8.0) / 2.0);
            put(288, Pane::Center, pad, 82.0, btn_w, 30.0);
            put(281, Pane::Center, pad + btn_w + 8.0, 82.0, btn_w, 30.0);
            scene.center_height = 240.0;

            let rpad = 18.0;
            let riw = (rw - 2.0) - 2.0 * rpad;
            put(282, Pane::Right, rpad, 44.0, riw, 28.0);
            let hr_w = (riw - 12.0) / 2.0;
            put(285, Pane::Right, rpad, 94.0, hr_w, 28.0);
            put(289, Pane::Right, rpad + hr_w + 12.0, 94.0, hr_w, 28.0);
            put(283, Pane::Right, rpad, 148.0, riw - 36.0, 30.0);
            put(290, Pane::Right, rpad + riw - 28.0, 148.0, 28.0, 30.0);
            put(284, Pane::Right, rpad, 192.0, riw - 36.0, 30.0);
            put(291, Pane::Right, rpad + riw - 28.0, 192.0, 28.0, 30.0);
            scene.right_height = 260.0;
        } else {
            // PREFS_TAB_GENERAL
            let pad = 8.0;
            let iw = (cw - 2.0) - 2.0 * pad;
            let prof_w = (iw - 16.0) / 3.0;
            for (idx, id) in [
                BTN_PREF_PROF_ADAPTIVE,
                BTN_PREF_PROF_ECO,
                BTN_PREF_PROF_CINEMA,
            ]
            .into_iter()
            .enumerate()
            {
                put(id, Pane::Center, pad + idx as f32 * (prof_w + 8.0), 36.0, prof_w, 62.0);
            }
            put(147, Pane::Center, pad, 114.0, iw, 28.0);
            let hk_w = ((iw - 12.0) * 0.58).round();
            put(280, Pane::Center, pad, 148.0, hk_w, 28.0);
            put(286, Pane::Center, pad + hk_w + 12.0, 148.0, iw - hk_w - 12.0, 28.0);

            let lbl_col = (iw * 0.44).round();
            let dd_w = iw - lbl_col;
            let theme_btn_w = ((dd_w - 8.0) / 2.0).max(56.0);
            put(BTN_PREF_THEME_DARK, Pane::Center, pad + lbl_col, 198.0, theme_btn_w, 28.0);
            put(
                BTN_PREF_THEME_WHITE,
                Pane::Center,
                pad + lbl_col + dd_w - theme_btn_w,
                198.0,
                theme_btn_w,
                28.0,
            );
            for (idx, id) in [146, 114, 115, 116, 117].into_iter().enumerate() {
                put(
                    id,
                    Pane::Center,
                    pad + lbl_col,
                    236.0 + idx as f32 * 36.0,
                    dd_w,
                    28.0,
                );
            }
            scene.center_height = 428.0;

            let rpad = 18.0;
            let riw = (rw - 2.0) - 2.0 * rpad;
            put(190, Pane::Right, rpad, 48.0, riw, 28.0);
            put(191, Pane::Right, rpad, 84.0, riw, 28.0);
            put(168, Pane::Right, rpad, 122.0, riw, 44.0);
            let third = (riw - 16.0) / 3.0;
            for (idx, id) in [165, 166, 170].into_iter().enumerate() {
                put(id, Pane::Right, rpad + idx as f32 * (third + 8.0), 176.0, third, 32.0);
            }
            let quarter = (riw - 18.0) / 4.0;
            for (idx, id) in [171, 172, 173, 174].into_iter().enumerate() {
                put(id, Pane::Right, rpad + idx as f32 * (quarter + 6.0), 218.0, quarter, 28.0);
            }
            put(CHK_REPLACE_UNCOMPRESSED, Pane::Right, rpad, 256.0, riw, 28.0);
            put(BTN_REMOVE_DUPLICATES, Pane::Right, rpad, 292.0, riw, 30.0);
            scene.right_height = 338.0;
        }
    }

    scene
}

#[cfg(test)]
mod tests {
    use super::{
        layout, Pane, DESKTOP_TAB_EXPLORER, DESKTOP_TAB_SHELL_PANELS,
        DESKTOP_TAB_START_MENU, DESKTOP_TAB_TASKBAR, DESKTOP_TAB_TOP_BAR,
        DESKTOP_TAB_TOP_BAR_BEHAVIOR, INSPECTOR_TAB_ADJUST, INSPECTOR_TAB_PLAYBACK,
        PAGE_DESKTOP, PAGE_PREFERENCES, PAGE_WALLPAPER, PAGE_WIDGETS, PREFS_TAB_AUTOMATION,
        PREFS_TAB_GENERAL, WGT_VIEW_CONFIG, WGT_VIEW_CONFIG_BORDERLESS, WGT_VIEW_PREVIEW,
    };

    #[test]
    fn panes_fit_default_minimum_and_large_windows() {
        for (width, height) in [(860.0, 580.0), (1100.0, 660.0), (1580.0, 900.0), (1920.0, 1080.0), (2200.0, 1280.0)] {
            for page in [PAGE_WALLPAPER, PAGE_PREFERENCES, PAGE_DESKTOP, PAGE_WIDGETS] {
                let tabs = if page == PAGE_WALLPAPER {
                    &[INSPECTOR_TAB_PLAYBACK, INSPECTOR_TAB_ADJUST][..]
                } else if page == PAGE_DESKTOP {
                    &[
                        DESKTOP_TAB_TASKBAR,
                        DESKTOP_TAB_START_MENU,
                        DESKTOP_TAB_SHELL_PANELS,
                        DESKTOP_TAB_EXPLORER,
                        DESKTOP_TAB_TOP_BAR,
                        DESKTOP_TAB_TOP_BAR_BEHAVIOR,
                    ][..]
                } else if page == PAGE_PREFERENCES {
                    &[PREFS_TAB_GENERAL, PREFS_TAB_AUTOMATION][..]
                } else {
                    &[WGT_VIEW_PREVIEW, WGT_VIEW_CONFIG, WGT_VIEW_CONFIG_BORDERLESS][..]
                };
                for &tab in tabs {
                    let scene = layout(width, height, page, tab);
                    assert!(scene.sidebar.right() <= width);
                    assert!(scene.center.x >= scene.sidebar.right());
                    assert!(scene.center.w > 0.0);
                    assert_eq!(scene.center.y, scene.right.y);
                    assert_eq!(scene.center.h, scene.right.h);
                    assert!(scene.right.right() <= width + 0.01);
                    assert!(scene.right.w > 0.0);
                    assert_eq!(scene.rail.bottom(), height);
                    for placement in &scene.controls {
                        if placement.pane == Pane::Shell {
                            assert!(
                                placement.rect.right() <= width + 0.01,
                                "{width}x{height} page {page} tab {tab} id {}",
                                placement.id
                            );
                            assert!(
                                placement.rect.bottom() <= height + 0.01,
                                "{width}x{height} page {page} tab {tab} id {}",
                                placement.id
                            );
                        } else if placement.pane == Pane::Center {
                            assert!(
                                placement.rect.right() <= scene.center.w + 0.01,
                                "{width}x{height} page {page} tab {tab} center id {}",
                                placement.id
                            );
                            assert!(
                                placement.rect.bottom() <= scene.center_height + 0.01,
                                "{width}x{height} page {page} tab {tab} center id {}",
                                placement.id
                            );
                        } else if placement.pane == Pane::Right {
                            assert!(
                                placement.rect.right() <= scene.right.w + 0.01,
                                "{width}x{height} page {page} tab {tab} right id {}",
                                placement.id
                            );
                            assert!(
                                placement.rect.bottom() <= scene.right_height + 0.01,
                                "{width}x{height} page {page} tab {tab} right id {}",
                                placement.id
                            );
                        }
                    }
                    for (i, a) in scene.controls.iter().enumerate() {
                        if !a.visible {
                            continue;
                        }
                        for b in &scene.controls[i + 1..] {
                            if !b.visible || a.pane != b.pane {
                                continue;
                            }
                            let overlap_x =
                                a.rect.x < b.rect.right() - 0.5 && b.rect.x < a.rect.right() - 0.5;
                            let overlap_y =
                                a.rect.y < b.rect.bottom() - 0.5 && b.rect.y < a.rect.bottom() - 0.5;
                            assert!(
                                !(overlap_x && overlap_y),
                                "{width}x{height} page {page} tab {tab} overlap between {} and {}",
                                a.id,
                                b.id
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn sidebar_and_panels_reflow_smoothly_across_resizes() {
        let small = layout(860.0, 580.0, PAGE_WALLPAPER, INSPECTOR_TAB_PLAYBACK);
        let medium = layout(1280.0, 800.0, PAGE_WALLPAPER, INSPECTOR_TAB_PLAYBACK);
        let wide = layout(2000.0, 1120.0, PAGE_WALLPAPER, INSPECTOR_TAB_PLAYBACK);
        assert!(small.sidebar.w < medium.sidebar.w);
        assert!(small.center.w < medium.center.w && medium.center.w < wide.center.w);
        assert!(small.right.w < medium.right.w);

        let d_small = layout(860.0, 580.0, PAGE_DESKTOP, DESKTOP_TAB_TASKBAR);
        let d_wide = layout(1920.0, 1080.0, PAGE_DESKTOP, DESKTOP_TAB_TASKBAR);
        assert!(d_small.desktop_tabs_bar.w < d_wide.desktop_tabs_bar.w);
        assert!(d_small.center.w < d_wide.center.w && d_small.right.w < d_wide.right.w);
    }

    #[test]
    fn all_pages_fit_without_scrolling() {
        for (width, height) in [(1100.0, 660.0), (1580.0, 900.0), (1920.0, 1080.0)] {
            for page in [PAGE_WALLPAPER, PAGE_PREFERENCES, PAGE_DESKTOP, PAGE_WIDGETS] {
                let tabs = if page == PAGE_WALLPAPER {
                    &[INSPECTOR_TAB_PLAYBACK, INSPECTOR_TAB_ADJUST][..]
                } else if page == PAGE_DESKTOP {
                    &[
                        DESKTOP_TAB_TASKBAR,
                        DESKTOP_TAB_START_MENU,
                        DESKTOP_TAB_SHELL_PANELS,
                        DESKTOP_TAB_EXPLORER,
                        DESKTOP_TAB_TOP_BAR,
                        DESKTOP_TAB_TOP_BAR_BEHAVIOR,
                    ][..]
                } else if page == PAGE_PREFERENCES {
                    &[PREFS_TAB_GENERAL, PREFS_TAB_AUTOMATION][..]
                } else {
                    &[WGT_VIEW_PREVIEW, WGT_VIEW_CONFIG, WGT_VIEW_CONFIG_BORDERLESS][..]
                };
                for &tab in tabs {
                    let scene = layout(width, height, page, tab);
                    assert!(
                        scene.center_height <= scene.center.h + 0.01,
                        "{width}x{height} page {page} tab {tab} overflows center: {} > {}",
                        scene.center_height,
                        scene.center.h
                    );
                    assert!(
                        scene.right_height <= scene.right.h + 0.01,
                        "{width}x{height} page {page} tab {tab} overflows right: {} > {}",
                        scene.right_height,
                        scene.right.h
                    );
                }
            }
        }
    }
}
