//! Native Win32 uninstaller invoked via `KRACK.exe --uninstall`.
//! Uses only standard Win32/COM APIs (zero `.cmd`, `.ps1`, `cmd.exe`,
//! `powershell.exe`, or `WScript.Shell` invocations) with interactive
//! keep-data vs purge choices via `TaskDialogIndirect`.

use crate::fileio::read_json;
use crate::paths;
use crate::startup_task;
use crate::strings::to_wide;
use krack_core::{Error, Json, Result};
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, MAX_PATH, WPARAM};
use windows::Win32::Storage::FileSystem::{
    GetFileAttributesW, MoveFileExW, SetFileAttributesW, FILE_ATTRIBUTE_READONLY,
    FILE_FLAGS_AND_ATTRIBUTES, INVALID_FILE_ATTRIBUTES, MOVEFILE_DELAY_UNTIL_REBOOT,
    MOVEFILE_REPLACE_EXISTING,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ,
};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Controls::{
    TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TDCBF_CANCEL_BUTTON,
    TDF_ALLOW_DIALOG_CANCELLATION, TDF_USE_COMMAND_LINKS,
};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, SHChangeNotify, SHGetKnownFolderPath,
    ShellLink, KF_FLAG_DEFAULT, SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SLGP_RAWPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, MessageBoxW, PostMessageW, IDCANCEL, IDYES,
    MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO, WM_CLOSE,
};

const PRODUCT_NAME: &str = "KRACK";
const APP_REG_KEY: &str = r"Software\KRACK";
const UNINSTALL_REG_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\KRACK";
const SHORTCUT_FILE: &str = "KRACK.lnk";
const LEGACY_SCRIPTS: [&str; 5] = [
    "Install.cmd",
    "Install.ps1",
    "Uninstall.cmd",
    "Uninstall.ps1",
    "StartupTask.ps1",
];
const EXTRA_INSTALL_FILES: [&str; 2] = ["package.json", "build-identity.json"];

/// Returns true only when `name` is a plain single filename segment without
/// directory separators, drive prefixes, traversal segments, or control chars.
pub fn is_safe_filename(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed != name || trimmed == "." || trimmed == ".." {
        return false;
    }
    if trimmed.contains(['\\', '/', ':', '\0']) || trimmed.chars().any(|c| c.is_control()) {
        return false;
    }
    Path::new(trimmed)
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n == trimmed)
}

/// Validates an installation `package.json` manifest and returns its verified
/// list of filename-only payload entries.
pub fn validate_uninstall_manifest(manifest: &Json) -> Result<Vec<String>> {
    if manifest.str_field("product") != Some(PRODUCT_NAME) {
        return Err(Error::new(
            "Run --uninstall from an installed KRACK folder.",
        ));
    }
    let Some(files) = manifest.array_field("files") else {
        return Err(Error::new("Install manifest is missing its files list."));
    };
    let mut names = Vec::with_capacity(files.len());
    for entry in files {
        let Some(name) = entry.str_field("name") else {
            return Err(Error::new("Install manifest contains an invalid entry."));
        };
        if !is_safe_filename(name) {
            return Err(Error::new(format!(
                "Install manifest contains an unsafe file name: {name}"
            )));
        }
        names.push(name.to_string());
    }
    Ok(names)
}

/// Computes the exact list of files inside `install_dir` safe to remove
/// immediately (skipping `self_exe`, which is scheduled for delete-on-reboot).
pub fn collect_safe_removal_paths(
    install_dir: &Path,
    manifest_files: &[String],
    self_exe: &Path,
) -> Vec<PathBuf> {
    let self_norm = normalize_path_key(self_exe);
    let mut out = Vec::new();
    let mut push_unique = |candidate: PathBuf| {
        let key = normalize_path_key(&candidate);
        if key == self_norm {
            return;
        }
        if !out.iter().any(|existing: &PathBuf| normalize_path_key(existing) == key) {
            out.push(candidate);
        }
    };
    for name in manifest_files {
        if is_safe_filename(name) {
            push_unique(install_dir.join(name));
        }
    }
    for name in EXTRA_INSTALL_FILES {
        push_unique(install_dir.join(name));
    }
    for name in LEGACY_SCRIPTS {
        push_unique(install_dir.join(name));
    }
    if let Ok(entries) = fs::read_dir(install_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if is_safe_filename(name_str)
                && name_str.to_ascii_lowercase().contains(".old-")
                && entry.path().is_file()
            {
                push_unique(entry.path());
            }
        }
    }
    out
}

