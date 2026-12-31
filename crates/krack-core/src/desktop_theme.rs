//! Unified desktop finish presets spanning Taskbar, Tray & Menus, Start Menu,
//! Shell Panels, File Explorer, and Dynamic Island while allowing per-element overrides.

use crate::explorer::ExplorerSettings;
use crate::shell_panels::ShellPanelsSettings;
use crate::start_menu::StartMenuSettings;
use crate::taskbar::TaskbarSettings;
use crate::top_bar::TopBarSettings;

pub const DESKTOP_THEMES: &[(&str, &str)] = &[
    ("clear", "Clear"),
    ("glass", "Glass"),
    ("frosted", "Frosted"),
    ("obsidian", "Obsidian"),
    ("frame", "Frame"),
];

struct ThemeSpec {
    id: &'static str,
    tb_style: &'static str,
    tb_opacity: u8,
    tb_rim: u8,
    tb_hide_border: bool,
    tb_adaptive_frost: bool,
    sm_style: &'static str,
    sm_opacity: u8,
    sm_blur: u8,
    sp_style: &'static str,
    sp_opacity: u8,
    sp_blur: u8,
    ex_opacity: u8,
    ex_blur: u8,
    island_surface: &'static str,
    island_opacity: u8,
}

const THEME_SPECS: &[ThemeSpec] = &[
    ThemeSpec {
        id: "clear",
        tb_style: "clear",
        tb_opacity: 0,
        tb_rim: 35,
        tb_hide_border: true,
        tb_adaptive_frost: false,
        sm_style: "clear",
        sm_opacity: 0,
        sm_blur: 16,
        sp_style: "glass",
        sp_opacity: 0,
        sp_blur: 36,
        ex_opacity: 12,
        ex_blur: 16,
        island_surface: "clear",
        island_opacity: 55,
    },
    ThemeSpec {
        id: "glass",
        tb_style: "islands",
        tb_opacity: 85,
        tb_rim: 90,
        tb_hide_border: true,
        tb_adaptive_frost: true,
        sm_style: "glass",
        sm_opacity: 24,
        sm_blur: 24,
        sp_style: "glass",
        sp_opacity: 16,
        sp_blur: 38,
        ex_opacity: 18,
        ex_blur: 24,
        island_surface: "glass",
        island_opacity: 76,
    },
    ThemeSpec {
        id: "frosted",
        tb_style: "acrylic",
        tb_opacity: 42,
        tb_rim: 55,
        tb_hide_border: true,
        tb_adaptive_frost: true,
        sm_style: "bento",
        sm_opacity: 32,
        sm_blur: 32,
        sp_style: "frosted",
        sp_opacity: 24,
        sp_blur: 40,
        ex_opacity: 26,
        ex_blur: 30,
        island_surface: "adaptive",
        island_opacity: 80,
    },
    ThemeSpec {
        id: "obsidian",
        tb_style: "opaque",
        tb_opacity: 96,
        tb_rim: 40,
        tb_hide_border: false,
        tb_adaptive_frost: false,
        sm_style: "obsidian",
        sm_opacity: 90,
        sm_blur: 8,
        sp_style: "obsidian",
        sp_opacity: 90,
        sp_blur: 10,
        ex_opacity: 55,
        ex_blur: 10,
        island_surface: "obsidian",
        island_opacity: 94,
    },
    ThemeSpec {
        id: "frame",
        tb_style: "blur",
        tb_opacity: 16,
        tb_rim: 100,
        tb_hide_border: false,
        tb_adaptive_frost: true,
        sm_style: "frame",
        sm_opacity: 10,
        sm_blur: 16,
        sp_style: "glass",
        sp_opacity: 8,
        sp_blur: 20,
        ex_opacity: 8,
        ex_blur: 12,
        island_surface: "frame",
        island_opacity: 65,
    },
];

