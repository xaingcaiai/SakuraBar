#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
#[path = "windows/main.rs"]
mod windows;
#[cfg(windows)]
fn main() {
    windows::main()
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Build the AppKit host with bash scripts/macos.sh");
}