fn normalize_path_key(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let trimmed = raw
        .strip_prefix(r"\\?\")
        .unwrap_or(&raw)
        .trim_end_matches(['\\', '/']);
    trimmed.to_ascii_lowercase()
}

fn show_msg(text: &str, flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) -> i32 {
    let title = to_wide("KRACK Uninstall");
    let body = to_wide(text);
    unsafe { MessageBoxW(None, PCWSTR(body.as_ptr()), PCWSTR(title.as_ptr()), flags).0 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UninstallChoice {
    KeepData,
    DeleteAllData,
    Cancel,
}

fn show_uninstall_dialog() -> UninstallChoice {
    const BTN_KEEP: i32 = 1001;
    const BTN_PURGE: i32 = 1002;
    let title = to_wide("Uninstall KRACK");
    let instruction = to_wide("Choose how you want to uninstall KRACK");
    let content = to_wide(
        "You can keep your wallpaper library and settings for future updates, or remove all KRACK application data.",
    );
    let keep_text = to_wide(
        "Uninstall (keep settings and library)\nDefault — removes program files and keeps %LOCALAPPDATA%\\KRACK.",
    );
    let purge_text = to_wide(
        "Uninstall and delete all data\nStops runtime, verifies static-restore.json is empty, removes binaries, and deletes %LOCALAPPDATA%\\KRACK.",
    );
    let buttons = [
        TASKDIALOG_BUTTON {
            nButtonID: BTN_KEEP,
            pszButtonText: PCWSTR(keep_text.as_ptr()),
        },
        TASKDIALOG_BUTTON {
            nButtonID: BTN_PURGE,
            pszButtonText: PCWSTR(purge_text.as_ptr()),
        },
    ];
    let cfg = TASKDIALOGCONFIG {
        cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags: TDF_USE_COMMAND_LINKS | TDF_ALLOW_DIALOG_CANCELLATION,
        dwCommonButtons: TDCBF_CANCEL_BUTTON,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        pszMainInstruction: PCWSTR(instruction.as_ptr()),
        pszContent: PCWSTR(content.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: BTN_KEEP,
        ..Default::default()
    };
    let mut pressed = IDCANCEL.0;
    let hr = unsafe { TaskDialogIndirect(&cfg, Some(&mut pressed), None, None) };
    if hr.is_err() {
        let fallback = show_msg(
            "Uninstall KRACK?\n\nYour library, playlists, widgets, and saved settings in %LOCALAPPDATA%\\KRACK will be preserved.",
            MB_YESNO | MB_ICONQUESTION,
        );
        return if fallback == IDYES.0 {
            UninstallChoice::KeepData
        } else {
            UninstallChoice::Cancel
        };
    }
    match pressed {
        BTN_KEEP => UninstallChoice::KeepData,
        BTN_PURGE => UninstallChoice::DeleteAllData,
        _ => UninstallChoice::Cancel,
    }
}

#[derive(Debug, Default)]
pub(crate) struct PurgeReport {
    pub locked_paths: Vec<PathBuf>,
    pub reboot_scheduled: bool,
}

fn clear_readonly_attr(path: &Path) {
    let wide = to_wide(&path.to_string_lossy());
    unsafe {
        let attrs = GetFileAttributesW(PCWSTR(wide.as_ptr()));
        if attrs != INVALID_FILE_ATTRIBUTES && (attrs & FILE_ATTRIBUTE_READONLY.0) != 0 {
            let _ = SetFileAttributesW(
                PCWSTR(wide.as_ptr()),
                FILE_FLAGS_AND_ATTRIBUTES(attrs & !FILE_ATTRIBUTE_READONLY.0),
            );
        }
    }
}

fn try_remove_file_force(path: &Path) -> bool {
    if fs::remove_file(path).is_ok() {
        return true;
    }
    clear_readonly_attr(path);
    fs::remove_file(path).is_ok()
}

fn try_move_out_to_temp(path: &Path, tag: &str) -> Option<PathBuf> {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let pid = unsafe { GetCurrentProcessId() };
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("item");
    let dest = std::env::temp_dir().join(format!("krack-{tag}-{pid}-{n}-{name}"));
    let from = to_wide(&path.to_string_lossy());
    let to = to_wide(&dest.to_string_lossy());
    let ok = unsafe {
        MoveFileExW(
            PCWSTR(from.as_ptr()),
            PCWSTR(to.as_ptr()),
            MOVEFILE_REPLACE_EXISTING,
        )
    }
    .is_ok();
    ok.then_some(dest)
}

fn remove_tree_best_effort(dir: &Path, report: &mut PurgeReport, retry_locked: bool) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut deferred = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            remove_tree_best_effort(&path, report, retry_locked);
            clear_readonly_attr(&path);
            let _ = fs::remove_dir(&path);
        } else if !try_remove_file_force(&path) {
            if retry_locked {
                deferred.push(path);
            } else if let Some(moved) = try_move_out_to_temp(&path, "stale") {
                if schedule_delete_on_reboot(&moved) {
                    report.reboot_scheduled = true;
                }
            } else {
                if schedule_delete_on_reboot(&path) {
                    report.reboot_scheduled = true;
                }
                report.locked_paths.push(path);
            }
        }
    }
    if !deferred.is_empty() {
        std::thread::sleep(Duration::from_millis(250));
        for path in deferred {
            if !try_remove_file_force(&path) {
                if let Some(moved) = try_move_out_to_temp(&path, "stale") {
                    if schedule_delete_on_reboot(&moved) {
                        report.reboot_scheduled = true;
                    }
                } else {
                    if schedule_delete_on_reboot(&path) {
                        report.reboot_scheduled = true;
                    }
                    report.locked_paths.push(path);
                }
            }
        }
    }
}

pub(crate) fn purge_user_data_dir(data_dir: &Path) -> Result<PurgeReport> {
    check_restore_journal_empty(data_dir)?;
    let mut report = PurgeReport::default();
    if !data_dir.exists() {
        return Ok(report);
    }
    // Try direct bottom-up deletion first, clearing read-only attributes and moving
    // locked TapCache/WebView2 files out to %TEMP% so %LOCALAPPDATA%\KRACK removes cleanly.
    remove_tree_best_effort(data_dir, &mut report, true);
    clear_readonly_attr(data_dir);
    if fs::remove_dir(data_dir).is_err() && data_dir.exists() && report.locked_paths.is_empty() {
        let _ = fs::remove_dir_all(data_dir);
    }
    Ok(report)
}

fn read_hkcu_string(subkey: &str, value_name: &str) -> Option<String> {
    let sub_w = to_wide(subkey);
    let val_w = to_wide(value_name);
    let mut buf = vec![0u16; 512];
    let mut size = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(sub_w.as_ptr()),
            PCWSTR(val_w.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            Some(&mut size),
        )
    };
    if status.0 != 0 || size < 2 {
        return None;
    }
    let units = (size as usize / 2).min(buf.len());
    let text = String::from_utf16_lossy(&buf[..units])
        .trim_end_matches('\0')
        .trim()
        .to_string();
    (!text.is_empty()).then_some(text)
}

