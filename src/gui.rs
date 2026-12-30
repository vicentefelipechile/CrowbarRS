use crate::sound::{self, Sfx};
use crate::{decompile, packages, patch::PatchOptions, settings::Settings, tools};
use eframe::egui;
#[allow(unused_imports)]
use egui_phosphor::regular as ph;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

// CrowbarRS "Foundry" palette: deep graphite surfaces, molten crowbar
// orange accent and a cold steel-cyan highlight.
const BG_APP: egui::Color32 = egui::Color32::from_rgb(10, 14, 20);
const BG_PANEL: egui::Color32 = egui::Color32::from_rgb(13, 18, 26);
const BG_CARD: egui::Color32 = egui::Color32::from_rgb(19, 25, 35);
const BG_CARD_TOP: egui::Color32 = egui::Color32::from_rgb(25, 33, 46);
const BG_FIELD: egui::Color32 = egui::Color32::from_rgb(8, 12, 18);
const BORDER: egui::Color32 = egui::Color32::from_rgb(31, 42, 58);
const BORDER_HI: egui::Color32 = egui::Color32::from_rgb(48, 65, 88);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(255, 122, 44);
const ACCENT_HI: egui::Color32 = egui::Color32::from_rgb(255, 158, 88);
const ACCENT_DIM: egui::Color32 = egui::Color32::from_rgb(66, 35, 17);
const CYAN: egui::Color32 = egui::Color32::from_rgb(99, 214, 224);
const TEXT_MAIN: egui::Color32 = egui::Color32::from_rgb(238, 243, 250);
const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(140, 156, 178);
const TEXT_DIM: egui::Color32 = egui::Color32::from_rgb(88, 102, 122);
const TEXT_ERR: egui::Color32 = egui::Color32::from_rgb(255, 107, 120);
const TEXT_WARN: egui::Color32 = egui::Color32::from_rgb(255, 200, 87);

include!("gui_theme.rs");

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Decompile,
    Compile,
    Edit,
    Patch,
    View,
    Pack,
    Unpack,
    Download,
    Publish,
    SetupGames,
    Options,
    Update,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LogLevel {
    Info,
    Ok,
    Warn,
    Error,
}

impl LogLevel {
    fn tag(self) -> &'static str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Ok => "OK",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }
    fn color(self) -> egui::Color32 {
        match self {
            LogLevel::Info => TEXT_MUTED,
            LogLevel::Ok => egui::Color32::from_rgb(91, 227, 160),
            LogLevel::Warn => TEXT_WARN,
            LogLevel::Error => TEXT_ERR,
        }
    }
}

struct LogEntry {
    time: String,
    level: LogLevel,
    text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PathTarget {
    Input,
    InputFolder,
    Output,
    PackOutput,
    UnpackPackage,
    CompileQc,
    CompileGame,
    CompileOut,
    WsFolder,
    WsPreview,
    WsOutdir,
    EditQc,
    PatchMdl,
    ViewSmd,
    ViewAnim,
    ViewGame,
    SetupGame,
    UpdateDownload,
    UpdateNew,
    Executable,
}

struct App {
    tab: Tab,
    input: String,
    output: String,
    compile_qc: String,
    compile_game: String,
    compile_out: String,
    compile_studiomdl: String,
    ws_publish: bool,
    ws_app: String,
    ws_item: String,
    ws_folder: String,
    ws_extra: String,
    ws_steamcmd: String,
    ws_gmpublish: String,
    ws_user: String,
    ws_outdir: String,
    ws_title: String,
    ws_tags: String,
    ws_pub_app: String,
    ws_pub_id: String,
    ws_preview: String,
    ws_confirm_delete: bool,
    ws_visibility: String,
    ws_desc: String,
    ws_changenote: String,
    ws_unpack: bool,
    unpack_folder_per_package: bool,
    unpack_keep_full_path: bool,
    unpack_strip_prefix: String,
    unpack_log_file: bool,
    unpack_recursive: bool,
    override_version_text: String,
    view_override_version: String,
    // SetupGames tab (edit buffer for the selected setup)
    su_name: String,
    su_game: String,
    su_studiomdl: String,
    su_appid: String,
    su_viewer: String,
    su_unpacker: String,
    su_engine: String,
    su_gameapp: String,
    su_gameopts: String,
    su_mapping: String,
    su_packer: String,
    su_libraries: String,
    su_macros: String,
    // Edit tab
    edit_qc: String,
    // Patch tab
    patch_mdl: String,
    patch_recursive: bool,
    patch_internal: String,
    patch_illum_x: String,
    patch_illum_y: String,
    patch_illum_z: String,
    patch_ani: String,
    patch_cd: String,
    patch_bodygroup: String,
    patch_ambient: bool,
    patch_opaque: bool,
    patch_mostly: bool,
    patch_hb_enabled: bool,
    patch_hb_index: String,
    patch_hb_group: String,
    patch_hb_min: String,
    patch_hb_max: String,
    settings: Settings,
    log: Vec<LogEntry>,
    pending: Option<Receiver<String>>,
    info_text: String,
    edit_preview: String,
    // View tab 3D preview
    view_smd: String,
    view_mesh: Option<crate::viewer::SmdMesh>,
    view_yaw: f32,
    view_pitch: f32,
    view_zoom: f32,
    view_anim: String,
    view_clip: Option<crate::viewer::AnimClip>,
    view_playing: bool,
    view_frame: f32,
    view_time: f32,
    view_textures: std::collections::HashMap<String, egui::TextureHandle>,
    view_game: String,
    view_activity: String,
    view_jigglebones: bool,
    view_anim_info: String,
    icon_tex: Option<egui::TextureHandle>,
}

impl Default for App {
    fn default() -> Self {
        let settings = crate::settings::load_settings();
        let sel = settings.selected().clone();
        let mut app = Self {
            tab: Tab::Decompile,
            input: String::new(),
            output: ".".to_string(),
            compile_qc: String::new(),
            compile_game: sel.game_dir.clone(),
            compile_out: String::new(),
            compile_studiomdl: sel.studiomdl.clone(),
            ws_publish: false,
            ws_app: if sel.app_id.is_empty() {
                "4000".to_string()
            } else {
                sel.app_id.clone()
            },
            ws_item: String::new(),
            ws_folder: String::new(),
            ws_extra: String::new(),
            ws_steamcmd: String::new(),
            ws_gmpublish: String::new(),
            ws_user: String::new(),
            ws_outdir: String::new(),
            ws_title: String::new(),
            ws_tags: String::new(),
            ws_pub_app: "4000".to_string(),
            ws_pub_id: "0".to_string(),
            ws_preview: String::new(),
            ws_confirm_delete: false,
            ws_visibility: "0".to_string(),
            ws_desc: String::new(),
            ws_changenote: String::new(),
            ws_unpack: false,
            unpack_folder_per_package: false,
            unpack_keep_full_path: false,
            unpack_strip_prefix: String::new(),
            unpack_log_file: false,
            unpack_recursive: false,
            override_version_text: String::new(),
            view_override_version: String::new(),
            su_name: sel.name.clone(),
            su_game: sel.game_dir.clone(),
            su_studiomdl: sel.studiomdl.clone(),
            su_appid: sel.app_id.clone(),
            su_viewer: sel.viewer.clone(),
            su_unpacker: sel.unpacker.clone(),
            su_engine: sel.engine.clone(),
            su_gameapp: sel.game_app_path.clone(),
            su_gameopts: sel.game_app_options.clone(),
            su_mapping: sel.mapping_tool.clone(),
            su_packer: sel.packer.clone(),
            su_libraries: settings.steam_libraries.join("\n"),
            su_macros: settings
                .macros
                .iter()
                .map(|(n, v)| format!("{}={}", n, v))
                .collect::<Vec<_>>()
                .join("\n"),
            edit_qc: settings.last_qc.clone(),
            patch_mdl: String::new(),
            patch_recursive: false,
            patch_internal: String::new(),
            patch_illum_x: String::new(),
            patch_illum_y: String::new(),
            patch_illum_z: String::new(),
            patch_ani: String::new(),
            patch_cd: String::new(),
            patch_bodygroup: String::new(),
            patch_ambient: false,
            patch_opaque: false,
            patch_mostly: false,
            patch_hb_enabled: false,
            patch_hb_index: "0".to_string(),
            patch_hb_group: String::new(),
            patch_hb_min: String::new(),
            patch_hb_max: String::new(),
            settings,
            log: Vec::new(),
            pending: None,
            info_text: String::new(),
            edit_preview: String::new(),
            view_smd: String::new(),
            view_mesh: None,
            view_yaw: 2.4,
            view_pitch: 0.35,
            view_zoom: 1.0,
            view_anim: String::new(),
            view_clip: None,
            view_playing: false,
            view_frame: 0.0,
            view_time: 0.0,
            view_textures: std::collections::HashMap::new(),
            view_game: std::env::var("CROWBARRS_GMOD_DIR").unwrap_or_default(),
            view_activity: "walk".to_string(),
            view_jigglebones: true,
            view_anim_info: String::new(),
            icon_tex: None,
        };
        if let Ok(p) = std::env::var("CROWBARRS_VIEW_SMD") {
            if !p.is_empty() {
                app.view_smd = p.clone();
                app.view_mesh = crate::viewer::load_reference_smd(&PathBuf::from(p)).ok();
                app.tab = Tab::View;
            }
        }
        if let Ok(p) = std::env::var("CROWBARRS_VIEW_ANIM") {
            if !p.is_empty() {
                app.view_anim = p.clone();
                app.view_clip = crate::viewer::load_animation_smd(&PathBuf::from(p)).ok();
                app.tab = Tab::View;
            }
        }
        if let Ok(f) = std::env::var("CROWBARRS_VIEW_FRAME") {
            app.view_frame = f.trim().parse().unwrap_or(0.0);
        }
        if let Ok(z) = std::env::var("CROWBARRS_VIEW_ZOOM") {
            app.view_zoom = z.trim().parse::<f32>().unwrap_or(1.0).clamp(0.2, 8.0);
        }
        app
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self::default();
        let image = decode_icon_image();
        let handle = cc
            .egui_ctx
            .load_texture("crowbars-icon", image, egui::TextureOptions::LINEAR);
        app.icon_tex = Some(handle);
        sound::set_enabled(app.settings.ui_sounds);
        app
    }

