use crate::rules::Target;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone)]
pub struct Drive {
    pub letter: String,
    pub total: u64,
    pub free: u64,
}

#[derive(Serialize, Clone)]
pub struct DriveItem {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub level: String,
    pub note: String,
    pub locked_by: Option<String>,
}

pub fn list() -> Vec<Drive> {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let mut out: Vec<Drive> = disks
        .iter()
        .filter(|d| d.total_space() > 0)
        .map(|d| Drive {
            letter: d
                .mount_point()
                .to_string_lossy()
                .trim_end_matches(['\\', '/'])
                .to_string(),
            total: d.total_space(),
            free: d.available_space(),
        })
        .collect();
    out.sort_by(|a, b| a.letter.cmp(&b.letter));
    out.dedup_by(|a, b| a.letter == b.letter);
    out
}

/// Ukur isi tiap entri tingkat-1 sebuah drive, kirim satu per satu lewat event.
pub fn scan(
    app: AppHandle,
    letter: String,
    cancel: Arc<AtomicBool>,
    targets: Vec<Target>,
    scanned: Arc<Mutex<HashMap<String, DriveItem>>>,
) {
    std::thread::spawn(move || {
        let root = PathBuf::from(format!("{}\\", letter));
        let Ok(entries) = fs::read_dir(&root) else {
            let _ = app.emit("drive:done", serde_json::json!({ "letter": letter, "total": 0, "count": 0 }));
            return;
        };

        let mut total = 0u64;
        let mut count = 0usize;

        for entry in entries.flatten() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let path = entry.path();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if is_reparse(&path) {
                continue;
            }
            let (size_bytes, cancelled) = crate::scanner::size_of_cancellable(&path, !is_dir, &cancel);
            if cancelled {
                break;
            }
            total += size_bytes;
            count += 1;

            let path_str = path.to_string_lossy().to_string();
            let (level, note, locked_by) = classify(&path_str, &targets);
            let item = DriveItem {
                name: entry.file_name().to_string_lossy().to_string(),
                path: path_str,
                is_dir,
                size_bytes,
                level,
                note,
                locked_by,
            };
            if let Ok(mut map) = scanned.lock() {
                map.insert(item.path.to_lowercase(), item.clone());
            }
            let _ = app.emit(
                "drive:item",
                serde_json::json!({ "letter": letter, "item": item }),
            );
        }

        let _ = app.emit(
            "drive:done",
            serde_json::json!({ "letter": letter, "total": total, "count": count }),
        );
    });
}

/// Label untuk entri drive: kalau cocok dengan aturan AI pakai label aturan itu,
/// kalau tidak dikenal tetap konservatif (Hati-hati).
fn classify(path: &str, targets: &[Target]) -> (String, String, Option<String>) {
    let p = path.to_lowercase();
    for t in targets {
        let tp = t.path.to_lowercase();
        if p == tp || p.starts_with(&format!("{tp}\\")) {
            return (t.level.clone(), t.note.clone(), t.locked_by.clone());
        }
        if tp.starts_with(&format!("{p}\\")) {
            return (
                "careful".to_string(),
                format!("Berisi folder AI: {}.", t.name),
                None,
            );
        }
    }
    (
        "careful".to_string(),
        "Folder tidak dikenal. Dianggap Hati-hati.".to_string(),
        None,
    )
}

/// Junction/symlink di root drive (mis. `C:\Documents and Settings`) bisa
/// menghitung isi folder yang sama dua kali.
fn is_reparse(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else { return true };
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}
