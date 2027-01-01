use crate::error::{hr, require, win32_error};
use crate::handles::OwnedHandle;
use crate::strings::{eq_ignore_case, to_utf8_lossy, to_wide};
use krack_core::{Error, Json, Result};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use windows::Win32::Foundation::{HANDLE, MAX_PATH};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, GetFinalPathNameByHandleW, CREATE_NEW, FILE_ATTRIBUTE_TEMPORARY,
    FILE_FLAG_DELETE_ON_CLOSE,
};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::UI::Shell::{FOLDERID_Pictures, SHGetKnownFolderPath, KF_FLAG_CREATE};

pub const CURRENT_DEFAULTS_VERSION: u32 = 2;
pub const CURRENT_WIDGETS_VERSION: u32 = 2;

static DATA_DIRECTORY: OnceLock<std::result::Result<PathBuf, String>> = OnceLock::new();

fn resolve_local_krack_dir() -> Result<PathBuf> {
    // An unrelated MSIX host can redirect AppData writes into its private cache.
    // Logon is unpackaged and cannot see that restore state. This application
    // must never create a second, silently virtualized state store.
    let mut length = 0u32;
    let package = unsafe {
        windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName(&mut length, None)
    };
    const APPMODEL_ERROR_NO_PACKAGE: u32 = 15700;
    if package.0 != APPMODEL_ERROR_NO_PACKAGE {
        return Err(Error::new(
            "Launch installed KRACK from Windows outside another app package",
        ));
    }
    let mut buffer = vec![0u16; 32768];
    let name = to_wide("LOCALAPPDATA");
    let size = unsafe {
        windows::Win32::System::Environment::GetEnvironmentVariableW(
            windows::core::PCWSTR(name.as_ptr()),
            Some(&mut buffer),
        )
    };
    require(size != 0 && size < buffer.len() as u32, "LOCALAPPDATA")?;
    buffer.truncate(size as usize);
    let local = PathBuf::from(String::from_utf16_lossy(&buffer));
    Ok(local.join("KRACK"))
}

pub fn data_directory_existing() -> Result<Option<PathBuf>> {
    let dir = resolve_local_krack_dir()?;
    Ok(dir.is_dir().then_some(dir))
}

fn init_data_directory() -> Result<PathBuf> {
    let result = resolve_local_krack_dir()?;
    std::fs::create_dir_all(&result)
        .map_err(|_| win32_error("Restore directory", crate::error::last_error()))?;
    // Directories can resolve normally while new files are redirected. A
    // bounded, delete-on-close probe verifies where restore writes would land.
    let probe = result.join(format!(".restore-store-check-{}", unsafe {
        windows::Win32::System::Threading::GetCurrentProcessId()
    }));
    let wide_probe = to_wide(&probe.to_string_lossy());
    const FILE_READ_ATTRIBUTES: u32 = 0x80;
    const DELETE_ACCESS: u32 = 0x10000;
    const GENERIC_WRITE_ACCESS: u32 = 0x4000_0000;
    let probe_handle = hr(
        unsafe {
            CreateFileW(
                windows::core::PCWSTR(wide_probe.as_ptr()),
                FILE_READ_ATTRIBUTES | DELETE_ACCESS | GENERIC_WRITE_ACCESS,
                windows::Win32::Storage::FileSystem::FILE_SHARE_READ
                    | windows::Win32::Storage::FileSystem::FILE_SHARE_WRITE
                    | windows::Win32::Storage::FileSystem::FILE_SHARE_DELETE,
                None,
                CREATE_NEW,
                FILE_ATTRIBUTE_TEMPORARY | FILE_FLAG_DELETE_ON_CLOSE,
                None,
            )
        },
        "Restore directory identity",
    )?;
    let probe_handle =
        OwnedHandle::new(probe_handle).ok_or_else(|| Error::new("Restore directory identity"))?;
    let mut final_path = vec![0u16; 32768];
    let final_size = unsafe {
        GetFinalPathNameByHandleW(
            probe_handle.get(),
            &mut final_path,
            windows::Win32::Storage::FileSystem::GETFINALPATHNAMEBYHANDLE_FLAGS(
                windows::Win32::Storage::FileSystem::FILE_NAME_NORMALIZED.0
                    | windows::Win32::Storage::FileSystem::VOLUME_NAME_DOS.0,
            ),
        )
    };
    require(
        final_size != 0 && (final_size as usize) < final_path.len(),
        "Resolved restore directory",
    )?;
    final_path.truncate(final_size as usize);
    let mut actual = to_utf8_lossy(&final_path);
    if let Some(stripped) = actual.strip_prefix(r"\\?\") {
        actual = stripped.to_string();
    }
    let expected =
        std::path::absolute(&probe).map_err(|_| Error::new("Resolved restore directory"))?;
    if !eq_ignore_case(&actual, &expected.to_string_lossy()) {
        return Err(Error::new(
            "Restore directory is redirected; launch KRACK from Windows File Explorer",
        ));
    }
    Ok(result)
}

