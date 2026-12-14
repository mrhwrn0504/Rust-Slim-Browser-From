use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=../launcher/app.rc"); println!("cargo:rerun-if-changed=../launcher/app.ico");
    println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS,6.01"); println!("cargo:rustc-link-arg=/ENTRY:mainCRTStartup");
    let res = PathBuf::from(env::var("OUT_DIR").unwrap()).join("app.res");
    let rc = fs::read_dir(r"C:\Program Files (x86)\Windows Kits\10\bin").ok().and_then(|e| e.filter_map(|x| x.ok().map(|d| d.path().join(r"x64\rc.exe"))).filter(|p| p.is_file()).max()).unwrap_or_else(|| PathBuf::from("rc.exe"));
    if Command::new(rc).args(["/fo"]).arg(&res).arg("../launcher/app.rc").status().is_ok_and(|s| s.success()) { println!("cargo:rustc-link-arg={}", res.display()); }
}
