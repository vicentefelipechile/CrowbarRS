//! Crowbar++ FileManager utilities not tied to the GUI.

use anyhow::{bail, Result};
use std::path::{Component, Path, PathBuf};

fn normalize_seps(s: &str) -> String {
    s.replace('\\', "/")
}

fn is_invalid_path_char(c: char) -> bool {
    (c as u32) < 32 || matches!(c, '"' | '<' | '>' | '|')
}

/// FileManager.ReadNullTerminatedString (bytes up to the first NUL).
pub fn read_null_terminated_string(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// FileManager.ReadKeyValueToken: skip whitespace and `//`-style
/// comment lines, then return a quoted string, `{`/`}` or bare token,
/// advancing `buffer` past what was consumed.
pub fn read_key_value_token(buffer: &mut String) -> String {
    loop {
        *buffer = buffer.trim_start().to_string();
        if buffer.starts_with('/') {
            if let Some(pos) = buffer[1..].find('\n') {
                *buffer = buffer[1 + pos + 1..].to_string();
                continue;
            }
            buffer.clear();
            break;
        }
        break;
    }
    if buffer.is_empty() {
        return String::new();
    }
    if buffer.starts_with('"') {
        if let Some(pos) = buffer[1..].find('"') {
            let tok = buffer[1..1 + pos].to_string();
            *buffer = buffer[1 + pos + 1..].to_string();
            return tok;
        }
        return String::new();
    }
    if buffer.starts_with('{') || buffer.starts_with('}') {
        let tok = buffer[..1].to_string();
        *buffer = buffer[1..].to_string();
        return tok;
    }
    let end = buffer
        .find(|c| c == '"' || c == '{' || c == '}')
        .unwrap_or(buffer.len());
    let first_part = &buffer[..end];
    let tok = first_part
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_string();
    let skip = tok.len().min(buffer.len());
    *buffer = buffer[skip..].to_string();
    tok
}

/// FileManager.ReadKeyValueLine: split a line on quotes; returns
/// (key, value, true) when the line has a value, (line, line, false)
/// otherwise.
pub fn read_key_value_line(line: &str) -> (String, String, bool) {
    let parts: Vec<&str> = line.split('"').filter(|s| !s.is_empty()).collect();
    match parts.len() {
        3 => (parts[0].to_string(), parts[2].to_string(), true),
        2 => (parts[0].to_string(), parts[1].to_string(), true),
        1 => (parts[0].to_string(), parts[0].to_string(), false),
        _ => (line.to_string(), line.to_string(), false),
    }
}

/// FileManager.CreatePath.
pub fn create_path(path: &str) -> Result<()> {
    if !Path::new(path).is_dir() {
        std::fs::create_dir_all(path)?;
    }
    Ok(())
}

/// FileManager.PathExistsAfterTryToCreate.
pub fn path_exists_after_try_to_create(path: &str) -> bool {
    if !Path::new(path).is_dir() {
        let _ = std::fs::create_dir_all(path);
    }
    Path::new(path).is_dir()
}

/// GetPathFileNameWithoutExtension: GetPath(path) + GetFileNameWithoutExtension.
pub fn get_path_file_name_without_extension(path_file_name: &str) -> String {
    let path = crate::filenames::get_path(path_file_name);
    let stem = crate::filenames::get_file_name_without_extension(path_file_name);
    if path.is_empty() {
        stem
    } else if stem.is_empty() {
        path
    } else {
        format!("{}/{}", path, stem)
    }
}

fn lexical_absolute(path: &str) -> String {
    let normalized = normalize_seps(path);
    let joined = if Path::new(&normalized).is_absolute() {
        PathBuf::from(&normalized)
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(&normalized)
    };
    let mut out: Vec<Component> = Vec::new();
    for c in joined.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(out.last(), Some(Component::Normal(_))) {
                    out.pop();
                }
            }
            other => out.push(other),
        }
    }
    let mut p = PathBuf::new();
    for c in out {
        p.push(c.as_os_str());
    }
    normalize_seps(&p.to_string_lossy())
}

/// FileManager.GetCleanPath.
pub fn get_clean_path(given_path: &str, return_full_path: bool) -> String {
    let mut text: String = given_path
        .chars()
        .filter(|c| !is_invalid_path_char(*c))
        .collect();
    if return_full_path {
        let candidate = normalize_seps(&text);
        if Path::new(&candidate).is_absolute() {
            text = lexical_absolute(&candidate);
        } else {
            text = text.replace(':', "");
        }
    }
    while text.ends_with('/') || text.ends_with('\\') {
        text.pop();
    }
    text
}

/// FileManager.GetTestedPath: append (1), (2)... when the directory exists.
pub fn get_tested_path(path: &str) -> String {
    let mut text = path.to_string();
    let mut num = 1usize;
    while Path::new(&text).is_dir() {
        text = format!("{}({})", path, num);
        num += 1;
    }
    text
}

/// FileManager.GetTestedPathFileName: append (1), (2)... before the
/// extension when the file exists.
pub fn get_tested_path_file_name(path_file_name: &str) -> String {
    let mut text = path_file_name.to_string();
    let base = get_path_file_name_without_extension(path_file_name);
    let ext = crate::filenames::get_extension(path_file_name);
    let mut num = 1usize;
    while Path::new(&text).exists() {
        text = format!("{}({}){}", base, num, ext);
        num += 1;
    }
    text
}