    fn now_hms() -> String {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!(
            "{:02}:{:02}:{:02}",
            (secs / 3600) % 24,
            (secs / 60) % 60,
            secs % 60
        )
    }

    fn log_entry(&mut self, level: LogLevel, text: impl Into<String>) {
        let text = text.into();
        let time = Self::now_hms();
        for line in text.lines() {
            let line = line.trim_end();
            if line.is_empty() {
                continue;
            }
            self.log.push(LogEntry {
                time: time.clone(),
                level,
                text: line.to_string(),
            });
        }
        if self.log.len() > 5000 {
            let extra = self.log.len() - 5000;
            self.log.drain(0..extra);
        }
    }

    fn log_info(&mut self, msg: impl Into<String>) {
        self.log_entry(LogLevel::Info, msg);
    }
    fn log_ok(&mut self, msg: impl Into<String>) {
        self.log_entry(LogLevel::Ok, msg);
    }
    fn log_warn(&mut self, msg: impl Into<String>) {
        self.log_entry(LogLevel::Warn, msg);
    }
    fn log_error(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        sound::play(Sfx::Error);
        self.log_entry(LogLevel::Error, msg);
    }

    fn finish_status(&mut self, msg: String) {
        let lines: Vec<&str> = msg.lines().collect();
        let failed = msg.starts_with("Error")
            || lines.iter().any(|l| l.starts_with("Error:"));
        sound::play(if failed { Sfx::Error } else { Sfx::Done });
        for line in lines {
            let level = if line.starts_with("Error:") {
                LogLevel::Error
            } else if failed {
                LogLevel::Error
            } else {
                LogLevel::Ok
            };
            self.log_entry(level, line);
        }
    }

    fn run_async<F>(&mut self, ctx: &egui::Context, label: &str, work: F)
    where
        F: FnOnce() -> Result<String, String> + Send + 'static,
    {
        let (tx, rx) = channel();
        self.pending = Some(rx);
        self.log_info(format!("{} started", label));
        std::thread::spawn(move || {
            let msg = match work() {
                Ok(m) => m,
                Err(e) => format!("Error: {}", e),
            };
            let _ = tx.send(msg);
        });
        ctx.request_repaint_after(Duration::from_millis(100));
    }

