use crate::{decompile, packages, patch::PatchOptions, settings::Settings, tools};
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Decompile,
    Compile,
    Pack,
    Unpack,
    View,
    Workshop,
    SetupGames,
    Edit,
    Patch,
    Options,
    Update,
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
    status: String,
    pending: Option<Receiver<String>>,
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
            status: String::new(),
            pending: None,
            view_smd: String::new(),
            view_mesh: None,
            view_yaw: 0.6,
            view_pitch: 0.35,
            view_zoom: 1.0,
            view_anim: String::new(),
            view_clip: None,
            view_playing: false,
            view_frame: 0.0,
            view_time: 0.0,
            view_textures: std::collections::HashMap::new(),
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
    fn run_async<F>(&mut self, ctx: &egui::Context, label: &str, work: F)
    where
        F: FnOnce() -> Result<String, String> + Send + 'static,
    {
        let (tx, rx) = channel();
        self.pending = Some(rx);
        self.status = format!("{} running...", label);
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
                    self.status = msg;
                    self.pending = None;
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
            Ok(()) => {
                self.status = format!(
                    "Settings saved to {}",
                    crate::settings::settings_path().display()
                )
            }
            Err(e) => self.status = format!("Error saving settings: {:#}", e),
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
        match decompile::decompile_model(&PathBuf::from(&self.input), &out) {
            Ok(r) => {
                self.status = format!(
                    "Decompiled to {} ({} triangles, {} vertices, {} physics faces)",
                    r.qc_path.display(),
                    r.triangle_count,
                    r.vertex_count,
                    r.physics_faces
                )
            }
            Err(e) => self.status = format!("Error: {:#}", e),
        }
    }
    fn run_info(&mut self) {
        let over: i32 = self.view_override_version.trim().parse().unwrap_or(0);
        let over = if over > 0 { Some(over) } else { None };
        match decompile::model_info_with_override(&PathBuf::from(&self.input), over) {
            Ok(info) => self.status = info,
            Err(e) => self.status = format!("Error: {:#}", e),
        }
    }
    fn run_unpack(&mut self) {
        let input = PathBuf::from(&self.input);
        let out = PathBuf::from(&self.output);
        let opts = packages::UnpackOptions {
            folder_per_package: self.unpack_folder_per_package,
            keep_full_path: self.unpack_keep_full_path,
            selected_relative_path: self.unpack_strip_prefix.clone(),
            log_file: self.unpack_log_file,
            append_log: false,
        };
        let out = if self.output.trim().is_empty() {
            crate::settings::resolve_unpack_output(&input, None, &self.settings)
        } else {
            out
        };
        let res = if input.is_dir() {
            packages::unpack_folder(&input, &out, self.unpack_recursive, &opts)
                .map(|(pkgs, files)| format!("{} files from {} packages", files, pkgs))
        } else {
            packages::unpack_package_with(&input, &out, &opts)
                .map(|n| format!("{} entries", n))
        };
        self.status = match res {
            Ok(m) => format!("Unpacked: {}", m),
            Err(e) => format!("Error: {:#}", e),
        };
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
                    self.status = format!("Error writing addon.json: {:#}", e);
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
            self.status = match res {
                Ok(v) => format!("Packed {} child folder(s) into {}", v.len(), output.display()),
                Err(e) => format!("Error: {:#}", e),
            };
            return;
        }
        // PackOptionMultiFileVpk only applies to VPK outputs.
        let out_is_vpk = output
            .extension()
            .map(|e| e.eq_ignore_ascii_case("vpk"))
            .unwrap_or(false);
        let multi = self.settings.pack_multi_vpk && out_is_vpk;
        let res = tools::pack_package_with_options(&input, &output, multi, &popts);
        self.status = match res {
            Ok(n) => format!("Packed {} files to {}", n, output.display()),
            Err(e) => format!("Error: {:#}", e),
        };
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
        };
        let recursive = self.settings.compile_recursive;
        let settings_for_folder = self.settings.clone();
        self.run_async(ctx, "Compile", move || {
            if qc.is_dir() {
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
                return Ok(format!(
                    "Compiled {} QC file(s) from {}",
                    results.len(),
                    qc.display()
                ));
            }
            let outcome =
                tools::compile_qc_with_options(&qc, game.as_deref(), out.as_deref(), studio.as_deref(), &[], &copts)
                    .map_err(|e| format!("{:#}", e))?;
            let mut msg = format!("Compiled {}", qc.display());
            if let Some(q) = outcome.qci_path {
                msg.push_str(&format!("; definebones QCI: {}", q.display()));
            }
            if let Some(l) = outcome.log_path {
                msg.push_str(&format!("; log: {}", l.display()));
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
                    self.status = "Error: invalid App ID".to_string();
                    return;
                }
            };
            let item: u64 = match self.ws_item.trim().parse() {
                Ok(v) => v,
                Err(_) => {
                    self.status = "Error: invalid Workshop item ID".to_string();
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
                self.status = msg;
            }
            Err(e) => self.status = format!("Error: {:#}", e),
        }
    }
    fn run_edit_decompile(&mut self) {
        self.input = self.edit_qc.clone();
        self.run_decompile();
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
    painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(18, 18, 22));
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(70, 70, 80)),
    );
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let rotate = |p: [f32; 3]| -> [f32; 3] {
        let rel = [
            p[0] - mesh.center[0],
            p[1] - mesh.center[1],
            p[2] - mesh.center[2],
        ];
        let x1 = rel[0] * cy + rel[2] * sy;
        let z1 = -rel[0] * sy + rel[2] * cy;
        let y2 = rel[1] * cp - z1 * sp;
        let z2 = rel[1] * sp + z1 * cp;
        [x1, y2, z2]
    };
    let dist = mesh.radius * 3.0;
    let base_scale = (rect.height().min(rect.width()) * 0.5) / (mesh.radius * 1.4);
    // Group triangles by material into textured meshes.
    let mut groups: Vec<(String, Vec<egui::epaint::Vertex>, Vec<u32>)> = Vec::new();
    let mut group_index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (ti, tri) in tris.iter().enumerate() {
        let r: [[f32; 3]; 3] = [rotate(tri[0]), rotate(tri[1]), rotate(tri[2])];
        let mut pts = [egui::Pos2::ZERO; 3];
        for (i, p) in r.iter().enumerate() {
            let persp = dist / (dist - p[2] * 0.25).max(mesh.radius * 0.2);
            pts[i] = egui::pos2(
                rect.center().x + p[0] * persp * base_scale * zoom,
                rect.center().y - p[1] * persp * base_scale * zoom,
            );
        }
        let u = [r[1][0] - r[0][0], r[1][1] - r[0][1], r[1][2] - r[0][2]];
        let v = [r[2][0] - r[0][0], r[2][1] - r[0][1], r[2][2] - r[0][2]];
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let light = [-0.4f32, -0.8, -0.45];
        let shade = if nl > f32::EPSILON {
            let d = (n[0] / nl) * light[0] + (n[1] / nl) * light[1] + (n[2] / nl) * light[2];
            0.55 + 0.45 * d.abs()
        } else {
            0.5
        };
        let gray = egui::Color32::from_gray((shade * 255.0) as u8);
        let mat = mesh
            .materials
            .get(ti)
            .cloned()
            .unwrap_or_else(|| "default".to_string());
        let gi = *group_index.entry(mat.clone()).or_insert_with(|| {
            groups.push((mat.clone(), Vec::new(), Vec::new()));
            groups.len() - 1
        });
        let uv = mesh.uv.get(ti).copied().unwrap_or([[0.0; 2]; 3]);
        let base = groups[gi].1.len() as u32;
        for i in 0..3 {
            groups[gi].1.push(egui::epaint::Vertex {
                pos: pts[i],
                uv: egui::pos2(uv[i][0], uv[i][1]),
                color: gray,
            });
        }
        groups[gi].2.extend([base, base + 1, base + 2]);
    }
    if std::env::var_os("CROWBARRS_DEBUG_ANIM").is_some() {
        for (mat, vertices, indices) in &groups {
            eprintln!("group {} verts={} indices={}", mat, vertices.len(), indices.len());
        }
    }
    for (mat, vertices, indices) in groups {
        let texture_id = tex_handles
            .get(&mat)
            .or_else(|| tex_handles.get(""))
            .map(|h| h.id())
            .unwrap_or_default();
        painter.add(egui::Shape::Mesh(egui::epaint::Mesh {
            indices,
            vertices,
            texture_id,
        }));
    }
    let _ = resp;
}

