#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cleaner;
mod drives;
mod guard;
mod log;
mod procs;
mod rules;
mod scanner;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(serde::Serialize, Clone)]
pub struct AppStatus {
    pub id: String,
    pub name: String,
    pub running: bool,
}

struct AppState {
    apps: Vec<rules::AppRule>,
    targets: Arc<Mutex<Vec<rules::Target>>>,
    drive_cancel: Arc<AtomicBool>,
    scanned: Arc<Mutex<HashMap<String, drives::DriveItem>>>,
}

fn running_ids(apps: &[rules::AppRule]) -> Vec<String> {
    apps.iter()
        .filter(|a| procs::running(&a.processes))
        .map(|a| a.id.clone())
        .collect()
}

#[tauri::command]
fn load_targets(state: State<AppState>) -> Vec<rules::Target> {
    let running = running_ids(&state.apps);
    let list = rules::targets(&state.apps, &running);
    *state.targets.lock().unwrap() = list.clone();
    list
}

#[tauri::command]
fn start_scan(app: AppHandle, state: State<AppState>) {
    let shared = Arc::clone(&state.targets);
    let snapshot = state.targets.lock().unwrap().clone();
    std::thread::spawn(move || {
        let mut total = 0u64;
        for target in snapshot {
            let size = scanner::size_of(Path::new(&target.path), target.kind == "file");
            total += size;
            if let Ok(mut list) = shared.lock() {
                if let Some(item) = list.iter_mut().find(|t| t.id == target.id) {
                    item.size_bytes = Some(size);
                }
            }
            let _ = app.emit(
                "scan:size",
                serde_json::json!({ "id": target.id, "size_bytes": size }),
            );
        }
        let _ = app.emit("scan:done", serde_json::json!({ "total_bytes": total }));
    });
}

#[tauri::command]
fn get_children(state: State<AppState>, target_id: String) -> Vec<scanner::Child> {
    let list = state.targets.lock().unwrap();
    match list.iter().find(|t| t.id == target_id) {
        Some(t) => scanner::children_of(Path::new(&t.path), t.kind == "file"),
        None => Vec::new(),
    }
}

#[tauri::command]
fn check_running(state: State<AppState>) -> Vec<AppStatus> {
    let mut out = Vec::new();
    let mut list = state.targets.lock().unwrap();
    for app in &state.apps {
        let running = procs::running(&app.processes);
        for t in list.iter_mut().filter(|t| t.app_id == app.id) {
            t.locked_by = if running && t.level == "careful" {
                Some(app.name.clone())
            } else {
                None
            };
        }
        out.push(AppStatus {
            id: app.id.clone(),
            name: app.name.clone(),
            running,
        });
    }
    out
}

#[tauri::command]
fn clean(app: AppHandle, state: State<AppState>, ids: Vec<String>) -> cleaner::CleanReport {
    let mut list = state.targets.lock().unwrap();
    cleaner::clean(&app, &mut list, ids)
}

#[tauri::command]
fn list_drives() -> Vec<drives::Drive> {
    drives::list()
}

#[tauri::command]
fn scan_drive(app: AppHandle, state: State<AppState>, letter: String) {
    let cancel = Arc::clone(&state.drive_cancel);
    cancel.store(false, Ordering::Relaxed);
    if let Ok(mut map) = state.scanned.lock() {
        map.clear();
    }
    let targets = state.targets.lock().unwrap().clone();
    drives::scan(app, letter, cancel, targets, Arc::clone(&state.scanned));
}

#[tauri::command]
fn cancel_drive(state: State<AppState>) {
    state.drive_cancel.store(true, Ordering::Relaxed);
}

/// Hapus entri hasil scan disk. Hanya path yang benar-benar pernah dikirim ke
/// frontend oleh scanner yang diterima, jadi UI tidak bisa menyuruh hapus path
/// sembarangan.
#[tauri::command]
fn clean_paths(app: AppHandle, state: State<AppState>, paths: Vec<String>) -> cleaner::CleanReport {
    let mut report = cleaner::CleanReport {
        freed_bytes: 0,
        failed: Vec::new(),
    };
    let total = paths.len();

    for (i, path) in paths.iter().enumerate() {
        let item = state
            .scanned
            .lock()
            .unwrap()
            .get(&path.to_lowercase())
            .cloned();

        let Some(item) = item else {
            report.failed.push(cleaner::Failure {
                id: path.clone(),
                reason: "Belum dipindai. Jalankan Pindai ulang.".into(),
            });
            continue;
        };

        match cleaner::delete_one(
            &item.path,
            &item.level,
            item.locked_by.is_some(),
            Some(item.size_bytes),
            true,
        ) {
            Ok(bytes) => {
                report.freed_bytes += bytes;
                if let Ok(mut map) = state.scanned.lock() {
                    map.remove(&path.to_lowercase());
                }
            }
            Err(reason) => report.failed.push(cleaner::Failure {
                id: path.clone(),
                reason,
            }),
        }

        let _ = app.emit(
            "clean:progress",
            serde_json::json!({ "done": i + 1, "total": total }),
        );
    }

    report
}

/// Buang bit WS_CAPTION: tanpa itu Windows tetap menyediakan tombol caption
/// bawaan (minimize/maximize/close) walau tidak digambar, jadi area kanan atas
/// masih menangkap hover dan klik.
#[cfg(windows)]
fn strip_caption(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED,
        SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    };

    let Ok(hwnd) = window.hwnd() else { return };
    unsafe {
        const WS_CAPTION: isize = 0x00C0_0000; // WS_BORDER | WS_DLGFRAME
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SetWindowLongPtrW(hwnd, GWL_STYLE, style & !WS_CAPTION);
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let rules_path = app
                .path()
                .resolve("resources/rules.json", tauri::path::BaseDirectory::Resource)
                .ok()
                .filter(|p| p.exists())
                .unwrap_or_else(|| {
                    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/rules.json")
                });

            let apps = rules::load_apps(&rules_path).unwrap_or_else(|err| {
                eprintln!("{err}");
                Vec::new()
            });
            log::record(true, "-", 0, "aplikasi dibuka");

            app.manage(AppState {
                apps,
                targets: Arc::new(Mutex::new(Vec::new())),
                drive_cancel: Arc::new(AtomicBool::new(false)),
                scanned: Arc::new(Mutex::new(HashMap::new())),
            });

            if let Some(window) = app.get_webview_window("main") {
                strip_caption(&window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_targets,
            start_scan,
            get_children,
            check_running,
            clean,
            list_drives,
            scan_drive,
            cancel_drive,
            clean_paths
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi");
}