pub fn ensure_startup_migrations() -> Result<bool> {
    let dir = data_directory()?;
    let mutex_name = to_wide("Local\\KRACK-Startup-Migrations");
    let mutex = unsafe {
        windows::Win32::System::Threading::CreateMutexW(
            None,
            false,
            windows::core::PCWSTR(mutex_name.as_ptr()),
        )
    };
    let mutex = OwnedHandle::new(hr(mutex, "migration mutex")?)
        .ok_or_else(|| Error::new("migration mutex"))?;
    let wait = unsafe {
        windows::Win32::System::Threading::WaitForSingleObject(mutex.get(), 5000)
    };
    if wait != windows::Win32::Foundation::WAIT_OBJECT_0
        && wait != windows::Win32::Foundation::WAIT_ABANDONED
    {
        return Err(Error::new("migration mutex timeout"));
    }
    struct Guard<'a>(&'a OwnedHandle);
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            unsafe {
                let _ = windows::Win32::System::Threading::ReleaseMutex(self.0.get());
            }
        }
    }
    let _guard = Guard(&mutex);
    run_startup_migrations(&dir)
}

fn default_work_width_dip() -> i32 {
    unsafe {
        let mut rc = windows::Win32::Foundation::RECT::default();
        let ok = windows::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
            windows::Win32::UI::WindowsAndMessaging::SPI_GETWORKAREA,
            0,
            Some((&raw mut rc).cast()),
            windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok();
        if ok && (rc.right - rc.left) >= 640 {
            let dpi = crate::dpi::system_dpi().max(96) as f32;
            (((rc.right - rc.left) as f32) * (96.0 / dpi)).round().max(640.0) as i32
        } else {
            1280
        }
    }
}

fn migrate_widget_array(arr: &mut Vec<Json>, work_w: i32) -> bool {
    let mut changed = false;
    let mut migrated = Vec::with_capacity(arr.len());
    for item in arr.drain(..) {
        let Some(kind_raw) = item.get("kind").and_then(Json::as_str) else {
            changed = true;
            continue;
        };
        let canonical = krack_core::widgets::canonical_widget_slug(kind_raw);
        let Some(entry) = krack_core::widgets::find_catalog(canonical) else {
            changed = true;
            continue;
        };
        let Some(mut map) = item.as_object().cloned() else {
            changed = true;
            continue;
        };
        if kind_raw != entry.slug {
            map.insert("kind".into(), Json::from(entry.slug));
            changed = true;
        }
        for stale_key in ["rainmeter_ini", "skin_dir", "starter_pack", "rmskin_path"] {
            if map.remove(stale_key).is_some() {
                changed = true;
            }
        }
        if map.get("uid").and_then(Json::as_str) == Some("mond_clock_1")
            && entry.slug == "mond_clock"
            && map.get("x").and_then(Json::as_f64) == Some(639.0)
            && map.get("y").and_then(Json::as_f64) == Some(28.0)
            && map.get("locked").and_then(Json::as_bool) == Some(true)
        {
            let scale = map
                .get("scale_pct")
                .and_then(Json::as_f64)
                .unwrap_or(126.0)
                .clamp(70.0, 180.0);
            let scaled_w = ((f64::from(entry.default_w) * scale) / 100.0).round() as i32;
            let centered_x = ((work_w.max(640) - scaled_w) / 2).max(24);
            map.insert("x".into(), Json::from(f64::from(centered_x)));
            map.insert("locked".into(), Json::from(false));
            changed = true;
        }
        migrated.push(Json::Object(map));
    }
    *arr = migrated;
    changed
}

fn cleanup_obsolete_prerelease_files(dir: &Path) {
    for rel_dir in ["RainmeterSkins", "rmskins"] {
        let target = dir.join(rel_dir);
        if target.is_dir() {
            let _ = std::fs::remove_dir_all(target);
        }
    }
    for rel_file in ["welcome-state.json", "rainmeter-cache.json"] {
        let target = dir.join(rel_file);
        if target.is_file() {
            let _ = std::fs::remove_file(target);
        }
    }
    for cache_dir_name in ["cache", "Cache"] {
        let cdir = dir.join(cache_dir_name);
        if let Ok(entries) = std::fs::read_dir(cdir) {
            for entry in entries.flatten() {
                let p = entry.path();
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if name.contains("rainmeter")
                    || name.starts_with("wheel-")
                    || name.starts_with("starter-pack")
                {
                    if p.is_dir() {
                        let _ = std::fs::remove_dir_all(p);
                    } else {
                        let _ = std::fs::remove_file(p);
                    }
                }
            }
        }
    }
}