fn process_image_path(pid: u32) -> Option<PathBuf> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
    }
}

fn matching_windows_for_exe(target_exe: &Path, exclude_pid: u32) -> Vec<HWND> {
    struct Ctx {
        target_key: String,
        exclude_pid: u32,
        found: Vec<HWND>,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lp: LPARAM) -> windows::core::BOOL {
        let ctx = &mut *(lp.0 as *mut Ctx);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == ctx.exclude_pid {
            return true.into();
        }
        if let Some(img) = process_image_path(pid) {
            if normalize_path_key(&img) == ctx.target_key {
                ctx.found.push(hwnd);
            }
        }
        true.into()
    }
    let mut ctx = Ctx {
        target_key: normalize_path_key(target_exe),
        exclude_pid,
        found: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM((&mut ctx as *mut Ctx) as isize));
    }
    ctx.found
}

fn close_other_studio_instances(exe_path: &Path) -> Result<()> {
    let own_pid = unsafe { GetCurrentProcessId() };
    let initial = matching_windows_for_exe(exe_path, own_pid);
    if initial.is_empty() {
        return Ok(());
    }
    for hwnd in initial {
        unsafe {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if matching_windows_for_exe(exe_path, own_pid).is_empty() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    Err(Error::new(
        "Close any open KRACK windows before uninstalling.",
    ))
}

fn runtime_process_running(runtime_names: &[&str]) -> Result<bool> {
    let mut pids = vec![0u32; 1024];
    loop {
        let mut needed = 0u32;
        let ok = unsafe {
            windows::Win32::System::ProcessStatus::EnumProcesses(
                pids.as_mut_ptr(),
                (pids.len() * std::mem::size_of::<u32>()) as u32,
                &mut needed,
            )
        }
        .is_ok();
        if !ok {
            return Err(Error::new(
                "Could not inspect running processes; close KRACK and try again.",
            ));
        }
        let count = needed as usize / std::mem::size_of::<u32>();
        if count < pids.len() {
            for &pid in &pids[..count] {
                if pid == 0 {
                    continue;
                }
                if let Some(img) = process_image_path(pid) {
                    if let Some(name) = img.file_name().and_then(|n| n.to_str()) {
                        if runtime_names.iter().any(|r| name.eq_ignore_ascii_case(r)) {
                            return Ok(true);
                        }
                    }
                }
            }
            return Ok(false);
        }
        if pids.len() >= 16384 {
            return Err(Error::new(
                "Process list exceeded limit; close KRACK and try again.",
            ));
        }
        pids.resize(pids.len() * 2, 0);
    }
}

fn stop_running_runtime(install_dir: &Path) -> Result<()> {
    const NAMES: [&str; 2] = ["KRACK.Runtime.exe", "KRACKRuntime.exe"];
    if !runtime_process_running(&NAMES)? {
        return Ok(());
    }
    let runtime_exe = install_dir.join("KRACK.Runtime.exe");
    if !runtime_exe.is_file() {
        return Err(Error::new(
            "Stop/restore the active wallpaper before uninstalling.",
        ));
    }
    let mut child = Command::new(&runtime_exe)
        .arg("--restore")
        .current_dir(install_dir)
        .spawn()
        .map_err(|e| Error::new(format!("Could not stop runtime: {e}")))?;
    let deadline = Instant::now() + Duration::from_secs(15);
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(120));
            }
            Ok(None) => {
                let _ = child.kill();
                return Err(Error::new(
                    "Timed out waiting for runtime to restore desktop.",
                ));
            }
            Err(e) => return Err(Error::new(format!("Failed waiting for runtime: {e}"))),
        }
    };
    if !status.success() {
        return Err(Error::new(
            "Stop/restore the active wallpaper before uninstalling.",
        ));
    }
    let exit_deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < exit_deadline {
        if !runtime_process_running(&NAMES)? {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    Err(Error::new("Runtime is still running; try again shortly."))
}

fn check_restore_journal_empty(data_dir: &Path) -> Result<()> {
    let journal = data_dir.join("static-restore.json");
    if !journal.is_file() {
        return Ok(());
    }
    let json = read_json(&journal, crate::fileio::MESSAGE_LIMIT).map_err(|_| {
        Error::new(
            "static-restore.json could not be read; restore displays and verify it before uninstalling.",
        )
    })?;
    let non_empty = match json {
        Json::Array(ref items) => !items.is_empty(),
        Json::Object(ref map) => !map.is_empty(),
        _ => true,
    };
    if non_empty {
        return Err(Error::new(
            "Reconnect displays and complete Restore before uninstalling.",
        ));
    }
    Ok(())
}

struct ComGuard {
    initialized: bool,
}

impl ComGuard {
    fn new() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self {
            initialized: hr.is_ok(),
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.initialized {
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn known_folder_path(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0.cast()));
        s.map(PathBuf::from)
    }
}

fn shortcut_target_matches(lnk_path: &Path, expected_exe: &Path) -> bool {
    let Ok(link) = (unsafe { CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER) })
    else {
        return false;
    };
    let Ok(persist) = link.cast::<IPersistFile>() else {
        return false;
    };
    let lnk_w = to_wide(&lnk_path.to_string_lossy());
    if unsafe { persist.Load(PCWSTR(lnk_w.as_ptr()), STGM_READ) }.is_err() {
        return false;
    }
    let mut target = [0u16; MAX_PATH as usize];
    if unsafe { link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32) }.is_err() {
        return false;
    }
    let len = target.iter().position(|&c| c == 0).unwrap_or(target.len());
    if len == 0 {
        return false;
    }
    let actual = PathBuf::from(String::from_utf16_lossy(&target[..len]));
    normalize_path_key(&actual) == normalize_path_key(expected_exe)
}

