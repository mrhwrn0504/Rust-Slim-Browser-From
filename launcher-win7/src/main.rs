#![no_std] #![no_main]
use core::{ffi::c_void, mem, panic::PanicInfo, ptr};
#[panic_handler] fn panic(_: &PanicInfo) -> ! { unsafe { ExitProcess(1) } }
#[repr(C)] struct StartupInfoW { cb: u32, r1: *mut u16, d: *mut u16, t: *mut u16, x: u32, y: u32, xs: u32, ys: u32, xc: u32, yc: u32, fa: u32, fl: u32, sw: u16, cb2: u16, r2: *mut u8, si: *mut c_void, so: *mut c_void, se: *mut c_void }
#[repr(C)] struct ProcessInfo { h_proc: *mut c_void, h_thr: *mut c_void, pid: u32, tid: u32 }
#[repr(C)] struct LastInputInfo { cb: u32, dw_time: u32 }
#[link(name = "kernel32")] unsafe extern "system" {
    fn GetModuleFileNameW(m: *mut c_void, s: *mut u16, n: u32) -> u32; fn GetFileAttributesW(p: *const u16) -> u32; fn DeleteFileW(p: *const u16) -> i32;
    fn SetEnvironmentVariableW(k: *const u16, v: *const u16) -> i32; fn CloseHandle(h: *mut c_void) -> i32; fn WaitForSingleObject(h: *mut c_void, ms: u32) -> u32;
    fn CreateProcessW(a: *const u16, c: *mut u16, pa: *mut c_void, ta: *mut c_void, inh: i32, fl: u32, env: *mut c_void, cwd: *const u16, si: *const StartupInfoW, pi: *mut ProcessInfo) -> i32;
    fn GetCurrentProcess() -> *mut c_void; fn SetProcessWorkingSetSize(h: *mut c_void, lo: usize, hi: usize) -> i32;
    fn Sleep(ms: u32); fn GetTickCount() -> u32; fn GetLastError() -> u32; fn ExitProcess(code: u32) -> !;
}
#[link(name = "user32")] unsafe extern "system" {
    fn EnumWindows(cb: unsafe extern "system" fn(*mut c_void, isize) -> i32, lp: isize) -> i32; fn GetWindowThreadProcessId(hw: *mut c_void, p: *mut u32) -> u32;
    fn GetClassNameW(hw: *mut c_void, c: *mut u16, m: i32) -> i32; fn SetWindowTextW(hw: *mut c_void, s: *const u16) -> i32;
    fn IsIconic(hw: *mut c_void) -> i32; fn GetLastInputInfo(l: *mut LastInputInfo) -> i32; fn MessageBoxW(hw: *mut c_void, t: *const u16, c: *const u16, u: u32) -> i32;
}
fn put_b(d: &mut [u16], mut p: usize, s: &[u8]) -> usize { for &b in s { if p + 1 >= d.len() { break; } d[p] = b as u16; p += 1; } d[p] = 0; p }
fn put_w(d: &mut [u16], mut p: usize, s: &[u16]) -> usize { for &c in s { if c == 0 || p + 1 >= d.len() { break; } d[p] = c; p += 1; } d[p] = 0; p }
struct Ctx { pid: u32, hwnd: *mut c_void }
unsafe extern "system" fn brand_cb(hw: *mut c_void, lp: isize) -> i32 {
    unsafe {
        let ctx = &mut *(lp as *mut Ctx); let mut pid = 0u32; GetWindowThreadProcessId(hw, &mut pid);
        if pid == ctx.pid {
            let mut cls = [0u16; 32]; let n = GetClassNameW(hw, cls.as_mut_ptr(), 32) as usize;
            if n == 18 && b"MozillaWindowClass".iter().enumerate().all(|(i, &b)| cls[i] == b as u16) { SetWindowTextW(hw, [70, 111, 114, 109, 0].as_ptr()); ctx.hwnd = hw; return 0; }
        }
        1
    }
}
#[unsafe(no_mangle)] pub unsafe extern "C" fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void { for i in 0..n { unsafe { *(d as *mut u8).add(i) = *(s as *const u8).add(i); } } d }
#[unsafe(no_mangle)] pub unsafe extern "C" fn memset(d: *mut c_void, c: i32, n: usize) -> *mut c_void { for i in 0..n { unsafe { *(d as *mut u8).add(i) = c as u8; } } d }
#[unsafe(no_mangle)] pub extern "system" fn mainCRTStartup() -> ! {
    unsafe {
        let (mut dir, mut lock, mut eng, mut cmd) = ([0u16; 512], [0u16; 512], [0u16; 512], [0u16; 1024]);
        let mut dlen = GetModuleFileNameW(ptr::null_mut(), dir.as_mut_ptr(), 512) as usize;
        while dlen > 0 { dlen -= 1; if dir[dlen] == b'\\' as u16 || dir[dlen] == b'/' as u16 { dlen += 1; break; } }
        let _ = put_w(&mut lock, 0, &dir[..dlen]); put_b(&mut lock, dlen, b"profile\\parent.lock"); DeleteFileW(lock.as_ptr());
        let (mut k, mut v) = ([0u16; 32], [0u16; 4]); put_b(&mut k, 0, b"MOZ_CRASHREPORTER_DISABLE"); put_b(&mut v, 0, b"1"); SetEnvironmentVariableW(k.as_ptr(), v.as_ptr());
        let _ = put_w(&mut eng, 0, &dir[..dlen]); put_b(&mut eng, dlen, b"zen.exe"); if GetFileAttributesW(eng.as_ptr()) == 0xFFFF_FFFF { put_b(&mut eng, dlen, b"firefox.exe"); }
        let mut p = put_b(&mut cmd, 0, b"\""); p = put_w(&mut cmd, p, &eng); p = put_b(&mut cmd, p, b"\" -wait-for-browser -profile \""); p = put_w(&mut cmd, p, &dir[..dlen]); put_b(&mut cmd, p, b"profile\" --allow-downgrade");
        let (mut si, mut pi): (StartupInfoW, ProcessInfo) = (mem::zeroed(), mem::zeroed()); si.cb = mem::size_of::<StartupInfoW>() as u32;
        if CreateProcessW(ptr::null(), cmd.as_mut_ptr(), ptr::null_mut(), ptr::null_mut(), 0, 0, ptr::null_mut(), ptr::null(), &si, &mut pi) == 0 {
            let (mut msg, mut cap) = ([0u16; 160], [0u16; 8]); put_b(&mut cap, 0, b"Form");
            put_b(&mut msg, 0, if matches!(GetLastError(), 193 | 216) { b"Requires Win10+ or Firefox 115 ESR (firefox.exe) on Win7 SP1." } else { b"Missing Form engine (zen.exe / firefox.exe)." });
            MessageBoxW(ptr::null_mut(), msg.as_ptr(), cap.as_ptr(), 0x10); ExitProcess(1);
        }
        CloseHandle(pi.h_thr);
        let (mut brand, mut ms, mut settled) = (Ctx { pid: pi.pid, hwnd: ptr::null_mut() }, 0u32, false);
        while WaitForSingleObject(pi.h_proc, 500) == 0x102 {
            ms = ms.saturating_add(500);
            if brand.hwnd.is_null() { EnumWindows(brand_cb, &mut brand as *mut _ as isize); }
            else if IsIconic(brand.hwnd) != 0 { SetProcessWorkingSetSize(pi.h_proc, usize::MAX, usize::MAX); SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); Sleep(2000); }
            else { let mut l = LastInputInfo { cb: mem::size_of::<LastInputInfo>() as u32, dw_time: 0 }; let idle = if GetLastInputInfo(&mut l) != 0 { GetTickCount().wrapping_sub(l.dw_time) } else { 0 };
                if (!settled && ms >= 5000) || idle >= 10_000 { SetProcessWorkingSetSize(pi.h_proc, usize::MAX, usize::MAX); SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); settled = true; } }
        }
        CloseHandle(pi.h_proc); DeleteFileW(lock.as_ptr()); ExitProcess(0);
    }
}
