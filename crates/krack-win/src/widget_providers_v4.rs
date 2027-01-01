//! Lazy on-demand data providers for active desktop widgets (`#64 Top Processes`,
//! `#65 GitHub Contributions`, `#66 CPU Core Matrix`). Workers stay dormant (0% CPU,
//! 0 threads) until an active desktop widget enables them.

use crate::strings::to_wide;
use crate::updates::fetch_https_bytes;
use krack_core::widgets::{normalize_github_username, parse_github_contribution_levels};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

// ---------- Top Processes Monitor (`#64`) ----------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub cpu_pct: f32,
    pub ram_mb: u32,
}

#[derive(Default)]
pub struct ProcessMonitor {
    prev_times: HashMap<u32, u64>,
    last_sample: Option<Instant>,
    pub entries: Vec<ProcessEntry>,
    pub entries_ram: Vec<ProcessEntry>,
}

impl ProcessMonitor {
    pub fn sample(&mut self, _sort_by_ram: bool) -> &[ProcessEntry] {
        let now = Instant::now();
        let dt_ms = self
            .last_sample
            .map(|t| now.saturating_duration_since(t).as_millis() as f64)
            .unwrap_or(0.0);
        if self.last_sample.is_some() && dt_ms < 1800.0 {
            return &self.entries;
        }
        self.last_sample = Some(now);
        let cores = std::thread::available_parallelism()
            .map(|n| n.get() as f64)
            .unwrap_or(4.0);
        let mut next_times = HashMap::new();
        let mut rows = Vec::new();
        unsafe {
            if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
                let mut pe = PROCESSENTRY32W {
                    dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                    ..Default::default()
                };
                if Process32FirstW(snap, &mut pe).is_ok() {
                    loop {
                        let pid = pe.th32ProcessID;
                        if pid > 4 {
                            if let Ok(hp) =
                                OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
                            {
                                let mut pmc = PROCESS_MEMORY_COUNTERS {
                                    cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                                    ..Default::default()
                                };
                                let ram_mb = if GetProcessMemoryInfo(hp, &mut pmc, pmc.cb).is_ok() {
                                    (pmc.WorkingSetSize / (1024 * 1024)) as u32
                                } else {
                                    0
                                };
                                let (mut cr, mut ex, mut kt, mut ut) = Default::default();
                                let mut cpu_pct = 0.0f32;
                                if GetProcessTimes(hp, &mut cr, &mut ex, &mut kt, &mut ut).is_ok() {
                                    let tot = ((u64::from(kt.dwHighDateTime) << 32)
                                        | u64::from(kt.dwLowDateTime))
                                        + ((u64::from(ut.dwHighDateTime) << 32)
                                            | u64::from(ut.dwLowDateTime));
                                    if let Some(prev) = self.prev_times.get(&pid) {
                                        if dt_ms > 200.0 && tot >= *prev {
                                            let delta_ms = (tot - prev) as f64 / 10_000.0;
                                            cpu_pct = ((delta_ms / (dt_ms * cores)) * 100.0)
                                                .clamp(0.0, 100.0)
                                                as f32;
                                        }
                                    }
                                    next_times.insert(pid, tot);
                                }
                                let _ = CloseHandle(hp);
                                let end = pe
                                    .szExeFile
                                    .iter()
                                    .position(|&c| c == 0)
                                    .unwrap_or(pe.szExeFile.len());
                                let raw = String::from_utf16_lossy(&pe.szExeFile[..end]);
                                let name = raw.strip_suffix(".exe").unwrap_or(&raw).to_string();
                                rows.push(ProcessEntry {
                                    pid,
                                    name,
                                    cpu_pct,
                                    ram_mb,
                                });
                            }
                        }
                        if Process32NextW(snap, &mut pe).is_err() {
                            break;
                        }
                    }
                }
                let _ = CloseHandle(snap);
            }
        }
        self.prev_times = next_times;
        let mut ram_rows = rows.clone();
        ram_rows.sort_by_key(|a| std::cmp::Reverse(a.ram_mb));
        ram_rows.truncate(4);
        self.entries_ram = ram_rows;