/// Runs idempotent once-per-version store migrations keyed on `defaults_version` and
/// `widgets_version` in `migration-state.json` without ever removing `Library/` or `posters/`.
pub fn run_startup_migrations(dir: &Path) -> Result<bool> {
    run_startup_migrations_with_width(dir, default_work_width_dip())
}

pub fn run_startup_migrations_with_width(dir: &Path, work_w: i32) -> Result<bool> {
    let state_path = dir.join("migration-state.json");
    let sel_path = dir.join("selection.json");

    let (mut cur_defaults, mut cur_widgets) = if state_path.is_file() {
        let v = crate::fileio::read_json(&state_path, crate::fileio::MESSAGE_LIMIT)?;
        (
            v.get("defaults_version").and_then(Json::as_f64).unwrap_or(0.0) as u32,
            v.get("widgets_version").and_then(Json::as_f64).unwrap_or(0.0) as u32,
        )
    } else {
        let sel_ver = if sel_path.is_file() {
            crate::fileio::read_json(&sel_path, crate::fileio::MESSAGE_LIMIT)
                .ok()
                .and_then(|v| v.get("defaults_version").and_then(Json::as_f64))
                .map(|n| n.max(0.0) as u32)
                .unwrap_or(0)
        } else {
            0
        };
        (sel_ver, 0)
    };

    if cur_defaults >= CURRENT_DEFAULTS_VERSION && cur_widgets >= CURRENT_WIDGETS_VERSION {
        return Ok(false);
    }

    if cur_defaults < CURRENT_DEFAULTS_VERSION {
        cleanup_obsolete_prerelease_files(dir);
        if sel_path.is_file() {
            if let Json::Object(mut sel_map) =
                crate::fileio::read_json(&sel_path, crate::fileio::MESSAGE_LIMIT)?
            {
                let mut sel_changed = false;
                for stale in ["rainmeter_skins", "starter_pack", "wheel_preset"] {
                    if sel_map.remove(stale).is_some() {
                        sel_changed = true;
                    }
                }
                let dv = sel_map.get("defaults_version").and_then(Json::as_f64).unwrap_or(0.0) as u32;
                if dv != CURRENT_DEFAULTS_VERSION {
                    sel_map.insert(
                        "defaults_version".into(),
                        Json::from(f64::from(CURRENT_DEFAULTS_VERSION)),
                    );
                    sel_changed = true;
                }
                if sel_changed {
                    crate::fileio::write_json(&sel_path, &Json::Object(sel_map))?;
                }
            }
        }
        cur_defaults = CURRENT_DEFAULTS_VERSION;
    }

    if cur_widgets < CURRENT_WIDGETS_VERSION {
        let wgt_path = dir.join("widgets.json");
        if wgt_path.is_file() {
            if let Json::Object(mut wmap) =
                crate::fileio::read_json(&wgt_path, crate::fileio::MESSAGE_LIMIT)?
            {
                let mut w_changed = false;
                for stale in ["rainmeter_enabled", "starter_pack"] {
                    if wmap.remove(stale).is_some() {
                        w_changed = true;
                    }
                }
                if let Some(Json::Array(ref mut arr)) = wmap.get_mut("widgets") {
                    if migrate_widget_array(arr, work_w) {
                        w_changed = true;
                    }
                }
                if w_changed {
                    crate::fileio::write_json(&wgt_path, &Json::Object(wmap))?;
                }
            }
        }
        let presets_path = dir.join("widget-presets.json");
        if presets_path.is_file() {
            if let Json::Object(mut pmap) =
                crate::fileio::read_json(&presets_path, crate::fileio::MESSAGE_LIMIT)?
            {
                let mut p_changed = false;
                if let Some(Json::Array(ref mut presets)) = pmap.get_mut("presets") {
                    for preset in presets.iter_mut() {
                        if let Some(Json::Array(ref mut arr)) = preset.get_mut("widgets") {
                            if migrate_widget_array(arr, work_w) {
                                p_changed = true;
                            }
                        }
                    }
                }
                if p_changed {
                    crate::fileio::write_json(&presets_path, &Json::Object(pmap))?;
                }
            }
        }
        cur_widgets = CURRENT_WIDGETS_VERSION;
    }

    let mut st = Json::object();
    st.set("schema", 1)
        .set("defaults_version", f64::from(cur_defaults))
        .set("widgets_version", f64::from(cur_widgets));
    crate::fileio::write_json(&state_path, &st)?;
    Ok(true)
}