fn remove_owned_shortcuts(exe_path: &Path) {
    let _com = ComGuard::new();
    for folder in [&FOLDERID_Programs, &FOLDERID_Desktop] {
        if let Some(dir) = known_folder_path(folder) {
            let lnk = dir.join(SHORTCUT_FILE);
            if lnk.is_file() && shortcut_target_matches(&lnk, exe_path) {
                let _ = fs::remove_file(&lnk);
            }
        }
    }
}

fn remove_owned_registry(install_dir: &Path) {
    let dir_key = normalize_path_key(install_dir);
    if let Some(reg_path) = read_hkcu_string(APP_REG_KEY, "InstallPath") {
        if normalize_path_key(Path::new(&reg_path)) == dir_key {
            let key_w = to_wide(APP_REG_KEY);
            let val_w = to_wide("InstallPath");
            unsafe {
                let _ = RegDeleteKeyValueW(
                    HKEY_CURRENT_USER,
                    PCWSTR(key_w.as_ptr()),
                    PCWSTR(val_w.as_ptr()),
                );
            }
        }
    }
    let remove_uninstall = match read_hkcu_string(UNINSTALL_REG_KEY, "InstallLocation") {
        Some(loc) => normalize_path_key(Path::new(&loc)) == dir_key,
        None => read_hkcu_string(UNINSTALL_REG_KEY, "DisplayName").as_deref() == Some(PRODUCT_NAME),
    };
    if remove_uninstall {
        let key_w = to_wide(UNINSTALL_REG_KEY);
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, PCWSTR(key_w.as_ptr()));
        }
    }
}

