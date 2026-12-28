//! OptionsUserControl / MainForm dropped or opened file dispatch
//! (SetDroppedPathFileName, SetDroppedUrlText, SetMdlDrop,
//! SetFolderDrop), driven by persisted AutoOpen / DragAndDrop options.

use crate::settings::Settings;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct DropResult {
    pub action: String,
    pub tab: String,
    /// Field values to assign, e.g. ("decompile_mdl", path).
    pub values: Vec<(String, String)>,
}

fn norm(s: &str) -> String {
    let s = s.trim();
    match s.to_lowercase().as_str() {
        "unpack" => "unpack".to_string(),
        "publish" => "publish".to_string(),
        "preview" => "preview".to_string(),
        "decompile" => "decompile".to_string(),
        "view" => "view".to_string(),
        "compile" => "compile".to_string(),
        "pack" => "pack".to_string(),
        "download" => "download".to_string(),
        "edit" => "edit".to_string(),
        "setUpGames" | "setupgames" => "setupgames".to_string(),
        _ => "unknown".to_string(),
    }
}

fn cur_is(current_tab: Option<&str>, name: &str) -> bool {
    current_tab
        .map(|t| t.trim().eq_ignore_ascii_case(name))
        .unwrap_or(false)
}

fn dir_has_ext(dir: &Path, exts: &[&str]) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return false;
    };
    rd.flatten().any(|e| {
        let p = e.path();
        p.is_file()
            && p.extension()
                .map(|x| {
                    let x = x.to_string_lossy().to_lowercase();
                    exts.iter().any(|e| *e == x)
                })
                .unwrap_or(false)
    })
}

/// MainForm.SetDroppedUrlText: any dropped URL/text goes to Download.
pub fn resolve_drop_url_text(url: &str) -> DropResult {
    DropResult {
        action: "download".to_string(),
        tab: "download".to_string(),
        values: vec![("download_item_url".to_string(), url.to_string())],
    }
}

