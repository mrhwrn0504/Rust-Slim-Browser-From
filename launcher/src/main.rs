//! Form Browser - Lightweight Win32 Launcher & Adaptive RAM Guard
#![windows_subsystem = "windows"]

use std::env;
use std::ffi::c_void;
use std::fs;
use std::mem;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[repr(C)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[repr(C)]
struct LastInputInfo {
    cb_size: u32,
    dw_time: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn SetProcessWorkingSetSize(h_process: *mut c_void, dw_min: usize, dw_max: usize) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut c_void;
    fn Process32FirstW(snapshot: *mut c_void, entry: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(snapshot: *mut c_void, entry: *mut ProcessEntry32W) -> i32;
    fn GetTickCount() -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(lp_enum_func: unsafe extern "system" fn(*mut c_void, isize) -> i32, l_param: isize) -> i32;
    fn GetWindowThreadProcessId(h_wnd: *mut c_void, lpdw_process_id: *mut u32) -> u32;
    fn GetClassNameW(h_wnd: *mut c_void, lp_class_name: *mut u16, n_max_count: i32) -> i32;
    fn GetWindowTextW(h_wnd: *mut c_void, lp_string: *mut u16, n_max_count: i32) -> i32;
    fn SetWindowTextW(h_wnd: *mut c_void, lp_string: *const u16) -> i32;
    fn LoadImageW(h_inst: *mut c_void, name: *const u16, type_: u32, cx: i32, cy: i32, fu_load: u32) -> *mut c_void;
    fn DestroyIcon(h_icon: *mut c_void) -> i32;
    fn SendMessageTimeoutW(h_wnd: *mut c_void, msg: u32, w: usize, l: isize, f: u32, t: u32, r: *mut usize) -> isize;
    fn IsIconic(h_wnd: *mut c_void) -> i32;
    fn GetLastInputInfo(plii: *mut LastInputInfo) -> i32;
    fn MessageBoxW(h_wnd: *mut c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
}

const MOZILLA_CLASS: &[u16] = &[
    b'M' as u16, b'o' as u16, b'z' as u16, b'i' as u16, b'l' as u16, b'l' as u16, b'a' as u16,
    b'W' as u16, b'i' as u16, b'n' as u16, b'd' as u16, b'o' as u16, b'w' as u16, b'C' as u16,
    b'l' as u16, b'a' as u16, b's' as u16, b's' as u16,
];

struct WindowBranding {
    pids: Vec<u32>,
    icon_big: usize,
    icon_small: usize,
    hwnd: usize,
}

fn sanitize_window_title(hwnd: *mut c_void) {
    if hwnd.is_null() { return; }
    unsafe {
        let mut tbuf = [0u16; 256];
        let tlen = GetWindowTextW(hwnd, tbuf.as_mut_ptr(), 256);
        let cur = if tlen > 0 { String::from_utf16_lossy(&tbuf[..tlen as usize]) } else { String::new() };
        if cur.is_empty() || matches!(cur.as_str(), "Mozilla Firefox" | "Nightly" | "微软浏览器" | "浏览器" | "Microsoft" | "AetherBrowser" | "Zen Browser") {
            let title: Vec<u16> = "Form\0".encode_utf16().collect();
            SetWindowTextW(hwnd, title.as_ptr());
        } else if ["Mozilla Firefox", "Nightly", "微软浏览器", "浏览器", "Microsoft", "AetherBrowser", "Zen Browser"].iter().any(|s| cur.contains(s)) {
            let fixed = cur.replace("Mozilla Firefox", "Form").replace("Nightly", "Form")
                .replace("微软浏览器", "Form").replace("浏览器", "Form")
                .replace("Microsoft", "Form").replace("AetherBrowser", "Form").replace("Zen Browser", "Form");
            let title: Vec<u16> = fixed.encode_utf16().chain(std::iter::once(0)).collect();
            SetWindowTextW(hwnd, title.as_ptr());
        }
    }
}

unsafe extern "system" fn brand_window_callback(hwnd: *mut c_void, lparam: isize) -> i32 {
    unsafe {
        let state = &mut *(lparam as *mut WindowBranding);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if state.pids.contains(&pid) {
            let mut cls = [0u16; 64];
            let len = GetClassNameW(hwnd, cls.as_mut_ptr(), 64);
            if len > 0 && &cls[..len as usize] == MOZILLA_CLASS {
                sanitize_window_title(hwnd);
                if state.hwnd == 0 {
                    let mut dummy = 0;
                    for (kind, handle) in [(1usize, state.icon_big), (0usize, state.icon_small)] {
                        if handle != 0 {
                            SendMessageTimeoutW(hwnd, 0x0080, kind, handle as isize, 0x0002, 50, &mut dummy);
                        }
                    }
                    state.hwnd = hwnd as usize;
                }
            }
        }
        1
    }
}

fn clean_lock(profile_dir: &Path) {
    let _ = fs::remove_file(profile_dir.join("parent.lock"));
}

fn trim_pid(pid: u32) {
    unsafe {
        let h = OpenProcess(0x0100 | 0x1000, 0, pid);
        if !h.is_null() {
            SetProcessWorkingSetSize(h, usize::MAX, usize::MAX);
            CloseHandle(h);
        }
    }
}

fn collect_process_tree(root_pid: u32) -> Vec<u32> {
    let mut tree = vec![root_pid];
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x00000002, 0);
        if snap == (-1isize as *mut c_void) || snap.is_null() {
            return tree;
        }
        let mut pairs = Vec::with_capacity(8);
        let mut entry: ProcessEntry32W = mem::zeroed();
        entry.dw_size = mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                pairs.push((entry.th32_process_id, entry.th32_parent_process_id));
                if Process32NextW(snap, &mut entry) == 0 { break; }
            }
        }
        CloseHandle(snap);
        let mut idx = 0;
        while idx < tree.len() {
            let p = tree[idx];
            for &(cid, ppid) in &pairs {
                if ppid == p && !tree.contains(&cid) { tree.push(cid); }
            }
            idx += 1;
        }
    }
    tree
}