/// FileManager.GetLongestExtantPath: returns (extant_path, top_nonextant).
pub fn get_longest_extant_path(path: &str) -> (String, String) {
    let mut i_path = path.to_string();
    let mut top_nonextant = String::new();
    loop {
        if !i_path.is_empty() && !Path::new(&i_path).is_dir() {
            top_nonextant = i_path.clone();
            let up = crate::filenames::get_path(&i_path);
            if up != i_path {
                i_path = up;
                continue;
            }
            i_path = String::new();
        }
        break;
    }
    (i_path, top_nonextant)
}

/// FileManager.GetTopFolderPath.
pub fn get_top_folder_path(path_file_name: &str) -> String {
    if crate::filenames::get_path(path_file_name).is_empty() {
        return String::new();
    }
    let norm = normalize_seps(path_file_name);
    let parts: Vec<&str> = norm.split('/').collect();
    let is_abs = norm.starts_with('/')
        || (norm.len() >= 3
            && norm.as_bytes()[1] == b':'
            && norm.as_bytes()[2] == b'/');
    if !is_abs {
        parts.first().copied().unwrap_or("").to_string()
    } else {
        format!(
            "{}/{}",
            parts.first().copied().unwrap_or(""),
            parts.get(1).copied().unwrap_or("")
        )
    }
}

/// FileManager.DeleteEmptySubpath: recursively delete empty subfolders
/// (post-order) and return the last deleted path, or "".
pub fn delete_empty_subpath(full_path: &str) -> String {
    fn rec(dir: &Path) -> String {
        let mut result = String::new();
        let Ok(rd) = std::fs::read_dir(dir) else {
            return result;
        };
        let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in &entries {
            if p.is_dir() {
                result = rec(p);
            }
        }
        let empty = std::fs::read_dir(dir)
            .map(|mut rd| rd.next().is_none())
            .unwrap_or(false);
        if empty && std::fs::remove_dir(dir).is_ok() {
            result = dir.to_string_lossy().into_owned();
        }
        result
    }
    if full_path.is_empty() {
        return String::new();
    }
    rec(Path::new(full_path))
}

/// FileManager.CopyFolder.
pub fn copy_folder(source: &Path, destination: &Path, overwrite: bool) -> Result<()> {
    if !source.is_dir() {
        bail!("copy source folder does not exist: {}", source.display());
    }
    std::fs::create_dir_all(destination)?;
    for e in std::fs::read_dir(source)? {
        let e = e?;
        let p = e.path();
        let to = destination.join(e.file_name());
        if p.is_dir() {
            copy_folder(&p, &to, overwrite)?;
        } else if p.is_file() {
            if to.exists() && !overwrite {
                bail!("destination file already exists: {}", to.display());
            }
            std::fs::copy(&p, &to)?;
        }
    }
    Ok(())
}

/// FileManager.GetFolderSize: recursive total bytes (0 on error).
pub fn get_folder_size(folder: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(folder) else {
        return 0;
    };
    let mut total = 0u64;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            total += get_folder_size(&p);
        } else if let Ok(md) = e.metadata() {
            total += md.len();
        }
    }
    total
}

/// FileManager.GetFolderFiles: files directly inside a folder matching
/// a `*.ext` pattern (case-insensitive extension) or a plain `*`
/// wildcard pattern.
pub fn get_folder_files(folder: &Path, pattern: &str) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let matched = if let Some(ext) = pattern.strip_prefix("*.") {
            !ext.contains('*')
                && crate::filenames::get_extension(&name).to_lowercase() == format!(".{}", ext.to_lowercase())
        } else if pattern == "*" {
            true
        } else if let Some(prefix) = pattern.strip_suffix('*') {
            name.to_lowercase().starts_with(&prefix.to_lowercase())
        } else {
            name.eq_ignore_ascii_case(pattern)
        };
        if matched {
            out.push(p.to_string_lossy().into_owned());
        }
    }
    out.sort();
    out
}

/// FileManager.GetRelativePathFileName: relative path from `from_path`
/// to `to_path` (URI MakeRelativeUri semantics, trimmed of `./`).
pub fn get_relative_path_file_name(from_path: &str, to_path: &str) -> String {
    if from_path.is_empty() {
        return to_path.to_string();
    }
    let from = lexical_absolute(from_path);
    let from = from.trim_end_matches('/').to_string();
    let to = lexical_absolute(to_path);
    let to = to.trim_end_matches('/').to_string();
    let from_parts: Vec<&str> = from.split('/').filter(|s| !s.is_empty()).collect();
    let to_parts: Vec<&str> = to.split('/').filter(|s| !s.is_empty()).collect();
    let mut common = 0usize;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    let mut rel: Vec<String> = Vec::new();
    for _ in common..from_parts.len() {
        rel.push("..".to_string());
    }
    for p in &to_parts[common..] {
        rel.push((*p).to_string());
    }
    let mut text = rel.join("/");
    if text.starts_with("./") {
        text = text[2..].to_string();
    }
    text
}
