//! Crowbar++ GameInfoTxtFile: temporarily insert a `Game` entry as the
//! first entry of `FileSystem { SearchPaths { ... } }`, keeping a backup
//! (`gameinfo_<newGamePath>.txt`) and restoring it afterwards.

use anyhow::Result;
use std::path::{Path, PathBuf};

/// Path.Combine(dir, stem + "_" + newGamePath + ext).
pub fn backup_path(gameinfo_path: &Path, new_game_path: &str) -> PathBuf {
    let parent = gameinfo_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let stem = gameinfo_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "gameinfo".to_string());
    let ext = gameinfo_path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    parent.join(format!("{}_{}{}", stem, new_game_path, ext))
}

struct Scanner<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(text: &'a str) -> Self {
        Self { text, pos: 0 }
    }

    /// FileManager.ReadKeyValueToken.
    fn next_token(&mut self) -> String {
        loop {
            while self.pos < self.text.len() {
                let c = self.text[self.pos..].chars().next().unwrap();
                if c.is_whitespace() {
                    self.pos += c.len_utf8();
                } else {
                    break;
                }
            }
            if self.text[self.pos..].starts_with('/') {
                if let Some(nl) = self.text[self.pos + 1..].find('\n') {
                    self.pos += 1 + nl + 1;
                    continue;
                }
                self.pos = self.text.len();
                return String::new();
            }
            break;
        }
        if self.pos >= self.text.len() {
            return String::new();
        }
        let rest = &self.text[self.pos..];
        if rest.starts_with('"') {
            if let Some(end) = rest[1..].find('"') {
                let tok = rest[1..1 + end].to_string();
                self.pos += 1 + end + 1;
                return tok;
            }
            return String::new();
        }
        if rest.starts_with('{') || rest.starts_with('}') {
            let tok = rest[..1].to_string();
            self.pos += 1;
            return tok;
        }
        // C#: Split('"', '{', '}')[0] then Split() default whitespace [0],
        // advancing by the token length from the current buffer start.
        let end = rest
            .find(|c| c == '"' || c == '{' || c == '}')
            .unwrap_or(rest.len());
        let first_part = &rest[..end];
        let tok = first_part
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        self.pos += tok.len();
        tok
    }
}

/// Return the modified gameinfo text when a new `Game` line must be
/// inserted, or None when the file already begins SearchPaths with
/// `Game <new_game_path>` or is not a GameInfo/SearchPaths file.
pub fn insert_game_search_path(text: &str, new_game_path: &str) -> Option<String> {
    let mut sc = Scanner::new(text);
    if sc.next_token() != "GameInfo" {
        return None;
    }
    if sc.next_token() != "{" {
        return None;
    }
    loop {
        let t = sc.next_token();
        if t.is_empty() {
            return None;
        }
        if t != "FileSystem" {
            continue;
        }
        if sc.next_token() != "{" {
            return None;
        }
        loop {
            let t = sc.next_token();
            if t.is_empty() {
                return None;
            }
            if t != "SearchPaths" {
                continue;
            }
            if sc.next_token() != "{" {
                return None;
            }
            let prefix_end = sc.pos;
            let prefix = &text[..prefix_end];
            let past = &text[prefix_end..];
            let first = sc.next_token();
            let second = sc.next_token();
            if first == "Game" && second == new_game_path {
                return None;
            }
            // MakeBackupOfGameInfoFile + WriteModifiedFile: prefix ending
            // after "{", newline, Game line, then the untouched past text.
            let mut out = String::with_capacity(text.len() + new_game_path.len() + 24);
            out.push_str(prefix);
            out.push('\n');
            out.push_str("\t\t\tGame\t\t\t\t");
            out.push_str(new_game_path);
            out.push_str(past);
            return Some(out);
        }
    }
}

/// GameInfoTxtFile.WriteNewGamePath. Makes the backup copy first (once,
/// same as the ++: it only copies when the backup does not exist yet)
/// and writes the modified file when needed. Returns true if modified.
pub fn write_new_game_path(gameinfo_path: &Path, new_game_path: &str) -> Result<bool> {
    if !gameinfo_path.is_file() {
        return Ok(false);
    }
    let backup = backup_path(gameinfo_path, new_game_path);
    if !backup.exists() {
        if let Some(parent) = backup.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(gameinfo_path, &backup)?;
    }
    let text = std::fs::read_to_string(gameinfo_path)?;
    let Some(modified) = insert_game_search_path(&text, new_game_path) else {
        return Ok(false);
    };
    std::fs::write(gameinfo_path, modified)?;
    Ok(true)
}

/// GameInfoTxtFile.RestoreGameInfoFile: restore from the backup created
/// by write_new_game_path and delete the backup.
pub fn restore_game_info_file(gameinfo_path: &Path, new_game_path: &str) -> Result<bool> {
    let backup = backup_path(gameinfo_path, new_game_path);
    if !backup.is_file() {
        return Ok(false);
    }
    std::fs::copy(&backup, gameinfo_path)?;
    std::fs::remove_file(&backup)?;
    Ok(true)
}
