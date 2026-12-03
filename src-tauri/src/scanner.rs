use jwalk::WalkDir;
use serde::Serialize;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Serialize, Clone)]
pub struct Child {
    pub name: String,
    pub size_bytes: u64,
}

pub fn size_of(path: &Path, is_file: bool) -> u64 {
    if is_file {
        return fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    WalkDir::new(path)
        .skip_hidden(false)
        .follow_links(false)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.metadata().map(|m| m.len()).unwrap_or(0))
        .sum()
}

/// Sama seperti `size_of`, tapi berhenti di tengah jalan bila `cancel` diset.
/// Mengembalikan (ukuran terbaca sejauh ini, apakah dibatalkan).
pub fn size_of_cancellable(path: &Path, is_file: bool, cancel: &AtomicBool) -> (u64, bool) {
    if is_file {
        return (fs::metadata(path).map(|m| m.len()).unwrap_or(0), false);
    }
    let mut total = 0u64;
    for (i, entry) in WalkDir::new(path)
        .skip_hidden(false)
        .follow_links(false)
        .into_iter()
        .enumerate()
    {
        if i % 512 == 0 && cancel.load(Ordering::Relaxed) {
            return (total, true);
        }
        let Ok(entry) = entry else { continue };
        if entry.file_type().is_file() {
            total += entry.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    (total, false)
}

pub fn children_of(path: &Path, is_file: bool) -> Vec<Child> {
    if is_file {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(path) else { return Vec::new() };
    let mut out: Vec<Child> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| {
            let p = entry.path();
            let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
            Child {
                name: entry.file_name().to_string_lossy().to_string(),
                size_bytes: size_of(&p, !is_dir),
            }
        })
        .collect();
    out.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    out.truncate(12);
    out
}
