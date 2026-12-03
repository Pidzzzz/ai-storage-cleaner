use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Clone)]
pub struct AppRule {
    pub id: String,
    pub name: String,
    pub processes: Vec<String>,
    pub targets: Vec<TargetRule>,
}

#[derive(Deserialize, Clone)]
pub struct TargetRule {
    pub id: String,
    pub path: String,
    pub level: String,
    pub note: String,
    #[serde(default)]
    pub children: u8,
    #[serde(default = "dir_kind")]
    pub kind: String,
}

fn dir_kind() -> String {
    "dir".to_string()
}

#[derive(Deserialize)]
struct RulesFile {
    apps: Vec<AppRule>,
}

#[derive(Clone, Serialize)]
pub struct Target {
    pub id: String,
    pub name: String,
    pub app: String,
    pub app_id: String,
    pub path: String,
    pub level: String,
    pub note: String,
    pub kind: String,
    pub size_bytes: Option<u64>,
    pub children: u8,
    pub locked_by: Option<String>,
}

pub fn load_apps(path: &Path) -> Result<Vec<AppRule>, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("rules.json tidak terbaca: {e}"))?;
    let file: RulesFile =
        serde_json::from_str(&raw).map_err(|e| format!("rules.json tidak valid: {e}"))?;
    Ok(file.apps)
}

pub fn targets(apps: &[AppRule], running: &[String]) -> Vec<Target> {
    let mut out = Vec::new();
    for app in apps {
        for rule in &app.targets {
            let Some(raw) = expand(&rule.path) else { continue };
            if !raw.exists() {
                continue;
            }
            let Some((canon, shown)) = canonical(&raw) else { continue };
            let name = canon
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| rule.id.clone());
            let locked = rule.level == "careful"
                && running.iter().any(|id| id.eq_ignore_ascii_case(&app.id));
            out.push(Target {
                id: rule.id.clone(),
                name,
                app: app.name.clone(),
                app_id: app.id.clone(),
                path: shown,
                level: rule.level.clone(),
                note: rule.note.clone(),
                kind: rule.kind.clone(),
                size_bytes: None,
                children: rule.children,
                locked_by: if locked { Some(app.name.clone()) } else { None },
            });
        }
    }
    out
}

fn home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

fn appdata() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        home().map(|h| h.join(".config"))
    }
}

fn localappdata() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        home().map(|h| h.join(".local/share"))
    }
}

fn expand(pattern: &str) -> Option<PathBuf> {
    let (head, rest) = pattern.split_once('/').unwrap_or((pattern, ""));
    let base = match head {
        "{home}" => home()?,
        "{appdata}" => appdata()?,
        "{localappdata}" => localappdata()?,
        "{config}" => appdata()?,
        _ => return Some(PathBuf::from(pattern)),
    };
    let mut out = base;
    for seg in rest.split('/').filter(|s| !s.is_empty()) {
        out.push(seg);
    }
    Some(out)
}

fn canonical(path: &Path) -> Option<(PathBuf, String)> {
    let canon = std::fs::canonicalize(path).ok()?;
    let raw = canon.to_string_lossy().to_string();
    let shown = raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string();
    Some((canon, shown))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_placeholders() {
        let p = expand("{home}/.cache/opencode").unwrap();
        let h = home().unwrap();
        assert_eq!(p, h.join(".cache").join("opencode"));
    }

    #[test]
    fn ignores_unknown_placeholder() {
        let p = expand("/absolute/path").unwrap();
        assert_eq!(p, PathBuf::from("/absolute/path"));
    }
}