fn trim_process_tree(root_pid: u32) {
    for pid in collect_process_tree(root_pid) { trim_pid(pid); }
    unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); }
}

fn user_idle_info() -> (u32, u32) {
    unsafe {
        let mut lii = LastInputInfo { cb_size: mem::size_of::<LastInputInfo>() as u32, dw_time: 0 };
        if GetLastInputInfo(&mut lii) != 0 && lii.dw_time != 0 {
            (GetTickCount().wrapping_sub(lii.dw_time), lii.dw_time)
        } else {
            (10_000, 0)
        }
    }
}

fn should_trim_idle(idle_ms: u32, input_tick: u32, last_tick: u32, since_last_trim_secs: u64) -> bool {
    if idle_ms < 8000 {
        return false;
    }
    // Wait until loading settles, trim once per idle episode (20s cooldown), or gently every 28s.
    (input_tick != last_tick && since_last_trim_secs >= 20)
        || (idle_ms >= 25_000 && since_last_trim_secs >= 28)
}

fn sleep_interruptible(running: &AtomicBool, total_ms: u64) {
    let mut rem = total_ms;
    while rem > 0 && running.load(Ordering::Relaxed) {
        let step = rem.min(200);
        thread::sleep(Duration::from_millis(step));
        rem -= step;
    }
}

fn is_zen_running() -> bool {
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x00000002, 0);
        if snap == (-1isize as *mut c_void) || snap.is_null() {
            return false;
        }
        let mut entry: ProcessEntry32W = mem::zeroed();
        entry.dw_size = mem::size_of::<ProcessEntry32W>() as u32;
        let mut found = false;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry.sz_exe_file.iter().position(|&c| c == 0).unwrap_or(260);
                if String::from_utf16_lossy(&entry.sz_exe_file[..len]).eq_ignore_ascii_case("zen.exe") {
                    found = true;
                    break;
                }
                if Process32NextW(snap, &mut entry) == 0 { break; }
            }
        }
        CloseHandle(snap);
        found
    }
}

fn build_zen_args(profile_dir: &Path, extra: &[String], secondary: bool) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = Vec::with_capacity(extra.len() * 2 + 4);
    if !secondary {
        args.push("-wait-for-browser".into());
    }
    args.push("-profile".into());
    args.push(profile_dir.as_os_str().to_os_string());
    if !secondary {
        args.push("--allow-downgrade".into());
    }
    let mut expect_val = false;
    for raw in extra {
        if expect_val || raw.starts_with('-') {
            expect_val = matches!(raw.as_str(), "-url" | "-new-tab" | "-new-window" | "-P" | "-profile");
            args.push(raw.into());
        } else {
            args.push(if secondary { "-new-tab" } else { "-url" }.into());
            args.push(raw.into());
        }
    }
    args
}

