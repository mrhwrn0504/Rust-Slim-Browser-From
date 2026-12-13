use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn find_rc_exe() -> PathBuf {
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(&kits) {
        let mut candidates: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|d| d.path().join(r"x64\rc.exe")))
            .filter(|p| p.is_file())
            .collect();
        candidates.sort();
        if let Some(latest) = candidates.pop() {
            return latest;
        }
    }
    PathBuf::from("rc.exe")
}

fn main() {
    println!("cargo:rerun-if-changed=../launcher/app.rc");
    println!("cargo:rerun-if-changed=../launcher/app.ico");
    println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS,6.01");
    println!("cargo:rustc-link-arg=/ENTRY:mainCRTStartup");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_path = out_dir.join("app.res");
    let rc_exe = find_rc_exe();
    if let Ok(status) = Command::new(&rc_exe).arg("/fo").arg(&res_path).arg("../launcher/app.rc").status() {
        if status.success() {
            println!("cargo:rustc-link-arg={}", res_path.display());
        }
    }
}