pub fn data_directory() -> Result<PathBuf> {
    let cached =
        DATA_DIRECTORY.get_or_init(|| init_data_directory().map_err(|error| error.to_string()));
    match cached {
        Ok(path) => Ok(path.clone()),
        Err(error) => Err(Error::new(error.clone())),
    }
}

pub fn legacy_poster_directory() -> Option<PathBuf> {
    known_folder_pictures()
        .ok()
        .map(|path| path.join("KRACK"))
}

pub fn poster_directory() -> Result<PathBuf> {
    match data_directory() {
        Ok(path) => Ok(path.join("posters")),
        Err(_) => known_folder_pictures().map(|path| path.join("KRACK")),
    }
}

fn known_folder_pictures() -> Result<PathBuf> {
    let raw = hr(
        unsafe { SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_CREATE, None) },
        "Pictures folder",
    )?;
    let path = if raw.0.is_null() {
        PathBuf::new()
    } else {
        let mut length = 0usize;
        while unsafe { *raw.0.add(length) } != 0 {
            length += 1;
        }
        let slice = unsafe { std::slice::from_raw_parts(raw.0, length) };
        PathBuf::from(String::from_utf16_lossy(slice))
    };
    unsafe {
        windows::Win32::System::Com::CoTaskMemFree(Some(raw.0 as *const _));
    }
    Ok(path)
}

pub fn final_path(path: &Path) -> Result<String> {
    let wide = to_wide(&path.to_string_lossy());
    let handle = hr(
        unsafe {
            CreateFileW(
                windows::core::PCWSTR(wide.as_ptr()),
                windows::Win32::Storage::FileSystem::FILE_READ_ATTRIBUTES.0,
                windows::Win32::Storage::FileSystem::FILE_SHARE_READ
                    | windows::Win32::Storage::FileSystem::FILE_SHARE_WRITE
                    | windows::Win32::Storage::FileSystem::FILE_SHARE_DELETE,
                None,
                windows::Win32::Storage::FileSystem::OPEN_EXISTING,
                windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL,
                None,
            )
        },
        "open final path",
    )?;
    let handle = OwnedHandle::new(handle).ok_or_else(|| Error::new("open final path"))?;
    let mut buffer = vec![0u16; 32768];
    let length = unsafe {
        GetFinalPathNameByHandleW(
            handle.get(),
            &mut buffer,
            windows::Win32::Storage::FileSystem::GETFINALPATHNAMEBYHANDLE_FLAGS(
                windows::Win32::Storage::FileSystem::FILE_NAME_NORMALIZED.0
                    | windows::Win32::Storage::FileSystem::VOLUME_NAME_DOS.0,
            ),
        )
    };
    if length == 0 || length as usize >= buffer.len() {
        return Err(Error::new("Resolved restore directory"));
    }
    buffer.truncate(length as usize);
    Ok(to_utf8_lossy(&buffer))
}

pub fn executable() -> Result<PathBuf> {
    let mut buffer = vec![0u16; 32768];
    let length = unsafe { GetModuleFileNameW(None, &mut buffer) };
    require(
        length != 0 && (length as usize) < buffer.len(),
        "Runtime location",
    )?;
    buffer.truncate(length as usize);
    Ok(PathBuf::from(String::from_utf16_lossy(&buffer)))
}

