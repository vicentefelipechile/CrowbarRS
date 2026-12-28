//! Crowbar++ GameApp: run the game's executable with
//! `-game "<game dir>" <GameAppOptions>` after checking the executable
//! exists.

use anyhow::{bail, Result};
use std::path::Path;
use std::process::Command;

/// Split a Windows-style options string into arguments (quotes group
/// spaces; `\"` yields a literal quote). Used for GameAppOptions.
pub fn split_command_line(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            '\\' => {
                if let Some(&next) = chars.peek() {
                    if next == '"' {
                        chars.next();
                        cur.push('"');
                        has_token = true;
                        continue;
                    }
                }
                cur.push('\\');
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    out.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            c => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        out.push(cur);
    }
    out
}

/// GameAppInputsAreOkay preflight: the executable must exist.
pub fn check_game_app_inputs(game_app_path: &Path) -> Result<()> {
    if !game_app_path.exists() {
        bail!(
            "The game's executable, \"{}\", does not exist.",
            game_app_path.display()
        );
    }
    Ok(())
}

/// Resolve the `-game` argument as FileManager.GetPath(gamePathFileName):
/// the folder containing gameinfo.txt when a file is given, or the
/// folder itself.
pub fn game_dir_for_arg(game_path: &Path) -> std::path::PathBuf {
    if game_path.is_file() {
        game_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::path::PathBuf::from("."))
    } else {
        game_path.to_path_buf()
    }
}

/// Run the game executable. `app_id` sets SteamAppId/SteamGameId
/// (App.SetSteamAppId) when non-empty.
pub fn run_game_app(
    game_path: &Path,
    game_app_path: &Path,
    game_app_options: &str,
    app_id: &str,
    extra: &[String],
) -> Result<()> {
    check_game_app_inputs(game_app_path)?;
    let game_dir = game_dir_for_arg(game_path);
    let mut cmd = Command::new(game_app_path);
    cmd.arg("-game").arg(&game_dir);
    let mut args = split_command_line(game_app_options);
    args.extend(extra.iter().cloned());
    cmd.args(&args);
    if !app_id.trim().is_empty() && app_id.trim() != "0" {
        cmd.env("SteamAppId", app_id.trim());
        cmd.env("SteamGameId", app_id.trim());
    }
    let status = cmd
        .status()
        .map_err(|e| anyhow::anyhow!("could not run game executable: {}", e))?;
    if !status.success() {
        bail!("game executable exited with {}", status);
    }
    Ok(())
}