    fn poll_pending(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(msg) => {
                    self.pending = None;
                    self.finish_status(msg);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(100));
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                }
            }
        }
    }

    fn sync_setup_fields(&mut self) {
        let idx = self.settings.selected_setup.min(
            self.settings.setups.len().saturating_sub(1),
        );
        if let Some(s) = self.settings.setups.get_mut(idx) {
            s.name = self.su_name.clone();
            s.game_dir = self.su_game.clone();
            s.studiomdl = self.su_studiomdl.clone();
            s.app_id = self.su_appid.clone();
            s.viewer = self.su_viewer.clone();
            s.unpacker = self.su_unpacker.clone();
            s.engine = self.su_engine.clone();
            s.game_app_path = self.su_gameapp.clone();
            s.game_app_options = self.su_gameopts.clone();
            s.mapping_tool = self.su_mapping.clone();
            s.packer = self.su_packer.clone();
        }
        self.settings.steam_libraries = self
            .su_libraries
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        self.settings.macros = self
            .su_macros
            .lines()
            .filter_map(|l| {
                let l = l.trim();
                let (n, v) = l.split_once('=')?;
                Some((n.trim().to_string(), v.trim().to_string()))
            })
            .filter(|(n, _)| !n.is_empty())
            .collect();
    }

    fn load_setup_fields(&mut self) {
        let s = self.settings.selected().clone();
        self.su_name = s.name;
        self.su_game = s.game_dir.clone();
        self.su_studiomdl = s.studiomdl.clone();
        self.su_appid = s.app_id.clone();
        self.su_viewer = s.viewer;
        self.su_unpacker = s.unpacker;
        self.su_engine = s.engine;
        self.su_gameapp = s.game_app_path;
        self.su_gameopts = s.game_app_options;
        self.su_mapping = s.mapping_tool;
        self.su_packer = s.packer;
        self.su_libraries = self.settings.steam_libraries.join("\n");
        self.su_macros = self
            .settings
            .macros
            .iter()
            .map(|(n, v)| format!("{}={}", n, v))
            .collect::<Vec<_>>()
            .join("\n");
        if !s.game_dir.is_empty() {
            self.compile_game =
                crate::settings::expand_macros(&s.game_dir, &self.settings.macros);
        }
        if !s.studiomdl.is_empty() {
            self.compile_studiomdl =
                crate::settings::expand_macros(&s.studiomdl, &self.settings.macros);
        }
        if !s.app_id.is_empty() {
            self.ws_app = s.app_id;
        }
    }

    fn save_settings(&mut self) {
        self.sync_setup_fields();
        self.settings.last_qc = self.edit_qc.clone();
        match crate::settings::save_settings(&self.settings) {
            Ok(()) => self.log_ok(format!(
                "Settings saved to {}",
                crate::settings::settings_path().display()
            )),
            Err(e) => self.log_error(format!("Error saving settings: {:#}", e)),
        }
    }

    fn run_decompile(&mut self) {
        if let Ok(v) = self.override_version_text.trim().parse::<i32>() {
            self.settings.decompile_override_version = v;
        }
        let _ = crate::settings::save_settings(&self.settings);
        let input = PathBuf::from(&self.input);
        let out = if self.output.trim().is_empty() {
            crate::settings::resolve_decompile_output(&input, None, &self.settings)
        } else {
            PathBuf::from(&self.output)
        };
        let msg = match decompile::decompile_model(&PathBuf::from(&self.input), &out) {
            Ok(r) => format!(
                "Decompiled to {} ({} triangles, {} vertices, {} physics faces)",
                r.qc_path.display(),
                r.triangle_count,
                r.vertex_count,
                r.physics_faces
            ),
            Err(e) => format!("Error: {:#}", e),
        };
        self.finish_status(msg);
    }
    fn run_info(&mut self) {
        let over: i32 = self.view_override_version.trim().parse().unwrap_or(0);
        let over = if over > 0 { Some(over) } else { None };
        let path = PathBuf::from(self.view_smd.trim());
        match decompile::model_info_with_override(&path, over) {
            Ok(info) => {
                let summary = info.lines().next().unwrap_or("Model info").to_string();
                self.info_text = info;
                self.finish_status(format!("Model info {}: {}", path.display(), summary));
            }
            Err(e) => {
                let msg = format!("Error: {:#}", e);
                self.info_text = msg.clone();
                self.finish_status(msg);
            }
        }
    }
    fn run_unpack(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        let input = PathBuf::from(&self.input);
        let opts = packages::UnpackOptions {
            folder_per_package: self.unpack_folder_per_package,
            keep_full_path: self.unpack_keep_full_path,
            selected_relative_path: self.unpack_strip_prefix.clone(),
            log_file: self.unpack_log_file,
            append_log: false,
        };
        let raw_out = self.output.trim().to_string();
        let out = if raw_out.is_empty() || raw_out == "." || raw_out == "./" || raw_out == ".\\" {
            if raw_out.is_empty() {
                crate::settings::resolve_unpack_output(&input, None, &self.settings)
            } else {
                // "." means next to the selected package/folder, not the
                // process working directory (which may be anywhere).
                if input.is_file() {
                    input
                        .parent()
                        .filter(|p| !p.as_os_str().is_empty())
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(|| PathBuf::from("."))
                } else {
                    input.clone()
                }
            }
        } else {
            let p = PathBuf::from(&raw_out);
            if p.is_absolute() {
                p
            } else {
                let base = if input.is_file() {
                    input
                        .parent()
                        .filter(|q| !q.as_os_str().is_empty())
                        .map(|q| q.to_path_buf())
                        .unwrap_or_else(|| PathBuf::from("."))
                } else {
                    input.clone()
                };
                base.join(p)
            }
        };
        let recursive = self.unpack_recursive;
        let cwd = std::env::current_dir().unwrap_or_default();
        let input_abs = std::fs::canonicalize(&input).unwrap_or_else(|_| {
            if input.is_absolute() { input.clone() } else { cwd.join(&input) }
        });
        let out_abs = std::fs::canonicalize(&out).unwrap_or_else(|_| {
            if out.is_absolute() { out.clone() } else { cwd.join(&out) }
        });
        let workers = packages::unpack_worker_count();
        self.log_info(format!("Unpack input : {}", input_abs.display()));
        self.log_info(format!("Output folder: {}", out_abs.display()));
        self.log_info(format!(
            "Workers      : {} CPU thread(s)",
            workers
        ));
        self.run_async(ctx, "Unpack", move || {
            let started = std::time::Instant::now();
            let folder_mode = input.is_dir();
            let report = if folder_mode {
                packages::unpack_folder_report(&input, &out, recursive, &opts)
            } else {
                packages::unpack_package_report_with(&input, &out, &opts)
            }
            .map_err(|e| format!("{:#}", e))?;
            let final_out = std::fs::canonicalize(&out).unwrap_or_else(|_| out.clone());
            let mut lines = Vec::new();
            if folder_mode {
                for (pkg, files, bytes) in &report.package_runs {
                    lines.push(format!(
                        "  {} -> {} file(s), {}",
                        pkg,
                        files,
                        fmt_bytes(*bytes)
                    ));
                }
            }
            lines.push(format!(
                "Unpacked {} file(s) ({}) from {} package(s) in {:.2}s using up to {} thread(s)",
                report.files,
                fmt_bytes(report.bytes),
                if report.packages.max(1) == 1 && report.package_runs.len() <= 1 {
                    1
                } else {
                    report.packages
                },
                started.elapsed().as_secs_f64(),
                workers
            ));
            lines.push(format!("Files written to: {}", final_out.display()));
            // Top-level folders breakdown
            let mut dirs: std::collections::BTreeMap<String, (usize, u64)> =
                std::collections::BTreeMap::new();
            let mut exts: std::collections::BTreeMap<String, (usize, u64)> =
                std::collections::BTreeMap::new();
            for (rel, size) in &report.entries {
                let norm = rel.replace('\\', "/");
                let key = match norm.split_once('/') {
                    Some((top, _)) if !top.is_empty() => format!("{}/", top),
                    _ => "(root)".to_string(),
                };
                let d = dirs.entry(key).or_insert((0, 0));
                d.0 += 1;
                d.1 += *size;
                if let Some((_, ext)) = norm.rsplit_once('.') {
                    if !ext.is_empty() && ext.len() <= 8 {
                        let e = exts.entry(format!(".{}", ext.to_lowercase())).or_insert((0, 0));
                        e.0 += 1;
                        e.1 += *size;
                    }
                }
            }
            let mut dir_list: Vec<(String, usize, u64)> = dirs
                .into_iter()
                .map(|(k, (c, b))| (k, c, b))
                .collect();
            dir_list.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.cmp(&a.1)));
            if !dir_list.is_empty() {
                lines.push("Top-level folders:".to_string());
                for (name, count, bytes) in dir_list.iter().take(14) {
                    lines.push(format!(
                        "  {:<28} {:>6} file(s)  {:>10}",
                        name,
                        count,
                        fmt_bytes(*bytes)
                    ));
                }
                if dir_list.len() > 14 {
                    lines.push(format!("  ... and {} more folder(s)", dir_list.len() - 14));
                }
            }
            let mut ext_list: Vec<(String, usize)> = exts
                .into_iter()
                .map(|(k, (c, _))| (k, c))
                .collect();
            ext_list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            if !ext_list.is_empty() {
                let top: Vec<String> = ext_list
                    .iter()
                    .take(10)
                    .map(|(e, c)| format!("{} x{}", e, c))
                    .collect();
                lines.push(format!("File types: {}", top.join("  ")));
            }
            for err in &report.errors {
                lines.push(format!("Error: {}", err));
            }
            Ok(lines.join("\n"))
        });
    }
    fn run_pack(&mut self) {
        let input = PathBuf::from(&self.input);
        let output = PathBuf::from(&self.output);
        if !self.settings.pack_multi_vpk {
            let is_gma = output
                .extension()
                .map(|e| e.eq_ignore_ascii_case("gma"))
                .unwrap_or(true);
            if is_gma && (!self.settings.pack_gma_title.trim().is_empty() || !self.settings.pack_gma_tags.trim().is_empty()) {
                let title = if self.settings.pack_gma_title.trim().is_empty() {
                    input
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "addon".to_string())
                } else {
                    self.settings.pack_gma_title.trim().to_string()
                };
                let tags: Vec<String> = self
                    .settings
                    .pack_gma_tags
                    .split(',')
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .collect();
                if let Err(e) = tools::create_addon_json(&input, &title, &tags) {
                    self.log_error(format!("Error writing addon.json: {:#}", e));
                    return;
                }
            }
        }
        let _ = crate::settings::save_settings(&self.settings);
        let popts = tools::PackOptions {
            options_text: self.settings.pack_options_text.clone(),
            ignore_whitelist_warnings: self.settings.pack_ignore_whitelist_warnings,
            log_file: self.settings.pack_log,
            vpk_chunk_size: 0,
        };
        if self.settings.pack_mode.eq_ignore_ascii_case("parent_folder") {
            let res = tools::pack_parent_folder_with_options(
                &input,
                &output,
                self.settings.pack_multi_vpk,
                &popts,
            );
            let msg = match res {
                Ok(v) => format!("Packed {} child folder(s) into {}", v.len(), output.display()),
                Err(e) => format!("Error: {:#}", e),
            };
            self.finish_status(msg);
            return;
        }
        // PackOptionMultiFileVpk only applies to VPK outputs.
        let out_is_vpk = output
            .extension()
            .map(|e| e.eq_ignore_ascii_case("vpk"))
            .unwrap_or(false);
        let multi = self.settings.pack_multi_vpk && out_is_vpk;
        let res = tools::pack_package_with_options(&input, &output, multi, &popts);
        let msg = match res {
            Ok(n) => format!("Packed {} files to {}", n, output.display()),
            Err(e) => format!("Error: {:#}", e),
        };
        self.finish_status(msg);
    }
    fn run_compile(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        let _ = crate::settings::save_settings(&self.settings);
        let qc = PathBuf::from(&self.compile_qc);
        let game = opt_path(&self.compile_game);
        let is_folder = qc.is_dir();
        let out = if self.compile_out.trim().is_empty() {
            if is_folder {
                None
            } else {
                Some(crate::settings::resolve_compile_output(
                    &qc,
                    None,
                    game.as_deref(),
                    &self.settings,
                ))
            }
        } else {
            opt_path(&self.compile_out)
        };
        let studio = opt_path(&self.compile_studiomdl);
        let copts = tools::CompileOptions {
            options_text: self.settings.compile_options_text.clone(),
            nop4: self.settings.compile_nop4,
            verbose: self.settings.compile_verbose,
            log_file: self.settings.compile_log,
            define_bones: self.settings.compile_define_bones,
            define_bones_create_file: self.settings.compile_define_bones_create_file,
            define_bones_overwrite_qci: self.settings.compile_define_bones_overwrite_qci,
            define_bones_modify_qc: self.settings.compile_define_bones_modify_qc,
            qci_file_name: self.settings.compile_qci_file_name.clone(),
            auto_lod: self.settings.compile_auto_lod,
            auto_lod_levels: self
                .settings
                .compile_auto_lod_levels
                .trim()
                .parse::<u32>()
                .unwrap_or(2)
                .clamp(1, 3),
            auto_lod_distances: crate::autolod::parse_lod_distances(
                &self.settings.compile_auto_lod_distances,
            )
            .unwrap_or_else(|_| crate::autolod::default_lod_distances()),
        };
        let recursive = self.settings.compile_recursive;
        let settings_for_folder = self.settings.clone();
        self.run_async(ctx, "Compile", move || {
            if qc.is_dir() {
                let started = std::time::Instant::now();
                let workers = packages::unpack_worker_count();
                let results = tools::compile_folder_with_options(
                    &qc,
                    recursive,
                    game.as_deref(),
                    out.as_deref(),
                    studio.as_deref(),
                    &[],
                    &copts,
                    &settings_for_folder,
                )
                .map_err(|e| format!("{:#}", e))?;
                let lod_files: usize = results
                    .iter()
                    .map(|(_, o)| o.auto_lod_files.len())
                    .sum();
                let mut lines = vec![format!(
                    "Compiled {} QC file(s) from {} in {:.2}s using up to {} thread(s)",
                    results.len(),
                    qc.display(),
                    started.elapsed().as_secs_f64(),
                    workers
                )];
                for (q, o) in &results {
                    let out = o.output.trim();
                    if out.is_empty() {
                        lines.push(format!("  {}", q.display()));
                    } else {
                        lines.push(format!("  {} -> {}", q.display(), out));
                    }
                    if !o.auto_lod_files.is_empty() {
                        lines.push(format!("    {} auto-LOD SMD(s)", o.auto_lod_files.len()));
                    }
                    if let Some(l) = &o.log_path {
                        lines.push(format!("    log: {}", l.display()));
                    }
                }
                if lod_files > 0 {
                    lines.push(format!("Total auto-LOD SMD(s): {}", lod_files));
                }
                return Ok(lines.join("\n"));
            }
            let outcome =
                tools::compile_qc_with_options(&qc, game.as_deref(), out.as_deref(), studio.as_deref(), &[], &copts)
                    .map_err(|e| format!("{:#}", e))?;
            let mut msg = format!("Compiled {}", qc.display());
            if !outcome.output.trim().is_empty() {
                msg.push_str(&format!(" -> {}", outcome.output.trim()));
            }
            if let Some(q) = outcome.qci_path {
                msg.push_str(&format!("; definebones QCI: {}", q.display()));
            }
            if let Some(l) = outcome.log_path {
                msg.push_str(&format!("; log: {}", l.display()));
            }
            if !outcome.auto_lod_files.is_empty() {
                msg.push_str(&format!(
                    "; {} auto-LOD SMD(s) generated",
                    outcome.auto_lod_files.len()
                ));
            }
            Ok(msg)
        });
    }
    fn run_workshop(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        if self.ws_publish {
            let folder = PathBuf::from(&self.ws_folder);
            let tool = opt_path(&self.ws_gmpublish);
            let extra: Vec<String> =
                self.ws_extra.split_whitespace().map(|s| s.to_string()).collect();
            let title = if self.ws_title.trim().is_empty() {
                None
            } else {
                Some(self.ws_title.trim().to_string())
            };
            let tags: Vec<String> = self
                .ws_tags
                .split(',')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect();
            let pub_app: u32 = self.ws_pub_app.trim().parse().unwrap_or(4000);
            if pub_app != 4000 {
                let pub_id: u64 = self.ws_pub_id.trim().parse().unwrap_or(0);
                let preview = opt_path(&self.ws_preview);
                let visibility: u32 = self.ws_visibility.trim().parse().unwrap_or(0);
                let desc = self.ws_desc.clone();
                let change = self.ws_changenote.clone();
                let steamcmd = opt_path(&self.ws_steamcmd);
                let user = if self.ws_user.trim().is_empty() {
                    None
                } else {
                    Some(self.ws_user.trim().to_string())
                };
                let title_str = title.clone().unwrap_or_default();
                self.run_async(ctx, "Publish", move || {
                    tools::publish_workshop_steamcmd(
                        pub_app,
                        pub_id,
                        &folder,
                        preview.as_deref(),
                        visibility,
                        &title_str,
                        &desc,
                        &change,
                        &tags,
                        steamcmd.as_deref(),
                        user.as_deref(),
                    )
                    .map_err(|e| format!("{:#}", e))
                });
                return;
            }
            let _ = extra;
            let pub_id: u64 = self.ws_pub_id.trim().parse().unwrap_or(0);
            let icon = opt_path(&self.ws_preview);
            let change = self.ws_changenote.clone();
            self.run_async(ctx, "Publish", move || {
                tools::publish_workshop_gmpublish(
                    &folder,
                    pub_id,
                    title.as_deref(),
                    &tags,
                    icon.as_deref(),
                    &change,
                    tool.as_deref(),
                )
                .map_err(|e| format!("{:#}", e))
            });
        } else {
            let app: u32 = match self.ws_app.trim().parse() {
                Ok(v) => v,
                Err(_) => {
                    self.log_error("Error: invalid App ID");
                    return;
                }
            };
            let item: u64 = match self.ws_item.trim().parse() {
                Ok(v) => v,
                Err(_) => {
                    self.log_error("Error: invalid Workshop item ID");
                    return;
                }
            };
            let tool = opt_path(&self.ws_steamcmd);
            let user = if self.ws_user.trim().is_empty() {
                None
            } else {
                Some(self.ws_user.trim().to_string())
            };
            let outdir = if self.ws_outdir.trim().is_empty() {
                Some(crate::settings::resolve_download_output(&self.settings))
            } else {
                opt_path(&self.ws_outdir)
            };
            let unpack = self.ws_unpack;
            let _ = crate::settings::save_settings(&self.settings);
            let naming = tools::DownloadNameOptions {
                use_item_id: self.settings.download_use_item_id,
                prepend_title: self.settings.download_prepend_title,
                append_datetime: self.settings.download_append_datetime,
                replace_spaces: self.settings.download_replace_spaces,
            };
            let post = tools::DownloadPostOptions {
                convert_expected: self.settings.download_convert_expected,
                lzma_exe: None,
            };
            self.run_async(ctx, "Download", move || {
                let outcome = tools::download_workshop_full_with_post_options(
                    app,
                    item,
                    user.as_deref(),
                    tool.as_deref(),
                    outdir.as_deref(),
                    unpack,
                    &naming,
                    None,
                    None,
                    &post,
                )
                .map_err(|e| format!("{:#}", e))?;
                let where_msg = outcome
                    .item_dir
                    .map(|d| d.display().to_string())
                    .unwrap_or_else(|| "content dir not found".to_string());
                Ok(format!(
                    "Downloaded item {} (app {}): {} .gma file(s) in {}{}",
                    item,
                    app,
                    outcome.gma_files.len(),
                    where_msg,
                    if unpack { " (unpacked)" } else { "" }
                ))
            });
        }
    }
    fn run_update(&mut self, ctx: &egui::Context, action: &str) {
        let action = action.to_string();
        let current = env!("CARGO_PKG_VERSION").to_string();
        let settings = self.settings.clone();
        let _ = crate::settings::save_settings(&self.settings);
        self.run_async(ctx, "Update", move || {
            let json = crate::updater::fetch_latest_release_json(
                crate::updater::DEFAULT_RELEASE_URL,
                crate::updater::USER_AGENT,
                None,
            )
            .map_err(|e| format!("{:#}", e))?;
            let status =
                crate::updater::check_release_status(&current, &json, true, true);
            let mut msg = status.status_message.clone();
            if let Some(rel) = &status.release {
                if !rel.body.trim().is_empty() {
                    msg.push_str(&format!("\nCrowbar++ {}\n{}", rel.version, rel.body.trim()));
                }
            }
            if action == "check" {
                return Ok(msg);
            }
            if !status.update_available {
                return Err("no update available".to_string());
            }
            let asset = status
                .release
                .and_then(|r| r.asset)
                .ok_or_else(|| "release has no Crowbar_*.7z asset".to_string())?;
            let dl_dir = std::path::PathBuf::from(&settings.update_download_path);
            let archive = crate::updater::download_release_asset(&asset, &dl_dir, None)
                .map_err(|e| format!("{:#}", e))?;
            msg.push_str(&format!("\nDownloaded: {}", archive.display()));
            if action == "update" {
                if settings.update_to_new_path
                    && !settings.update_download_path_new.trim().is_empty()
                {
                    let target = std::path::PathBuf::from(&settings.update_download_path_new);
                    let out = crate::updater::extract_update_archive(&archive, &target, None)
                        .map_err(|e| format!("{:#}", e))?;
                    msg.push_str(&format!("\nExtracted to {}: {}", target.display(), out.trim()));
                    if settings.update_copy_settings {
                        if let Some(p) =
                            crate::updater::copy_settings_to_update_dir(&target)
                                .map_err(|e| format!("{:#}", e))?
                        {
                            msg.push_str(&format!("\nCopied settings: {}", p.display()));
                        }
                    }
                } else {
                    let stem = archive
                        .file_stem()
                        .map(|x| x.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "update".to_string());
                    let staging = crate::updater::tested_path_dir(
                        &dl_dir.join(format!("{}_extracted", stem)),
                    );
                    let out = crate::updater::extract_update_archive(&archive, &staging, None)
                        .map_err(|e| format!("{:#}", e))?;
                    msg.push_str(&format!(
                        "\nExtracted to staging {}: {}",
                        staging.display(),
                        out.trim()
                    ));
                    let cur_exe = std::env::current_exe().ok();
                    let install_dir = cur_exe
                        .as_ref()
                        .and_then(|e| e.parent())
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(|| dl_dir.clone());
                    let launch_exe = cur_exe.as_ref().and_then(|e| {
                        let name = e.file_name()?.to_str()?.to_string();
                        if staging.join(&name).is_file() {
                            Some(install_dir.join(name))
                        } else {
                            None
                        }
                    });
                    let sf = crate::settings::settings_path();
                    let settings_file = if settings.update_copy_settings && sf.is_file() {
                        Some(sf)
                    } else {
                        None
                    };
                    let pid = crate::updater::spawn_update_launcher(
                        &staging,
                        &install_dir,
                        launch_exe.as_deref(),
                        settings_file.as_deref(),
                    )
                    .map_err(|e| format!("{:#}", e))?;
                    msg.push_str(&format!(
                        "\nStarted update launcher (pid {}); it waits for this process to close, replaces {} and relaunches.",
                        pid,
                        install_dir.display()
                    ));
                }
            }
            Ok(msg)
        });
    }
    fn run_patch(&mut self) {
        let input = PathBuf::from(&self.patch_mdl);
        let stem = input
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "model".to_string());
        let output = input.with_file_name(format!("{}_patched.mdl", stem));
        let illum = if self.patch_illum_x.is_empty()
            && self.patch_illum_y.is_empty()
            && self.patch_illum_z.is_empty()
        {
            None
        } else {
            Some([
                self.patch_illum_x.trim().parse().unwrap_or(0.0),
                self.patch_illum_y.trim().parse().unwrap_or(0.0),
                self.patch_illum_z.trim().parse().unwrap_or(0.0),
            ])
        };
        let some_nonempty = |s: &String| {
            if s.trim().is_empty() {
                None
            } else {
                Some(s.trim().to_string())
            }
        };
        let opts = PatchOptions {
            internal_name: some_nonempty(&self.patch_internal),
            illum,
            ani_name: some_nonempty(&self.patch_ani),
            cdmaterial: some_nonempty(&self.patch_cd),
            bodygroup_name: some_nonempty(&self.patch_bodygroup),
            ambient_boost: self.patch_ambient,
            opaque: self.patch_opaque,
            mostly_opaque: self.patch_mostly,
            hitbox: if self.patch_hb_enabled {
                let parse3 = |s: &str| -> [f32; 3] {
                    let v: Vec<f32> = s
                        .split_whitespace()
                        .filter_map(|t| t.parse().ok())
                        .collect();
                    [v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0)]
                };
                Some((
                    self.patch_hb_index.trim().parse().unwrap_or(0),
                    self.patch_hb_group.trim().parse().unwrap_or(0),
                    parse3(&self.patch_hb_min),
                    parse3(&self.patch_hb_max),
                ))
            } else {
                None
            },
        };
        let _ = (stem, output);
        match crate::patch::patch_input(&input, self.patch_recursive, &opts) {
            Ok(results) => {
                let mut msg = String::new();
                for (src, dst, log) in &results {
                    msg.push_str(&format!(
                        "Patched {} -> {}\n{}\n",
                        src.display(),
                        dst.display(),
                        log.join("\n")
                    ));
                }
                msg.push_str(&format!("{} model(s) patched", results.len()));
                self.finish_status(msg);
            }
            Err(e) => self.finish_status(format!("Error: {:#}", e)),
        }
    }
    fn run_edit_decompile(&mut self) {
        self.input = self.edit_qc.clone();
        self.run_decompile();
    }
}