pub fn sibling_runtime() -> Result<PathBuf> {
    let exe = executable()?;
    let dir = exe
        .parent()
        .ok_or_else(|| Error::new("Runtime directory missing"))?;
    for name in ["KRACK.Runtime.exe", "KRACKRuntime.exe"] {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(Error::new("Runtime executable missing"))
}

pub fn absolute(path: &Path) -> Result<PathBuf> {
    std::path::absolute(path).map_err(|error| Error::new(format!("absolute path: {error}")))
}

pub fn quote(value: &str) -> String {
    let mut result = String::from("\"");
    let mut slashes = 0usize;
    for c in value.chars() {
        if c == '\\' {
            slashes += 1;
            continue;
        }
        if c == '"' {
            result.push_str(&"\\".repeat(slashes * 2 + 1));
        } else {
            result.push_str(&"\\".repeat(slashes));
        }
        slashes = 0;
        result.push(c);
    }
    result.push_str(&"\\".repeat(slashes * 2));
    result.push('"');
    result
}

pub fn is_regular_file(path: &Path) -> bool {
    path.is_file()
}

pub fn exists(path: &Path) -> bool {
    path.exists()
}

pub fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub fn remove(path: &Path) -> bool {
    std::fs::remove_file(path).is_ok()
}

pub fn known_path_from_utf16(value: &[u16]) -> String {
    to_utf8_lossy(value)
}

pub fn max_path() -> usize {
    MAX_PATH as usize
}

pub fn invalid_handle(handle: HANDLE) -> bool {
    handle.0.is_null() || handle.0 as isize == -1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_migration_runs_once_migrates_slugs_layouts_and_cleans_obsolete_files() {
        let root = std::env::temp_dir().join(format!(
            "krack-migration-test-{}",
            unsafe { windows::Win32::System::Threading::GetCurrentProcessId() }
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("RainmeterSkins").join("Mond")).unwrap();
        std::fs::create_dir_all(root.join("Library")).unwrap();
        std::fs::create_dir_all(root.join("posters")).unwrap();
        std::fs::create_dir_all(root.join("Cache")).unwrap();
        std::fs::write(root.join("RainmeterSkins").join("Mond").join("Clock.ini"), b"[Rainmeter]").unwrap();
        std::fs::write(root.join("welcome-state.json"), b"{}").unwrap();
        std::fs::write(root.join("rainmeter-cache.json"), b"{}").unwrap();
        std::fs::write(root.join("Cache").join("rainmeter-thumbs.bin"), b"x").unwrap();
        std::fs::write(root.join("Cache").join("valid-poster.png"), b"keep").unwrap();
        std::fs::write(root.join("Library").join("clip.mp4"), b"user-media").unwrap();
        std::fs::write(root.join("posters").join("poster.png"), b"user-poster").unwrap();

        std::fs::write(
            root.join("selection.json"),
            br#"{"schema":1,"defaults_version":1,"path":"Library/clip.mp4","rainmeter_skins":true}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("widgets.json"),
            br#"{"schema":1,"enabled":true,"widgets":[
                {"uid":"mond_clock_1","kind":"mond-clock","x":639,"y":28,"scale_pct":126,"locked":true,"rainmeter_ini":"x"},
                {"uid":"rm_old","kind":"rainmeter_custom","x":10,"y":10}
            ]}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("widget-presets.json"),
            br#"{"schema":1,"presets":[{"name":"Old","widgets":[
                {"uid":"v_1","kind":"mond-vertical-clock","x":50,"y":50},
                {"uid":"dead_1","kind":"obsolete_widget","x":0,"y":0}
            ]}]}"#,
        )
        .unwrap();

        // First run executes migrations.
        assert!(run_startup_migrations_with_width(&root, 1920).unwrap());
        assert!(!root.join("RainmeterSkins").exists());
        assert!(!root.join("welcome-state.json").exists());
        assert!(!root.join("rainmeter-cache.json").exists());
        assert!(!root.join("Cache").join("rainmeter-thumbs.bin").exists());
        assert!(root.join("Cache").join("valid-poster.png").exists());
        assert!(root.join("Library").join("clip.mp4").exists());
        assert!(root.join("posters").join("poster.png").exists());

        let wgt = crate::fileio::read_json(&root.join("widgets.json"), 65536).unwrap();
        let parsed = krack_core::widgets::WidgetsSettings::parse(&wgt).unwrap();
        assert_eq!(parsed.widgets.len(), 1);
        assert_eq!(parsed.widgets[0].kind, "mond_clock");
        assert!(!parsed.widgets[0].locked);
        assert_ne!(parsed.widgets[0].x, 639);

        let presets = crate::fileio::read_json(&root.join("widget-presets.json"), 65536).unwrap();
        let p_store = krack_core::widgets::WidgetPresetStore::parse(&presets).unwrap();
        assert_eq!(p_store.presets[0].widgets.len(), 1);
        assert_eq!(p_store.presets[0].widgets[0].kind, "mond_vertical_clock");

        // Second run is strictly idempotent (no-op).
        assert!(!run_startup_migrations_with_width(&root, 1920).unwrap());

        // Corrupt migration-state.json fails cleanly instead of resetting to (0, 0).
        std::fs::write(root.join("migration-state.json"), b"{corrupt").unwrap();
        assert!(run_startup_migrations_with_width(&root, 1920).is_err());

        let _ = std::fs::remove_dir_all(&root);
    }
}
