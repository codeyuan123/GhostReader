#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use tauri::Manager;

#[tauri::command]
fn set_window_size(window: tauri::WebviewWindow, width: f64, height: f64) {
    let _ = window.set_size(tauri::LogicalSize::new(width, height));
}

#[tauri::command]
fn set_window_position(window: tauri::WebviewWindow, x: f64, y: f64) {
    let _ = window.set_position(tauri::LogicalPosition::new(x, y));
}

#[tauri::command]
fn get_screen_size(window: tauri::WebviewWindow) -> Result<(f64, f64), String> {
    let monitor = window.primary_monitor().map_err(|e| e.to_string())?;
    match monitor {
        Some(m) => {
            let size = m.size();
            let scale = m.scale_factor();
            Ok((size.width as f64 / scale, size.height as f64 / scale))
        }
        None => Err("No monitor found".into()),
    }
}

#[tauri::command]
fn set_always_on_top(window: tauri::WebviewWindow, on_top: bool) {
    let _ = window.set_always_on_top(on_top);
}

#[tauri::command]
fn show_window(window: tauri::WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

#[tauri::command]
fn hide_window(window: tauri::WebviewWindow) {
    let _ = window.hide();
}

#[tauri::command]
fn close_window(window: tauri::WebviewWindow) {
    let _ = window.close();
}

/// 读取PDF文件并返回字节数组（跨平台兼容）
#[tauri::command]
fn read_pdf_file(path: String) -> Result<Vec<u8>, String> {
    fs::read(&path).map_err(|e| format!("Failed to read file '{}': {}", path, e))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            set_window_size,
            set_window_position,
            get_screen_size,
            set_always_on_top,
            show_window,
            hide_window,
            close_window,
            read_pdf_file,
        ])
        .setup(|app| {
            eprintln!("GhostReader v0.1.0 starting...");
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                eprintln!("Main window shown successfully");
            } else {
                eprintln!("ERROR: Main window not found!");
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| {
            eprintln!("GhostReader crashed: {}", e);
        });
}
