#![windows_subsystem = "windows"]

mod controller;
mod playlists;

use krack_core::build;
use krack_core::config::{command_from_args, Config};
use krack_core::json::Json;
use krack_core::{Error, Result};
use krack_win::error::{hr, require};
use krack_win::fileio::{clear_fatal_exit, read_fatal_exit, read_json, write_json};
use krack_win::ipc::{local_identity, send_command, PipeServer};
use krack_win::{paths, session};
use windows::Win32::Foundation::{WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Security::Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, GetCurrentProcessId, ReleaseMutex, SetPriorityClass,
    WaitForSingleObject, HIGH_PRIORITY_CLASS,
};

struct Apartment {
    initialized: bool,
}

impl Apartment {
    fn new() -> Result<Self> {
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if result.is_err() {
            return Err(Error::new(format!("control COM: {result:?}")));
        }
        Ok(Self {
            initialized: result.is_ok(),
        })
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.initialized {
            unsafe { CoUninitialize() };
        }
    }
}

fn print_json(value: &Json) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout(), "{}", value.dump());
}

fn record_autostart(stage: &str, error: &str) {
    let _ = (|| -> Result<()> {
        let mut value = Json::object();
        value
            .set("stage", stage)
            .set("error", error)
            .set("pid", f64::from(unsafe { GetCurrentProcessId() }))
            .set("build", build::metadata())
            .set(
                "startup",
                krack_core::startup_trace::startup_trace().json(),
            )
            .set("utc_filetime", session::now_filetime().to_string());
        if let Ok(path) = paths::executable() {
            value.set("executable", path.to_string_lossy().to_string());
        }
        write_json(
            &paths::data_directory()?.join("last-autostart.json"),
            &value,
        )
    })();
}

fn not_running_status() -> Json {
    let mut value = Json::object();
    value
        .set("state", "not-running")
        .set("own_host_count", 0)
        .set("decoder_count", 0)
        .set("version", build::VERSION)
        .set("build", build::metadata())
        .set("product", "KRACK")
        .set("control_protocol", 3)
        .set("windows_build", f64::from(session::windows_build()));
    if let Ok(directory) = paths::data_directory() {
        if directory.join("config.json").is_file() {
            let _ = read_json(
                &directory.join("config.json"),
                krack_win::fileio::MESSAGE_LIMIT,
            )
            .and_then(|value| Config::parse(&value))
            .map(|config| {
                value.set("configuration", config.json());
            });
        }
        if directory.join("last-status.json").is_file() {
            if let Ok(last) = read_json(
                &directory.join("last-status.json"),
                krack_win::fileio::MESSAGE_LIMIT,
            ) {
                if last
                    .get("build")
                    .and_then(|build| build.str_field("commit"))
                    == Some(build::COMMIT)
                {
                    value.set("last_run", last);
                }
            }
        }
    }
    let exit = read_fatal_exit();
    if exit.is_object() {
        value
            .set("last_exit", exit)
            .set(
                "last_exit_guidance",
                "KRACK stopped after a terminal media failure. Open KRACK and press Apply, or run KRACK.Runtime --start, to relaunch playback.",
            );
    }
    value
}

fn load_json_file(path: &str) -> Result<Json> {
    read_json(
        std::path::Path::new(path),
        krack_win::fileio::MESSAGE_LIMIT,
    )
}

fn any_desktop_tool_enabled(flags: [bool; 6]) -> bool {
    flags.into_iter().any(|enabled| enabled)
}

