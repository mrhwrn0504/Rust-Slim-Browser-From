#![windows_subsystem = "windows"]
use std::{env, ffi::{c_void, OsString}, fs, mem, path::{Path, PathBuf}, process::Command, sync::{Arc, OnceLock, atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering}}, thread, time::{Duration, Instant}};
#[repr(C)] struct ProcessEntry32W { dw_size: u32, cnt_usage: u32, th32_process_id: u32, th32_default_heap_id: usize, th32_module_id: u32, cnt_threads: u32, th32_parent_process_id: u32, pc_pri_class_base: i32, dw_flags: u32, sz_exe_file: [u16; 260] }
#[repr(C)] struct LastInputInfo { cb_size: u32, dw_time: u32 }
#[repr(C)] #[derive(Default, Copy, Clone)] struct FileTime { dw_low_date_time: u32, dw_high_date_time: u32 }
#[repr(C)] #[derive(Default)] struct ProcessMemoryCountersEx { cb: u32, page_fault_count: u32, peak_ws: usize, ws: usize, quota_pp: usize, pp: usize, quota_npp: usize, npp: usize, pf: usize, peak_pf: usize, private_usage: usize }
#[repr(C)] struct Point { x: i32, y: i32 }
#[repr(C)] struct Msg { hwnd: *mut c_void, message: u32, w_param: usize, l_param: isize, time: u32, pt: Point, l_private: u32 }
#[repr(C)] struct WndClassExW { cb_size: u32, style: u32, wnd_proc: unsafe extern "system" fn(*mut c_void, u32, usize, isize) -> isize, cls_extra: i32, wnd_extra: i32, inst: *mut c_void, ico: *mut c_void, cur: *mut c_void, bg: *mut c_void, menu: *const u16, cls: *const u16, ico_sm: *mut c_void }
#[repr(C)] struct NotifyIconDataW { cb_size: u32, hwnd: *mut c_void, u_id: u32, u_flags: u32, u_cb: u32, h_icon: *mut c_void, sz_tip: [u16; 128], dw_state: u32, dw_state_mask: u32, sz_info: [u16; 256], u_ver: u32, sz_title: [u16; 64], dw_info_flags: u32, guid: [u8; 16], h_balloon: *mut c_void }
#[link(name = "kernel32")] unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void; fn GetProcessHeap() -> *mut c_void; fn HeapCompact(h: *mut c_void, fl: u32) -> usize; fn GetModuleHandleW(n: *const u16) -> *mut c_void; fn OpenProcess(a: u32, i: i32, p: u32) -> *mut c_void; fn CloseHandle(h: *mut c_void) -> i32;
    fn SetProcessWorkingSetSize(h: *mut c_void, lo: usize, hi: usize) -> i32; fn SetProcessWorkingSetSizeEx(h: *mut c_void, lo: usize, hi: usize, f: u32) -> i32; fn SetProcessInformation(h: *mut c_void, cls: u32, info: *const c_void, sz: u32) -> i32;
    fn GetProcessTimes(h: *mut c_void, c: *mut FileTime, e: *mut FileTime, k: *mut FileTime, u: *mut FileTime) -> i32; fn GetTickCount() -> u32;
    fn CreateToolhelp32Snapshot(f: u32, p: u32) -> *mut c_void; fn Process32FirstW(s: *mut c_void, e: *mut ProcessEntry32W) -> i32; fn Process32NextW(s: *mut c_void, e: *mut ProcessEntry32W) -> i32; fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32;
}
#[link(name = "psapi")] unsafe extern "system" { fn GetProcessMemoryInfo(h: *mut c_void, p: *mut ProcessMemoryCountersEx, cb: u32) -> i32; }
#[link(name = "shell32")] unsafe extern "system" { fn Shell_NotifyIconW(msg: u32, d: *mut NotifyIconDataW) -> i32; }
#[link(name = "user32")] unsafe extern "system" {
    fn EnumWindows(cb: unsafe extern "system" fn(*mut c_void, isize) -> i32, lp: isize) -> i32; fn GetWindowThreadProcessId(hw: *mut c_void, p: *mut u32) -> u32;
    fn GetClassNameW(hw: *mut c_void, c: *mut u16, m: i32) -> i32; fn GetWindowTextW(hw: *mut c_void, s: *mut u16, m: i32) -> i32; fn SetWindowTextW(hw: *mut c_void, s: *const u16) -> i32;
    fn LoadImageW(i: *mut c_void, n: *const u16, t: u32, x: i32, y: i32, f: u32) -> *mut c_void; fn DestroyIcon(h: *mut c_void) -> i32;
    fn SendMessageTimeoutW(hw: *mut c_void, m: u32, w: usize, l: isize, f: u32, to: u32, r: *mut usize) -> isize; fn PostMessageW(hw: *mut c_void, m: u32, w: usize, l: isize) -> i32;
    fn IsIconic(hw: *mut c_void) -> i32; fn IsWindowVisible(hw: *mut c_void) -> i32; fn ShowWindow(hw: *mut c_void, cmd: i32) -> i32;
    fn SetForegroundWindow(hw: *mut c_void) -> i32; fn AllowSetForegroundWindow(pid: u32) -> i32; fn FindWindowW(cls: *const u16, name: *const u16) -> *mut c_void;
    fn GetLastInputInfo(l: *mut LastInputInfo) -> i32; fn MessageBoxW(hw: *mut c_void, t: *const u16, c: *const u16, u: u32) -> i32;
    fn RegisterClassExW(wc: *const WndClassExW) -> u16; fn CreateWindowExW(ex: u32, c: *const u16, t: *const u16, st: u32, x: i32, y: i32, w: i32, h: i32, p: *mut c_void, m: *mut c_void, i: *mut c_void, lp: *mut c_void) -> *mut c_void;
    fn DefWindowProcW(hw: *mut c_void, m: u32, w: usize, l: isize) -> isize; fn DestroyWindow(hw: *mut c_void) -> i32; fn PostQuitMessage(c: i32);
    fn GetMessageW(m: *mut Msg, hw: *mut c_void, lo: u32, hi: u32) -> i32; fn TranslateMessage(m: *const Msg) -> i32; fn DispatchMessageW(m: *const Msg) -> isize;
    fn CreatePopupMenu() -> *mut c_void; fn AppendMenuW(m: *mut c_void, f: u32, id: usize, s: *const u16) -> i32; fn DestroyMenu(m: *mut c_void) -> i32;
    fn TrackPopupMenu(m: *mut c_void, f: u32, x: i32, y: i32, r: i32, hw: *mut c_void, rc: *const c_void) -> i32; fn GetCursorPos(p: *mut Point) -> i32;
}
const MB: usize = 1024 * 1024;
const BRANDS: [&str; 7] = ["Mozilla Firefox", "Nightly", "微软浏览器", "浏览器", "Microsoft", "AetherBrowser", "Zen Browser"];
static ZEN_HWND: AtomicUsize = AtomicUsize::new(0); static ZEN_PID: AtomicU32 = AtomicU32::new(0);
static TRAY_HWND: AtomicUsize = AtomicUsize::new(0); static TRAY_ICO: AtomicUsize = AtomicUsize::new(0);
static IN_TRAY: AtomicBool = AtomicBool::new(false); static AUTO_CAP: AtomicBool = AtomicBool::new(false); static PROF_DIR: OnceLock<PathBuf> = OnceLock::new();
struct BrandState { pids: Vec<u32>, big: usize, small: usize, hwnd: usize }
#[derive(Copy, Clone, PartialEq)] enum WsOp { Trim, Cap, Uncap, Tray }
fn to_w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn tray_budget(p: usize) -> (usize, usize) { if p >= 100 * MB { (MB, 4 * MB) } else { (MB, 2 * MB) } }
fn working_set_budget(p: usize) -> (usize, usize) { if p >= 260 * MB { (64 * MB, 208 * MB) } else if p >= 150 * MB { (36 * MB, 120 * MB) } else if p >= 50 * MB { (16 * MB, 52 * MB) } else if p >= 20 * MB { (4 * MB, 12 * MB) } else { (MB, 4 * MB) } }
fn clean_lock(dir: &Path) { let _ = fs::remove_file(dir.join("parent.lock")); }
fn proc_priv(h: *mut c_void) -> Option<usize> { let mut pmc = ProcessMemoryCountersEx { cb: mem::size_of::<ProcessMemoryCountersEx>() as u32, ..Default::default() }; unsafe { (GetProcessMemoryInfo(h, &mut pmc, pmc.cb) != 0).then_some(pmc.private_usage) } }
fn snap_procs<F: FnMut(&ProcessEntry32W)>(mut f: F) { unsafe { let s = CreateToolhelp32Snapshot(2, 0); if s.is_null() || s == (-1isize as *mut c_void) { return; } let mut e: ProcessEntry32W = mem::zeroed(); e.dw_size = mem::size_of::<ProcessEntry32W>() as u32; if Process32FirstW(s, &mut e) != 0 { loop { f(&e); if Process32NextW(s, &mut e) == 0 { break; } } } CloseHandle(s); } }
fn collect_process_tree(root: u32) -> Vec<u32> { let mut pairs = Vec::with_capacity(8); snap_procs(|e| pairs.push((e.th32_process_id, e.th32_parent_process_id))); let (mut tree, mut i) = (vec![root], 0); while i < tree.len() { let p = tree[i]; for &(c, pp) in &pairs { if pp == p && !tree.contains(&c) { tree.push(c); } } i += 1; } tree }
fn find_zen(ppid: Option<u32>) -> Option<u32> { let mut pid = None; snap_procs(|e| if pid.is_none() && ppid.map_or(true, |p| e.th32_parent_process_id == p) { let n = e.sz_exe_file.iter().position(|&c| c == 0).unwrap_or(260); if String::from_utf16_lossy(&e.sz_exe_file[..n]).eq_ignore_ascii_case("zen.exe") { pid = Some(e.th32_process_id); } }); pid }
fn tree_cpu_ms(pids: &[u32]) -> u64 { let u = |ft: FileTime| ((ft.dw_high_date_time as u64) << 32) | ft.dw_low_date_time as u64; pids.iter().map(|&p| unsafe { let h = OpenProcess(0x1000, 0, p); if h.is_null() { return 0; } let (mut c, mut e, mut k, mut us) = Default::default(); let ms = if GetProcessTimes(h, &mut c, &mut e, &mut k, &mut us) != 0 { u(k) + u(us) } else { 0 }; CloseHandle(h); ms }).sum::<u64>() / 10_000 }
fn apply_tree(root: u32, op: WsOp) {
    let prio: u32 = if op == WsOp::Uncap { 5 } else { 1 };
    let set = |h: *mut c_void, lo: usize, hi: usize| unsafe { SetProcessInformation(h, 0, &prio as *const u32 as _, 4); match op { WsOp::Trim => SetProcessWorkingSetSize(h, usize::MAX, usize::MAX), WsOp::Cap => SetProcessWorkingSetSizeEx(h, lo, hi, 4), WsOp::Tray => { SetProcessWorkingSetSize(h, usize::MAX, usize::MAX); SetProcessWorkingSetSizeEx(h, lo, hi, 4) }, WsOp::Uncap => SetProcessWorkingSetSizeEx(h, lo, hi, 8) } };
    for pid in collect_process_tree(root) { let h = unsafe { OpenProcess(0x1300, 0, pid) }; if !h.is_null() { let (lo, hi) = match op { WsOp::Cap => working_set_budget(proc_priv(h).unwrap_or(60 * MB)), WsOp::Tray => tray_budget(proc_priv(h).unwrap_or(60 * MB)), WsOp::Uncap => (4 * MB, 512 * MB), WsOp::Trim => (0, 0) }; set(h, lo, hi); unsafe { CloseHandle(h); } } }
    let (lo, hi) = match op { WsOp::Cap | WsOp::Tray => (MB, 2 * MB), _ => (MB, 32 * MB) }; unsafe { HeapCompact(GetProcessHeap(), 0); } set(unsafe { GetCurrentProcess() }, lo, hi);
}
fn restore_from_tray() { IN_TRAY.store(false, Ordering::Release); let cpid = ZEN_PID.load(Ordering::Relaxed); if cpid != 0 { apply_tree(cpid, WsOp::Uncap); } let hw = ZEN_HWND.load(Ordering::Acquire) as *mut c_void; if !hw.is_null() { unsafe { AllowSetForegroundWindow(u32::MAX); ShowWindow(hw, 9); ShowWindow(hw, 5); SetForegroundWindow(hw); } } }
fn sanitize_title(hwnd: *mut c_void) -> Option<bool> {
    if hwnd.is_null() { return None; }
    let mut b = [0u16; 256]; let n = unsafe { GetWindowTextW(hwnd, b.as_mut_ptr(), 256) }; let s = if n > 0 { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() };
    if s.contains("FORM_TRAY_HIDE") { unsafe { SetWindowTextW(hwnd, to_w("Form").as_ptr()); ShowWindow(hwnd, 0); } return Some(true); }
    if s.contains("FORM_TRAY_SHOW") { unsafe { SetWindowTextW(hwnd, to_w("Form").as_ptr()); } return Some(false); }
    let out = if s.is_empty() || BRANDS.contains(&s.as_str()) { "Form".into() } else if BRANDS.iter().any(|k| s.contains(k)) { BRANDS.iter().fold(s, |a, k| a.replace(k, "Form")) } else { return None; };
    unsafe { SetWindowTextW(hwnd, to_w(&out).as_ptr()); } None
}
unsafe extern "system" fn brand_cb(hwnd: *mut c_void, lp: isize) -> i32 {
    unsafe { let st = &mut *(lp as *mut BrandState); let mut pid = 0u32; GetWindowThreadProcessId(hwnd, &mut pid); if st.pids.contains(&pid) { let mut cls = [0u16; 32]; let n = GetClassNameW(hwnd, cls.as_mut_ptr(), 32) as usize; if n == 18 && b"MozillaWindowClass".iter().enumerate().all(|(i, &b)| cls[i] == b as u16) { sanitize_title(hwnd); if st.hwnd == 0 && IsWindowVisible(hwnd) != 0 { let mut d = 0; for (k, h) in [(1, st.big), (0, st.small)] { if h != 0 { SendMessageTimeoutW(hwnd, 0x80, k, h as isize, 2, 50, &mut d); } } st.hwnd = hwnd as usize; } } } 1 }
}
unsafe extern "system" fn tray_wnd_proc(hw: *mut c_void, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        if msg == 0x8002 { restore_from_tray(); return 0; } if msg == 0x8003 { let p = ZEN_PID.load(Ordering::Relaxed); if p != 0 { apply_tree(p, WsOp::Trim); } return 0; } if msg == 0x8004 { AUTO_CAP.store(false, Ordering::Release); if !IN_TRAY.load(Ordering::Acquire) { let p = ZEN_PID.load(Ordering::Relaxed); if p != 0 { apply_tree(p, WsOp::Uncap); } } return 0; } if msg == 0x8005 { AUTO_CAP.store(true, Ordering::Release); return 0; }
        if msg == 0x8001 {
            let ev = (lp & 0xFFFF) as u32; if ev == 0x0202 || ev == 0x0203 { restore_from_tray(); return 0; }
            if ev == 0x0205 { let (mut pt, hm) = (Point { x: 0, y: 0 }, CreatePopupMenu()); GetCursorPos(&mut pt); AppendMenuW(hm, 0, 101, to_w("显示 Form 浏览器").as_ptr()); AppendMenuW(hm, 0, 102, to_w("深度释放运行内存").as_ptr()); AppendMenuW(hm, 0, 103, to_w("彻底退出 Form").as_ptr()); SetForegroundWindow(hw); let cmd = TrackPopupMenu(hm, 0x0102, pt.x, pt.y, 0, hw, std::ptr::null()); PostMessageW(hw, 0, 0, 0); DestroyMenu(hm); if cmd == 101 { restore_from_tray(); } else if cmd == 102 { let p = ZEN_PID.load(Ordering::Relaxed); if p != 0 { apply_tree(p, WsOp::Trim); } } else if cmd == 103 { IN_TRAY.store(false, Ordering::Release); if let Some(d) = PROF_DIR.get() { let _ = fs::write(d.join(".form_quit"), b"1"); } let zhw = ZEN_HWND.load(Ordering::Acquire) as *mut c_void; if !zhw.is_null() { ShowWindow(zhw, 4); PostMessageW(zhw, 0x0010, 0, 0); } } return 0; }
        }
        if msg == 0x0010 { DestroyWindow(hw); return 0; } if msg == 0x0002 { PostQuitMessage(0); return 0; } DefWindowProcW(hw, msg, wp, lp)
    }
}
fn spawn_tray_thread(ico_path: Vec<u16>) -> thread::JoinHandle<()> {
    thread::spawn(move || unsafe {
        let (inst, cls) = (GetModuleHandleW(std::ptr::null()), to_w("FormTrayMsgWnd"));
        let wc = WndClassExW { cb_size: mem::size_of::<WndClassExW>() as u32, style: 0, wnd_proc: tray_wnd_proc, cls_extra: 0, wnd_extra: 0, inst, ico: std::ptr::null_mut(), cur: std::ptr::null_mut(), bg: std::ptr::null_mut(), menu: std::ptr::null(), cls: cls.as_ptr(), ico_sm: std::ptr::null_mut() };
        RegisterClassExW(&wc); let hw = CreateWindowExW(0, cls.as_ptr(), to_w("FormTray").as_ptr(), 0, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), inst, std::ptr::null_mut()); if hw.is_null() { return; }
        TRAY_HWND.store(hw as usize, Ordering::Release); let hico = LoadImageW(std::ptr::null_mut(), ico_path.as_ptr(), 1, 16, 16, 0x10); TRAY_ICO.store(hico as usize, Ordering::Release);
        let mut nid: NotifyIconDataW = mem::zeroed(); nid.cb_size = mem::size_of::<NotifyIconDataW>() as u32; nid.hwnd = hw; nid.u_id = 1; nid.u_flags = 7; nid.u_cb = 0x8001; nid.h_icon = hico;
        for (i, &c) in to_w("Form 浏览器 · 托盘常驻 & AI 就绪").iter().enumerate().take(127) { nid.sz_tip[i] = c; }
        Shell_NotifyIconW(0, &mut nid); let mut m: Msg = mem::zeroed(); while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 { TranslateMessage(&m); DispatchMessageW(&m); }
        Shell_NotifyIconW(2, &mut nid); if !hico.is_null() { DestroyIcon(hico); } TRAY_HWND.store(0, Ordering::Release);
    })
}
fn user_idle_ms() -> u32 { let mut l = LastInputInfo { cb_size: mem::size_of::<LastInputInfo>() as u32, dw_time: 0 }; unsafe { if GetLastInputInfo(&mut l) != 0 && l.dw_time != 0 { GetTickCount().wrapping_sub(l.dw_time) } else { 10_000 } } }
fn build_zen_args(prof: &Path, extra: &[String], sec: bool) -> Vec<OsString> {
    let mut args = Vec::with_capacity(extra.len() * 2 + 4); args.extend(["-profile".into(), prof.as_os_str().to_os_string()]); if !sec { args.push("--allow-downgrade".into()); }
    let mut fv = false; for a in extra { if fv || a.starts_with('-') { fv = matches!(a.as_str(), "-url" | "-new-tab" | "-new-window" | "-P" | "-profile"); } else { args.push(if sec { "-new-tab" } else { "-url" }.into()); } args.push(a.into()); } args
}
fn sleep_if(run: &AtomicBool, mut ms: u64) { while ms > 0 && run.load(Ordering::Relaxed) { let s = ms.min(180); thread::sleep(Duration::from_millis(s)); ms -= s; } }
fn main() {
    let exe = env::current_exe().unwrap_or_else(|_| PathBuf::from(".")); let dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let (prof, zen, extra) = (dir.join("profile"), dir.join("zen.exe"), env::args().skip(1).collect::<Vec<_>>());
    let spawn = |sec| Command::new(&zen).args(build_zen_args(&prof, &extra, sec)).env("MOZ_LAUNCHER_PROCESS", "0").env("MOZ_CRASHREPORTER_DISABLE", "1").env("MOZ_CRASHREPORTER", "0").spawn();
    if find_zen(None).is_some() { let tw = unsafe { FindWindowW(to_w("FormTrayMsgWnd").as_ptr(), std::ptr::null()) }; if !tw.is_null() { unsafe { PostMessageW(tw, 0x8002, 0, 0); } } if !extra.is_empty() { let _ = spawn(true); } return; }
    let _ = PROF_DIR.set(prof.clone()); clean_lock(&prof); let _ = fs::remove_file(prof.join(".form_quit"));
    let (t0, mut child) = (Instant::now(), match spawn(false) { Ok(c) => c, Err(e) => { let m = to_w(&format!("Failed to launch Form engine ({}). Use launcher-win7 for Win7 SP1.", e.raw_os_error().unwrap_or(0))); unsafe { MessageBoxW(std::ptr::null_mut(), m.as_ptr(), to_w("Form").as_ptr(), 0x10); } return; } });
    let (cpid, run) = (child.id(), Arc::new(AtomicBool::new(true))); ZEN_PID.store(cpid, Ordering::Relaxed);
    let grun = Arc::clone(&run); let ico = to_w(&dir.join("form_browser.ico").to_string_lossy()); let tray_th = spawn_tray_thread(ico.clone());
    let guard = thread::spawn(move || {
        let rpid = || ZEN_PID.load(Ordering::Relaxed);
        let (big, small) = unsafe { (LoadImageW(std::ptr::null_mut(), ico.as_ptr(), 1, 32, 32, 0x10) as usize, LoadImageW(std::ptr::null_mut(), ico.as_ptr(), 1, 16, 16, 0x10) as usize) };
        let mut st = BrandState { pids: collect_process_tree(rpid()), big, small, hwnd: 0 }; thread::sleep(Duration::from_millis(20));
        for n in 0..350 { if n % 6 == 0 { st.pids = collect_process_tree(rpid()); } unsafe { EnumWindows(brand_cb, &mut st as *mut _ as isize); } if st.hwnd != 0 || !grun.load(Ordering::Relaxed) { break; } thread::sleep(Duration::from_millis(8)); }
        ZEN_HWND.store(st.hwnd, Ordering::Release);
        let (mut min_t, mut cap, mut tray_t, mut streak, boot, mut cap_at, mut cpu_at, mut tray_at) = (false, false, false, 0u8, Instant::now(), Instant::now(), Instant::now(), Instant::now());
        let init = collect_process_tree(rpid()); let (mut prev_n, mut prev_cpu) = (init.len(), tree_cpu_ms(&init));
        while grun.load(Ordering::Relaxed) {
            sleep_if(&grun, if IN_TRAY.load(Ordering::Acquire) { 400 } else { 350 }); if !grun.load(Ordering::Relaxed) { break; }
            let hwnd = st.hwnd as *mut c_void;
            match sanitize_title(hwnd) { Some(true) => { IN_TRAY.store(true, Ordering::Release); tray_at = Instant::now(); tray_t = false; cap = false; continue; } Some(false) => { restore_from_tray(); tray_t = false; cap = false; streak = 0; continue; } None => {} }
            if IN_TRAY.load(Ordering::Acquire) { if !hwnd.is_null() && unsafe { IsWindowVisible(hwnd) != 0 } { unsafe { ShowWindow(hwnd, 0); } } if (!tray_t && tray_at.elapsed().as_millis() >= 1200) || (tray_t && tray_at.elapsed().as_secs() >= 15) { apply_tree(rpid(), WsOp::Tray); tray_t = true; tray_at = Instant::now(); } continue; }
            tray_t = false;
            if !hwnd.is_null() && unsafe { IsIconic(hwnd) != 0 } {
                if AUTO_CAP.load(Ordering::Acquire) && (!min_t || cap_at.elapsed().as_secs() >= 45) { if !min_t { sleep_if(&grun, 2000); } if grun.load(Ordering::Relaxed) && !IN_TRAY.load(Ordering::Acquire) && AUTO_CAP.load(Ordering::Acquire) && unsafe { IsIconic(hwnd) != 0 } { apply_tree(rpid(), WsOp::Trim); min_t = true; cap = false; cap_at = Instant::now(); } }
            } else if !AUTO_CAP.load(Ordering::Acquire) {
                min_t = false; if cap { apply_tree(rpid(), WsOp::Uncap); cap = false; } streak = 0;
            } else {
                min_t = false; let pids = collect_process_tree(rpid()); let cpu = tree_cpu_ms(&pids);
                let (rate, idle) = (cpu.saturating_sub(prev_cpu) * 1000 / (cpu_at.elapsed().as_millis() as u64).max(1), user_idle_ms());
                let busy = (pids.len() > prev_n && (!cap || rate >= 600)) || rate >= if cap { 2400 } else { 250 } || (idle < 4500 && rate >= 250);
                (prev_n, prev_cpu, cpu_at) = (pids.len(), cpu, Instant::now()); streak = if busy || idle < 5500 { 0 } else { streak.saturating_add(1) };
                if cap && (idle < 2500 || busy) { apply_tree(rpid(), WsOp::Uncap); cap = false; } else if streak >= 3 && boot.elapsed().as_millis() >= 7000 && (!cap || cap_at.elapsed().as_secs() >= 45) { apply_tree(rpid(), WsOp::Cap); cap = true; cap_at = Instant::now(); }
            }
        }
        unsafe { if big != 0 { DestroyIcon(big as _); } if small != 0 { DestroyIcon(small as _); } }
    });
    let _ = child.wait(); let mut rpid = find_zen(Some(cpid));
    if rpid.is_none() && t0.elapsed().as_secs() < 3 { for _ in 0..20 { thread::sleep(Duration::from_millis(10)); rpid = find_zen(Some(cpid)); if rpid.is_some() { break; } } }
    if let Some(p) = rpid { ZEN_PID.store(p, Ordering::Relaxed); let h = unsafe { OpenProcess(0x0010_0000, 0, p) }; if !h.is_null() { unsafe { WaitForSingleObject(h, u32::MAX); CloseHandle(h); } } }
    run.store(false, Ordering::Relaxed);
    let tw = TRAY_HWND.load(Ordering::Acquire) as *mut c_void; if !tw.is_null() { unsafe { PostMessageW(tw, 0x0010, 0, 0); } }
    let _ = guard.join(); let _ = tray_th.join(); clean_lock(&prof);
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn test_lock_cleaner() { let t = env::temp_dir().join(format!("f-{}", std::process::id())); let _ = fs::create_dir_all(&t); let l = t.join("parent.lock"); let _ = fs::write(&l, b"x"); clean_lock(&t); assert!(!l.exists()); let _ = fs::remove_dir_all(&t); }
    #[test] fn test_process_tree_includes_root() { let p = std::process::id(); assert!(collect_process_tree(p).contains(&p) && find_zen(Some(u32::MAX)).is_none()); }
    #[test] fn test_working_set_budget_tiers() { assert_eq!(working_set_budget(320*MB), (64*MB,208*MB)); assert_eq!(working_set_budget(220*MB), (36*MB,120*MB)); assert_eq!(working_set_budget(80*MB), (16*MB,52*MB)); assert_eq!(working_set_budget(28*MB), (4*MB,12*MB)); assert_eq!(working_set_budget(7*MB), (MB,4*MB)); assert!(proc_priv(unsafe { GetCurrentProcess() }).unwrap_or(0) > 0); }
    #[test] fn test_build_zen_args_routes_urls() { let p = Path::new("profile"); let c = build_zen_args(p, &["https://cn.bing.com".into()], false); assert!(!c.iter().any(|a| a == "-wait-for-browser") && c.windows(2).any(|w| w[0] == "-url" && w[1] == "https://cn.bing.com")); let h = build_zen_args(p, &["https://www.baidu.com".into()], true); assert!(!h.iter().any(|a| a == "-wait-for-browser" || a == "--allow-downgrade") && h.windows(2).any(|w| w[0] == "-new-tab" && w[1] == "https://www.baidu.com")); }
    #[test] fn test_win32_tray_struct_layouts() { assert_eq!(mem::size_of::<NotifyIconDataW>(), 976); assert_eq!(mem::size_of::<WndClassExW>(), 80); assert_eq!(tray_budget(200*MB), (MB, 4*MB)); assert_eq!(tray_budget(40*MB), (MB, 2*MB)); }
}