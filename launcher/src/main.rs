#![windows_subsystem = "windows"]
use std::{env, ffi::{c_void, OsString}, fs, mem, path::{Path, PathBuf}, process::Command, sync::{Arc, atomic::{AtomicBool, Ordering}}, thread, time::{Duration, Instant}};
#[repr(C)] struct ProcessEntry32W { dw_size: u32, cnt_usage: u32, th32_process_id: u32, th32_default_heap_id: usize, th32_module_id: u32, cnt_threads: u32, th32_parent_process_id: u32, pc_pri_class_base: i32, dw_flags: u32, sz_exe_file: [u16; 260] }
#[repr(C)] struct LastInputInfo { cb_size: u32, dw_time: u32 }
#[repr(C)] #[derive(Default, Copy, Clone)] struct FileTime { dw_low_date_time: u32, dw_high_date_time: u32 }
#[repr(C)] #[derive(Default)] struct ProcessMemoryCountersEx { cb: u32, page_fault_count: u32, peak_ws: usize, ws: usize, quota_pp: usize, pp: usize, quota_npp: usize, npp: usize, pf: usize, peak_pf: usize, private_usage: usize }
#[link(name = "kernel32")] unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void; fn OpenProcess(a: u32, i: i32, p: u32) -> *mut c_void; fn CloseHandle(h: *mut c_void) -> i32;
    fn SetProcessWorkingSetSize(h: *mut c_void, lo: usize, hi: usize) -> i32; fn SetProcessWorkingSetSizeEx(h: *mut c_void, lo: usize, hi: usize, f: u32) -> i32;
    fn GetProcessTimes(h: *mut c_void, c: *mut FileTime, e: *mut FileTime, k: *mut FileTime, u: *mut FileTime) -> i32; fn GetTickCount() -> u32;
    fn CreateToolhelp32Snapshot(f: u32, p: u32) -> *mut c_void; fn Process32FirstW(s: *mut c_void, e: *mut ProcessEntry32W) -> i32; fn Process32NextW(s: *mut c_void, e: *mut ProcessEntry32W) -> i32;
}
#[link(name = "psapi")] unsafe extern "system" { fn GetProcessMemoryInfo(h: *mut c_void, p: *mut ProcessMemoryCountersEx, cb: u32) -> i32; }
#[link(name = "user32")] unsafe extern "system" {
    fn EnumWindows(cb: unsafe extern "system" fn(*mut c_void, isize) -> i32, lp: isize) -> i32; fn GetWindowThreadProcessId(hw: *mut c_void, p: *mut u32) -> u32;
    fn GetClassNameW(hw: *mut c_void, c: *mut u16, m: i32) -> i32; fn GetWindowTextW(hw: *mut c_void, s: *mut u16, m: i32) -> i32; fn SetWindowTextW(hw: *mut c_void, s: *const u16) -> i32;
    fn LoadImageW(i: *mut c_void, n: *const u16, t: u32, x: i32, y: i32, f: u32) -> *mut c_void; fn DestroyIcon(h: *mut c_void) -> i32;
    fn SendMessageTimeoutW(hw: *mut c_void, m: u32, w: usize, l: isize, f: u32, to: u32, r: *mut usize) -> isize;
    fn IsIconic(hw: *mut c_void) -> i32; fn GetLastInputInfo(l: *mut LastInputInfo) -> i32; fn MessageBoxW(hw: *mut c_void, t: *const u16, c: *const u16, u: u32) -> i32;
}
const MB: usize = 1024 * 1024;
const BRANDS: [&str; 7] = ["Mozilla Firefox", "Nightly", "微软浏览器", "浏览器", "Microsoft", "AetherBrowser", "Zen Browser"];
struct BrandState { pids: Vec<u32>, big: usize, small: usize, hwnd: usize }
#[derive(Copy, Clone)] enum WsOp { Trim, Cap, Uncap }
fn sanitize_title(hwnd: *mut c_void) {
    if hwnd.is_null() { return; }
    let mut b = [0u16; 256]; let n = unsafe { GetWindowTextW(hwnd, b.as_mut_ptr(), 256) };
    let s = if n > 0 { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() };
    let out = if s.is_empty() || BRANDS.contains(&s.as_str()) { "Form".into() }
        else if BRANDS.iter().any(|k| s.contains(k)) { BRANDS.iter().fold(s, |a, k| a.replace(k, "Form")) } else { return; };
    let w: Vec<u16> = out.encode_utf16().chain([0]).collect(); unsafe { SetWindowTextW(hwnd, w.as_ptr()); }
}
unsafe extern "system" fn brand_cb(hwnd: *mut c_void, lp: isize) -> i32 {
    unsafe {
        let st = &mut *(lp as *mut BrandState); let mut pid = 0u32; GetWindowThreadProcessId(hwnd, &mut pid);
        if st.pids.contains(&pid) {
            let mut cls = [0u16; 32]; let n = GetClassNameW(hwnd, cls.as_mut_ptr(), 32) as usize;
            if n == 18 && b"MozillaWindowClass".iter().enumerate().all(|(i, &b)| cls[i] == b as u16) {
                sanitize_title(hwnd);
                if st.hwnd == 0 { let mut d = 0; for (k, h) in [(1, st.big), (0, st.small)] { if h != 0 { SendMessageTimeoutW(hwnd, 0x80, k, h as isize, 2, 50, &mut d); } } st.hwnd = hwnd as usize; }
            }
        }
        1
    }
}
fn clean_lock(dir: &Path) { let _ = fs::remove_file(dir.join("parent.lock")); }
fn working_set_budget(p: usize) -> (usize, usize) {
    if p >= 260 * MB { (64 * MB, 208 * MB) } else if p >= 150 * MB { (36 * MB, 120 * MB) } else if p >= 50 * MB { (16 * MB, 52 * MB) } else if p >= 20 * MB { (4 * MB, 12 * MB) } else { (MB, 4 * MB) }
}
fn proc_priv(h: *mut c_void) -> Option<usize> {
    let mut pmc = ProcessMemoryCountersEx { cb: mem::size_of::<ProcessMemoryCountersEx>() as u32, ..Default::default() };
    unsafe { (GetProcessMemoryInfo(h, &mut pmc, pmc.cb) != 0).then_some(pmc.private_usage) }
}
fn snap_procs<F: FnMut(&ProcessEntry32W)>(mut f: F) {
    unsafe {
        let s = CreateToolhelp32Snapshot(2, 0); if s.is_null() || s == (-1isize as *mut c_void) { return; }
        let mut e: ProcessEntry32W = mem::zeroed(); e.dw_size = mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(s, &mut e) != 0 { loop { f(&e); if Process32NextW(s, &mut e) == 0 { break; } } }
        CloseHandle(s);
    }
}
fn collect_process_tree(root: u32) -> Vec<u32> {
    let mut pairs = Vec::with_capacity(8); snap_procs(|e| pairs.push((e.th32_process_id, e.th32_parent_process_id)));
    let mut tree = vec![root]; let mut i = 0;
    while i < tree.len() { let p = tree[i]; for &(c, pp) in &pairs { if pp == p && !tree.contains(&c) { tree.push(c); } } i += 1; }
    tree
}
fn is_zen_running() -> bool {
    let mut ok = false;
    snap_procs(|e| if !ok { let n = e.sz_exe_file.iter().position(|&c| c == 0).unwrap_or(260); ok = String::from_utf16_lossy(&e.sz_exe_file[..n]).eq_ignore_ascii_case("zen.exe"); });
    ok
}
fn tree_cpu_ms(pids: &[u32]) -> u64 {
    let u = |ft: FileTime| ((ft.dw_high_date_time as u64) << 32) | ft.dw_low_date_time as u64;
    pids.iter().map(|&p| unsafe {
        let h = OpenProcess(0x1000, 0, p); if h.is_null() { return 0; }
        let (mut c, mut e, mut k, mut us) = Default::default();
        let ms = if GetProcessTimes(h, &mut c, &mut e, &mut k, &mut us) != 0 { u(k) + u(us) } else { 0 };
        CloseHandle(h); ms
    }).sum::<u64>() / 10_000
}
fn apply_tree(root: u32, op: WsOp) {
    let set = |h: *mut c_void, lo: usize, hi: usize| unsafe { match op { WsOp::Trim => SetProcessWorkingSetSize(h, usize::MAX, usize::MAX), WsOp::Cap => SetProcessWorkingSetSizeEx(h, lo, hi, 4), WsOp::Uncap => SetProcessWorkingSetSizeEx(h, lo, hi, 8) } };
    for pid in collect_process_tree(root) {
        let h = unsafe { OpenProcess(0x1100, 0, pid) };
        if !h.is_null() { let (lo, hi) = match op { WsOp::Cap => working_set_budget(proc_priv(h).unwrap_or(60 * MB)), WsOp::Uncap => (4 * MB, 512 * MB), WsOp::Trim => (0, 0) }; set(h, lo, hi); unsafe { CloseHandle(h); } }
    }
    let (lo, hi) = match op { WsOp::Cap => (MB, 4 * MB), _ => (MB, 32 * MB) };
    set(unsafe { GetCurrentProcess() }, lo, hi);
}
fn user_idle_ms() -> u32 {
    let mut l = LastInputInfo { cb_size: mem::size_of::<LastInputInfo>() as u32, dw_time: 0 };
    unsafe { if GetLastInputInfo(&mut l) != 0 && l.dw_time != 0 { GetTickCount().wrapping_sub(l.dw_time) } else { 10_000 } }
}
fn build_zen_args(prof: &Path, extra: &[String], sec: bool) -> Vec<OsString> {
    let mut args = Vec::with_capacity(extra.len() * 2 + 4);
    if !sec { args.push("-wait-for-browser".into()); }
    args.extend(["-profile".into(), prof.as_os_str().to_os_string()]);
    if !sec { args.push("--allow-downgrade".into()); }
    let mut fv = false;
    for a in extra { if fv || a.starts_with('-') { fv = matches!(a.as_str(), "-url" | "-new-tab" | "-new-window" | "-P" | "-profile"); } else { args.push(if sec { "-new-tab" } else { "-url" }.into()); } args.push(a.into()); }
    args
}
fn sleep_if(run: &AtomicBool, mut ms: u64) { while ms > 0 && run.load(Ordering::Relaxed) { let s = ms.min(200); thread::sleep(Duration::from_millis(s)); ms -= s; } }
fn main() {
    let exe = env::current_exe().unwrap_or_else(|_| PathBuf::from(".")); let dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let (prof, zen, extra) = (dir.join("profile"), dir.join("zen.exe"), env::args().skip(1).collect::<Vec<_>>());
    let spawn = |sec| Command::new(&zen).args(build_zen_args(&prof, &extra, sec)).env("MOZ_CRASHREPORTER_DISABLE", "1").env("MOZ_CRASHREPORTER", "0").spawn();
    if is_zen_running() { let _ = spawn(true); return; }
    clean_lock(&prof);
    let mut child = match spawn(false) { Ok(c) => c, Err(e) => {
        let m: Vec<u16> = format!("Failed to launch Form engine ({}). Use launcher-win7 for Win7 SP1.\0", e.raw_os_error().unwrap_or(0)).encode_utf16().collect();
        let c: Vec<u16> = "Form\0".encode_utf16().collect(); unsafe { MessageBoxW(std::ptr::null_mut(), m.as_ptr(), c.as_ptr(), 0x10); } return;
    } };
    let (cpid, run) = (child.id(), Arc::new(AtomicBool::new(true))); let grun = Arc::clone(&run);
    let ico: Vec<u16> = dir.join("form_browser.ico").to_string_lossy().encode_utf16().chain([0]).collect();
    let guard = thread::spawn(move || {
        let (big, small) = unsafe { (LoadImageW(std::ptr::null_mut(), ico.as_ptr(), 1, 32, 32, 0x10) as usize, LoadImageW(std::ptr::null_mut(), ico.as_ptr(), 1, 16, 16, 0x10) as usize) };
        let mut st = BrandState { pids: collect_process_tree(cpid), big, small, hwnd: 0 }; thread::sleep(Duration::from_millis(20));
        for n in 0..350 { if n % 6 == 0 { st.pids = collect_process_tree(cpid); } unsafe { EnumWindows(brand_cb, &mut st as *mut _ as isize); } if st.hwnd != 0 || !grun.load(Ordering::Relaxed) { break; } thread::sleep(Duration::from_millis(8)); }
        let (mut min_t, mut cap, mut streak, boot, mut cap_at, mut cpu_at) = (false, false, 0u8, Instant::now(), Instant::now(), Instant::now());
        let init = collect_process_tree(cpid); let (mut prev_n, mut prev_cpu) = (init.len(), tree_cpu_ms(&init));
        while grun.load(Ordering::Relaxed) {
            sleep_if(&grun, if cap { 1000 } else { 1500 }); if !grun.load(Ordering::Relaxed) { break; }
            let hwnd = st.hwnd as *mut c_void; sanitize_title(hwnd);
            if !hwnd.is_null() && unsafe { IsIconic(hwnd) != 0 } {
                if !min_t || cap_at.elapsed().as_secs() >= 45 {
                    if !min_t { sleep_if(&grun, 2000); }
                    if grun.load(Ordering::Relaxed) && unsafe { IsIconic(hwnd) != 0 } { apply_tree(cpid, WsOp::Trim); min_t = true; cap = false; cap_at = Instant::now(); }
                }
            } else {
                min_t = false; let pids = collect_process_tree(cpid); let cpu = tree_cpu_ms(&pids);
                let rate = cpu.saturating_sub(prev_cpu) * 1000 / (cpu_at.elapsed().as_millis() as u64).max(1);
                let idle = user_idle_ms();
                let busy = (pids.len() > prev_n && (!cap || rate >= 600)) || rate >= if cap { 2400 } else { 250 } || (idle < 4500 && rate >= 250);
                (prev_n, prev_cpu, cpu_at) = (pids.len(), cpu, Instant::now());
                streak = if busy || idle < 5500 { 0 } else { streak.saturating_add(1) };
                if cap && (idle < 2500 || busy) { apply_tree(cpid, WsOp::Uncap); cap = false; }
                else if streak >= 3 && boot.elapsed().as_millis() >= 7000 && (!cap || cap_at.elapsed().as_secs() >= 45) { apply_tree(cpid, WsOp::Cap); cap = true; cap_at = Instant::now(); }
            }
        }
        unsafe { if big != 0 { DestroyIcon(big as _); } if small != 0 { DestroyIcon(small as _); } }
    });
    let _ = child.wait(); run.store(false, Ordering::Relaxed); let _ = guard.join(); clean_lock(&prof);
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn test_lock_cleaner() { let t = env::temp_dir().join(format!("f-{}", std::process::id())); let _ = fs::create_dir_all(&t); let l = t.join("parent.lock"); let _ = fs::write(&l, b"x"); clean_lock(&t); assert!(!l.exists()); let _ = fs::remove_dir_all(&t); }
    #[test] fn test_process_tree_includes_root() { let p = std::process::id(); assert!(collect_process_tree(p).contains(&p)); }
    #[test] fn test_working_set_budget_tiers() { assert_eq!(working_set_budget(320*MB), (64*MB,208*MB)); assert_eq!(working_set_budget(220*MB), (36*MB,120*MB)); assert_eq!(working_set_budget(80*MB), (16*MB,52*MB)); assert_eq!(working_set_budget(28*MB), (4*MB,12*MB)); assert_eq!(working_set_budget(7*MB), (MB,4*MB)); assert!(proc_priv(unsafe { GetCurrentProcess() }).unwrap_or(0) > 0); }
    #[test] fn test_build_zen_args_routes_urls() { let p = Path::new("profile"); let c = build_zen_args(p, &["https://cn.bing.com".into()], false); assert!(c.iter().any(|a| a == "-wait-for-browser") && c.windows(2).any(|w| w[0] == "-url" && w[1] == "https://cn.bing.com")); let h = build_zen_args(p, &["https://www.baidu.com".into()], true); assert!(!h.iter().any(|a| a == "-wait-for-browser" || a == "--allow-downgrade") && h.windows(2).any(|w| w[0] == "-new-tab" && w[1] == "https://www.baidu.com")); }
}