fn fmt_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

fn opt_path(s: &str) -> Option<PathBuf> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(PathBuf::from(t))
    }
}

fn draw_mesh_view(
    ui: &mut egui::Ui,
    tris: &[[[f32; 3]; 3]],
    mesh: &crate::viewer::SmdMesh,
    tex_handles: &std::collections::HashMap<String, egui::TextureHandle>,
    yaw: &mut f32,
    pitch: &mut f32,
    zoom: &mut f32,
) {
    let height = 380.0;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::drag());
    if resp.dragged() {
        let d = resp.drag_delta();
        *yaw += d.x * 0.01;
        *pitch = (*pitch + d.y * 0.01).clamp(-1.45, 1.45);
    }
    if resp.hovered() {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy != 0.0 {
            *zoom = (*zoom * (1.0 + dy * 0.001)).clamp(0.2, 8.0);
        }
    }
    let yaw = *yaw;
    let pitch = *pitch;
    let zoom = *zoom;
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(6, 9, 14));
    painter.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(1.0_f32, BORDER_HI),
    );
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let radius = mesh.radius.max(0.001);
    // Same Source Z-up -> Y-up conversion as the software renderer
    // (render.rs), otherwise models lie on their back/side.
    let rotate_dir = |p: [f32; 3]| -> [f32; 3] {
        let rel = [p[0], p[2], p[1]];
        let x1 = rel[0] * cy + rel[2] * sy;
        let z1 = -rel[0] * sy + rel[2] * cy;
        let y2 = rel[1] * cp - z1 * sp;
        let z2 = rel[1] * sp + z1 * cp;
        [x1, y2, z2]
    };
    let rotate_point = |p: [f32; 3]| -> [f32; 3] {
        rotate_dir([
            p[0] - mesh.center[0],
            p[1] - mesh.center[1],
            p[2] - mesh.center[2],
        ])
    };
    let cam_dist = radius * 4.5;
    let fit = (rect.height().min(rect.width()) * 0.5) / (radius * 1.32)
        * zoom.clamp(0.05, 32.0);
    let focal = fit * cam_dist;
    let key_light = {
        let l = [-0.38f32, 0.62, 0.72];
        let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        [l[0] / n, l[1] / n, l[2] / n]
    };
    let fill_light = {
        let l = [0.62f32, 0.18, 0.55];
        let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        [l[0] / n, l[1] / n, l[2] / n]
    };
    struct PTri {
        mat: usize,
        pts: [egui::Pos2; 3],
        uv: [[f32; 2]; 3],
        col: [egui::Color32; 3],
    }
    let bucket_count = 32usize;
    let mut buckets: Vec<Vec<PTri>> = (0..bucket_count).map(|_| Vec::new()).collect();
    for (ti, tri) in tris.iter().enumerate() {
        let r: [[f32; 3]; 3] = [
            rotate_point(tri[0]),
            rotate_point(tri[1]),
            rotate_point(tri[2]),
        ];
        let mut pts = [egui::Pos2::ZERO; 3];
        let mut zs = [0.0f32; 3];
        let mut invw = [0.0f32; 3];
        let mut near = false;
        for (i, p) in r.iter().enumerate() {
            let wcam = cam_dist - p[2];
            if wcam <= radius * 0.05 {
                near = true;
                break;
            }
            invw[i] = 1.0 / wcam;
            zs[i] = p[2];
            pts[i] = egui::pos2(
                rect.center().x + p[0] * focal * invw[i],
                rect.center().y - p[1] * focal * invw[i],
            );
        }
        if near {
            continue;
        }
        let area = (pts[1].x - pts[0].x) * (pts[2].y - pts[0].y)
            - (pts[1].y - pts[0].y) * (pts[2].x - pts[0].x);
        // Source models are single-sided; cull backfaces like the CLI renderer.
        if area < 0.0 {
            continue;
        }
        let depth = (zs[0] + zs[1] + zs[2]) / 3.0;
        let rotated_normals: Option<[[f32; 3]; 3]> = mesh
            .normals
            .get(ti)
            .map(|n| [rotate_dir(n[0]), rotate_dir(n[1]), rotate_dir(n[2])]);
        let face_n = {
            let u = [
                r[1][0] - r[0][0],
                r[1][1] - r[0][1],
                r[1][2] - r[0][2],
            ];
            let v = [
                r[2][0] - r[0][0],
                r[2][1] - r[0][1],
                r[2][2] - r[0][2],
            ];
            let c = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let n = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt().max(1e-8);
            [c[0] / n, c[1] / n, c[2] / n]
        };
        let mut cols = [egui::Color32::WHITE; 3];
        for i in 0..3 {
            let mut n = rotated_normals
                .map(|nn| nn[i])
                .unwrap_or(face_n);
            let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if nl > 1e-8 {
                n = [n[0] / nl, n[1] / nl, n[2] / nl];
            } else {
                n = face_n;
            }
            if n[2] < 0.0 {
                n = [-n[0], -n[1], -n[2]];
            }
            let hemi = 0.5 + 0.5 * n[1];
            let key = (n[0] * key_light[0] + n[1] * key_light[1] + n[2] * key_light[2]).max(0.0);
            let fill = (n[0] * fill_light[0] + n[1] * fill_light[1] + n[2] * fill_light[2]).max(0.0);
            let light = (0.46 + 0.16 * hemi + 0.68 * key + 0.30 * fill).clamp(0.42, 1.25);
            let v = (light * 255.0).min(255.0) as u8;
            cols[i] = egui::Color32::from_rgb(v, v, v);
        }
        let uv = mesh.uv.get(ti).copied().unwrap_or([[0.0; 2]; 3]);
        let mat = if ti < mesh.materials.len() { ti } else { 0 };
        let b = (((depth + radius) / (2.0 * radius)) * (bucket_count as f32 - 1.0))
            .clamp(0.0, bucket_count as f32 - 1.0) as usize;
        let _ = area;
        buckets[b].push(PTri {
            mat,
            pts,
            uv,
            col: cols,
        });
    }
    // Draw far-to-near (painter's algorithm) in depth buckets grouped by
    // material, so front faces overwrite back faces and textures show cleanly.
    let mat_count = mesh.materials.len().max(1);
    let mut mat_tex_ids: Vec<egui::TextureId> = Vec::with_capacity(mat_count);
    for mi in 0..mat_count {
        let mat_name = mesh
            .materials
            .get(mi)
            .cloned()
            .unwrap_or_else(|| "default".to_string());
        let id = tex_handles
            .get(&mat_name)
            .or_else(|| tex_handles.get(""))
            .map(|h| h.id())
            .unwrap_or_default();
        mat_tex_ids.push(id);
    }
    for bucket in buckets {
        if bucket.is_empty() {
            continue;
        }
        let mut by_mat: std::collections::BTreeMap<usize, (Vec<egui::epaint::Vertex>, Vec<u32>)> =
            std::collections::BTreeMap::new();
        for t in bucket {
            let mi = if t.mat < mat_count { t.mat } else { 0 };
            let entry = by_mat.entry(mi).or_default();
            let base = entry.0.len() as u32;
            for k in 0..3 {
                entry.0.push(egui::epaint::Vertex {
                    pos: t.pts[k],
                    // Source UVs need the same V flip as render.rs.
                    uv: egui::pos2(t.uv[k][0], 1.0 - t.uv[k][1]),
                    color: t.col[k],
                });
            }
            entry.1.extend([base, base + 1, base + 2]);
        }
        for (mi, (vertices, indices)) in by_mat {
            painter.add(egui::Shape::Mesh(egui::epaint::Mesh {
                indices,
                vertices,
                texture_id: mat_tex_ids.get(mi).copied().unwrap_or_default(),
            }));
        }
    }
    let _ = resp;
}