fn run_cli(args: Vec<String>) -> Result<i32> {
    let command = command_from_args(&args, load_json_file)?;
    if command.verb == "help" {
        println!("KRACK: --set-video LOCAL.mp4 --poster FRAME.png [--fit fill|fit|stretch] [--run-for 1..3600]\n--set-image IMAGE | --start | --pause | --resume | --stop | --restore | --status | --diagnostics | --fix-fit\n--fix-fit sets the Windows wallpaper fit to Fill when a global Span fit blocks motion (it changes the fit for all displays).");
        return Ok(0);
    }
    if matches!(
        command.verb.as_str(),
        "register-startup" | "unregister-startup" | "query-startup"
    ) {
        let _apartment = Apartment::new()?;
        if command.verb == "query-startup" {
            let enabled = krack_win::startup_task::task_startup_enabled()
                || krack_win::startup_task::legacy_startup_enabled();
            let mut value = Json::object();
            value.set("ok", true).set("enabled", enabled);
            print_json(&value);
            return Ok(if enabled { 0 } else { 1 });
        }
        let enabled = command.verb == "register-startup";
        let exe = std::env::current_exe()
            .map_err(|error| Error::new(format!("runtime executable path: {error}")))?;
        krack_win::startup_task::configure_startup_task(enabled, &exe)?;
        let mut value = Json::object();
        value.set("ok", true).set("enabled", enabled);
        print_json(&value);
        return Ok(0);
    }
    let identity = local_identity()?;
    let mut descriptor = windows::Win32::Security::PSECURITY_DESCRIPTOR::default();
    hr(
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                windows::core::PCWSTR(identity.sddl.as_ptr()),
                1,
                &mut descriptor,
                None,
            )
        },
        "instance ACL",
    )?;
    let security = windows::Win32::Security::SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<windows::Win32::Security::SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: false.into(),
    };
    let mutex = unsafe {
        CreateMutexW(
            Some(&security),
            false,
            windows::core::PCWSTR(identity.mutex.as_ptr()),
        )
    };
    unsafe {
        windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(
            descriptor.0,
        )));
    }
    let mutex =
        krack_win::OwnedHandle::new(krack_win::error::hr(mutex, "single instance mutex")?)
            .ok_or_else(|| Error::new("single instance mutex"))?;
    let ownership = unsafe {
        WaitForSingleObject(
            mutex.get(),
            if command.verb == "autostart" { 5000 } else { 0 },
        )
    };
    require(
        ownership == WAIT_OBJECT_0 || ownership == WAIT_ABANDONED || ownership == WAIT_TIMEOUT,
        "instance ownership",
    )?;
    let mut owned = ownership != WAIT_TIMEOUT;
    if !owned {
        if !krack_win::ipc::pipe_present(&identity) {
            let retry = unsafe { WaitForSingleObject(mutex.get(), 2000) };
            if retry != WAIT_OBJECT_0 && retry != WAIT_ABANDONED {
                return Err(Error::new("IPC availability"));
            }
            owned = true;
        } else {
            let fallback = (|| -> Result<i32> {
                if command.verb == "autostart" {
                    record_autostart("existing-owner", "");
                    return Ok(0);
                }
                let response = send_command(&identity, &command)?;
                print_json(&response);
                Ok(if response.bool_field("ok") == Some(false) {
                    1
                } else {
                    0
                })
            })();
            match fallback {
                Ok(code) => return Ok(code),
                Err(_) => {
                    let retry = unsafe { WaitForSingleObject(mutex.get(), 2000) };
                    if retry != WAIT_OBJECT_0 && retry != WAIT_ABANDONED {
                        return Err(Error::new("IPC availability"));
                    }
                    owned = true;
                }
            }
        }
    }
    struct Lease<'a> {
        handle: &'a krack_win::OwnedHandle,
        owned: bool,
    }
    impl Drop for Lease<'_> {
        fn drop(&mut self) {
            if self.owned {
                unsafe {
                    let _ = ReleaseMutex(self.handle.get());
                }
            }
        }
    }
    let _lease = Lease {
        handle: &mutex,
        owned,
    };
    if matches!(
        command.verb.as_str(),
        "status" | "diagnostics" | "restore" | "stop" | "pause" | "resume"
    ) {
        let mut value = not_running_status();
        if command.verb == "restore" {
            let _apartment = Apartment::new()?;
            if let Ok(directory) = paths::data_directory() {
                let file = directory.join("config.json");
                if file.is_file() {
                    if let Ok(saved) = read_json(&file, krack_win::fileio::MESSAGE_LIMIT)
                        .and_then(|value| Config::parse(&value))
                    {
                        let mut saved = saved;
                        saved.active = false;
                        let _ = write_json(&file, &saved.json());
                    }
                }
            }
            value.set(
                "static_restore",
                krack_win::wallpaper::restore_managed_wallpapers("", false),
            );
            print_json(&value);
            return Ok(0);
        }
        print_json(&value);
        return Ok(if command.verb == "pause" || command.verb == "resume" {
            1
        } else {
            0
        });
    }
    if command.verb == "taskbar-restore" {
        let _apartment = Apartment::new()?;
        let dir = paths::data_directory()?;
        let tb_path = dir.join("taskbar.json");
        let mut settings = if tb_path.is_file() {
            read_json(&tb_path, krack_win::fileio::MESSAGE_LIMIT)
                .and_then(|v| krack_core::taskbar::TaskbarSettings::parse(&v))
                .unwrap_or_default()
        } else {
            krack_core::taskbar::TaskbarSettings::default()
        };
        settings.enabled = false;
        let _ = write_json(&tb_path, &settings.json());
        let mut tb = krack_win::taskbar::TaskbarController::new();
        tb.restore();
        let mut value = Json::object();
        value.set("ok", true).set("state", "taskbar-restored");
        print_json(&value);
        return Ok(0);
    }
    if command.verb == "start-menu-restore" {
        let _apartment = Apartment::new()?;
        let dir = paths::data_directory()?;
        let sm_path = dir.join("start-menu.json");
        let mut settings = if sm_path.is_file() {
            read_json(&sm_path, krack_win::fileio::MESSAGE_LIMIT)
                .and_then(|v| krack_core::start_menu::StartMenuSettings::parse(&v))
                .unwrap_or_default()
        } else {
            krack_core::start_menu::StartMenuSettings::default()
        };
        settings.enabled = false;
        let _ = write_json(&sm_path, &settings.json());
        let mut sm = krack_win::start_menu::StartMenuController::new();
        sm.restore();
        let mut value = Json::object();
        value.set("ok", true).set("state", "start-menu-restored");
        print_json(&value);
        return Ok(0);
    }
    if command.verb == "shell-panels-restore" {
        let _apartment = Apartment::new()?;
        let dir = paths::data_directory()?;
        let sp_path = dir.join("shell-panels.json");
        let mut settings = if sp_path.is_file() {
            read_json(&sp_path, krack_win::fileio::MESSAGE_LIMIT)
                .and_then(|v| krack_core::shell_panels::ShellPanelsSettings::parse(&v))
                .unwrap_or_default()
        } else {
            krack_core::shell_panels::ShellPanelsSettings::default()
        };
        settings.enabled = false;
        let _ = write_json(&sp_path, &settings.json());
        let mut sp = krack_win::shell_panels::ShellPanelsController::new();
        sp.restore();
        let mut value = Json::object();
        value.set("ok", true).set("state", "shell-panels-restored");
        print_json(&value);
        return Ok(0);
    }
    if command.verb == "explorer-restore" {
        let _apartment = Apartment::new()?;
        let dir = paths::data_directory()?;
        let ex_path = dir.join("explorer.json");
        let mut settings = if ex_path.is_file() {
            read_json(&ex_path, krack_win::fileio::MESSAGE_LIMIT)
                .and_then(|v| krack_core::explorer::ExplorerSettings::parse(&v))
                .unwrap_or_default()
        } else {
            krack_core::explorer::ExplorerSettings::default()
        };
        settings.enabled = false;
        let _ = write_json(&ex_path, &settings.json());
        let mut ex = krack_win::explorer::ExplorerController::new();
        ex.restore();
        let mut value = Json::object();
        value.set("ok", true).set("state", "explorer-restored");
        print_json(&value);
        return Ok(0);
    }
    if command.verb == "widgets-restore" {
        let _apartment = Apartment::new()?;
        let dir = paths::data_directory()?;
        let wgt_path = dir.join("widgets.json");
        let mut settings = if wgt_path.is_file() {
            read_json(&wgt_path, krack_win::fileio::MESSAGE_LIMIT)
                .and_then(|v| krack_core::widgets::WidgetsSettings::parse(&v))
                .unwrap_or_default()
        } else {
            krack_core::widgets::WidgetsSettings::default()
        };
        settings.enabled = false;
        let _ = write_json(&wgt_path, &settings.json());
        let mut value = Json::object();
        value.set("ok", true).set("state", "widgets-restored");
        print_json(&value);
        return Ok(0);
    }
    let _apartment = Apartment::new()?;
    let _ = paths::ensure_startup_migrations();
    if command.verb == "fix-fit" {
        krack_win::wallpaper::set_wallpaper_fit_fill()?;
        let mut value = Json::object();
        value
            .set("ok", true)
            .set("state", "fit-changed")
            .set(
                "guidance",
                "Windows wallpaper fit is now Fill. Open KRACK and press Apply to start motion.",
            );
        print_json(&value);
        return Ok(0);
    }
    if matches!(
        command.verb.as_str(),
        "settings" | "fit" | "monitor-mode" | "next" | "previous" | "playlist"
    ) {
        return Err(Error::new("No active runtime for this command"));
    }
    let mut restored: Option<Config> = None;
    if command.verb == "autostart" || command.verb == "start" {
        unsafe {
            let _ = windows::Win32::System::Threading::SetPriorityClass(
                windows::Win32::System::Threading::GetCurrentProcess(),
                windows::Win32::System::Threading::HIGH_PRIORITY_CLASS,
            );
        }
        let dir = paths::data_directory()?;
        let file = dir.join("config.json");
        krack_core::startup_trace::startup_trace()
            .mark(krack_core::startup_trace::Stage::ConfigBegin);
        let config = if file.is_file() {
            Config::parse(&read_json(&file, krack_win::fileio::MESSAGE_LIMIT)?)?
        } else {
            Config::default()
        };
        krack_core::startup_trace::startup_trace()
            .mark(krack_core::startup_trace::Stage::ConfigLoaded);
        let config_has_media = config.active
            && matches!(config.kind.as_str(), "video" | "gif" | "image" | "web");
        if command.verb == "autostart" && !config_has_media {
            let taskbar_on = if dir.join("taskbar.json").is_file() {
                read_json(&dir.join("taskbar.json"), krack_win::fileio::MESSAGE_LIMIT)
                    .and_then(|v| krack_core::taskbar::TaskbarSettings::parse(&v))
                    .is_ok_and(|s| s.enabled)
            } else {
                krack_core::taskbar::TaskbarSettings::default().enabled
            };
            let start_menu_on = if krack_win::session::windows_build() < 22000 {
                false
            } else if dir.join("start-menu.json").is_file() {
                read_json(
                    &dir.join("start-menu.json"),
                    krack_win::fileio::MESSAGE_LIMIT,
                )
                .and_then(|v| krack_core::start_menu::StartMenuSettings::parse(&v))
                .is_ok_and(|s| s.enabled)
            } else {
                krack_core::start_menu::StartMenuSettings::default().enabled
            };
            let widgets_on = if dir.join("widgets.json").is_file() {
                read_json(&dir.join("widgets.json"), krack_win::fileio::MESSAGE_LIMIT)
                    .and_then(|v| krack_core::widgets::WidgetsSettings::parse(&v))
                    .is_ok_and(|s| s.any_active())
            } else {
                krack_core::widgets::WidgetsSettings::default().any_active()
            };
            let top_bar_on = if dir.join("top-bar.json").is_file() {
                read_json(&dir.join("top-bar.json"), krack_win::fileio::MESSAGE_LIMIT)
                    .and_then(|v| krack_core::top_bar::TopBarSettings::parse(&v))
                    .is_ok_and(|s| s.enabled)
            } else {
                krack_core::top_bar::TopBarSettings::default().enabled
            };
            let shell_panels_on = if krack_win::session::windows_build() < 22000 {
                false
            } else if dir.join("shell-panels.json").is_file() {
                read_json(
                    &dir.join("shell-panels.json"),
                    krack_win::fileio::MESSAGE_LIMIT,
                )
                .and_then(|v| krack_core::shell_panels::ShellPanelsSettings::parse(&v))
                .is_ok_and(|s| s.enabled)
            } else {
                krack_core::shell_panels::ShellPanelsSettings::default().enabled
            };
            let explorer_on = if krack_win::session::windows_build() < 22000 {
                false
            } else if dir.join("explorer.json").is_file() {
                read_json(&dir.join("explorer.json"), krack_win::fileio::MESSAGE_LIMIT)
                    .and_then(|v| krack_core::explorer::ExplorerSettings::parse(&v))
                    .is_ok_and(|s| s.enabled)
            } else {
                krack_core::explorer::ExplorerSettings::default().enabled
            };
            let any_tool_on = any_desktop_tool_enabled([
                taskbar_on,
                start_menu_on,
                widgets_on,
                top_bar_on,
                shell_panels_on,
                explorer_on,
            ]);
            if !any_tool_on {
                record_autostart(
                    if !file.is_file() {
                        "inactive:no-assignment"
                    } else {
                        "inactive"
                    },
                    "",
                );
                return Ok(0);
            }
        }
        if read_fatal_exit().is_object() {
            eprintln!(
                "previous run ended: {}",
                read_fatal_exit()
                    .str_field("reason")
                    .unwrap_or("unspecified")
            );
            clear_fatal_exit();
        }
        restored = Some(config);
    }
    if matches!(
        command.verb.as_str(),
        "set-video" | "set-image" | "set-gif"
    ) {
        let source = paths::absolute(std::path::Path::new(&command.path))?;
        if source.to_string_lossy().starts_with(r"\\") || !source.is_file() {
            return Err(Error::new("Choose an existing local media file"));
        }
        if command.verb == "set-video" {
            let poster = paths::absolute(std::path::Path::new(&command.poster))?;
            if poster.to_string_lossy().starts_with(r"\\") || !poster.is_file() {
                return Err(Error::new("Choose an existing local poster image"));
            }
        }
    }
    let mut controller = controller::Controller::create()?;
    let mut pipe = PipeServer::new(&identity)?;
    let response = controller.execute(command.clone(), restored.as_ref());
    if command.verb == "autostart" {
        record_autostart(
            &format!(
                "restored:{}",
                response.str_field("state").unwrap_or("unknown")
            ),
            "",
        );
    }
    print_json(&response);
    use std::io::Write;
    let _ = std::io::stdout().flush();
    if response.bool_field("ok") == Some(false) {
        return Ok(1);
    }
    controller.run(&mut pipe)
}

