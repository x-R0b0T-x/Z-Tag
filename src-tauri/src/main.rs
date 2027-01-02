#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cover_search;
mod shell_install;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use cover_search::{search_all_covers, CoverSearchResult};
use shell_install::{ExplorerIntegrationStatus, ScriptActionResult};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use ztag_core::cover::{
    decode_base64_image, process_cover_bytes, process_cover_bytes_ex, upscale_cover_to_1400,
    ProcessedCover,
};
use ztag_core::formats::expand_input_paths;
use ztag_core::rename::{apply_rename, preview_rename, RenameInput, RenameOp, RenamePreviewItem, RenameResult};
use ztag_core::tags::{load_session, save_session, SavePayload, SaveResult, SessionData};

struct AppState {
    session_paths: Mutex<Vec<PathBuf>>,
    last_incoming: Mutex<Instant>,
}

fn collect_paths_from_args(args: &[String]) -> Vec<PathBuf> {
    let mut raw_paths: Vec<PathBuf> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--paths-file" {
            if let Some(file_arg) = args.get(i + 1) {
                let p = PathBuf::from(file_arg);
                if let Ok(content) = std::fs::read_to_string(&p) {
                    for line in content.lines() {
                        let trimmed = line.trim();
                        if !trimmed.is_empty() {
                            raw_paths.push(PathBuf::from(trimmed));
                        }
                    }
                }
                let _ = std::fs::remove_file(&p);
                i += 2;
                continue;
            }
        } else if !args[i].starts_with("--") {
            raw_paths.push(PathBuf::from(&args[i]));
        }
        i += 1;
    }
    expand_input_paths(&raw_paths)
}

fn collect_cli_paths() -> Vec<PathBuf> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    collect_paths_from_args(&args)
}

#[tauri::command]
fn get_initial_session(state: State<AppState>) -> SessionData {
    let paths = state
        .session_paths
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    load_session(&paths)
}

#[tauri::command]
fn load_paths(paths: Vec<String>, state: State<AppState>) -> SessionData {
    let raw: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let expanded = expand_input_paths(&raw);
    if let Ok(mut cur) = state.session_paths.lock() {
        *cur = expanded.clone();
    }
    load_session(&expanded)
}

