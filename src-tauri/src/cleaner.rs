use crate::{guard, log, rules::Target};
use serde::Serialize;
use std::path::Path;
use tauri::{AppHandle, Emitter};

#[derive(Serialize)]
pub struct Failure {
    pub id: String,
    pub reason: String,
}

#[derive(Serialize)]
pub struct CleanReport {
    pub freed_bytes: u64,
    pub failed: Vec<Failure>,
}

pub fn clean(app: &AppHandle, list: &mut Vec<Target>, ids: Vec<String>) -> CleanReport {
    let mut freed_bytes = 0u64;
    let mut failed = Vec::new();
    let total = ids.len();

    for (i, id) in ids.iter().enumerate() {
        let Some(idx) = list.iter().position(|t| &t.id == id) else {
            failed.push(Failure {
                id: id.clone(),
                reason: "Folder tidak dikenal.".into(),
            });
            continue;
        };
        let target = list[idx].clone();

        match delete_one(
            &target.path,
            &target.level,
            target.locked_by.is_some(),
            target.size_bytes,
            false,
        ) {
            Ok(bytes) => {
                freed_bytes += bytes;
                list.remove(idx);
            }
            Err(reason) => failed.push(Failure { id: id.clone(), reason }),
        }

        let _ = app.emit(
            "clean:progress",
            serde_json::json!({ "done": i + 1, "total": total }),
        );
    }

    CleanReport { freed_bytes, failed }
}

/// Hapus satu path setelah lolos guard, ke Recycle Bin, dan dicatat ke log.
pub fn delete_one(
    path: &str,
    level: &str,
    locked: bool,
    known_size: Option<u64>,
    drive_mode: bool,
) -> Result<u64, String> {
    let target = Path::new(path);
    if drive_mode {
        guard::check_drive(target, level, locked)?;
    } else {
        guard::check(target, level, locked)?;
    }
    let size = known_size.unwrap_or_else(|| crate::scanner::size_of(target, !target.is_dir()));

    match trash::delete(target) {
        Ok(()) => {
            log::record(true, path, size, "dipindah ke Recycle Bin");
            Ok(size)
        }
        Err(err) => {
            let reason = reason_of(&err);
            log::record(false, path, 0, &reason);
            Err(reason)
        }
    }
}

fn reason_of(err: &trash::Error) -> String {
    let text = err.to_string().to_lowercase();
    let in_use = text.contains("in use by another process")
        || text.contains("0x80270028")
        || text.contains("sharing violation")
        || text.contains("0x80070020");
    if in_use {
        "Sedang dipakai aplikasi lain. Tutup aplikasinya lalu coba lagi.".into()
    } else if text.contains("denied") || text.contains("akses") || text.contains("0x80070005") {
        "Akses ditolak. Tutup aplikasi yang memakainya lalu coba lagi.".into()
    } else if text.contains("recycle") || text.contains("bin") {
        "Recycle Bin tidak bisa dipakai. Periksa pengaturannya.".into()
    } else {
        "Gagal dipindah ke Recycle Bin.".into()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn trash_memindahkan_folder_sementara() {
        let dir = std::env::temp_dir().join("ai-storage-cleaner-trash-test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("catatan.txt"), b"uji").unwrap();
        let result = trash::delete(&dir);
        assert!(result.is_ok(), "trash gagal: {:?}", result.err());
        assert!(!dir.exists(), "folder masih ada setelah dipindah");
    }
}

