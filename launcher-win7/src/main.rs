//! Form Browser - Zero-Std Pure Win32 Windows 7 SP1 Compatible Launcher
//! Strictly imports Windows 7 (NT 6.1) Kernel32/User32 APIs (zero Win8/Win10+ syscalls).

#![no_std]
#![no_main]

use core::ffi::c_void;
use core::mem;
use core::panic::PanicInfo;
use core::ptr;

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    unsafe { ExitProcess(1) }
}

#[repr(C)]
struct StartupInfoW {
    cb: u32,
    lp_reserved: *mut u16,
    lp_desktop: *mut u16,
    lp_title: *mut u16,
    dw_x: u32,
    dw_y: u32,
    dw_x_size: u32,
    dw_y_size: u32,
    dw_x_count_chars: u32,
    dw_y_count_chars: u32,
    dw_fill_attribute: u32,
    dw_flags: u32,
    w_show_window: u16,
    cb_reserved2: u16,
    lp_reserved2: *mut u8,
    h_std_input: *mut c_void,
    h_std_output: *mut c_void,
    h_std_error: *mut c_void,
}

#[repr(C)]
struct ProcessInformation {
    h_process: *mut c_void,
    h_thread: *mut c_void,
    dw_process_id: u32,
    dw_thread_id: u32,
}

