#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::Command;

fn main() {
    let dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let exe_path = std::fs::read_to_string(dir.join("ztag_exe_path.txt"))
        .ok()
        .map(|s| PathBuf::from(s.trim()))
        .filter(|p| p.exists())
        .or_else(|| {
            let p1 = dir.join("Z-Tag.exe");
            if p1.exists() {
                Some(p1)
            } else {
                let p2 = dir.join("z-tag.exe");
                if p2.exists() { Some(p2) } else { None }
            }
        });

    if let Some(exe) = exe_path {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let _ = Command::new(exe).args(args).spawn();
    }
}