fn decode_icon_rgba() -> (Vec<u8>, u32, u32) {
    let bytes: &[u8] = include_bytes!("../assets/icon.png");
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = match decoder.read_info() {
        Ok(r) => r,
        Err(_) => return (vec![255, 122, 44, 255], 1, 1),
    };
    let size = match reader.output_buffer_size() {
        Some(n) if n > 0 => n,
        _ => return (vec![255, 122, 44, 255], 1, 1),
    };
    let mut buf = vec![0u8; size];
    let info = match reader.next_frame(&mut buf) {
        Ok(i) => i,
        Err(_) => return (vec![255, 122, 44, 255], 1, 1),
    };
    let w = info.width;
    let h = info.height;
    let rgba = match info.color_type {
        png::ColorType::Rgba => {
            buf[..(w * h * 4) as usize].to_vec()
        }
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((w * h * 4) as usize);
            for chunk in buf[..(w * h * 3) as usize].chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        _ => vec![255, 122, 44, 255],
    };
    if rgba.len() == (w * h * 4) as usize {
        (rgba, w, h)
    } else {
        (vec![255, 122, 44, 255], 1, 1)
    }
}

fn decode_icon_image() -> egui::ColorImage {
    let (rgba, w, h) = decode_icon_rgba();
    let pixels: Vec<egui::Color32> = rgba
        .chunks_exact(4)
        .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
        .collect();
    egui::ColorImage {
        size: [w as usize, h as usize],
        pixels,
    }
}