        rows.sort_by(|a, b| {
            b.cpu_pct
                .total_cmp(&a.cpu_pct)
                .then_with(|| b.ram_mb.cmp(&a.ram_mb))
        });
        rows.truncate(4);
        self.entries = rows;
        &self.entries
    }

    pub fn entries_for(&self, sort_by_ram: bool) -> &[ProcessEntry] {
        if sort_by_ram {
            &self.entries_ram
        } else {
            &self.entries
        }
    }
}

// ---------- Per-Core CPU Grid via Dynamic ntdll.dll (`#66`) ----------

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct SysProcPerfInfo {
    idle_time: i64,
    kernel_time: i64,
    user_time: i64,
    dpc_time: i64,
    interrupt_time: i64,
    interrupt_count: u32,
}

#[derive(Default)]
pub struct CpuCoreGridProvider {
    prev: Vec<SysProcPerfInfo>,
    last_sample: Option<Instant>,
    pub cores_pct: Vec<f32>,
}

impl CpuCoreGridProvider {
    pub fn sample(&mut self) -> &[f32] {
        if self
            .last_sample
            .is_some_and(|t| t.elapsed() < Duration::from_millis(900))
        {
            return &self.cores_pct;
        }
        self.last_sample = Some(Instant::now());
        type NtQueryFn = unsafe extern "system" fn(u32, *mut c_void, u32, *mut u32) -> i32;
        static NT_QUERY: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
        let Some(fn_addr) = *NT_QUERY.get_or_init(|| {
            let nt_w = to_wide("ntdll.dll");
            let ntdll = unsafe { GetModuleHandleW(PCWSTR(nt_w.as_ptr())) }.ok()?;
            let proc = unsafe {
                GetProcAddress(ntdll, PCSTR(c"NtQuerySystemInformation".as_ptr().cast()))
            }?;
            Some(proc as usize)
        }) else {
            return &self.cores_pct;
        };
        let nt_query: NtQueryFn = unsafe { std::mem::transmute::<usize, NtQueryFn>(fn_addr) };
        let max_cores = std::thread::available_parallelism()
            .map(|n| n.get().clamp(1, 64))
            .unwrap_or(8);
        let mut buf = vec![SysProcPerfInfo::default(); max_cores];
        let mut ret_len = 0u32;
        let byte_len = (buf.len() * std::mem::size_of::<SysProcPerfInfo>()) as u32;
        // SystemProcessorPerformanceInformation = 8
        let status = unsafe { nt_query(8, buf.as_mut_ptr() as *mut c_void, byte_len, &mut ret_len) };
        if status != 0 || ret_len == 0 {
            return &self.cores_pct;
        }
        let n = (ret_len as usize / std::mem::size_of::<SysProcPerfInfo>()).min(buf.len());
        buf.truncate(n);
        if self.prev.len() == n {
            self.cores_pct.clear();
            for i in 0..n.min(32) {
                let di = (buf[i].idle_time - self.prev[i].idle_time).max(0) as f64;
                let dk = (buf[i].kernel_time - self.prev[i].kernel_time).max(0) as f64;
                let du = (buf[i].user_time - self.prev[i].user_time).max(0) as f64;
                let total = (dk + du).max(1.0);
                let busy = ((total - di).max(0.0) / total * 100.0).clamp(0.0, 100.0) as f32;
                self.cores_pct.push(busy);
            }
        }
        self.prev = buf;
        &self.cores_pct
    }
}

// ---------- Lazy GitHub Contributions Fetcher (`#65`) ----------

#[derive(Default)]
struct ExtNetShared {
    github_users: Vec<String>,
    github_cells_map: HashMap<String, Vec<u8>>,
    github_fetched_at: HashMap<String, Instant>,
    force_github: bool,
    stop: bool,
}