fn schedule_delete_on_reboot(path: &Path) -> bool {
    let w = to_wide(&path.to_string_lossy());
    unsafe { MoveFileExW(PCWSTR(w.as_ptr()), None, MOVEFILE_DELAY_UNTIL_REBOOT) }.is_ok()
}

fn dir_contains_only_file(dir: &Path, target_file: &Path) -> bool {
    let target_key = normalize_path_key(target_file);
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    let mut saw_target = false;
    for entry in entries {
        let Ok(e) = entry else {
            return false;
        };
        if normalize_path_key(&e.path()) == target_key {
            saw_target = true;
        } else {
            return false;
        }
    }
    saw_target
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UninstallPlan {
    Prompt,
    KeepQuiet,
    PurgeQuiet,
}

fn resolve_uninstall_plan(quiet: bool, purge: bool) -> UninstallPlan {
    if purge {
        UninstallPlan::PurgeQuiet
    } else if quiet {
        UninstallPlan::KeepQuiet
    } else {
        UninstallPlan::Prompt
    }
}

fn perform_uninstall(quiet: bool, purge: bool) -> Result<i32> {
    let exe_path =
        std::env::current_exe().map_err(|e| Error::new(format!("Cannot locate executable: {e}")))?;
    let install_dir = exe_path
        .parent()
        .ok_or_else(|| Error::new("Cannot resolve installation folder."))?
        .to_path_buf();
    let manifest_path = install_dir.join("package.json");
    if !manifest_path.is_file() {
        return Err(Error::new(
            "Run --uninstall from an installed KRACK folder containing package.json.",
        ));
    }
    let manifest = read_json(&manifest_path, crate::fileio::MESSAGE_LIMIT)?;
    let manifest_files = validate_uninstall_manifest(&manifest)?;

    let delete_user_data = match resolve_uninstall_plan(quiet, purge) {
        UninstallPlan::Prompt => match show_uninstall_dialog() {
            UninstallChoice::KeepData => false,
            UninstallChoice::DeleteAllData => true,
            UninstallChoice::Cancel => return Ok(0),
        },
        UninstallPlan::KeepQuiet => false,
        UninstallPlan::PurgeQuiet => true,
    };

    close_other_studio_instances(&exe_path)?;
    stop_running_runtime(&install_dir)?;

    let data_dir = paths::data_directory_existing()?;
    if delete_user_data {
        if let Some(ref dir) = data_dir {
            check_restore_journal_empty(dir)?;
        }
    }

    let runtime_exe = install_dir.join("KRACK.Runtime.exe");
    let _ = startup_task::configure_startup_task(false, &runtime_exe);

    remove_owned_shortcuts(&exe_path);
    remove_owned_registry(&install_dir);

    let mut reboot_scheduled = false;
    for path in collect_safe_removal_paths(&install_dir, &manifest_files, &exe_path) {
        if path.is_file() && !try_remove_file_force(&path) && schedule_delete_on_reboot(&path) {
            reboot_scheduled = true;
        }
    }

    // Move the executing Studio binary out to %TEMP% so an unelevated uninstall can
    // remove install_dir right away without relying on Admin-only PendingFileRenameOperations.
    let mut install_dir_removed = false;
    if dir_contains_only_file(&install_dir, &exe_path) {
        if let Some(moved_exe) = try_move_out_to_temp(&exe_path, "uninst-exe") {
            if schedule_delete_on_reboot(&moved_exe) {
                reboot_scheduled = true;
            }
            install_dir_removed = fs::remove_dir(&install_dir).is_ok();
            if !install_dir_removed && schedule_delete_on_reboot(&install_dir) {
                reboot_scheduled = true;
            }
        } else {
            if schedule_delete_on_reboot(&exe_path) {
                reboot_scheduled = true;
            }
            if schedule_delete_on_reboot(&install_dir) {
                reboot_scheduled = true;
            }
        }
    } else if schedule_delete_on_reboot(&exe_path) {
        reboot_scheduled = true;
    }

    let purge_report = if delete_user_data {
        if let Some(ref dir) = data_dir {
            let report = purge_user_data_dir(dir)?;
            if report.reboot_scheduled {
                reboot_scheduled = true;
            }
            Some(report)
        } else {
            None
        }
    } else {
        None
    };

    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }

    if !quiet && !purge {
        let locked_count = purge_report.as_ref().map_or(0, |r| r.locked_paths.len());
        let done_msg = if delete_user_data {
            if locked_count > 0 {
                format!(
                    "KRACK has been uninstalled.\n\n{locked_count} cached shell file(s) in %LOCALAPPDATA%\\KRACK are currently held open by Windows Explorer and can be deleted after signing out or restarting."
                )
            } else if reboot_scheduled {
                "KRACK and all data in %LOCALAPPDATA%\\KRACK have been uninstalled. Remaining cleanup finishes on restart.".to_string()
            } else if install_dir_removed {
                "KRACK and all data in %LOCALAPPDATA%\\KRACK have been uninstalled.".to_string()
            } else {
                format!(
                    "KRACK and all data in %LOCALAPPDATA%\\KRACK have been uninstalled.\n\nYou can remove the remaining executable folder manually: {}",
                    install_dir.display()
                )
            }
        } else if reboot_scheduled {
            "KRACK has been uninstalled.\n\nYour library, playlists, widgets, and settings in %LOCALAPPDATA%\\KRACK were preserved. The main executable finishes removing on restart.".to_string()
        } else if install_dir_removed {
            "KRACK has been uninstalled.\n\nYour library, playlists, widgets, and settings in %LOCALAPPDATA%\\KRACK were preserved.".to_string()
        } else {
            format!(
                "KRACK has been uninstalled.\n\nYour library, playlists, widgets, and settings in %LOCALAPPDATA%\\KRACK were preserved.\nYou can remove the remaining executable folder manually: {}",
                install_dir.display()
            )
        };
        show_msg(&done_msg, MB_OK | MB_ICONINFORMATION);
    }
    Ok(0)
}