fn window_icon_data() -> egui::IconData {
    let (rgba, w, h) = decode_icon_rgba();
    egui::IconData {
        rgba,
        width: w,
        height: h,
    }
}

impl App {
    fn set_tab(&mut self, tab: Tab) {
        self.tab = tab;
        if tab == Tab::Publish {
            self.ws_publish = true;
        } else if tab == Tab::Download {
            self.ws_publish = false;
        }
    }

    fn tab_name_str(&self) -> Option<&'static str> {
        match self.tab {
            Tab::Decompile => Some("decompile"),
            Tab::Compile => Some("compile"),
            Tab::Pack => Some("pack"),
            Tab::Unpack => Some("unpack"),
            Tab::View => Some("view"),
            Tab::Publish => Some("publish"),
            Tab::Download => Some("download"),
            Tab::Edit => Some("edit"),
            _ => None,
        }
    }

    fn apply_drop_path(&mut self, path: &PathBuf, set_via_auto_open: bool) {
        let r = crate::options::resolve_drop_path(
            path,
            set_via_auto_open,
            self.tab_name_str(),
            &self.settings,
        );
        if r.action == "unknown" {
            self.log_warn(format!("Unhandled file: {}", path.display()));
            return;
        }
        for (k, v) in &r.values {
            match k.as_str() {
                "unpack_package"
                | "decompile_mdl"
                | "pack_input" => self.input = v.clone(),
                "preview_mdl" | "view_mdl" => {
                    self.input = v.clone();
                    self.view_smd = v.clone();
                }
                "publish_content" => {
                    self.ws_folder = v.clone();
                    self.ws_publish = true;
                }
                "publish_preview" => {
                    self.ws_preview = v.clone();
                    self.ws_publish = true;
                }
                "compile_qc" => self.compile_qc = v.clone(),
                "download_item_url" => {
                    self.ws_item = v.clone();
                    self.ws_publish = false;
                }
                _ => {}
            }
        }
        let tab = match r.tab.as_str() {
            "unpack" => Some(Tab::Unpack),
            "publish" => Some(Tab::Publish),
            "download" => Some(Tab::Download),
            "preview" | "view" => Some(Tab::View),
            "decompile" => Some(Tab::Decompile),
            "compile" => Some(Tab::Compile),
            "pack" => Some(Tab::Pack),
            _ => None,
        };
        if let Some(t) = tab {
            self.set_tab(t);
        }
        if matches!(r.tab.as_str(), "preview" | "view") && !self.view_smd.trim().is_empty() {
            // A dropped model must land directly in the 3D viewport.
            let model_path = PathBuf::from(self.view_smd.trim());
            match crate::viewer::load_preview_mesh(&model_path) {
                Ok(mesh) => {
                    let msg = format!(
                        "Loaded {} ({} triangles, radius {:.2})",
                        self.view_smd,
                        mesh.tris.len(),
                        mesh.radius
                    );
                    self.view_textures.clear();
                    self.view_mesh = Some(mesh);
                    self.finish_status(msg);
                }
                Err(e) => {
                    self.view_textures.clear();
                    self.view_mesh = None;
                    self.log_error(format!("Error loading model: {:#}", e));
                }
            }
        }
        self.log_info(format!(
            "Opened {} -> {} ({})",
            path.display(),
            r.action,
            r.tab
        ));
    }
}