fn main() {
    let exe = env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let app_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let profile_dir = app_dir.join("profile");
    let user_args: Vec<String> = env::args().skip(1).collect();
    let zen_exe = app_dir.join("zen.exe");

    if is_zen_running() {
        let _ = Command::new(&zen_exe)
            .args(build_zen_args(&profile_dir, &user_args, true))
            .env("MOZ_CRASHREPORTER_DISABLE", "1")
            .env("MOZ_CRASHREPORTER", "0")
            .spawn();
        return;
    }

    clean_lock(&profile_dir);
    let mut cmd = Command::new(&zen_exe);
    cmd.args(build_zen_args(&profile_dir, &user_args, false))
        .env("MOZ_CRASHREPORTER_DISABLE", "1")
        .env("MOZ_CRASHREPORTER", "0");

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(err) => {
            let msg: Vec<u16> = format!(
                "Failed to launch Form core engine (OS error {:?}).\n\nFor Windows 7 SP1 x64, please use the Win7 launcher (launcher-win7) with Firefox 115 ESR or a Win10 API compatibility layer.\0",
                err.raw_os_error().unwrap_or(0)
            ).encode_utf16().collect();
            let cap: Vec<u16> = "Form\0".encode_utf16().collect();
            unsafe { MessageBoxW(std::ptr::null_mut(), msg.as_ptr(), cap.as_ptr(), 0x10); }
            return;
        }
    };
    let child_pid = child.id();
    let running = Arc::new(AtomicBool::new(true));
    let guard_running = Arc::clone(&running);
    let icon_path = app_dir.join("form_browser.ico");

    let guard = thread::spawn(move || {
        let icon_wide: Vec<u16> = icon_path.to_string_lossy().encode_utf16().chain(std::iter::once(0)).collect();
        let (icon_big, icon_small) = unsafe {
            (
                LoadImageW(std::ptr::null_mut(), icon_wide.as_ptr(), 1, 32, 32, 0x0010) as usize,
                LoadImageW(std::ptr::null_mut(), icon_wide.as_ptr(), 1, 16, 16, 0x0010) as usize,
            )
        };
        let mut branding = WindowBranding { pids: collect_process_tree(child_pid), icon_big, icon_small, hwnd: 0 };
        thread::sleep(Duration::from_millis(20));
        for n in 0..350 {
            if n % 6 == 0 { branding.pids = collect_process_tree(child_pid); }
            unsafe { EnumWindows(brand_window_callback, &mut branding as *mut WindowBranding as isize); }
            if branding.hwnd != 0 || !guard_running.load(Ordering::Relaxed) { break; }
            thread::sleep(Duration::from_millis(8));
        }

        let mut trimmed_minimized = false;
        let mut settle_stage = 0u8;
        let launch_done_at = Instant::now();
        let mut last_idle_trim = Instant::now();
        let mut last_trimmed_input_tick = 0u32;
        while guard_running.load(Ordering::Relaxed) {
            sleep_interruptible(&guard_running, if settle_stage < 2 { 500 } else { 3000 });
            if !guard_running.load(Ordering::Relaxed) { break; }

            let hwnd = branding.hwnd as *mut c_void;
            sanitize_window_title(hwnd);
            let minimized = !hwnd.is_null() && unsafe { IsIconic(hwnd) != 0 };
            if minimized && (!trimmed_minimized || last_idle_trim.elapsed().as_secs() >= 45) {
                if !trimmed_minimized {
                    thread::sleep(Duration::from_secs(2));
                }
                if guard_running.load(Ordering::Relaxed) && unsafe { IsIconic(hwnd) != 0 } {
                    trim_process_tree(child_pid);
                    trimmed_minimized = true;
                    last_idle_trim = Instant::now();
                }
            } else if !minimized {
                trimmed_minimized = false;
                let elapsed = launch_done_at.elapsed().as_millis();
                if settle_stage == 0 && elapsed >= 6000 {
                    trim_process_tree(child_pid);
                    settle_stage = 1;
                    last_idle_trim = Instant::now();
                } else if settle_stage == 1 && elapsed >= 15000 {
                    trim_process_tree(child_pid);
                    settle_stage = 2;
                    last_idle_trim = Instant::now();
                } else if settle_stage >= 2 {
                    let (idle_ms, input_tick) = user_idle_info();
                    if should_trim_idle(idle_ms, input_tick, last_trimmed_input_tick, last_idle_trim.elapsed().as_secs()) {
                        trim_process_tree(child_pid);
                        last_idle_trim = Instant::now();
                        last_trimmed_input_tick = input_tick;
                    }
                }
            }
        }
        unsafe {
            if icon_big != 0 { DestroyIcon(icon_big as *mut c_void); }
            if icon_small != 0 { DestroyIcon(icon_small as *mut c_void); }
        }
    });

    let _ = child.wait();
    running.store(false, Ordering::Relaxed);
    let _ = guard.join();
    clean_lock(&profile_dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lock_cleaner() {
        let temp = env::temp_dir().join(format!("form-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let lock = temp.join("parent.lock");
        let _ = fs::write(&lock, b"test");
        assert!(lock.exists());
        clean_lock(&temp);
        assert!(!lock.exists());
        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn test_process_tree_includes_root() {
        let pid = std::process::id();
        assert!(collect_process_tree(pid).contains(&pid));
    }

    #[test]
    fn test_idle_trim_policy() {
        assert!(!should_trim_idle(3000, 100, 50, 25));
        assert!(!should_trim_idle(8500, 100, 50, 10));
        assert!(should_trim_idle(8500, 100, 50, 20));
        assert!(!should_trim_idle(12_000, 100, 100, 22));
        assert!(should_trim_idle(30_000, 100, 100, 28));
    }

    #[test]
    fn test_build_zen_args_routes_urls() {
        let prof = Path::new("profile");
        let cold = build_zen_args(prof, &["https://cn.bing.com".into()], false);
        assert!(cold.iter().any(|a| a == "-wait-for-browser"));
        assert!(cold.windows(2).any(|w| w[0] == "-url" && w[1] == "https://cn.bing.com"));

        let hot = build_zen_args(prof, &["https://www.baidu.com".into()], true);
        assert!(!hot.iter().any(|a| a == "-wait-for-browser"));
        assert!(!hot.iter().any(|a| a == "--allow-downgrade"));
        assert!(hot.windows(2).any(|w| w[0] == "-new-tab" && w[1] == "https://www.baidu.com"));
    }
}