fn main() {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|value| value.to_string_lossy().to_string())
        .collect();
    if (args.len() == 5 || args.len() == 6) && args[0] == "--tap-inject-winui" {
        let pid = args[1].parse::<u32>().unwrap_or(0);
        let dll = std::path::PathBuf::from(&args[2]);
        let init_data = &args[3];
        let max_endpoints = args[4].parse::<u32>().unwrap_or(8);
        let wait_ms = args
            .get(5)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let hr = krack_win::taskbar::invoke_initialize_xaml_diagnostics_winui_inproc_wait(
            pid,
            &dll,
            init_data,
            max_endpoints,
            wait_ms,
        );
        println!("HR={}", hr.0);
        let _ = std::io::Write::flush(&mut std::io::stdout());
        std::process::exit(0);
    }
    if (args.len() == 5 || args.len() == 6) && args[0] == "--tap-inject" {
        let pid = args[1].parse::<u32>().unwrap_or(0);
        let dll = std::path::PathBuf::from(&args[2]);
        let init_data = &args[3];
        let max_endpoints = args[4].parse::<u32>().unwrap_or(1);
        let wait_ms = args
            .get(5)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let hr = krack_win::taskbar::invoke_initialize_xaml_diagnostics_inproc_wait(
            pid,
            &dll,
            init_data,
            max_endpoints,
            wait_ms,
        );
        println!("HR={}", hr.0);
        let _ = std::io::Write::flush(&mut std::io::stdout());
        std::process::exit(0);
    }
    let autostart = std::env::args_os().any(|value| value == "--autostart");
    if autostart {
        unsafe {
            let _ = SetPriorityClass(GetCurrentProcess(), HIGH_PRIORITY_CLASS);
        }
    }
    let _ = krack_core::startup_trace::startup_trace();
    match run_cli(args) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            if autostart {
                record_autostart("error", error.message());
            }
            eprintln!("KRACK: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{any_desktop_tool_enabled, Apartment};

    #[test]
    fn runtime_initializes_control_com_apartment() {
        let apartment = Apartment::new().expect("control COM apartment");
        drop(apartment);
    }

    #[test]
    fn autostart_recognizes_every_standalone_desktop_feature() {
        assert!(!any_desktop_tool_enabled([false; 6]));
        for i in 0..6 {
            let mut flags = [false; 6];
            flags[i] = true;
            assert!(
                any_desktop_tool_enabled(flags),
                "feature index {i} did not enable autostart"
            );
        }
    }
}
