use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedAppManifest {
    pub app_id: String,
    pub name: String,
    pub install_dir: String,
    pub state_flags: u64,
    pub last_updated: Option<String>,
}

/// Extracts all library root paths listed in a Steam `libraryfolders.vdf` file.
pub fn parse_library_folders(content: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for line in content.lines() {
        if let Some((key, value)) = parse_kv_line(line) {
            if key.eq_ignore_ascii_case("path") && !value.is_empty() {
                let normalized = value.replace("\\\\", "\\");
                paths.push(PathBuf::from(normalized));
            }
        }
    }
    paths
}

/// Parses a Steam `appmanifest_<appid>.acf` file into structured fields.
pub fn parse_app_manifest(content: &str) -> Option<ParsedAppManifest> {
    let mut fields: HashMap<String, String> = HashMap::new();
    for line in content.lines() {
        if let Some((key, value)) = parse_kv_line(line) {
            fields.insert(key.to_lowercase(), value);
        }
    }

    let app_id = fields.remove("appid")?.trim().to_string();
    let name = fields.remove("name")?.trim().to_string();
    let install_dir = fields.remove("installdir")?.trim().to_string();
    let state_flags = fields
        .get("stateflags")
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let last_updated = fields.remove("lastupdated");

    if app_id.is_empty() || name.is_empty() || install_dir.is_empty() {
        return None;
    }

    Some(ParsedAppManifest {
        app_id,
        name,
        install_dir,
        state_flags,
        last_updated,
    })
}

fn parse_kv_line(line: &str) -> Option<(String, String)> {
    let trimmed = line.trim();
    if !trimmed.starts_with('"') {
        return None;
    }

    let mut tokens = Vec::new();
    let mut chars = trimmed.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            let mut buf = String::new();
            let mut escaped = false;
            for next in chars.by_ref() {
                if escaped {
                    buf.push(next);
                    escaped = false;
                } else if next == '\\' {
                    escaped = true;
                } else if next == '"' {
                    break;
                } else {
                    buf.push(next);
                }
            }
            tokens.push(buf);
            if tokens.len() == 2 {
                break;
            }
        }
    }

    if tokens.len() == 2 {
        Some((tokens.remove(0), tokens.remove(0)))
    } else {
        None
    }
}