/// Runs the native per-user uninstaller.
pub fn run_uninstall_with_options(quiet: bool, purge: bool) -> Result<i32> {
    let result = perform_uninstall(quiet, purge);
    if let Err(ref err) = result {
        if !quiet && !purge {
            show_msg(&err.to_string(), MB_OK | MB_ICONERROR);
        }
    }
    result
}

/// Runs the native per-user uninstaller preserving `%LOCALAPPDATA%\KRACK`.
pub fn run_uninstall(quiet: bool) -> Result<i32> {
    run_uninstall_with_options(quiet, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_filename_rejects_traversal_and_paths() {
        assert!(is_safe_filename("KRACK.exe"));
        assert!(is_safe_filename("package.json"));
        assert!(!is_safe_filename(""));
        assert!(!is_safe_filename("."));
        assert!(!is_safe_filename(".."));
        assert!(!is_safe_filename("../evil.exe"));
        assert!(!is_safe_filename(r"sub\file.exe"));
        assert!(!is_safe_filename("C:file.exe"));
        assert!(!is_safe_filename(" bad.exe"));
    }

    #[test]
    fn validate_manifest_checks_product_and_entry_safety() {
        let ok = Json::parse(
            r#"{"product":"KRACK","files":[{"name":"KRACK.exe"},{"name":"KRACK.Runtime.exe"}]}"#,
        )
        .unwrap();
        assert_eq!(
            validate_uninstall_manifest(&ok).unwrap(),
            vec!["KRACK.exe", "KRACK.Runtime.exe"]
        );

        let wrong_product =
            Json::parse(r#"{"product":"Other App","files":[{"name":"a.exe"}]}"#).unwrap();
        assert!(validate_uninstall_manifest(&wrong_product).is_err());

        let traversal =
            Json::parse(r#"{"product":"KRACK","files":[{"name":"../a.exe"}]}"#).unwrap();
        assert!(validate_uninstall_manifest(&traversal).is_err());
    }

    #[test]
    fn collect_safe_removal_paths_skips_self_and_includes_legacy_scripts() {
        let tmp = std::env::temp_dir().join(format!(
            "lw-uninstall-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let self_exe = tmp.join("KRACK.exe");
        let rt_exe = tmp.join("KRACK.Runtime.exe");
        let old_file = tmp.join("KRACK.Runtime.exe.old-123");
        fs::write(&self_exe, b"ui").unwrap();
        fs::write(&rt_exe, b"rt").unwrap();
        fs::write(&old_file, b"old").unwrap();

        let list = collect_safe_removal_paths(
            &tmp,
            &[
                "KRACK.exe".into(),
                "KRACK.Runtime.exe".into(),
                "../escape.exe".into(),
            ],
            &self_exe,
        );
        assert!(!list.iter().any(|p| p == &self_exe));
        assert!(list.iter().any(|p| p == &rt_exe));
        assert!(list.iter().any(|p| p == &old_file));
        assert!(list.iter().any(|p| p == &tmp.join("package.json")));
        assert!(list.iter().any(|p| p == &tmp.join("Uninstall.cmd")));
        assert!(!list.iter().any(|p| p.to_string_lossy().contains("escape")));
        assert!(!dir_contains_only_file(&tmp, &self_exe));

        for p in list {
            let _ = fs::remove_file(p);
        }
        assert!(dir_contains_only_file(&tmp, &self_exe));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn uninstall_plan_and_purge_safety_checks_work() {
        assert_eq!(resolve_uninstall_plan(false, false), UninstallPlan::Prompt);
        assert_eq!(resolve_uninstall_plan(true, false), UninstallPlan::KeepQuiet);
        assert_eq!(resolve_uninstall_plan(false, true), UninstallPlan::PurgeQuiet);
        assert_eq!(resolve_uninstall_plan(true, true), UninstallPlan::PurgeQuiet);

        let tmp = std::env::temp_dir().join(format!(
            "krack-purge-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("selection.json"), b"{}").unwrap();
        fs::write(tmp.join("static-restore.json"), br#"[{"monitor":"1"}]"#).unwrap();

        // Must refuse purge when static-restore.json is non-empty!
        assert!(purge_user_data_dir(&tmp).is_err());
        assert!(tmp.join("selection.json").exists());

        // Must refuse purge when static-restore.json is corrupt/unreadable!
        fs::write(tmp.join("static-restore.json"), b"{not valid json").unwrap();
        assert!(purge_user_data_dir(&tmp).is_err());
        assert!(tmp.join("selection.json").exists());

        // Must refuse purge when static-restore.json has an unexpected JSON primitive!
        fs::write(tmp.join("static-restore.json"), b"\"pending\"").unwrap();
        assert!(purge_user_data_dir(&tmp).is_err());
        assert!(tmp.join("selection.json").exists());

        // Succeeds even when nested files are marked read-only once static-restore.json is empty.
        let nested = tmp.join("TapCache").join("ro-test.dll");
        fs::create_dir_all(nested.parent().unwrap()).unwrap();
        fs::write(&nested, b"stub").unwrap();
        let nested_w = to_wide(&nested.to_string_lossy());
        unsafe {
            let _ = SetFileAttributesW(PCWSTR(nested_w.as_ptr()), FILE_ATTRIBUTE_READONLY);
        }
        fs::write(tmp.join("static-restore.json"), b"[]").unwrap();
        let report = purge_user_data_dir(&tmp).unwrap();
        assert!(report.locked_paths.is_empty());
        assert!(!tmp.exists());
    }
}