#[tauri::command]
async fn save_tags(payload: SavePayload) -> Result<SaveResult, String> {
    tokio::task::spawn_blocking(move || save_session(&payload))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn load_cover_from_file(path: String, auto_convert_png_1400: bool) -> Result<ProcessedCover, String> {
    let raw = std::fs::read(&path).map_err(|e| format!("Failed to read image: {}", e))?;
    process_cover_bytes(&raw, auto_convert_png_1400).map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_covers(
    artist: String,
    album: String,
    folder: Option<String>,
    catalog: Option<String>,
    upc: Option<String>,
) -> Vec<CoverSearchResult> {
    search_all_covers(
        artist,
        album,
        folder.unwrap_or_default(),
        catalog.unwrap_or_default(),
        upc.unwrap_or_default(),
    )
    .await
}

#[tauri::command]
async fn process_pasted_cover_bytes(
    base64_data: String,
    auto_png_max_1400: bool,
) -> Result<ProcessedCover, String> {
    tokio::task::spawn_blocking(move || {
        let raw = decode_base64_image(&base64_data).map_err(|e| e.to_string())?;
        process_cover_bytes_ex(&raw, auto_png_max_1400, None).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn write_text_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, content.as_bytes()).map_err(|e| e.to_string())
}

#[tauri::command]
fn read_text_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| e.to_string())
}

#[tauri::command]
async fn download_and_optimize_cover(
    url: String,
    local_path: Option<String>,
    auto_png_max_1400: bool,
    upscale_small: bool,
) -> Result<ProcessedCover, String> {
    let raw_bytes: Vec<u8> = if let Some(lp) = local_path.filter(|s| !s.trim().is_empty()) {
        std::fs::read(&lp).map_err(|e| format!("Failed to read local cover: {}", e))?
    } else {
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client
            .get(&url)
            .header("Accept", "image/avif,image/webp,image/png,image/*,*/*;q=0.8")
            .send()
            .await
            .map_err(|e| format!("Download failed: {}", e))?;
        if !resp.status().is_success() {
            return Err(format!("Server returned HTTP {}", resp.status()));
        }
        resp.bytes()
            .await
            .map_err(|e| format!("Failed to read response bytes: {}", e))?
            .to_vec()
    };

    let upscale_thresh = if upscale_small { Some(700) } else { None };
    tokio::task::spawn_blocking(move || {
        process_cover_bytes_ex(&raw_bytes, auto_png_max_1400, upscale_thresh)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn optimize_current_cover(base64_data: String) -> Result<ProcessedCover, String> {
    tokio::task::spawn_blocking(move || {
        let raw = decode_base64_image(&base64_data).map_err(|e| e.to_string())?;
        process_cover_bytes(&raw, true).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn upscale_current_cover(base64_data: String) -> Result<ProcessedCover, String> {
    tokio::task::spawn_blocking(move || {
        let raw = decode_base64_image(&base64_data).map_err(|e| e.to_string())?;
        upscale_cover_to_1400(&raw).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn export_cover_to_file(base64_data: String, dest_path: String) -> Result<(), String> {
    let raw = decode_base64_image(&base64_data).map_err(|e| e.to_string())?;
    std::fs::write(&dest_path, &raw).map_err(|e| format!("Failed to save file: {}", e))
}

#[tauri::command]
fn read_cover_as_data_url(base64_data: String, mime: String) -> String {
    format!("data:{};base64,{}", mime, base64_data)
}

#[tauri::command]
async fn open_cover_search_window(
    app: AppHandle,
    artist: String,
    album: String,
    folder: Option<String>,
    catalog: Option<String>,
    upc: Option<String>,
) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("cover-search") {
        let _ = existing.close();
    }

    let query = format!(
        "cover-search.html?artist={}&album={}&folder={}&catalog={}&upc={}",
        urlencoding::encode(&artist),
        urlencoding::encode(&album),
        urlencoding::encode(&folder.unwrap_or_default()),
        urlencoding::encode(&catalog.unwrap_or_default()),
        urlencoding::encode(&upc.unwrap_or_default())
    );
    WebviewWindowBuilder::new(&app, "cover-search", WebviewUrl::App(query.into()))
        .title("Cover Search")
        .fullscreen(true)
        .decorations(false)
        .resizable(true)
        .focused(true)
        .background_color(tauri::window::Color(0x19, 0x1b, 0x20, 0xff))
        .build()
        .map_err(|e| format!("Unable to open cover search window: {}", e))?;

    Ok(())
}

#[tauri::command]
fn apply_picked_cover_from_search(app: AppHandle, cover: ProcessedCover) -> Result<(), String> {
    app.emit("ztag-cover-picked", &cover)
        .map_err(|e| e.to_string())?;
    if let Some(win) = app.get_webview_window("cover-search") {
        let _ = win.close();
    }
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.set_focus();
    }
    Ok(())
}

#[tauri::command]
fn close_cover_search_window(app: AppHandle) {
    if let Some(win) = app.get_webview_window("cover-search") {
        let _ = win.close();
    }
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.set_focus();
    }
}

#[tauri::command]
fn preview_rename_cmd(files: Vec<RenameInput>, pattern: String) -> Vec<RenamePreviewItem> {
    preview_rename(&files, &pattern)
}

#[tauri::command]
fn apply_rename_cmd(ops: Vec<RenameOp>) -> RenameResult {
    apply_rename(&ops)
}

#[tauri::command]
fn get_explorer_integration_status() -> ExplorerIntegrationStatus {
    shell_install::get_status()
}

#[tauri::command]
fn install_explorer_integration() -> ScriptActionResult {
    shell_install::install()
}

#[tauri::command]
fn uninstall_explorer_integration() -> ScriptActionResult {
    shell_install::uninstall()
}

#[tauri::command]
fn read_file_bytes_base64(path: String) -> Result<String, String> {
    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    Ok(BASE64.encode(&bytes))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--install-explorer") {
        let res = shell_install::install();
        if !res.ok {
            eprintln!("{}", res.output);
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|a| a == "--uninstall-explorer") {
        let res = shell_install::uninstall();
        if !res.ok {
            eprintln!("{}", res.output);
            std::process::exit(1);
        }
        return;
    }

    let initial = collect_cli_paths();

    tauri::Builder::default()
        .manage(AppState {
            session_paths: Mutex::new(initial),
            last_incoming: Mutex::new(Instant::now()),
        })
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let incoming = if argv.len() > 1 {
                collect_paths_from_args(&argv[1..])
            } else {
                Vec::new()
            };

            if !incoming.is_empty() {
                let state = app.state::<AppState>();
                let now = Instant::now();
                let is_same_batch = {
                    let mut last = state.last_incoming.lock().unwrap_or_else(|e| e.into_inner());
                    let same = now.duration_since(*last) <= Duration::from_millis(1500);
                    *last = now;
                    same
                };

                if let Ok(mut paths) = state.session_paths.lock() {
                    if !is_same_batch {
                        paths.clear();
                    }
                    for p in incoming {
                        if !paths.contains(&p) {
                            paths.push(p);
                        }
                    }
                }

                let _ = app.emit("ztag-paths-updated", ());
            }

            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Some(win) = app.get_webview_window("main") {
                #[cfg(target_os = "windows")]
                {
                    let _ = window_vibrancy::apply_mica(&win, Some(true));
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_initial_session,
            load_paths,
            save_tags,
            load_cover_from_file,
            search_covers,
            process_pasted_cover_bytes,
            write_text_file,
            read_text_file,
            download_and_optimize_cover,
            optimize_current_cover,
            upscale_current_cover,
            export_cover_to_file,
            read_cover_as_data_url,
            open_cover_search_window,
            apply_picked_cover_from_search,
            close_cover_search_window,
            preview_rename_cmd,
            apply_rename_cmd,
            get_explorer_integration_status,
            install_explorer_integration,
            uninstall_explorer_integration,
            read_file_bytes_base64,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Z-Tag");
}