/// Applies one cohesive desktop theme across Taskbar (including Tray & right-click menus),
/// Start Menu, Shell Panels, File Explorer, and Dynamic Island. Any element may still be
/// customized independently afterwards.
pub fn apply_desktop_theme(
    theme_id: &str,
    tb: &mut TaskbarSettings,
    sm: &mut StartMenuSettings,
    sp: &mut ShellPanelsSettings,
    ex: &mut ExplorerSettings,
    island: &mut TopBarSettings,
) -> bool {
    let Some(spec) = THEME_SPECS.iter().find(|s| s.id == theme_id) else {
        return false;
    };

    tb.enabled = true;
    tb.style = spec.tb_style.into();
    tb.opacity = spec.tb_opacity;
    tb.rim_intensity = spec.tb_rim;
    tb.hide_border = spec.tb_hide_border;
    tb.adaptive_frost = spec.tb_adaptive_frost;
    tb.style_tray_menus = true;
    tb.tint_rgb = 0;
    tb.use_accent_color = false;
    tb.start_menu_style = "same".into();

    sm.enabled = true;
    sm.style = spec.sm_style.into();
    sm.opacity = spec.sm_opacity;
    sm.blur_amount = spec.sm_blur;

    sp.enabled = true;
    sp.style = spec.sp_style.into();
    sp.opacity = spec.sp_opacity;
    sp.blur_amount = spec.sp_blur;

    ex.enabled = true;
    ex.style = "clear".into();
    ex.opacity = spec.ex_opacity;
    ex.blur_amount = spec.ex_blur;

    island.enabled = true;
    island.surface = spec.island_surface.into();
    island.opacity = spec.island_opacity;
    true
}

/// Returns the matching one-click preset ID when all themed elements align, or `None` once
/// the user overrides any element independently.
pub fn active_desktop_theme(
    tb: &TaskbarSettings,
    sm: &StartMenuSettings,
    sp: &ShellPanelsSettings,
    island: &TopBarSettings,
) -> Option<&'static str> {
    if !(tb.enabled && tb.style_tray_menus && sm.enabled && sp.enabled && island.enabled) {
        return None;
    }
    THEME_SPECS
        .iter()
        .find(|s| {
            tb.style == s.tb_style
                && sm.style == s.sm_style
                && sp.style == s.sp_style
                && island.surface == s.island_surface
        })
        .map(|s| s.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_click_themes_apply_cohesively_and_allow_independent_overrides() {
        let mut tb = TaskbarSettings::default();
        let mut sm = StartMenuSettings::default();
        let mut sp = ShellPanelsSettings::default();
        let mut ex = ExplorerSettings::default();
        let mut island = TopBarSettings::default();

        for &(id, _) in DESKTOP_THEMES {
            assert!(apply_desktop_theme(
                id,
                &mut tb,
                &mut sm,
                &mut sp,
                &mut ex,
                &mut island
            ));
            assert!(tb.enabled && tb.style_tray_menus);
            assert!(sm.enabled && sp.enabled && ex.enabled && island.enabled);
            assert_eq!(active_desktop_theme(&tb, &sm, &sp, &island), Some(id));
        }

        assert!(!apply_desktop_theme(
            "unknown",
            &mut tb,
            &mut sm,
            &mut sp,
            &mut ex,
            &mut island
        ));

        // Apply Obsidian overall, then override individual elements independently:
        // Taskbar = obsidian (opaque), Panels = glass, Island = frame.
        assert!(apply_desktop_theme(
            "obsidian",
            &mut tb,
            &mut sm,
            &mut sp,
            &mut ex,
            &mut island
        ));
        sp.style = "glass".into();
        island.surface = "frame".into();
        assert_eq!(tb.style, "opaque");
        assert_eq!(sm.style, "obsidian");
        assert_eq!(sp.style, "glass");
        assert_eq!(island.surface, "frame");
        assert_eq!(active_desktop_theme(&tb, &sm, &sp, &island), None);
    }
}