/// MainForm.SetDroppedPathFileName.
/// `set_via_auto_open` = true for a path passed when opening the app
/// (command-line argument); false for a drag-and-drop.
pub fn resolve_drop_path(
    path: &Path,
    set_via_auto_open: bool,
    current_tab: Option<&str>,
    settings: &Settings,
) -> DropResult {
    let path_s = path.to_string_lossy().into_owned();
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    let unknown = || DropResult {
        action: "unknown".to_string(),
        tab: String::new(),
        values: Vec::new(),
    };
    match ext.as_str() {
        ".url" => {
            let Ok(text) = std::fs::read_to_string(path) else {
                return unknown();
            };
            let mut lines = text.lines();
            if lines.next().map(|l| l.trim()) != Some("[InternetShortcut]") {
                return unknown();
            }
            for l in text.lines() {
                if let Some(url) = l.strip_prefix("URL=") {
                    return resolve_drop_url_text(url.trim());
                }
            }
            unknown()
        }
        ".vpk" | ".gma" => {
            let is_vpk = ext == ".vpk";
            let action = if !set_via_auto_open {
                if cur_is(current_tab, "unpack") {
                    "unpack".to_string()
                } else if !cur_is(current_tab, "publish") {
                    norm(if is_vpk {
                        &settings.opt_drag_vpk_action
                    } else {
                        &settings.opt_drag_gma_action
                    })
                } else {
                    "publish".to_string()
                }
            } else if if is_vpk {
                settings.opt_auto_vpk
            } else {
                settings.opt_auto_gma
            } {
                norm(if is_vpk {
                    &settings.opt_auto_vpk_action
                } else {
                    &settings.opt_auto_gma_action
                })
            } else {
                "unknown".to_string()
            };
            match action.as_str() {
                "unpack" => DropResult {
                    action,
                    tab: "unpack".to_string(),
                    values: vec![("unpack_package".to_string(), path_s)],
                },
                "publish" => DropResult {
                    action,
                    tab: "publish".to_string(),
                    values: vec![("publish_content".to_string(), path_s)],
                },
                _ => unknown(),
            }
        }
        ".fpx" => {
            let action = if set_via_auto_open {
                if settings.opt_auto_fpx {
                    "unpack".to_string()
                } else {
                    "unknown".to_string()
                }
            } else {
                "unpack".to_string()
            };
            if action == "unpack" {
                DropResult {
                    action,
                    tab: "unpack".to_string(),
                    values: vec![("unpack_package".to_string(), path_s)],
                }
            } else {
                unknown()
            }
        }
        ".mdl" => {
            let mut values: Vec<(String, String)> = Vec::new();
            let mut push = |k: &str| values.push((k.to_string(), path_s.clone()));
            let mut drag_setup = |values: &mut Vec<(String, String)>| {
                if settings.opt_drag_mdl_preview {
                    values.push(("preview_mdl".to_string(), path_s.clone()));
                }
                if settings.opt_drag_mdl_decompile {
                    values.push(("decompile_mdl".to_string(), path_s.clone()));
                }
                if settings.opt_drag_mdl_view {
                    values.push(("view_mdl".to_string(), path_s.clone()));
                }
            };
            let action = if set_via_auto_open {
                if settings.opt_auto_mdl {
                    if settings.opt_auto_mdl_preview {
                        push("preview_mdl");
                    }
                    if settings.opt_auto_mdl_decompile {
                        push("decompile_mdl");
                    }
                    if settings.opt_auto_mdl_view {
                        push("view_mdl");
                    }
                    norm(&settings.opt_auto_mdl_action)
                } else {
                    "unknown".to_string()
                }
            } else if cur_is(current_tab, "preview") {
                push("preview_mdl");
                if settings.opt_drag_mdl_preview {
                    drag_setup(&mut values);
                }
                "preview".to_string()
            } else if cur_is(current_tab, "decompile") {
                push("decompile_mdl");
                if settings.opt_drag_mdl_decompile {
                    drag_setup(&mut values);
                }
                "decompile".to_string()
            } else if cur_is(current_tab, "view") {
                push("view_mdl");
                if settings.opt_drag_mdl_view {
                    drag_setup(&mut values);
                }
                "view".to_string()
            } else {
                drag_setup(&mut values);
                norm(&settings.opt_drag_mdl_action)
            };
            let tab = match action.as_str() {
                "preview" => "preview",
                "decompile" => "decompile",
                "view" => "view",
                _ => "",
            };
            DropResult {
                action,
                tab: tab.to_string(),
                values,
            }
        }
        ".qc" => {
            let action = if set_via_auto_open {
                if settings.opt_auto_qc {
                    "compile".to_string()
                } else {
                    "unknown".to_string()
                }
            } else {
                "compile".to_string()
            };
            if action == "compile" {
                DropResult {
                    action,
                    tab: "compile".to_string(),
                    values: vec![("compile_qc".to_string(), path_s)],
                }
            } else {
                unknown()
            }
        }
        ".bmp" | ".gif" | ".jpeg" | ".jpg" | ".png" | ".wmf" => DropResult {
            action: "publish".to_string(),
            tab: "publish".to_string(),
            values: vec![("publish_preview".to_string(), path_s)],
        },
        _ => {
            // SetFolderDrop.
            let mut action;
            let mut tab_override = false;
            if set_via_auto_open {
                action = norm(&settings.opt_auto_folder_action);
            } else if cur_is(current_tab, "publish") {
                action = "publish".to_string();
                tab_override = true;
            } else if cur_is(current_tab, "unpack") {
                action = "unpack".to_string();
                tab_override = true;
            } else if cur_is(current_tab, "decompile") {
                action = "decompile".to_string();
                tab_override = true;
            } else if cur_is(current_tab, "compile") {
                action = "compile".to_string();
                tab_override = true;
            } else if cur_is(current_tab, "pack") {
                action = "pack".to_string();
                tab_override = true;
            } else {
                action = norm(&settings.opt_drag_folder_action);
            }
            if !tab_override && path.is_dir() {
                // SourcePackage.GetListOfPackageExtensions + mdl/qc sniff.
                if dir_has_ext(path, &["apk", "fpx", "gma", "vpk"]) {
                    action = "unpack".to_string();
                } else if dir_has_ext(path, &["mdl"]) {
                    action = "decompile".to_string();
                } else if dir_has_ext(path, &["qc"]) {
                    action = "compile".to_string();
                }
            }
            match action.as_str() {
                "unpack" => DropResult {
                    action,
                    tab: "unpack".to_string(),
                    values: vec![("unpack_package".to_string(), path_s)],
                },
                "decompile" => DropResult {
                    action,
                    tab: "decompile".to_string(),
                    values: vec![("decompile_mdl".to_string(), path_s)],
                },
                "compile" => DropResult {
                    action,
                    tab: "compile".to_string(),
                    values: vec![("compile_qc".to_string(), path_s)],
                },
                "pack" => DropResult {
                    action,
                    tab: "pack".to_string(),
                    values: vec![("pack_input".to_string(), path_s)],
                },
                "publish" => DropResult {
                    action,
                    tab: "publish".to_string(),
                    values: vec![("publish_content".to_string(), path_s)],
                },
                _ => unknown(),
            }
        }
    }
}