fn labeled(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        ui.add_sized([170.0, 0.0], egui::Label::new(egui::RichText::new(label).color(egui::Color32::from_rgb(180, 188, 200))));
        ui.add(
            egui::TextEdit::singleline(value)
                .desired_width(f32::INFINITY)
                .margin(egui::vec2(6.0, 3.0)),
        );
    });
}

impl App {
    fn tab_name_str(&self) -> Option<&'static str> {
        match self.tab {
            Tab::Decompile => Some("decompile"),
            Tab::Compile => Some("compile"),
            Tab::Pack => Some("pack"),
            Tab::Unpack => Some("unpack"),
            Tab::View => Some("view"),
            Tab::Workshop => Some("publish"),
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
            self.status = format!("Unhandled file: {}", path.display());
            return;
        }
        for (k, v) in &r.values {
            match k.as_str() {
                "unpack_package"
                | "decompile_mdl"
                | "pack_input"
                | "preview_mdl"
                | "view_mdl" => self.input = v.clone(),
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
            "publish" | "download" => Some(Tab::Workshop),
            "preview" | "view" => Some(Tab::View),
            "decompile" => Some(Tab::Decompile),
            "compile" => Some(Tab::Compile),
            "pack" => Some(Tab::Pack),
            _ => None,
        };
        if let Some(t) = tab {
            self.tab = t;
        }
        self.status = format!("Opened {} -> {} ({})", path.display(), r.action, r.tab);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_pending(ctx);
        // MainForm_DragDrop: dropped files use the DragAndDrop options.
        let dropped: Option<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .find_map(|f| f.path.clone())
        });
        if let Some(p) = dropped {
            self.apply_drop_path(&p, false);
        }
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (Tab::Decompile, "Decompile"),
                    (Tab::Compile, "Compile"),
                    (Tab::Pack, "Pack"),
                    (Tab::Unpack, "Unpack"),
                    (Tab::View, "View"),
                    (Tab::Workshop, "Workshop"),
                    (Tab::SetupGames, "Setup Games"),
                    (Tab::Edit, "Edit"),
                    (Tab::Patch, "Patch"),
                    (Tab::Options, "Options"),
                    (Tab::Update, "Update"),
                ] {
                    ui.selectable_value(&mut self.tab, tab, label);
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label(
                egui::RichText::new("CrowbarRS")
                    .size(20.0)
                    .strong()
                    .color(egui::Color32::from_rgb(225, 232, 242)),
            );
            match self.tab {
                Tab::Compile => {
                    ui.label("Compile a QC via studiomdl (Crowbar++ Compile mode)");
                    labeled(ui, "QC file", &mut self.compile_qc);
                    labeled(ui, "Game dir (-game)", &mut self.compile_game);
                    labeled(ui, "Output dir (-outdir)", &mut self.compile_out);
                    labeled(ui, "studiomdl path", &mut self.compile_studiomdl);
                    labeled(ui, "Options text", &mut self.settings.compile_options_text);
                    ui.checkbox(&mut self.settings.compile_nop4, "-nop4");
                    ui.checkbox(&mut self.settings.compile_verbose, "-verbose");
                    ui.checkbox(&mut self.settings.compile_log, "Write compile-log.txt");
                    ui.checkbox(&mut self.settings.compile_define_bones, "DefineBones QCI from compiler output");
                    ui.checkbox(&mut self.settings.compile_define_bones_create_file, "DefineBones: CreateFile");
                    ui.checkbox(&mut self.settings.compile_define_bones_overwrite_qci, "DefineBones: OverwriteQciFile");
                    ui.checkbox(&mut self.settings.compile_define_bones_modify_qc, "DefineBones: ModifyQcFile ($include)");
                    labeled(ui, "DefineBones QCI file", &mut self.settings.compile_qci_file_name);
                    ui.checkbox(
                        &mut self.settings.compile_recursive,
                        "Folder and subfolders (when QC is a folder)",
                    );
                    labeled(
                        ui,
                        "Output option (game_models_folder|work_folder|subfolder)",
                        &mut self.settings.compile_output_option,
                    );
                    labeled(ui, "Output subfolder name", &mut self.settings.compile_output_subfolder_name);
                    labeled(ui, "Compile work path", &mut self.settings.compile_output_work_path);
                    if ui.button("Use output option for Output dir").clicked() {
                        let qc = PathBuf::from(&self.compile_qc);
                        let game = opt_path(&self.compile_game);
                        self.compile_out = crate::settings::resolve_compile_output(
                            &qc,
                            None,
                            game.as_deref(),
                            &self.settings,
                        )
                        .to_string_lossy()
                        .into_owned();
                    }
                }
                Tab::Workshop => {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.ws_publish, false, "Download");
                        ui.selectable_value(&mut self.ws_publish, true, "Publish");
                    });
                    if self.ws_publish {
                        labeled(ui, "Addon folder", &mut self.ws_folder);
                        labeled(ui, "App ID (4000=GMod gmpublish, else SteamCMD VDF)", &mut self.ws_pub_app);
                        labeled(ui, "Workshop item ID (0 = new)", &mut self.ws_pub_id);
                        labeled(ui, "Title", &mut self.ws_title);
                        labeled(ui, "Tags (comma separated)", &mut self.ws_tags);
                        labeled(ui, "Description", &mut self.ws_desc);
                        labeled(ui, "Change note", &mut self.ws_changenote);
                        labeled(ui, "Preview file", &mut self.ws_preview);
                        labeled(ui, "Visibility (0 public,1 friends,2 private)", &mut self.ws_visibility);
                        labeled(ui, "SteamCMD path", &mut self.ws_steamcmd);
                        labeled(ui, "Steam user", &mut self.ws_user);
                        ui.horizontal(|ui| {
                            if ui.button("List published items (gmpublish list)").clicked() {
                                let tool = opt_path(&self.ws_gmpublish);
                                match tools::list_workshop_gmpublish(tool.as_deref()) {
                                    Ok(out) => self.status = out.trim().to_string(),
                                    Err(e) => self.status = format!("Error: {:#}", e),
                                }
                            }
                            ui.checkbox(
                                &mut self.ws_confirm_delete,
                                "Confirm delete (DeleteItemForm)",
                            );
                            if ui.button("Delete item...").clicked() {
                                let id: u64 = self.ws_pub_id.trim().parse().unwrap_or(0);
                                match tools::delete_workshop_item(id, self.ws_confirm_delete) {
                                    Ok(m) => self.status = m,
                                    Err(e) => self.status = format!("Error: {:#}", e),
                                }
                            }
                        });
                        if ui.button("Read addon.json from folder").clicked() {
                            let p = PathBuf::from(&self.ws_folder).join("addon.json");
                            match tools::read_addon_json(&p) {
                                Ok(info) => {
                                    self.ws_title = info.title;
                                    let mut all = Vec::new();
                                    if !info.type_name.is_empty() {
                                        all.push(info.type_name);
                                    }
                                    all.extend(info.tags);
                                    self.ws_tags = all.join(", ");
                                    self.status =
                                        format!("Loaded {}", p.display());
                                }
                                Err(e) => {
                                    self.status = format!("Error: {:#}", e)
                                }
                            }
                        }
                        labeled(ui, "gmpublish path", &mut self.ws_gmpublish);
                        labeled(ui, "Extra args", &mut self.ws_extra);
                    } else {
                        // Crowbar++ SteamAppInfo list: pick a known game
                        // profile (fills App ID and shows content types).
                        let current = self
                            .ws_app
                            .trim()
                            .parse::<u32>()
                            .ok()
                            .and_then(crate::games::info_for_app);
                        let selected_text = current
                            .map(|g| format!("{} ({})", g.name, g.app_id))
                            .unwrap_or_else(|| "Custom / unknown app".to_string());
                        egui::ComboBox::from_label("Game profile")
                            .selected_text(selected_text)
                            .show_ui(ui, |ui| {
                                for g in crate::games::STEAM_APP_INFOS {
                                    let selected =
                                        self.ws_app.trim() == g.app_id.to_string();
                                    if ui
                                        .selectable_label(
                                            selected,
                                            format!("{} ({})", g.name, g.app_id),
                                        )
                                        .clicked()
                                    {
                                        self.ws_app = g.app_id.to_string();
                                    }
                                }
                            });
                        if let Some(g) = current {
                            let exts = if g.content_extensions.is_empty() {
                                "any".to_string()
                            } else {
                                g.content_extensions
                                    .iter()
                                    .map(|(e, d)| format!(".{} ({})", e, d))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            };
                            ui.label(format!("Content: {}", exts));
                            if !g.tags.is_empty() {
                                ui.label(format!("Upload tags: {}", g.tags.join(", ")));
                            }
                        }
                        labeled(ui, "App ID", &mut self.ws_app);
                        labeled(ui, "Workshop item ID", &mut self.ws_item);
                        labeled(ui, "Steam user (blank=anonymous)", &mut self.ws_user);
                        labeled(ui, "SteamCMD path", &mut self.ws_steamcmd);
                        labeled(ui, "Copy .gma to (output dir)", &mut self.ws_outdir);
                        ui.checkbox(&mut self.ws_unpack, "Unpack .gma after download");
                        ui.label("Download output file name options");
                        ui.checkbox(
                            &mut self.settings.download_use_item_id,
                            "Use item ID as file name",
                        );
                        ui.checkbox(
                            &mut self.settings.download_prepend_title,
                            "Prepend item title",
                        );
                        ui.checkbox(
                            &mut self.settings.download_append_datetime,
                            "Append update date/time",
                        );
                        ui.checkbox(
                            &mut self.settings.download_replace_spaces,
                            "Replace spaces with underscores",
                        );
                        ui.checkbox(
                            &mut self.settings.download_convert_expected,
                            "Convert to expected file or folder (GMod .lzma -> .gma)",
                        );
                        labeled(
                            ui,
                            "Download output option (documents_folder|work_folder)",
                            &mut self.settings.download_output_option,
                        );
                        labeled(ui, "Download work path", &mut self.settings.download_work_path);
                        if ui.button("Use output option for output dir").clicked() {
                            self.ws_outdir = crate::settings::resolve_download_output(&self.settings)
                                .to_string_lossy()
                                .into_owned();
                        }
                    }
                }
                Tab::SetupGames => {
                    ui.label("Game setups (feeds Compile/Workshop defaults)");
                    let names: Vec<String> = self
                        .settings
                        .setups
                        .iter()
                        .map(|s| s.name.clone())
                        .collect();
                    let mut changed = false;
                    for (i, n) in names.into_iter().enumerate() {
                        if ui
                            .radio_value(&mut self.settings.selected_setup, i, n)
                            .changed()
                        {
                            changed = true;
                        }
                    }
                    if changed {
                        self.load_setup_fields();
                    }
                    labeled(ui, "Name", &mut self.su_name);
                    labeled(ui, "Game dir (gameinfo.txt)", &mut self.su_game);
                    labeled(ui, "studiomdl path", &mut self.su_studiomdl);
                    labeled(ui, "Steam App ID", &mut self.su_appid);
                    labeled(ui, "Viewer path", &mut self.su_viewer);
                    labeled(ui, "Unpacker path", &mut self.su_unpacker);
                    labeled(ui, "Engine", &mut self.su_engine);
                    labeled(ui, "GameApp path", &mut self.su_gameapp);
                    labeled(ui, "GameApp options", &mut self.su_gameopts);
                    labeled(ui, "Mapping tool path", &mut self.su_mapping);
                    labeled(ui, "Packer path", &mut self.su_packer);
                    ui.label("Steam library paths (one per line)");
                    ui.add(
                        egui::TextEdit::multiline(&mut self.su_libraries)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                    ui.label("Macros ($NAME$=value, one per line)");
                    ui.add(
                        egui::TextEdit::multiline(&mut self.su_macros)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Add").clicked() {
                            self.sync_setup_fields();
                            let mut s = self.settings.selected().clone();
                            if s.name.trim().is_empty() {
                                s.name = "<New Game>".to_string();
                            }
                            self.settings.setups.push(s);
                            self.settings.selected_setup =
                                self.settings.setups.len() - 1;
                            self.load_setup_fields();
                            self.save_settings();
                        }
                        if ui.button("Clone").clicked() {
                            self.sync_setup_fields();
                            let mut s = self.settings.selected().clone();
                            s.name = format!("Clone of {}", s.name);
                            self.settings.setups.push(s);
                            self.settings.selected_setup =
                                self.settings.setups.len() - 1;
                            self.load_setup_fields();
                            self.save_settings();
                        }
                        if ui.button("Run game").clicked() {
                            self.sync_setup_fields();
                            let sel = self.settings.selected().clone();
                            let game = PathBuf::from(&sel.game_dir);
                            let exe = PathBuf::from(&sel.game_app_path);
                            let opts = sel.game_app_options.clone();
                            let app = sel.app_id.clone();
                            self.run_async(ctx, "Run game", move || {
                                crate::gameapp::run_game_app(
                                    &game, &exe, &opts, &app, &[],
                                )
                                .map_err(|e| format!("{:#}", e))?;
                                Ok(format!(
                                    "Game app {} finished for {}",
                                    exe.display(),
                                    game.display()
                                ))
                            });
                        }
                        if ui.button("Run mapping tool").clicked() {
                            self.sync_setup_fields();
                            let sel = self.settings.selected().clone();
                            let game = PathBuf::from(&sel.game_dir);
                            let tool = PathBuf::from(&sel.mapping_tool);
                            self.run_async(ctx, "Mapping tool", move || {
                                tools::run_mapping_tool(&game, &tool, &[])
                                    .map_err(|e| format!("{:#}", e))?;
                                Ok(format!(
                                    "Mapping tool {} finished for {}",
                                    tool.display(),
                                    game.display()
                                ))
                            });
                        }
                        if ui.button("Delete").clicked()
                            && self.settings.setups.len() > 1
                        {
                            let idx = self.settings.selected_setup;
                            self.settings.setups.remove(idx);
                            self.settings.selected_setup =
                                idx.min(self.settings.setups.len() - 1);
                            self.load_setup_fields();
                            self.save_settings();
                        }
                        if ui.button("Save").clicked() {
                            self.save_settings();
                        }
                        if ui.button("Auto-detect from libraries").clicked() {
                            self.sync_setup_fields();
                            let detected =
                                crate::settings::autodetect_from_libraries(
                                    &self.settings.steam_libraries.clone(),
                                );
                            let mut names: Vec<String> = Vec::new();
                            for g in &detected {
                                names.push(format!("{} ({})", g.name, g.app_id));
                                if let Some(existing) = self
                                    .settings
                                    .setups
                                    .iter_mut()
                                    .find(|s| s.app_id == g.app_id)
                                {
                                    existing.game_dir =
                                        g.game_dir.to_string_lossy().into_owned();
                                    if !g.studiomdl.as_os_str().is_empty() {
                                        existing.studiomdl =
                                            g.studiomdl.to_string_lossy().into_owned();
                                    }
                                    existing.name = g.name.clone();
                                } else {
                                    self.settings.setups.push(
                                        crate::settings::GameSetup {
                                            name: g.name.clone(),
                                            game_dir: g
                                                .game_dir
                                                .to_string_lossy()
                                                .into_owned(),
                                            studiomdl: g
                                                .studiomdl
                                                .to_string_lossy()
                                                .into_owned(),
                                            app_id: g.app_id.clone(),
                                            viewer: String::new(),
                                            unpacker: String::new(),
                                            engine: String::new(),
                                            game_app_path: g
                                                .install_dir
                                                .to_string_lossy()
                                                .into_owned(),
                                            game_app_options: String::new(),
                                            mapping_tool: String::new(),
                                            packer: String::new(),
                                        },
                                    );
                                }
                            }
                            self.load_setup_fields();
                            self.save_settings();
                            self.status = if detected.is_empty() {
                                "Auto-detect: no games found in the configured libraries"
                                    .to_string()
                            } else {
                                format!(
                                    "Auto-detected {} game(s): {}",
                                    detected.len(),
                                    names.join(", ")
                                )
                            };
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Create models folder tree (game VPKs)").clicked() {
                            let path = self.su_game.trim();
                            if path.is_empty() {
                                self.status =
                                    "Create models folder tree: Game dir is empty".to_string();
                            } else {
                                match packages::create_models_folder_tree(std::path::Path::new(path))
                                {
                                    Ok(t) => {
                                        self.status = format!(
                                            "Models folder tree: {} package(s), {} models/ entries, {} folder(s) created",
                                            t.packages_scanned, t.model_entries, t.dirs_created
                                        )
                                    }
                                    Err(e) => self.status = format!("Error: {:#}", e),
                                }
                            }
                        }
                    });
                }
                Tab::Edit => {
                    ui.label("QC file or folder:");
                    labeled(ui, "QC path", &mut self.edit_qc);
                    ui.horizontal(|ui| {
                        if ui.button("Use in Compile").clicked() {
                            self.compile_qc = self.edit_qc.clone();
                            self.settings.last_qc = self.edit_qc.clone();
                            let _ = crate::settings::save_settings(&self.settings);
                            self.tab = Tab::Compile;
                            self.status = "QC set in Compile tab".to_string();
                        }
                        if ui.button("Open in editor").clicked() {
                            let path = self.edit_qc.clone();
                            match std::process::Command::new("xdg-open")
                                .arg(&path)
                                .spawn()
                            {
                                Ok(_) => self.status = format!("Opening {}", path),
                                Err(e) => {
                                    self.status = format!("Error opening editor: {}", e)
                                }
                            }
                        }
                        if ui.button("Decompile").clicked() {
                            self.run_edit_decompile();
                        }
                    });
                }
                Tab::Patch => {
                    ui.label("Patch an MDL binary (writes a *_patched.mdl copy)");
                    labeled(ui, "MDL input (file or folder)", &mut self.patch_mdl);
                    ui.checkbox(
                        &mut self.patch_recursive,
                        "Folder and subfolders (when input is a folder)",
                    );
                    labeled(ui, "Internal MDL name", &mut self.patch_internal);
                    ui.horizontal(|ui| {
                        ui.label("Illum position (X Y Z)");
                        ui.text_edit_singleline(&mut self.patch_illum_x);
                        ui.text_edit_singleline(&mut self.patch_illum_y);
                        ui.text_edit_singleline(&mut self.patch_illum_z);
                    });
                    labeled(ui, "ANI file name", &mut self.patch_ani);
                    labeled(ui, "CD material (first path)", &mut self.patch_cd);
                    labeled(ui, "Bodygroup name (first)", &mut self.patch_bodygroup);
                    ui.checkbox(&mut self.patch_ambient, "Ambient Boost");
                    ui.checkbox(&mut self.patch_opaque, "Opaque");
                    ui.checkbox(&mut self.patch_mostly, "Mostly Opaque");
                    ui.checkbox(&mut self.patch_hb_enabled, "Edit hitbox (first set)");
                    labeled(ui, "Hitbox index", &mut self.patch_hb_index);
                    labeled(ui, "Hitbox group", &mut self.patch_hb_group);
                    labeled(ui, "Hitbox min (X Y Z)", &mut self.patch_hb_min);
                    labeled(ui, "Hitbox max (X Y Z)", &mut self.patch_hb_max);
                }
                Tab::Update => {
                    ui.label(format!(
                        "Current version: {}",
                        env!("CARGO_PKG_VERSION")
                    ));
                    ui.label("Check the latest Crowbar++ GitHub release, download and extract it (UpdateUserControl).");
                    labeled(ui, "Download folder", &mut self.settings.update_download_path);
                    ui.checkbox(
                        &mut self.settings.update_to_new_path,
                        "Update to new folder (keep current version)",
                    );
                    labeled(
                        ui,
                        "Update folder",
                        &mut self.settings.update_download_path_new,
                    );
                    ui.checkbox(
                        &mut self.settings.update_copy_settings,
                        "Copy settings from current version to new version",
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Check for update").clicked() {
                            self.run_update(ctx, "check");
                        }
                        if ui.button("Download update").clicked() {
                            self.run_update(ctx, "download");
                        }
                        if ui.button("Update").clicked() {
                            self.run_update(ctx, "update");
                        }
                        if ui.button("Save settings").clicked() {
                            self.save_settings();
                            self.status = "Settings saved".to_string();
                        }
                    });
                }
                Tab::Options => {
                    ui.label("Options (persisted alongside game setups)");
                    ui.checkbox(
                        &mut self.settings.stricter_format,
                        "Stricter SMD format (no indent on time lines)",
                    );
                    ui.checkbox(
                        &mut self.settings.debug_info,
                        "Write decompile debug log files",
                    );
                    ui.checkbox(
                        &mut self.settings.bone_anim_subfolder,
                        "Bone animations in subfolder",
                    );
                    ui.checkbox(
                        &mut self.settings.mixed_case,
                        "Mixed-case QC keywords ($ModelName, $BodyGroup...)",
                    );
                    ui.checkbox(
                        &mut self.settings.seqkv_as_sequence,
                        "Emit all sequences as single-line $sequence (keyvalues always kept via keyvalues block)",
                    );
                    ui.checkbox(
                        &mut self.settings.skin_family_single_line,
                        "QC skin families on single line ($texturegroup)",
                    );
                    ui.separator();
                    ui.label("Auto-open (command-line) / Drag-and-drop options");
                    ui.checkbox(&mut self.settings.opt_auto_vpk, "Auto-open VPK");
                    labeled(ui, "  VPK action (unpack|publish|unknown)", &mut self.settings.opt_auto_vpk_action);
                    ui.checkbox(&mut self.settings.opt_auto_gma, "Auto-open GMA");
                    labeled(ui, "  GMA action (unpack|publish|unknown)", &mut self.settings.opt_auto_gma_action);
                    ui.checkbox(&mut self.settings.opt_auto_fpx, "Auto-open FPX");
                    ui.checkbox(&mut self.settings.opt_auto_mdl, "Auto-open MDL");
                    ui.checkbox(&mut self.settings.opt_auto_mdl_preview, "  MDL for Preview");
                    ui.checkbox(&mut self.settings.opt_auto_mdl_decompile, "  MDL for Decompile");
                    ui.checkbox(&mut self.settings.opt_auto_mdl_view, "  MDL for View");
                    labeled(ui, "  MDL action (preview|decompile|view)", &mut self.settings.opt_auto_mdl_action);
                    ui.checkbox(&mut self.settings.opt_auto_qc, "Auto-open QC");
                    labeled(ui, "  Folder action (decompile|compile|pack|publish|unpack)", &mut self.settings.opt_auto_folder_action);
                    labeled(ui, "Drag-drop VPK action", &mut self.settings.opt_drag_vpk_action);
                    labeled(ui, "Drag-drop GMA action", &mut self.settings.opt_drag_gma_action);
                    ui.checkbox(&mut self.settings.opt_drag_mdl_preview, "Drag-drop MDL for Preview");
                    ui.checkbox(&mut self.settings.opt_drag_mdl_decompile, "Drag-drop MDL for Decompile");
                    ui.checkbox(&mut self.settings.opt_drag_mdl_view, "Drag-drop MDL for View");
                    labeled(ui, "Drag-drop MDL action", &mut self.settings.opt_drag_mdl_action);
                    labeled(ui, "Drag-drop folder action", &mut self.settings.opt_drag_folder_action);
                    ui.separator();
                    ui.label("Windows context-menu / Open With (persisted selection)");
                    ui.checkbox(&mut self.settings.opt_ctx_menu, "Integrate context menu items");
                    ui.checkbox(&mut self.settings.opt_ctx_submenu, "Integrate submenu");
                    ui.checkbox(&mut self.settings.opt_open_with, "Open With Crowbar");
                    ui.checkbox(&mut self.settings.opt_open_view_mdl, "View MDL file");
                    ui.checkbox(&mut self.settings.opt_open_decompile_mdl, "Decompile MDL file");
                    ui.checkbox(&mut self.settings.opt_open_decompile_folder, "Decompile folder");
                    ui.checkbox(&mut self.settings.opt_open_decompile_folder_recursive, "Decompile folder and subfolders");
                    ui.checkbox(&mut self.settings.opt_open_compile_qc, "Compile QC file");
                    ui.checkbox(&mut self.settings.opt_open_compile_folder, "Compile folder");
                    ui.checkbox(&mut self.settings.opt_open_compile_folder_recursive, "Compile folder and subfolders");
                    if ui
                        .button("Apply file associations (.vpk/.gma/.fpx/.mdl/.qc)")
                        .clicked()
                    {
                        let exe = std::env::current_exe()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_else(|_| "CrowbarRS".to_string());
                        match crate::shell::apply_file_associations(
                            &self.settings,
                            &exe,
                            None,
                        ) {
                            Ok(ops) => {
                                self.status = format!(
                                    "Applied {} file-association registry operation(s)",
                                    ops.len()
                                )
                            }
                            Err(e) => self.status = format!("Error: {:#}", e),
                        }
                    }
                    ui.label(format!(
                        "Settings file: {}",
                        crate::settings::settings_path().display()
                    ));
                    if ui.button("Save").clicked() {
                        self.save_settings();
                    }
                }
                Tab::View => {
                    ui.label("Data Viewer: model information (Crowbar++ View mode)");
                    ui.horizontal(|ui| {
                        ui.label("MDL file");
                        ui.text_edit_singleline(&mut self.input);
                        ui.label("Override MDL version (0=none)");
                        ui.text_edit_singleline(&mut self.view_override_version);
                        if ui.button("Show model information").clicked() {
                            self.run_info();
                        }
                    });
                    ui.separator();
                    ui.label("3D preview: drag to orbit, wheel to zoom");
                    labeled(ui, "SMD file", &mut self.view_smd);
                    if ui.button("Load SMD").clicked() {
                        match crate::viewer::load_reference_smd(&PathBuf::from(
                            self.view_smd.trim(),
                        )) {
                            Ok(m) => {
                                self.status = format!(
                                    "Loaded {} ({} triangles, radius {:.2})",
                                    self.view_smd,
                                    m.tris.len(),
                                    m.radius
                                );
                                self.view_mesh = Some(m);
                            }
                            Err(e) => {
                                self.status = format!("Error loading SMD: {:#}", e);
                                self.view_mesh = None;
                            }
                        }
                    }
                    labeled(ui, "Animation SMD", &mut self.view_anim);
                    if ui.button("Load Anim").clicked() {
                        match crate::viewer::load_animation_smd(&PathBuf::from(
                            self.view_anim.trim(),
                        )) {
                            Ok(c) => {
                                self.status = format!(
                                    "Loaded animation {} ({} frames)",
                                    self.view_anim,
                                    c.frames.len()
                                );
                                self.view_clip = Some(c);
                                self.view_frame = 0.0;
                                self.view_time = 0.0;
                            }
                            Err(e) => {
                                self.status = format!("Error loading anim: {:#}", e);
                                self.view_clip = None;
                            }
                        }
                    }
                    if let Some(clip) = &self.view_clip {
                        let max_frame = (clip.frames.len().saturating_sub(1)) as f32;
                        ui.checkbox(&mut self.view_playing, "Play animation (30 fps)");
                        ui.add(
                            egui::Slider::new(&mut self.view_frame, 0.0..=max_frame)
                                .text("Frame"),
                        );
                        if self.view_playing && clip.frames.len() > 1 {
                            self.view_time += ctx.input(|i| i.predicted_dt);
                            let f = (self.view_time * 30.0) as usize
                                % clip.frames.len();
                            self.view_frame = f as f32;
                            ctx.request_repaint_after(Duration::from_millis(33));
                        }
                    }
                    if let Some(mut mesh) = self.view_mesh.clone() {
                        let draw_tris = match &self.view_clip {
                            Some(clip) => crate::viewer::skin_frame(
                                &mesh,
                                clip,
                                self.view_frame.round().max(0.0) as usize,
                            ),
                            None => mesh.tris.clone(),
                        };
                        // Frame the *drawn* pose (animation may move
                        // the bounds away from the bind center).
                        {
                            let mut mn = [f32::INFINITY; 3];
                            let mut mx = [f32::NEG_INFINITY; 3];
                            for t in &draw_tris {
                                for p in t {
                                    for c in 0..3 {
                                        mn[c] = mn[c].min(p[c]);
                                        mx[c] = mx[c].max(p[c]);
                                    }
                                }
                            }
                            if mn[0].is_finite() {
                                mesh.center = [
                                    (mn[0] + mx[0]) / 2.0,
                                    (mn[1] + mx[1]) / 2.0,
                                    (mn[2] + mx[2]) / 2.0,
                                ];
                                mesh.radius = [
                                    (mx[0] - mn[0]) / 2.0,
                                    (mx[1] - mn[1]) / 2.0,
                                    (mx[2] - mn[2]) / 2.0,
                                ]
                                .into_iter()
                                .fold(0.0f32, f32::max)
                                .max(0.001);
                            }
                        }
                        if !self.view_textures.contains_key("") {
                            let white = ctx.load_texture(
                                "white1x1",
                                egui::ColorImage::new([1, 1], egui::Color32::WHITE),
                                egui::TextureOptions::LINEAR,
                            );
                            self.view_textures.insert(String::new(), white);
                        }
                        for (mat, tex) in &mesh.textures {
                            if !self.view_textures.contains_key(mat) {
                                let pixels: Vec<egui::Color32> = tex
                                    .pixels
                                    .iter()
                                    .map(|p| egui::Color32::from_rgb(p[0], p[1], p[2]))
                                    .collect();
                                let image = egui::ColorImage {
                                    size: [tex.width as usize, tex.height as usize],
                                    pixels,
                                };
                                let handle = ctx.load_texture(
                                    format!("mat-{}", mat),
                                    image,
                                    egui::TextureOptions::LINEAR,
                                );
                                self.view_textures.insert(mat.clone(), handle);
                            }
                        }
                        draw_mesh_view(
                            ui,
                            &draw_tris,
                            &mesh,
                            &self.view_textures.clone(),
                            &mut self.view_yaw,
                            &mut self.view_pitch,
                            &mut self.view_zoom,
                        );
                    } else {
                        ui.label("No mesh loaded — pick a decompiled *_reference.smd");
                    }
                }
                _ => {
                    ui.label(match self.tab {
                        Tab::Decompile => "Decompile a Source/GoldSrc/Titanfall model (.mdl) to QC + SMD",
                        Tab::Pack => "Pack a folder into .gma, .vpk or .apk",
                        Tab::Unpack => "Unpack a .gma, .vpk, .fpx or .apk package",
                        Tab::View => "Show model information",
                        _ => unreachable!(),
                    });
                    labeled(ui, "Input", &mut self.input);
                    labeled(ui, "Output", &mut self.output);
                    if self.tab == Tab::Decompile {
                        ui.label("Outputs (Crowbar++ Decompile settings)");
                        ui.checkbox(&mut self.settings.out_qc, "QC file");
                        ui.checkbox(
                            &mut self.settings.out_reference_smd,
                            "Reference mesh SMD (LOD0)",
                        );
                        ui.checkbox(&mut self.settings.out_lod_smd, "LOD mesh SMDs");
                        ui.checkbox(&mut self.settings.out_bone_anim_smd, "Bone animation SMDs");
                        ui.checkbox(&mut self.settings.out_physics_smd, "Physics mesh SMD");
                        ui.checkbox(&mut self.settings.out_vta, "Vertex animation VTA files");
                        ui.checkbox(&mut self.settings.out_texture_bmp, "Texture BMP files");
                        ui.checkbox(&mut self.settings.out_log, "Decompile log file");
                        ui.checkbox(
                            &mut self.settings.remove_path_from_smd_materials,
                            "Remove path from SMD material names",
                        );
                        ui.checkbox(
                            &mut self.settings.qc_only_changed_materials,
                            "Only changed materials in $texturegroup",
                        );
                        ui.checkbox(
                            &mut self.settings.qc_include_define_bone_lines,
                            "Include $definebone lines in QC",
                        );
                        ui.checkbox(
                            &mut self.settings.debug_info_files,
                            "Debug info files + VMT comments",
                        );
                        ui.checkbox(
                            &mut self.settings.procedural_bones_vrd,
                            "Procedural bones VRD file",
                        );
                        ui.checkbox(
                            &mut self.settings.declare_sequence_qci,
                            "DeclareSequence QCI file",
                        );
                        ui.checkbox(
                            &mut self.settings.group_into_qci,
                            "Group QC into QCI files",
                        );
                        ui.checkbox(
                            &mut self.settings.folder_for_each_model,
                            "Folder for each model",
                        );
                        ui.checkbox(
                            &mut self.settings.prefix_file_names_with_model_name,
                            "Prefix mesh file names with model name",
                        );
                        ui.checkbox(
                            &mut self.settings.use_non_valve_uv_conversion,
                            "Use non-Valve UV conversion",
                        );
                        labeled(
                            ui,
                            "Decompile output option (work_folder|subfolder)",
                            &mut self.settings.decompile_output_option,
                        );
                        labeled(ui, "Decompile output subfolder", &mut self.settings.decompile_output_subfolder_name);
                        labeled(ui, "Decompile work path", &mut self.settings.decompile_output_work_path);
                        ui.horizontal(|ui| {
                            ui.label("Override MDL version (0=none)");
                            ui.text_edit_singleline(&mut self.override_version_text);
                        });
                        if ui.button("Use output option for Output").clicked() {
                            let input = PathBuf::from(&self.input);
                            self.output = crate::settings::resolve_decompile_output(
                                &input,
                                None,
                                &self.settings,
                            )
                            .to_string_lossy()
                            .into_owned();
                        }
                    }
                    if self.tab == Tab::Pack {
                        ui.checkbox(
                            &mut self.settings.pack_multi_vpk,
                            "Multi-file VPK (_dir.vpk + _000.vpk siblings)",
                        );
                        if !self.settings.pack_multi_vpk {
                            labeled(ui, "GMA title (addon.json)", &mut self.settings.pack_gma_title);
                            labeled(ui, "GMA tags (comma separated)", &mut self.settings.pack_gma_tags);
                        }
                        labeled(ui, "Pack options text", &mut self.settings.pack_options_text);
                        ui.checkbox(
                            &mut self.settings.pack_ignore_whitelist_warnings,
                            "Ignore whitelist warnings",
                        );
                        ui.checkbox(&mut self.settings.pack_log, "Write pack-log.txt");
                        // checkbox needs a bool; bind through a temporary
                        let mut parent_mode =
                            self.settings.pack_mode.eq_ignore_ascii_case("parent_folder");
                        if ui
                            .checkbox(&mut parent_mode, "Parent of child folders (pack each child folder)")
                            .changed()
                        {
                            self.settings.pack_mode = if parent_mode {
                                "parent_folder".to_string()
                            } else {
                                "folder".to_string()
                            };
                        }
                    }
                    if self.tab == Tab::Unpack {
                        ui.checkbox(
                            &mut self.unpack_folder_per_package,
                            "Unpack into a folder for each package",
                        );
                        ui.checkbox(
                            &mut self.unpack_keep_full_path,
                            "Keep full path in package",
                        );
                        labeled(ui, "Strip path prefix", &mut self.unpack_strip_prefix);
                        ui.checkbox(&mut self.unpack_log_file, "Write unpack-log.txt");
                        ui.checkbox(
                            &mut self.unpack_recursive,
                            "Folder and subfolders (when Input is a folder)",
                        );
                        labeled(
                            ui,
                            "Output option (same_folder|subfolder|work_folder|game_addons)",
                            &mut self.settings.unpack_output_option,
                        );
                        labeled(ui, "Output subfolder name", &mut self.settings.unpack_output_subfolder_name);
                        labeled(ui, "Unpack work path", &mut self.settings.unpack_output_work_path);
                        if ui.button("Use output option for Output").clicked() {
                            let input = PathBuf::from(&self.input);
                            self.output = crate::settings::resolve_unpack_output(
                                &input,
                                None,
                                &self.settings,
                            )
                            .to_string_lossy()
                            .into_owned();
                        }
                    }
                }
            }
            let busy = self.pending.is_some();
            let show_run = !matches!(
                self.tab,
                Tab::SetupGames | Tab::Edit | Tab::Patch | Tab::Options | Tab::View | Tab::Update
            );
            ui.horizontal(|ui| {
                if show_run && ui.add_enabled(!busy, egui::Button::new("Run")).clicked() {
                    match self.tab {
                        Tab::Decompile => self.run_decompile(),
                        Tab::View => self.run_info(),
                        Tab::Unpack => self.run_unpack(),
                        Tab::Pack => self.run_pack(),
                        Tab::Compile => self.run_compile(ctx),
                        Tab::Workshop => self.run_workshop(ctx),
                        _ => {}
                    }
                }
                if self.tab == Tab::Patch && ui.button("Patch").clicked() {
                    self.run_patch();
                }
                if busy {
                    ui.spinner();
                    ui.label("working...");
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(&self.status);
            });
        });
    }
}

pub fn launch() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1150.0, 760.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "CrowbarRS",
        options,
        Box::new(|cc| {
            let ctx = &cc.egui_ctx;
            let mut style = (*ctx.style()).clone();
            style.spacing.item_spacing = egui::vec2(10.0, 8.0);
            style.spacing.button_padding = egui::vec2(12.0, 5.0);
            style.visuals.panel_fill = egui::Color32::from_rgb(34, 36, 41);
            style.visuals.window_fill = egui::Color32::from_rgb(34, 36, 41);
            style.visuals.extreme_bg_color = egui::Color32::from_rgb(22, 23, 27);
            style.visuals.selection.bg_fill = egui::Color32::from_rgb(52, 105, 175);
            style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(48, 52, 60);
            style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(62, 68, 80);
            ctx.set_style(style);
            Ok(Box::<App>::default())
        }),
    );
}