include!("gui_pages.rs");

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    fonts.font_data.insert(
        "inter-regular".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/inter-regular.ttf")),
    );
    fonts.font_data.insert(
        "inter-medium".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/inter-medium.ttf")),
    );
    fonts.font_data.insert(
        "inter-semibold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/inter-semibold.ttf")),
    );
    fonts.font_data.insert(
        "inter-bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/inter-bold.ttf")),
    );
    fonts.font_data.insert(
        "crowbar-mono".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/DejaVuSansMono.ttf")),
    );
    let fam = |primary: &str, fallback: &str| -> Vec<String> {
        vec![
            primary.to_owned(),
            fallback.to_owned(),
            "phosphor".to_owned(),
        ]
    };
    // Dedicated icon family: Phosphor glyphs live in the Private Use Area and
    // some text fonts also ship PUA symbols, so icon runs are laid out with
    // this family explicitly instead of relying on fallback order.
    fonts
        .families
        .insert(egui::FontFamily::Name("icons".into()), vec!["phosphor".to_owned()]);
    fonts
        .families
        .insert(egui::FontFamily::Proportional, fam("inter-regular", "inter-medium"));
    fonts
        .families
        .insert(egui::FontFamily::Monospace, fam("crowbar-mono", "inter-regular"));
    fonts.families.insert(
        egui::FontFamily::Name("medium".into()),
        fam("inter-medium", "inter-regular"),
    );
    fonts.families.insert(
        egui::FontFamily::Name("semibold".into()),
        fam("inter-semibold", "inter-medium"),
    );
    fonts.families.insert(
        egui::FontFamily::Name("bold".into()),
        fam("inter-bold", "inter-semibold"),
    );
    ctx.set_fonts(fonts);
}