pub struct ExtendedNetWorker {
    shared: Arc<(Mutex<ExtNetShared>, Condvar)>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Default for ExtendedNetWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl ExtendedNetWorker {
    pub fn new() -> Self {
        Self {
            shared: Arc::new((Mutex::new(ExtNetShared::default()), Condvar::new())),
            thread: None,
        }
    }

    pub fn configure(&mut self, github_user: Option<&str>) {
        if let Some(u) = github_user {
            self.configure_users(&[u]);
        } else {
            self.configure_users(&[]);
        }
    }

    pub fn configure_users(&mut self, users: &[&str]) {
        let mut norm_users = Vec::new();
        for u in users {
            let u_clean = normalize_github_username(u);
            if !u_clean.is_empty() && !norm_users.contains(&u_clean) {
                norm_users.push(u_clean);
            }
        }
        let spawn = {
            let mut g = self.shared.0.lock().unwrap();
            let changed = g.github_users != norm_users;
            g.github_users = norm_users.clone();
            g.github_cells_map.retain(|k, _| norm_users.contains(k));
            g.github_fetched_at.retain(|k, _| norm_users.contains(k));
            g.stop = false;
            if changed {
                self.shared.1.notify_one();
            }
            !g.github_users.is_empty()
        };
        if spawn && self.thread.is_none() {
            let sh = self.shared.clone();
            self.thread = std::thread::Builder::new()
                .name("krack-ext-net".into())
                .spawn(move || ext_net_loop(sh))
                .ok();
        }
    }

    pub fn force_refresh_github(&self) {
        let mut g = self.shared.0.lock().unwrap();
        g.force_github = true;
        self.shared.1.notify_one();
    }

    pub fn github_cells_for(&self, user: &str) -> Vec<u8> {
        let u_clean = normalize_github_username(user);
        if u_clean.is_empty() {
            return Vec::new();
        }
        self.shared
            .0
            .lock()
            .unwrap()
            .github_cells_map
            .get(&u_clean)
            .cloned()
            .unwrap_or_default()
    }
}

impl Drop for ExtendedNetWorker {
    fn drop(&mut self) {
        {
            let mut g = self.shared.0.lock().unwrap();
            g.stop = true;
            self.shared.1.notify_one();
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn ext_net_loop(shared: Arc<(Mutex<ExtNetShared>, Condvar)>) {
    loop {
        let gh_user = {
            let mut g = shared.0.lock().unwrap();
            if g.stop {
                break;
            }
            let force = g.force_github;
            let next_user = g
                .github_users
                .iter()
                .find(|u| {
                    force
                        || g.github_fetched_at
                            .get(*u)
                            .is_none_or(|t| t.elapsed() >= Duration::from_secs(1800))
                })
                .cloned();
            if let Some(u) = next_user {
                g.force_github = false;
                u
            } else {
                let _ = shared.1.wait_timeout(g, Duration::from_secs(15));
                continue;
            }
        };
        let url = format!("https://github.com/users/{gh_user}/contributions");
        let cells = fetch_https_bytes(&url, 256 * 1024, 5_000)
            .ok()
            .map(|bytes| parse_github_contribution_levels(&String::from_utf8_lossy(&bytes)))
            .unwrap_or_default();
        let mut g = shared.0.lock().unwrap();
        if !cells.is_empty() && g.github_users.contains(&gh_user) {
            g.github_cells_map.insert(gh_user.clone(), cells);
        }
        g.github_fetched_at.insert(gh_user, Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ext_net_github_user_clears_when_empty_and_normalizes_urls() {
        let mut net = ExtendedNetWorker::new();
        net.configure(Some("https://github.com/@torvalds"));
        {
            let mut g = net.shared.0.lock().unwrap();
            assert_eq!(g.github_users, vec!["torvalds".to_string()]);
            g.github_cells_map.insert("torvalds".into(), vec![1, 2, 3]);
        }
        assert_eq!(net.github_cells_for("@torvalds"), vec![1, 2, 3]);
        net.configure(Some("   "));
        {
            let g = net.shared.0.lock().unwrap();
            assert!(g.github_users.is_empty());
            assert!(g.github_cells_map.is_empty());
        }
    }
}