#[repr(C)]
struct LastInputInfo {
    cb_size: u32,
    dw_time: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleFileNameW(h_module: *mut c_void, lp_filename: *mut u16, n_size: u32) -> u32;
    fn GetFileAttributesW(lp_file_name: *const u16) -> u32;
    fn DeleteFileW(lp_file_name: *const u16) -> i32;
    fn SetEnvironmentVariableW(lp_name: *const u16, lp_value: *const u16) -> i32;
    fn CreateProcessW(
        app: *const u16,
        cmd: *mut u16,
        pa: *mut c_void,
        ta: *mut c_void,
        inherit: i32,
        flags: u32,
        env: *mut c_void,
        cwd: *const u16,
        si: *const StartupInfoW,
        pi: *mut ProcessInformation,
    ) -> i32;
    fn WaitForSingleObject(h_handle: *mut c_void, dw_milliseconds: u32) -> u32;
    fn CloseHandle(h_object: *mut c_void) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn SetProcessWorkingSetSize(h_process: *mut c_void, dw_min: usize, dw_max: usize) -> i32;
    fn Sleep(dw_milliseconds: u32);
    fn GetTickCount() -> u32;
    fn GetLastError() -> u32;
    fn ExitProcess(u_exit_code: u32) -> !;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(lp_enum_func: unsafe extern "system" fn(*mut c_void, isize) -> i32, l_param: isize) -> i32;
    fn GetWindowThreadProcessId(h_wnd: *mut c_void, lpdw_process_id: *mut u32) -> u32;
    fn GetClassNameW(h_wnd: *mut c_void, lp_class_name: *mut u16, n_max_count: i32) -> i32;
    fn SetWindowTextW(h_wnd: *mut c_void, lp_string: *const u16) -> i32;
    fn IsIconic(h_wnd: *mut c_void) -> i32;
    fn GetLastInputInfo(plii: *mut LastInputInfo) -> i32;
    fn MessageBoxW(h_wnd: *mut c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
}

const INVALID_FILE_ATTRIBUTES: u32 = 0xFFFF_FFFF;
const WAIT_TIMEOUT: u32 = 0x0000_0102;

fn copy_utf16_ascii(dst: &mut [u16], s: &[u8]) -> usize {
    let mut i = 0;
    while i < s.len() && i + 1 < dst.len() {
        dst[i] = s[i] as u16;
        i += 1;
    }
    dst[i] = 0;
    i
}

fn append_utf16(dst: &mut [u16], mut pos: usize, src: &[u8]) -> usize {
    let mut i = 0;
    while i < src.len() && pos + 1 < dst.len() {
        dst[pos] = src[i] as u16;
        pos += 1;
        i += 1;
    }
    dst[pos] = 0;
    pos
}

fn dir_len_of(path: &[u16], len: usize) -> usize {
    let mut i = len;
    while i > 0 {
        i -= 1;
        if path[i] == b'\\' as u16 || path[i] == b'/' as u16 {
            return i + 1;
        }
    }
    0
}

fn file_exists(path: &[u16]) -> bool {
    unsafe { GetFileAttributesW(path.as_ptr()) != INVALID_FILE_ATTRIBUTES }
}

struct BrandCtx {
    pid: u32,
    hwnd: *mut c_void,
}

unsafe extern "system" fn enum_brand_cb(hwnd: *mut c_void, lparam: isize) -> i32 {
    unsafe {
        let ctx = &mut *(lparam as *mut BrandCtx);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == ctx.pid {
            let mut cls = [0u16; 32];
            let len = GetClassNameW(hwnd, cls.as_mut_ptr(), 32) as usize;
            // Match "MozillaWindowClass" (18 UTF-16 code units)
            let target = b"MozillaWindowClass";
            if len == target.len() && target.iter().enumerate().all(|(i, &b)| cls[i] == b as u16) {
                let title: [u16; 5] = [b'F' as u16, b'o' as u16, b'r' as u16, b'm' as u16, 0];
                SetWindowTextW(hwnd, title.as_ptr());
                ctx.hwnd = hwnd;
                return 0;
            }
        }
        1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    let d = dest as *mut u8;
    let s = src as *const u8;
    let mut i = 0;
    while i < n {
        unsafe { *d.add(i) = *s.add(i); }
        i += 1;
    }
    dest
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memset(dest: *mut c_void, c: i32, n: usize) -> *mut c_void {
    let d = dest as *mut u8;
    let mut i = 0;
    while i < n {
        unsafe { *d.add(i) = c as u8; }
        i += 1;
    }
    dest
}

#[unsafe(no_mangle)]
pub extern "system" fn mainCRTStartup() -> ! {
    unsafe {
        let mut exe_dir = [0u16; 512];
        let full_len = GetModuleFileNameW(ptr::null_mut(), exe_dir.as_mut_ptr(), 512) as usize;
        let dir_len = dir_len_of(&exe_dir, full_len);

        // Clean stale profile/parent.lock before launch
        let mut lock_path = [0u16; 512];
        lock_path[..dir_len].copy_from_slice(&exe_dir[..dir_len]);
        append_utf16(&mut lock_path, dir_len, b"profile\\parent.lock");
        DeleteFileW(lock_path.as_ptr());

        // Disable crash reporter process overhead
        let mut k1 = [0u16; 32];
        let mut v1 = [0u16; 4];
        copy_utf16_ascii(&mut k1, b"MOZ_CRASHREPORTER_DISABLE");
        copy_utf16_ascii(&mut v1, b"1");
        SetEnvironmentVariableW(k1.as_ptr(), v1.as_ptr());

        // Prefer zen.exe (Win10/11 or VxKex), fall back to firefox.exe (Firefox 115 ESR native Win7)
        let mut engine_path = [0u16; 512];
        engine_path[..dir_len].copy_from_slice(&exe_dir[..dir_len]);
        append_utf16(&mut engine_path, dir_len, b"zen.exe");
        if !file_exists(&engine_path) {
            append_utf16(&mut engine_path, dir_len, b"firefox.exe");
        }

        let mut cmd = [0u16; 1024];
        cmd[0] = b'"' as u16;
        let mut pos = 1;
        let mut i = 0;
        while engine_path[i] != 0 && pos + 2 < cmd.len() {
            cmd[pos] = engine_path[i];
            pos += 1;
            i += 1;
        }
        pos = append_utf16(&mut cmd, pos, b"\" -wait-for-browser -profile \"");
        for j in 0..dir_len {
            if pos + 2 < cmd.len() {
                cmd[pos] = exe_dir[j];
                pos += 1;
            }
        }
        append_utf16(&mut cmd, pos, b"profile\" --allow-downgrade");

        let mut si: StartupInfoW = mem::zeroed();
        si.cb = mem::size_of::<StartupInfoW>() as u32;
        let mut pi: ProcessInformation = mem::zeroed();

        if CreateProcessW(
            ptr::null(),
            cmd.as_mut_ptr(),
            ptr::null_mut(),
            ptr::null_mut(),
            0,
            0,
            ptr::null_mut(),
            ptr::null(),
            &si,
            &mut pi,
        ) == 0
        {
            let err = GetLastError();
            let mut msg = [0u16; 160];
            let mut cap = [0u16; 16];
            copy_utf16_ascii(&mut cap, b"Form");
            if err == 193 || err == 216 {
                copy_utf16_ascii(
                    &mut msg,
                    b"This engine binary requires Windows 10/11 or VxKex. On Windows 7 SP1 x64, use Firefox 115 ESR engine files (firefox.exe).",
                );
            } else {
                copy_utf16_ascii(&mut msg, b"Failed to start Form engine (zen.exe / firefox.exe missing or incompatible).");
            }
            MessageBoxW(ptr::null_mut(), msg.as_ptr(), cap.as_ptr(), 0x10);
            ExitProcess(1);
        }

        CloseHandle(pi.h_thread);
        let mut brand = BrandCtx { pid: pi.dw_process_id, hwnd: ptr::null_mut() };

        // Poll briefly for main window branding & trim own working set after settle
        let mut elapsed_ms = 0u32;
        let mut settled = false;
        while WaitForSingleObject(pi.h_process, 500) == WAIT_TIMEOUT {
            elapsed_ms = elapsed_ms.saturating_add(500);
            if brand.hwnd.is_null() {
                EnumWindows(enum_brand_cb, &mut brand as *mut BrandCtx as isize);
            } else if IsIconic(brand.hwnd) != 0 {
                SetProcessWorkingSetSize(pi.h_process, usize::MAX, usize::MAX);
                SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
                Sleep(2000);
            } else {
                let mut lii = LastInputInfo { cb_size: mem::size_of::<LastInputInfo>() as u32, dw_time: 0 };
                let idle = if GetLastInputInfo(&mut lii) != 0 { GetTickCount().wrapping_sub(lii.dw_time) } else { 0 };
                if (!settled && elapsed_ms >= 5000) || idle >= 10_000 {
                    SetProcessWorkingSetSize(pi.h_process, usize::MAX, usize::MAX);
                    SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
                    settled = true;
                }
            }
        }

        CloseHandle(pi.h_process);
        DeleteFileW(lock_path.as_ptr());
        ExitProcess(0);
    }
}