fn apply_theme(ctx: &egui::Context) {
    install_fonts(ctx);
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (
            egui::TextStyle::Heading,
            egui::FontId::new(24.0, egui::FontFamily::Name("bold".into())),
        ),
        (egui::TextStyle::Body, f_reg(13.5)),
        (egui::TextStyle::Button, f_med(13.0)),
        (egui::TextStyle::Small, f_reg(11.5)),
        (egui::TextStyle::Monospace, f_mono(12.0)),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size = egui::vec2(34.0, 26.0);
    style.spacing.indent = 16.0;
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.spacing.scroll.bar_width = 7.0;
    style.spacing.scroll.floating_width = 4.0;
    style.spacing.scroll.floating_allocated_width = 4.0;
    style.spacing.scroll.bar_inner_margin = 4.0;
    style.spacing.scroll.handle_min_length = 28.0;
    style.spacing.scroll.dormant_background_opacity = 0.0;
    style.spacing.scroll.active_background_opacity = 0.15;
    style.spacing.scroll.interact_background_opacity = 0.45;
    style.spacing.scroll.foreground_color = false;
    style.spacing.scroll.dormant_handle_opacity = 0.35;
    style.spacing.scroll.active_handle_opacity = 0.75;
    style.spacing.scroll.interact_handle_opacity = 1.0;
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.override_text_color = None;
    v.dark_mode = true;
    v.panel_fill = BG_APP;
    v.window_fill = BG_CARD;
    v.window_stroke = egui::Stroke::new(1.0_f32, BORDER_HI);
    v.window_rounding = egui::Rounding::same(10.0);
    v.menu_rounding = egui::Rounding::same(8.0);
    v.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 12.0),
        blur: 28.0,
        spread: 0.0,
        color: egui::Color32::from_black_alpha(150),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 22.0,
        spread: 0.0,
        color: egui::Color32::from_black_alpha(150),
    };
    v.extreme_bg_color = BG_FIELD;
    v.faint_bg_color = BG_CARD;
    v.code_bg_color = BG_FIELD;
    v.selection.bg_fill = ACCENT_DIM;
    v.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);
    v.hyperlink_color = CYAN;
    v.warn_fg_color = TEXT_WARN;
    v.error_fg_color = TEXT_ERR;
    v.text_cursor.stroke = egui::Stroke::new(2.0_f32, ACCENT);
    v.text_cursor.preview = false;
    v.button_frame = true;
    v.collapsing_header_frame = false;
    v.indent_has_left_vline = false;
    v.widgets.noninteractive.bg_fill = BG_CARD;
    v.widgets.noninteractive.weak_bg_fill = BG_CARD;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_MUTED);
    v.widgets.noninteractive.rounding = egui::Rounding::same(6.0);
    v.widgets.inactive.bg_fill = BORDER_HI;
    v.widgets.inactive.weak_bg_fill = BG_CARD_TOP;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_MAIN);
    v.widgets.inactive.rounding = egui::Rounding::same(6.0);
    v.widgets.hovered.bg_fill = ACCENT;
    v.widgets.hovered.weak_bg_fill = BG_CARD_TOP;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
    v.widgets.hovered.rounding = egui::Rounding::same(6.0);
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT_HI);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
    v.widgets.active.rounding = egui::Rounding::same(6.0);
    v.widgets.open.bg_fill = ACCENT_DIM;
    v.widgets.open.weak_bg_fill = ACCENT_DIM;
    v.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
    v.widgets.open.rounding = egui::Rounding::same(6.0);
    ctx.set_style(style);
}

/// If the GUI was started from a terminal, re-launch it detached from the
/// controlling terminal so closing the terminal (or the terminal window that
/// some file managers open) does not leave a console stuck behind the app.
#[cfg(unix)]
pub fn detach_terminal_if_needed() {
    use std::io::IsTerminal;
    if std::env::var_os("CROWBARRS_DETACHED").is_some()
        || std::env::var_os("CROWBARRS_ATTACH").is_some()
    {
        return;
    }
    if !(std::io::stdin().is_terminal()
        || std::io::stdout().is_terminal()
        || std::io::stderr().is_terminal())
    {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("gui");
    cmd.env("CROWBARRS_DETACHED", "1");
    cmd.stdin(std::process::Stdio::null());
    cmd.stdout(std::process::Stdio::null());
    cmd.stderr(std::process::Stdio::null());
    unsafe {
        use std::os::unix::process::CommandExt;
        cmd.pre_exec(|| {
            extern "C" {
                fn setsid() -> i32;
            }
            setsid();
            Ok(())
        });
    }
    if cmd.spawn().is_ok() {
        std::process::exit(0);
    }
}

#[cfg(not(unix))]
pub fn detach_terminal_if_needed() {}

/// Windows GUI mode keeps the console subsystem so CLI commands
/// (`--help`, `decompile`, ...) work normally. When the GUI is started by
/// double-clicking the executable, Windows gives it a private console window;
/// hide that window only when no other process (cmd/PowerShell) shares it.
#[cfg(windows)]
pub fn hide_owned_console() {
    type Hwnd = *mut core::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleWindow() -> Hwnd;
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
        fn FreeConsole() -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn ShowWindow(hwnd: Hwnd, cmd_show: i32) -> i32;
    }
    const SW_HIDE: i32 = 0;
    unsafe {
        let hwnd = GetConsoleWindow();
        if hwnd.is_null() {
            return;
        }
        let mut pids = [0u32; 2];
        let count = GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32);
        if count <= 1 {
            ShowWindow(hwnd, SW_HIDE);
            FreeConsole();
        }
    }
}

#[cfg(not(windows))]
pub fn hide_owned_console() {}

pub fn launch() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1380.0, 880.0])
            .with_min_inner_size([1060.0, 700.0])
            .with_title(format!("CrowbarRS {}", env!("CARGO_PKG_VERSION")))
            .with_app_id("CrowbarRS")
            .with_icon(window_icon_data()),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "CrowbarRS",
        options,
        Box::new(|cc| {
            apply_theme(&cc.egui_ctx);
            Ok(Box::new(App::new(cc)))
        }),
    );
}
