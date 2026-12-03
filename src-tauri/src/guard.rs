use std::fs;
use std::path::{Component, Path, PathBuf};

fn norm(p: &Path) -> String {
    p.to_string_lossy()
        .to_lowercase()
        .trim_end_matches(['\\', '/'])
        .to_string()
}

fn strip_unc(p: PathBuf) -> PathBuf {
    let raw = p.to_string_lossy().to_string();
    PathBuf::from(raw.strip_prefix(r"\\?\").unwrap_or(&raw))
}

/// Pengaman terakhir sebelum menyentuh file dari daftar aturan AI.
pub fn check(path: &Path, level: &str, locked: bool) -> Result<(), String> {
    check_with(path, level, locked, 3, false)
}

/// Pengaman untuk entri hasil scan disk. Boleh lebih dangkal (folder tingkat-1
/// di root drive), tapi akar drive dan folder sistem tetap ditolak.
pub fn check_drive(path: &Path, level: &str, locked: bool) -> Result<(), String> {
    check_with(path, level, locked, 1, true)
}

fn check_with(
    path: &Path,
    level: &str,
    locked: bool,
    min_depth: usize,
    drive_mode: bool,
) -> Result<(), String> {
    if level == "keep" {
        return Err("Folder ini dilindungi.".into());
    }
    if level == "careful" && locked {
        return Err("Aplikasinya sedang berjalan. Tutup dulu.".into());
    }

    let real =
        strip_unc(fs::canonicalize(path).map_err(|_| "Folder tidak bisa dibaca.".to_string())?);
    let given = strip_unc(path.to_path_buf());
    if real != given {
        return Err("Path berubah setelah dibuka (symlink atau junction).".into());
    }

    let meta = fs::symlink_metadata(path).map_err(|_| "Folder tidak bisa dibaca.".to_string())?;
    if meta.file_type().is_symlink() {
        return Err("Ini symlink.".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & REPARSE_POINT != 0 {
            return Err("Ini junction atau symlink.".into());
        }
    }

    let depth = given
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count();
    if depth < min_depth {
        return Err("Path terlalu dangkal untuk dihapus.".into());
    }

    let first = given
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .next();

    let mut protected: Vec<PathBuf> = Vec::new();
    if let Some(h) = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
    {
        for sub in ["Desktop", "Documents", "Downloads"] {
            protected.push(h.join(sub));
        }
        protected.push(h);
    }
    for var in ["APPDATA", "LOCALAPPDATA"] {
        if let Some(v) = std::env::var_os(var) {
            protected.push(PathBuf::from(v));
        }
    }
    let given_norm = norm(&given);
    for p in protected {
        if let Ok(real) = fs::canonicalize(&p) {
            if norm(&strip_unc(real)) == given_norm {
                return Err("Folder ini terlalu penting untuk dihapus.".into());
            }
        }
    }

    // Folder sistem: cek dari environment, jadi berlaku di drive mana pun.
    for var in ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"] {
        if let Some(v) = std::env::var_os(var) {
            if let Ok(real) = fs::canonicalize(&v) {
                let root = norm(&strip_unc(real));
                if given_norm == root || given_norm.starts_with(&format!("{root}\\")) {
                    return Err("Folder sistem dilindungi.".into());
                }
            }
        }
    }

    // Jaga-jaga kalau env tidak lengkap: segmen pertama bernama sistem.
    if matches!(
        first.as_deref(),
        Some("windows") | Some("program files") | Some("program files (x86)") | Some("programdata")
    ) {
        return Err("Folder sistem dilindungi.".into());
    }

    // Entri tingkat-1 di root drive: akar drive dan folder kritis tidak boleh.
    if drive_mode && depth == 1 {
        const BLOCKED: [&str; 8] = [
            "users",
            "windows",
            "program files",
            "program files (x86)",
            "programdata",
            "$recycle.bin",
            "system volume information",
            "recovery",
        ];
        if let Some(name) = first.as_deref() {
            if BLOCKED.contains(&name) {
                return Err("Folder sistem dilindungi.".into());
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn rejects_keep_level() {
        assert!(check(Path::new(r"C:\Users\x\.config\opencode"), "keep", false).is_err());
    }

    #[test]
    fn rejects_running_careful() {
        assert!(check(Path::new(r"C:\Users\x\AppData\Roaming\a\Cache"), "careful", true).is_err());
    }

    #[test]
    fn rejects_shallow_path() {
        assert!(check(Path::new(r"C:\Users"), "safe", false).is_err());
    }

    #[test]
    fn rejects_system_path() {
        assert!(check(Path::new(r"C:\Windows\Temp\x"), "safe", false).is_err());
    }

    #[test]
    fn rejects_windows_on_any_drive() {
        assert!(check(Path::new(r"D:\Windows\Temp\x"), "safe", false).is_err());
    }

    #[test]
    fn accepts_normal_deep_path() {
        let p = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_else(|_| r"C:\Users\x".into()))
            .join(".cache")
            .join("opencode");
        std::fs::create_dir_all(&p).ok();
        assert!(check(&p, "safe", false).is_ok());
    }

    #[test]
    fn drive_mode_allows_top_level_folder() {
        let p = PathBuf::from(r"D:\_ai_cleaner_test");
        std::fs::create_dir_all(&p).ok();
        assert!(check_drive(&p, "careful", false).is_ok());
    }

    #[test]
    fn drive_mode_blocks_critical_roots() {
        assert!(check_drive(Path::new(r"C:\Users"), "careful", false).is_err());
        assert!(check_drive(Path::new(r"C:\Windows"), "careful", false).is_err());
        assert!(check_drive(Path::new(r"D:\"), "careful", false).is_err());
    }
}
