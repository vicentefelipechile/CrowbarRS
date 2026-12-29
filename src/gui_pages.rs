// CrowbarRS GUI pages: sidebar navigation + file explorer, modal file
// browser, card-based tool pages and bottom activity log.

fn muted(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(11.5)
            .color(TEXT_MUTED),
    );
}

fn card(ui: &mut egui::Ui, icon: &str, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(icon)
                        .size(16.0)
                        .color(ACCENT),
                );
                ui.label(
                    egui::RichText::new(title)
                        .size(15.0)
                        .strong()
                        .color(TEXT_MAIN),
                );
            });
            ui.add_space(4.0);
            add(ui);
        });
    ui.add_space(10.0);
}

fn target_is_folder(target: PathTarget) -> bool {
    matches!(
        target,
        PathTarget::InputFolder
            | PathTarget::Output
            | PathTarget::CompileGame
            | PathTarget::CompileOut
            | PathTarget::WsFolder
            | PathTarget::WsOutdir
            | PathTarget::ViewGame
            | PathTarget::SetupGame
            | PathTarget::UpdateDownload
            | PathTarget::UpdateNew
    )
}

fn pick_dialog(target: PathTarget, current: &str) -> Option<PathBuf> {
    let mut dlg = rfd::FileDialog::new();
    let cur = current.trim();
    if !cur.is_empty() {
        let p = Path::new(cur);
        let dir = if p.is_dir() {
            Some(p.to_path_buf())
        } else {
            p.parent().filter(|d| d.is_dir()).map(|d| d.to_path_buf())
        };
        if let Some(d) = dir {
            dlg = dlg.set_directory(d);
        }
    }
    if target_is_folder(target) {
        return dlg.pick_folder();
    }
    match target {
        PathTarget::Input | PathTarget::PatchMdl => {
            dlg = dlg.add_filter("Source / GoldSrc model", &["mdl"]);
        }
        PathTarget::CompileQc | PathTarget::EditQc => {
            dlg = dlg.add_filter("Valve QC", &["qc"]);
        }
        PathTarget::ViewSmd => {
            dlg = dlg
                .add_filter("Source model or SMD", &["mdl", "smd"])
                .add_filter("Compiled model", &["mdl"])
                .add_filter("StudioModel SMD", &["smd"]);
        }
        PathTarget::ViewAnim => {
            dlg = dlg.add_filter("StudioModel SMD", &["smd"]);
        }
        PathTarget::WsPreview => {
            dlg = dlg.add_filter(
                "Preview image",
                &["jpg", "jpeg", "png", "bmp", "tga", "gif", "vtf"],
            );
        }
        PathTarget::UnpackPackage => {
            dlg = dlg.add_filter("Packages", &["gma", "vpk", "fpx", "apk", "hfs"]);
        }
        PathTarget::PackOutput => {
            if cur.is_empty() {
                dlg = dlg.set_file_name("addon.gma");
            }
            dlg = dlg
                .add_filter("Garry's Mod addon", &["gma"])
                .add_filter("Source VPK", &["vpk"])
                .add_filter("APK package", &["apk"]);
            return dlg.save_file();
        }
        _ => {}
    }
    dlg.pick_file()
}

fn path_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    hint: &str,
    target: PathTarget,
) {
    ui.label(
        egui::RichText::new(label)
            .size(12.5)
            .color(TEXT_MUTED),
    );
    ui.horizontal(|ui| {
        let btn_w = 108.0_f32;
        let edit_w = (ui.available_width() - btn_w - 6.0).max(100.0);
        ui.add_sized(
            [edit_w, 27.0],
            egui::TextEdit::singleline(value)
                .hint_text("Enter path or use Browse…")
                .margin(egui::vec2(8.0, 5.0)),
        );
        if ui
            .add_sized(
                [btn_w, 27.0],
                egui::Button::new(format!("{}  Browse…", ph::FOLDER_OPEN)),
            )
            .clicked()
        {
            if let Some(picked) = pick_dialog(target, value) {
                let p = if target_is_folder(target) && picked.is_file() {
                    picked
                        .parent()
                        .map(|x| x.to_path_buf())
                        .unwrap_or(picked)
                } else {
                    picked
                };
                *value = p.to_string_lossy().into_owned();
            }
        }
    });
    if !hint.is_empty() {
        muted(ui, hint);
    }
    ui.add_space(5.0);
}

fn text_field(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    ui.label(egui::RichText::new(label).size(12.5).color(TEXT_MUTED));
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(f32::INFINITY)
            .margin(egui::vec2(8.0, 6.0)),
    );
    ui.add_space(5.0);
}

fn combo_field(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    value: &mut String,
    options: &[(&str, &str)],
    hint: &str,
) {
    ui.label(
        egui::RichText::new(label)
            .size(12.5)
            .color(TEXT_MUTED),
    );
    let display = options
        .iter()
        .find(|(v, _)| v.eq_ignore_ascii_case(value.trim()))
        .map(|(_, d)| (*d).to_string())
        .unwrap_or_else(|| value.clone());
    egui::ComboBox::from_id_salt(id)
        .selected_text(display)
        .width(ui.available_width().min(380.0))
        .show_ui(ui, |ui| {
            for (v, d) in options {
                if ui
                    .selectable_label(value.eq_ignore_ascii_case(v), *d)
                    .clicked()
                {
                    *value = (*v).to_string();
                }
            }
        });
    if !hint.is_empty() {
        muted(ui, hint);
    }
    ui.add_space(5.0);
}

fn primary_action(ui: &mut egui::Ui, icon: &str, label: &str, enabled: bool) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(
            egui::RichText::new(format!("{}  {}", icon, label))
                .size(14.0)
                .strong()
                .color(egui::Color32::WHITE),
        )
        .fill(if enabled { ACCENT } else { ACCENT_DARK })
        .stroke(egui::Stroke::new(1.0_f32, ACCENT))
        .rounding(6.0)
        .min_size(egui::vec2(200.0, 34.0)),
    )
    .clicked()
}

fn nav_item(ui: &mut egui::Ui, selected: bool, icon: &str, title: &str, desc: &str) -> bool {
    let fill = if selected {
        ACCENT_DARK
    } else {
        egui::Color32::TRANSPARENT
    };
    let stroke = if selected {
        egui::Stroke::new(1.0_f32, ACCENT)
    } else {
        egui::Stroke::NONE
    };
    let text_color = if selected { TEXT_MAIN } else { TEXT_MUTED };
    let icon_color = if selected {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_rgb(122, 166, 255)
    };
    let mut job = egui::text::LayoutJob::default();
    job.append(
        icon,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(16.0),
            color: icon_color,
            valign: egui::Align::Center,
            ..Default::default()
        },
    );
    job.append(
        &format!("   {}", title),
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(13.5),
            color: text_color,
            valign: egui::Align::Center,
            ..Default::default()
        },
    );
    let resp = ui
        .add(
            egui::Button::new(job)
                .fill(fill)
                .stroke(stroke)
                .rounding(6.0)
                .min_size(egui::vec2(ui.available_width(), 27.0)),
        )
        .on_hover_text(desc);
    resp.clicked()
}

fn nav_group(ui: &mut egui::Ui, label: &str) {
    ui.add_space(3.0);
    ui.label(
        egui::RichText::new(label)
            .size(9.5)
            .strong()
            .color(egui::Color32::from_rgb(112, 126, 150)),
    );
}

impl App {
    fn sidebar_ui(&mut self, ctx: &egui::Context) {
        let mut chosen_tab: Option<Tab> = None;
        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(238.0)
            .width_range(220.0..=320.0)
            .frame(
                egui::Frame::none()
                    .fill(BG_PANEL)
                    .inner_margin(egui::Margin::same(10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(ph::CUBE_TRANSPARENT)
                            .size(27.0)
                            .color(ACCENT),
                    );
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("CrowbarRS")
                                .size(19.0)
                                .strong()
                                .color(TEXT_MAIN),
                        );
                        muted(ui, "Source + GoldSrc asset toolkit");
                    });
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(2.0);
                ui.spacing_mut().item_spacing.y = 3.0;
                let groups: [(&str, &[(&str, &str, &str, Tab)]); 5] = [
                    (
                        "MODEL",
                        &[
                            (ph::ARROW_FAT_LINES_DOWN, "Decompile", "MDL to QC + SMD", Tab::Decompile),
                            (ph::HAMMER, "Compile", "QC to MDL (studiomdl++)", Tab::Compile),
                            (ph::PENCIL_SIMPLE, "Edit QC", "Edit QC and send to Compile", Tab::Edit),
                            (ph::WRENCH, "Patch MDL", "Binary MDL patcher", Tab::Patch),
                        ],
                    ),
                    (
                        "INSPECT",
                        &[(ph::CUBE, "View / 3D", "Model info and 3D preview", Tab::View)],
                    ),
                    (
                        "PACKAGES",
                        &[
                            (ph::PACKAGE, "Pack", "Folder to GMA / VPK / APK", Tab::Pack),
                            (ph::FOLDER_OPEN, "Unpack", "GMA / VPK / FPX / APK / HFS", Tab::Unpack),
                        ],
                    ),
                    (
                        "WORKSHOP",
                        &[
                            (ph::DOWNLOAD_SIMPLE, "Download", "Steam Workshop downloader", Tab::Download),
                            (ph::UPLOAD_SIMPLE, "Publish", "Publish to Steam Workshop", Tab::Publish),
                        ],
                    ),
                    (
                        "CONFIG",
                        &[
                            (ph::GAME_CONTROLLER, "Game Setups", "Games, tools, libraries, macros", Tab::SetupGames),
                            (ph::SLIDERS, "Options", "Decompile, drag/drop, shell options", Tab::Options),
                            (ph::ARROWS_CLOCKWISE, "Update", "Check and install updates", Tab::Update),
                        ],
                    ),
                ];
                egui::ScrollArea::vertical()
                    .id_salt("nav_scroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (group, items) in groups {
                            nav_group(ui, group);
                            for (icon, title, desc, tab) in items {
                                if nav_item(ui, self.tab == *tab, icon, title, desc) {
                                    chosen_tab = Some(*tab);
                                }
                            }
                        }
                    });
                let footer_y = ui.available_height();
                if footer_y > 48.0 {
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        muted(
                            ui,
                            &format!(
                                "v{} · Drop a file anywhere to open it",
                                env!("CARGO_PKG_VERSION")
                            ),
                        );
                        ui.separator();
                    });
                }
            });
        if let Some(t) = chosen_tab {
            self.set_tab(t);
            self.status = format!("{} selected", page_title(t));
        }
    }

    // ------------------------------------------------------------ pages

    fn ui_decompile(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::CUBE, "Source model", |ui| {
            path_field(
                ui,
                "MDL file or folder",
                &mut self.input,
                "Select a .mdl file, or a folder (use recursive processing below for subfolders).",
                PathTarget::Input,
            );
            ui.horizontal(|ui| {
                if ui
                    .button(format!("{}  Choose folder…", ph::FOLDER_OPEN))
                    .clicked()
                {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.input = p.to_string_lossy().into_owned();
                    }
                }
                ui.checkbox(&mut self.settings.stricter_format, "Stricter SMD format");
                ui.checkbox(&mut self.settings.mixed_case, "Mixed-case QC keywords");
            });
        });
        card(ui, ph::FOLDER_OPEN, "Destination", |ui| {
            path_field(
                ui,
                "Output folder",
                &mut self.output,
                "Leave empty to resolve from the output option below.",
                PathTarget::Output,
            );
            let mut resolve = false;
            ui.horizontal(|ui| {
                combo_field(
                    ui,
                    "dec_out_opt",
                    "Output path option",
                    &mut self.settings.decompile_output_option,
                    &[("work_folder", "Work folder"), ("subfolder", "Subfolder from MDL")],
                    "",
                );
                if ui.button(format!("{}  Resolve", ph::ARROW_RIGHT)).clicked() {
                    resolve = true;
                }
            });
            if resolve {
                let input = PathBuf::from(&self.input);
                self.output = crate::settings::resolve_decompile_output(
                    &input,
                    None,
                    &self.settings,
                )
                .to_string_lossy()
                .into_owned();
            }
            text_field(ui, "Output subfolder name", &mut self.settings.decompile_output_subfolder_name, "");
            path_field(
                ui,
                "Work folder",
                &mut self.settings.decompile_output_work_path,
                "",
                PathTarget::Output,
            );
            let mut ver = self.override_version_text.clone();
            if ver.trim().is_empty() {
                ver = "0".to_string();
            }
            combo_field(
                ui,
                "mdl_override",
                "MDL format override",
                &mut ver,
                &[
                    ("0", "Auto-detect from header"),
                    ("6", "Legacy 06"),
                    ("10", "GoldSrc 10"),
                    ("27", "Source 27"),
                    ("28", "Source 28"),
                    ("29", "Source 29"),
                    ("30", "Source 30"),
                    ("31", "Source 31"),
                    ("32", "Source 32"),
                    ("35", "Source 35/36"),
                    ("36", "Source 36"),
                    ("37", "Source 37"),
                    ("38", "Source 38"),
                    ("44", "Source 44"),
                    ("45", "Source 45"),
                    ("46", "Source 46"),
                    ("47", "Source 47"),
                    ("48", "Source 48"),
                    ("49", "Source 49"),
                    ("52", "Titanfall 52"),
                    ("53", "Titanfall 53"),
                    ("57", "Titanfall 57"),
                ],
                "Use only when the MDL header version cannot be detected correctly.",
            );
            self.override_version_text = ver;
        });
        card(ui, ph::CHECK_SQUARE, "Mesh, animation and QC outputs", |ui| {
            ui.columns(2, |cols| {
                cols[0].checkbox(&mut self.settings.out_qc, "QC file (.qc)");
                cols[0].checkbox(&mut self.settings.out_reference_smd, "Reference mesh SMD (LOD0)");
                cols[0].checkbox(&mut self.settings.out_lod_smd, "LOD mesh SMDs");
                cols[0].checkbox(&mut self.settings.out_bone_anim_smd, "Bone animation SMDs");
                cols[0].checkbox(&mut self.settings.bone_anim_subfolder, "  animations in subfolder");
                cols[0].checkbox(&mut self.settings.out_physics_smd, "Physics mesh SMD");
                cols[0].checkbox(&mut self.settings.out_vta, "Vertex animation VTA files");
                cols[0].checkbox(&mut self.settings.out_texture_bmp, "Texture BMP files");
                cols[1].checkbox(&mut self.settings.out_log, "Decompile log file");
                cols[1].checkbox(&mut self.settings.debug_info, "Debug info VMT comments");
                cols[1].checkbox(&mut self.settings.debug_info_files, "Debug accessed-bytes files");
                cols[1].checkbox(&mut self.settings.procedural_bones_vrd, "Procedural bones VRD");
                cols[1].checkbox(&mut self.settings.declare_sequence_qci, "DeclareSequence QCI");
                cols[1].checkbox(&mut self.settings.group_into_qci, "Group QC into QCI files");
                cols[1].checkbox(&mut self.settings.folder_for_each_model, "Folder for each model");
                cols[1].checkbox(&mut self.settings.seqkv_as_sequence, "All sequences as $sequence");
            });
        });
        card(ui, ph::SLIDERS, "QC and material options", |ui| {
            ui.columns(2, |cols| {
                cols[0].checkbox(
                    &mut self.settings.remove_path_from_smd_materials,
                    "Move texture paths to $cdmaterials",
                );
                cols[0].checkbox(
                    &mut self.settings.qc_only_changed_materials,
                    "Only changed materials in $texturegroup",
                );
                cols[0].checkbox(
                    &mut self.settings.qc_include_define_bone_lines,
                    "Include $definebone lines in QC",
                );
                cols[0].checkbox(
                    &mut self.settings.use_non_valve_uv_conversion,
                    "Non-Valve UV conversion",
                );
                cols[1].checkbox(
                    &mut self.settings.prefix_file_names_with_model_name,
                    "Prefix mesh names with model name",
                );
                cols[1].checkbox(
                    &mut self.settings.skin_family_single_line,
                    "Skin family on one line",
                );
            });
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::ARROW_FAT_LINES_DOWN, "Decompile Model", !self.input.trim().is_empty()) {
                self.run_decompile();
            }
            muted(ui, "Runs decompile, writes files to the output folder and reports counts in the log.");
        });
    }

    fn ui_compile(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        card(ui, ph::HAMMER, "Input and toolchain", |ui| {
            path_field(
                ui,
                "QC file or folder",
                &mut self.compile_qc,
                "Select a .qc file, or a folder of QCs with recursive mode enabled.",
                PathTarget::CompileQc,
            );
            ui.checkbox(
                &mut self.settings.compile_recursive,
                "Folder mode: compile subfolders recursively",
            );
            path_field(
                ui,
                "Game directory (-game)",
                &mut self.compile_game,
                "Folder that contains gameinfo.txt.",
                PathTarget::CompileGame,
            );
            path_field(
                ui,
                "Output directory (-outdir)",
                &mut self.compile_out,
                "Leave empty to resolve from the output option below.",
                PathTarget::CompileOut,
            );
            let mut resolve = false;
            ui.horizontal(|ui| {
                if ui.button(format!("{}  Resolve output dir", ph::ARROW_RIGHT)).clicked() {
                    resolve = true;
                }
                if ui
                    .button(format!("{}  Select game folder…", ph::FOLDER_OPEN))
                    .clicked()
                {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.compile_game = p.to_string_lossy().into_owned();
                    }
                }
            });
            if resolve {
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
            path_field(
                ui,
                "studiomdl executable",
                &mut self.compile_studiomdl,
                "Path to studiomdl++ / studiomdl.",
                PathTarget::Executable,
            );
        });
        card(ui, ph::STACK, "Automatic LODs", |ui| {
            ui.checkbox(
                &mut self.settings.compile_auto_lod,
                "Generate LOD models automatically during compile",
            );
            muted(
                ui,
                "Creates <name>_lodN.smd from every $model/$bodygroup SMD and appends $lod blocks to a temporary copy of the QC. The source QC is restored unchanged; QCs that already contain $lod are skipped.",
            );
            ui.add_space(3.0);
            let auto_lod = self.settings.compile_auto_lod;
            ui.add_enabled_ui(auto_lod, |ui| {
                combo_field(
                    ui,
                    "auto_lod_levels",
                    "Generated LOD levels",
                    &mut self.settings.compile_auto_lod_levels,
                    &[
                        ("1", "1 LOD  (~50% triangles, switch 14)"),
                        ("2", "2 LODs (~50% / ~25%, switch 14 / 28)"),
                        ("3", "3 LODs (~50% / ~25% / ~12%, switch 14 / 28 / 50)"),
                    ],
                    "",
                );
                text_field(
                    ui,
                    "LOD switch distances (Hammer units)",
                    &mut self.settings.compile_auto_lod_distances,
                    "Comma separated, e.g. 300,500,800 (LOD1, LOD2, LOD3)",
                );
            });
        });
        card(ui, ph::GEAR, "Compiler options", |ui| {
            text_field(ui, "Additional options text", &mut self.settings.compile_options_text, "Passed to studiomdl after CrowbarRS flags.");
            ui.columns(2, |cols| {
                cols[0].checkbox(&mut self.settings.compile_nop4, "-nop4");
                cols[0].checkbox(&mut self.settings.compile_verbose, "-verbose");
                cols[0].checkbox(&mut self.settings.compile_log, "Write compile-log.txt");
                cols[1].checkbox(
                    &mut self.settings.compile_define_bones,
                    "Extract $definebone from compiler output",
                );
                cols[1].checkbox(
                    &mut self.settings.compile_define_bones_create_file,
                    "DefineBones: create QCI file",
                );
                cols[1].checkbox(
                    &mut self.settings.compile_define_bones_overwrite_qci,
                    "DefineBones: overwrite existing QCI",
                );
                cols[1].checkbox(
                    &mut self.settings.compile_define_bones_modify_qc,
                    "DefineBones: append $include to QC",
                );
            });
            text_field(ui, "DefineBones QCI file name", &mut self.settings.compile_qci_file_name, "Name only, e.g. DefineBones (written next to the QC).");
        });
        card(ui, ph::FOLDER_OPEN, "Output path options", |ui| {
            combo_field(
                ui,
                "compile_out_opt",
                "Default output location",
                &mut self.settings.compile_output_option,
                &[
                    ("game_models_folder", "Game's models folder"),
                    ("work_folder", "Work folder"),
                    ("subfolder", "Subfolder inside QC folder"),
                ],
                "",
            );
            text_field(ui, "Output subfolder name", &mut self.settings.compile_output_subfolder_name, "");
            path_field(
                ui,
                "Work folder",
                &mut self.settings.compile_output_work_path,
                "",
                PathTarget::CompileOut,
            );
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::HAMMER, "Compile QC", !self.compile_qc.trim().is_empty()) {
                self.run_compile(ctx);
            }
            muted(ui, "studiomdl++ output and errors are shown in the log below.");
        });
    }

    fn ui_pack(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::PACKAGE, "Input and output", |ui| {
            path_field(
                ui,
                "Input folder",
                &mut self.input,
                "Folder to package.",
                PathTarget::InputFolder,
            );
            path_field(
                ui,
                "Output package file",
                &mut self.output,
                "Example: addon.gma, addon.vpk, addon.apk.",
                PathTarget::PackOutput,
            );
            let current_fmt = Path::new(self.output.trim())
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_else(|| "gma".to_string());
            let mut fmt = current_fmt.clone();
            combo_field(
                ui,
                "pack_format",
                "Package format",
                &mut fmt,
                &[("gma", "GMA (Garry's Mod addon)"), ("vpk", "VPK (Source engine)"), ("apk", "APK (Android/source package)")],
                "",
            );
            if fmt != current_fmt {
                let mut p = PathBuf::from(self.output.trim());
                if !self.output.trim().is_empty() {
                    p.set_extension(&fmt);
                    self.output = p.to_string_lossy().into_owned();
                }
            }
        });
        card(ui, ph::TAG, "GMA metadata", |ui| {
            muted(ui, "Used to regenerate addon.json inside the folder before packing a GMA.");
            text_field(ui, "GMA title", &mut self.settings.pack_gma_title, "Addon title; leave empty to keep addon.json.");
            text_field(ui, "GMA tags (comma separated)", &mut self.settings.pack_gma_tags, "Example: Model, Prop");
        });
        card(ui, ph::SLIDERS, "Packing options", |ui| {
            ui.checkbox(
                &mut self.settings.pack_multi_vpk,
                "Multi-file VPK (_dir.vpk + _000.vpk sibling archives)",
            );
            let mut parent_mode = self
                .settings
                .pack_mode
                .eq_ignore_ascii_case("parent_folder");
            if ui
                .checkbox(
                    &mut parent_mode,
                    "Parent folder mode: pack every child folder",
                )
                .changed()
            {
                self.settings.pack_mode = if parent_mode {
                    "parent_folder".to_string()
                } else {
                    "folder".to_string()
                };
            }
            combo_field(
                ui,
                "pack_out_opt",
                "Output location option",
                &mut self.settings.pack_output_option,
                &[("work_folder", "Work folder"), ("parent_folder", "Parent folder")],
                "",
            );
            path_field(
                ui,
                "Pack parent path",
                &mut self.settings.pack_output_parent_path,
                "",
                PathTarget::Output,
            );
            path_field(
                ui,
                "Pack work folder",
                &mut self.settings.pack_work_path,
                "",
                PathTarget::Output,
            );
            text_field(ui, "Pack options text", &mut self.settings.pack_options_text, "Recorded in pack-log.txt / passed to packer.");
            ui.horizontal(|ui| {
                ui.checkbox(
                    &mut self.settings.pack_ignore_whitelist_warnings,
                    "Ignore whitelist warnings",
                );
                ui.checkbox(&mut self.settings.pack_log, "Write pack-log.txt");
            });
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::PACKAGE, "Pack", !self.input.trim().is_empty() && !self.output.trim().is_empty()) {
                self.run_pack();
            }
            muted(ui, "Output file extension selects the archive format.");
        });
    }

    fn ui_unpack(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::ARCHIVE, "Package and destination", |ui| {
            path_field(
                ui,
                "Package file",
                &mut self.input,
                "Select a .gma/.vpk/.fpx/.apk/.hfs package (or pick a folder below).",
                PathTarget::UnpackPackage,
            );
            ui.horizontal(|ui| {
                ui.checkbox(
                    &mut self.unpack_recursive,
                    "Folder mode: include subfolders",
                );
                if ui
                    .button(format!("{}  Select folder…", ph::FOLDER_OPEN))
                    .clicked()
                {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.input = p.to_string_lossy().into_owned();
                    }
                }
            });
            path_field(
                ui,
                "Output folder",
                &mut self.output,
                "Leave empty to resolve from the output option below.",
                PathTarget::Output,
            );
            let mut resolve = false;
            if ui.button(format!("{}  Resolve output folder", ph::ARROW_RIGHT)).clicked() {
                resolve = true;
            }
            if resolve {
                let input = PathBuf::from(&self.input);
                self.output = crate::settings::resolve_unpack_output(
                    &input,
                    None,
                    &self.settings,
                )
                .to_string_lossy()
                .into_owned();
            }
            combo_field(
                ui,
                "unpack_out_opt",
                "Output option",
                &mut self.settings.unpack_output_option,
                &[
                    ("same_folder", "Same folder as package"),
                    ("subfolder", "Subfolder of package"),
                    ("work_folder", "Work folder"),
                    ("game_addons", "Game's add-ons folder"),
                ],
                "",
            );
            text_field(ui, "Output subfolder name", &mut self.settings.unpack_output_subfolder_name, "");
            path_field(
                ui,
                "Work folder",
                &mut self.settings.unpack_output_work_path,
                "",
                PathTarget::Output,
            );
        });
        card(ui, ph::SLIDERS, "Extraction options", |ui| {
            ui.checkbox(
                &mut self.unpack_folder_per_package,
                "Unpack into a folder for each package",
            );
            ui.checkbox(
                &mut self.unpack_keep_full_path,
                "Keep full path inside package",
            );
            text_field(ui, "Strip path prefix", &mut self.unpack_strip_prefix, "Relative path prefix to remove when Keep full path is off.");
            ui.checkbox(&mut self.unpack_log_file, "Write unpack-log.txt");
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::FOLDER_OPEN, "Unpack", !self.input.trim().is_empty()) {
                self.run_unpack();
            }
            muted(ui, "Supports GMA, VPK, FPX, APK and HFS archives.");
        });
    }

    fn ui_download(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        self.ws_publish = false;
        card(ui, ph::DOWNLOAD_SIMPLE, "Workshop item", |ui| {
            let current = self
                .ws_app
                .trim()
                .parse::<u32>()
                .ok()
                .and_then(crate::games::info_for_app);
            let selected_text = current
                .map(|g| format!("{} ({})", g.name, g.app_id))
                .unwrap_or_else(|| "Custom / unknown app".to_string());
            ui.label(egui::RichText::new("Game profile").size(12.5).color(TEXT_MUTED));
            egui::ComboBox::from_id_salt("dl_profile")
                .selected_text(selected_text)
                .width(380.0)
                .show_ui(ui, |ui| {
                    for g in crate::games::STEAM_APP_INFOS {
                        if ui
                            .selectable_label(
                                self.ws_app.trim() == g.app_id.to_string(),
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
                    "any content".to_string()
                } else {
                    g.content_extensions
                        .iter()
                        .map(|(e, d)| format!(".{} ({})", e, d))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                muted(ui, &format!("Expected content: {}", exts));
            }
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                text_field(&mut cols[0], "Workshop item ID", &mut self.ws_item, "Numeric item ID or Workshop URL.");
                text_field(&mut cols[1], "Steam App ID", &mut self.ws_app, "e.g. 4000 (Garry's Mod), 550 (L4D2).");
            });
            text_field(ui, "Steam user (blank = anonymous)", &mut self.ws_user, "");
            path_field(
                ui,
                "SteamCMD executable",
                &mut self.ws_steamcmd,
                "Leave empty to search PATH.",
                PathTarget::Executable,
            );
        });
        card(ui, ph::FOLDER_OPEN, "Output and naming", |ui| {
            path_field(
                ui,
                "Output folder",
                &mut self.ws_outdir,
                "Leave empty to resolve from the download output option.",
                PathTarget::WsOutdir,
            );
            if ui.button(format!("{}  Resolve output folder", ph::ARROW_RIGHT)).clicked() {
                self.ws_outdir =
                    crate::settings::resolve_download_output(&self.settings)
                        .to_string_lossy()
                        .into_owned();
            }
            combo_field(
                ui,
                "dl_out_opt",
                "Download output option",
                &mut self.settings.download_output_option,
                &[("documents_folder", "Documents folder"), ("work_folder", "Work folder")],
                "",
            );
            path_field(
                ui,
                "Download work folder",
                &mut self.settings.download_work_path,
                "",
                PathTarget::WsOutdir,
            );
            ui.checkbox(&mut self.ws_unpack, "Unpack downloaded package after download");
            ui.checkbox(
                &mut self.settings.download_convert_expected,
                "Convert to expected file or folder (GMod .lzma to .gma)",
            );
            ui.separator();
            ui.label(egui::RichText::new("File name options").strong());
            ui.columns(2, |cols| {
                cols[0].checkbox(&mut self.settings.download_use_item_id, "Use item ID as file name");
                cols[0].checkbox(&mut self.settings.download_prepend_title, "Prepend item title");
                cols[1].checkbox(&mut self.settings.download_append_datetime, "Append update date/time");
                cols[1].checkbox(&mut self.settings.download_replace_spaces, "Replace spaces with underscores");
            });
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::DOWNLOAD_SIMPLE, "Download Item", !self.ws_item.trim().is_empty()) {
                self.run_workshop(ctx);
            }
            muted(ui, "SteamCMD downloads the item; output naming comes from the options above.");
        });
    }

    fn ui_publish(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        self.ws_publish = true;
        card(ui, ph::PACKAGE, "Addon content", |ui| {
            path_field(
                ui,
                "Addon folder",
                &mut self.ws_folder,
                "Folder containing your addon files (and addon.json for GMod).",
                PathTarget::WsFolder,
            );
            ui.horizontal(|ui| {
                if ui.button(format!("{}  Read addon.json", ph::FILE_CODE)).clicked() {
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
                            if !info.description.is_empty() {
                                self.ws_desc = info.description;
                            }
                            self.status = format!("Loaded {}", p.display());
                        }
                        Err(e) => self.status = format!("Error: {:#}", e),
                    }
                }
                if ui.button(format!("{}  Read workshop item metadata", ph::GLOBE)).clicked() {
                    self.status = "Use Download to inspect Workshop items; Read addon.json reads local metadata.".to_string();
                }
                muted(ui, "addon.json title/tags are filled automatically when present.");
            });
            path_field(
                ui,
                "Preview image (512x512 JPG for GMod)",
                &mut self.ws_preview,
                "Icon/preview used by gmpublish.",
                PathTarget::WsPreview,
            );
        });
        card(ui, ph::CLIPBOARD_TEXT, "Workshop details", |ui| {
            text_field(ui, "Title", &mut self.ws_title, "");
            text_field(ui, "Tags (comma separated)", &mut self.ws_tags, "GMod example: ServerContent, Model, Prop");
            ui.label(egui::RichText::new("Description").size(12.5).color(TEXT_MUTED));
            ui.add(
                egui::TextEdit::multiline(&mut self.ws_desc)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(5.0);
            text_field(ui, "Change note", &mut self.ws_changenote, "Update notes for this revision.");
            ui.columns(2, |cols| {
                text_field(&mut cols[0], "App ID (4000 = GMod gmpublish)", &mut self.ws_pub_app, "");
                text_field(&mut cols[1], "Workshop item ID (0 = new item)", &mut self.ws_pub_id, "");
            });
            combo_field(
                ui,
                "publish_visibility",
                "Visibility (SteamCMD games)",
                &mut self.ws_visibility,
                &[("0", "Public"), ("1", "Friends only"), ("2", "Private")],
                "",
            );
        });
        card(ui, ph::WRENCH, "Tools and credentials", |ui| {
            path_field(
                ui,
                "gmpublish executable (GMod)",
                &mut self.ws_gmpublish,
                "Leave empty to search PATH / server bin.",
                PathTarget::Executable,
            );
            path_field(
                ui,
                "SteamCMD executable (other games)",
                &mut self.ws_steamcmd,
                "",
                PathTarget::Executable,
            );
            text_field(ui, "Steam user (blank = anonymous)", &mut self.ws_user, "");
            text_field(ui, "Extra gmpublish args", &mut self.ws_extra, "");
        });
        card(ui, ph::GLOBE, "Published items", |ui| {
            ui.horizontal(|ui| {
                if ui.button(format!("{}  List published items (gmpublish list)", ph::GLOBE)).clicked() {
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
                if ui.button(format!("{}  Delete item…", ph::TRASH)).clicked() {
                    let id: u64 = self.ws_pub_id.trim().parse().unwrap_or(0);
                    match tools::delete_workshop_item(id, self.ws_confirm_delete) {
                        Ok(m) => self.status = m,
                        Err(e) => self.status = format!("Error: {:#}", e),
                    }
                }
            });
            muted(ui, "Deleting a Workshop item requires Steamworks UGC DeleteItem (SDK/login); other publish flows use gmpublish or SteamCMD VDF.");
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::UPLOAD_SIMPLE, "Publish / Update", !self.ws_folder.trim().is_empty()) {
                self.run_workshop(ctx);
            }
            muted(ui, "GMod uses gmpublish create/update; other games use SteamCMD workshop_build_item.");
        });
    }

    fn ui_view(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        card(ui, ph::MAGNIFYING_GLASS, "Data Viewer (model information)", |ui| {
            path_field(
                ui,
                "MDL file",
                &mut self.input,
                "Select a .mdl model to inspect.",
                PathTarget::Input,
            );
            let mut ver = self.view_override_version.clone();
            if ver.trim().is_empty() {
                ver = "0".to_string();
            }
            combo_field(
                ui,
                "view_override",
                "MDL version override",
                &mut ver,
                &[
                    ("0", "Auto-detect"),
                    ("10", "GoldSrc 10"),
                    ("27", "Source 27"),
                    ("31", "Source 31"),
                    ("36", "Source 36"),
                    ("37", "Source 37"),
                    ("44", "Source 44"),
                    ("48", "Source 48"),
                    ("49", "Source 49"),
                    ("52", "Titanfall 52"),
                    ("53", "Titanfall 53"),
                    ("57", "Titanfall 57"),
                ],
                "",
            );
            self.view_override_version = ver;
            ui.horizontal(|ui| {
                if ui.button(format!("{}  Inspect model", ph::MAGNIFYING_GLASS)).clicked() {
                    self.run_info();
                }
                if ui.button(format!("{}  Clear", ph::X)).clicked() {
                    self.info_text.clear();
                }
                muted(ui, "Output is shown below; scroll for full details.");
            });
            if !self.info_text.is_empty() {
                ui.add(
                    egui::TextEdit::multiline(&mut self.info_text)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(10)
                        .desired_width(f32::INFINITY),
                );
            }
        });
        card(ui, ph::CUBE, "3D Preview", |ui| {
            path_field(
                ui,
                "Model file (MDL) or reference SMD",
                &mut self.view_smd,
                "Select a compiled .mdl or a decompiled reference .smd.",
                PathTarget::ViewSmd,
            );
            ui.horizontal(|ui| {
                if ui.button(format!("{}  Load model", ph::CUBE)).clicked() {
                    let path = PathBuf::from(self.view_smd.trim());
                    match crate::viewer::load_preview_mesh(&path) {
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
                            self.status = format!("Error loading model: {:#}", e);
                            self.view_mesh = None;
                        }
                    }
                }
                if self.view_mesh.is_some() {
                    muted(ui, "Mesh loaded — scroll down to the preview canvas.");
                } else {
                    muted(ui, "Select a .mdl or a decompiled reference .smd.");
                }
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            path_field(
                ui,
                "Animation SMD",
                &mut self.view_anim,
                "Optional: load a bone-animation SMD to pose the reference mesh.",
                PathTarget::ViewAnim,
            );
            ui.horizontal(|ui| {
                if ui.button(format!("{}  Load Anim", ph::PLAY)).clicked() {
                    match crate::viewer::load_animation_smd(&PathBuf::from(self.view_anim.trim())) {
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
                if self.view_clip.is_some() {
                    if ui.button(format!("{}  Clear animation", ph::X)).clicked() {
                        self.view_clip = None;
                        self.view_playing = false;
                        self.view_frame = 0.0;
                    }
                    muted(ui, "Animation loaded. Use the playback controls below.");
                } else {
                    muted(ui, "No animation loaded.");
                }
            });
            ui.add_space(6.0);
            ui.separator();
            path_field(
                ui,
                "GMod game folder (garrysmod)",
                &mut self.view_game,
                "Optional: auto-detected from the model path. Source of models/m_anm.mdl (loose or game VPK).",
                PathTarget::ViewGame,
            );
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("GMod playermodel animation")
                        .size(12.5)
                        .color(TEXT_MUTED),
                );
                egui::ComboBox::from_id_salt("view_gmod_activity")
                    .selected_text(self.view_activity.clone())
                    .show_ui(ui, |ui| {
                        for a in [
                            "walk",
                            "run",
                            "idle",
                            "crouchwalk",
                            "crouchidle",
                            "swim",
                            "jump",
                        ] {
                            ui.selectable_value(&mut self.view_activity, a.to_string(), a);
                        }
                    });
                ui.checkbox(&mut self.view_jigglebones, "Simular jigglebones");
                if ui
                    .button(format!("{}  Load GMod animation", ph::PLAY))
                    .clicked()
                {
                    let path = PathBuf::from(self.view_smd.trim());
                    let ext = path
                        .extension()
                        .map(|e| e.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    if ext != "mdl" {
                        self.status =
                            "GMod animation requires a compiled .mdl playermodel".to_string();
                    } else {
                        let gd = {
                            let s = self.view_game.trim();
                            if s.is_empty() {
                                None
                            } else {
                                Some(PathBuf::from(s))
                            }
                        };
                        match crate::playermodel::load_gmod_anim(
                            &path,
                            gd.as_deref(),
                            &self.view_activity,
                            self.view_mesh.as_ref(),
                            self.view_jigglebones,
                        ) {
                            Ok(ga) => {
                                self.view_anim_info = format!(
                                    "GMod {} · sequence '{}' / '{}' · {}/{} bones matched · {:.0} fps · {} frames · jigglebones: {}",
                                    ga.activity,
                                    ga.sequence,
                                    ga.animation,
                                    ga.matched_bones,
                                    ga.target_bones,
                                    ga.fps,
                                    ga.clip.frames.len(),
                                    if self.view_jigglebones {
                                        format!("{} simulados", ga.jiggle_bones)
                                    } else {
                                        "desactivados".to_string()
                                    }
                                );
                                self.status = format!(
                                    "Loaded GMod animation {} ({} frames) from {}",
                                    ga.animation,
                                    ga.clip.frames.len(),
                                    ga.source
                                );
                                self.view_clip = Some(ga.clip);
                                self.view_frame = 0.0;
                                self.view_time = 0.0;
                                self.view_playing = true;
                            }
                            Err(e) => {
                                self.status =
                                    format!("Error loading GMod animation: {:#}", e);
                                self.view_anim_info.clear();
                            }
                        }
                    }
                }
            });
            if !self.view_anim_info.is_empty() {
                muted(ui, &self.view_anim_info);
            }
            muted(
                ui,
                "Load a .mdl playermodel above, then Load GMod animation to preview the in-game walking pose.",
            );
            ui.add_space(6.0);
            if let Some(clip) = self.view_clip.clone() {
                let fps = if clip.fps > 0.0 { clip.fps } else { 30.0 };
                let max_frame = (clip.frames.len().saturating_sub(1)) as f32;
                ui.horizontal(|ui| {
                    ui.checkbox(
                        &mut self.view_playing,
                        format!("Play animation ({:.0} fps)", fps),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.view_frame, 0.0..=max_frame)
                            .text("Frame"),
                    );
                    muted(ui, &format!("{} frames", clip.frames.len()));
                });
                if self.view_playing && clip.frames.len() > 1 {
                    self.view_time += ctx.input(|i| i.predicted_dt);
                    let f = (self.view_time * fps) as usize % clip.frames.len();
                    self.view_frame = f as f32;
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
                ui.horizontal(|ui| {
                    if ui
                        .button(format!("{}  Export PNG (frame)", ph::DOWNLOAD_SIMPLE))
                        .clicked()
                    {
                        let stem = Path::new(self.view_smd.trim())
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("model")
                            .to_string();
                        let frame = self.view_frame.round().max(0.0) as usize;
                        let default_name =
                            format!("{}_{}_f{}.png", stem, self.view_activity, frame);
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("PNG image", &["png"])
                            .set_file_name(&default_name)
                            .save_file()
                        {
                            match self.view_mesh.clone() {
                                None => {
                                    self.status = "Load a model first".to_string();
                                }
                                Some(mut m) => {
                                    let opts = crate::render::RenderOptions {
                                        width: 768,
                                        height: 768,
                                        yaw: self.view_yaw,
                                        pitch: self.view_pitch,
                                        zoom: self.view_zoom,
                                    };
                                    match crate::viewer::export_clip_png(
                                        &mut m, &clip, frame, opts, &path,
                                    ) {
                                        Ok(()) => {
                                            self.status = format!(
                                                "PNG exported: {} (frame {})",
                                                path.display(),
                                                frame
                                            );
                                        }
                                        Err(e) => {
                                            self.status =
                                                format!("Error exporting PNG: {:#}", e);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if ui
                        .button(format!("{}  Export GIF (loop)", ph::DOWNLOAD_SIMPLE))
                        .clicked()
                    {
                        let stem = Path::new(self.view_smd.trim())
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("model")
                            .to_string();
                        let default_name =
                            format!("{}_{}.gif", stem, self.view_activity);
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Animated GIF", &["gif"])
                            .set_file_name(&default_name)
                            .save_file()
                        {
                            match self.view_mesh.clone() {
                                None => {
                                    self.status = "Load a model first".to_string();
                                }
                                Some(mut m) => {
                                    let opts = crate::render::RenderOptions {
                                        width: 512,
                                        height: 512,
                                        yaw: self.view_yaw,
                                        pitch: self.view_pitch,
                                        zoom: self.view_zoom,
                                    };
                                    let clip2 = clip.clone();
                                    let path2 = path.clone();
                                    self.run_async(ctx, "GIF export", move || {
                                        match crate::viewer::export_clip_gif(
                                            &mut m, &clip2, opts, &path2,
                                        ) {
                                            Ok((n, delay)) => Ok(format!(
                                                "GIF exported: {} ({} frames, {} cs/frame, loop)",
                                                path2.display(),
                                                n,
                                                delay
                                            )),
                                            Err(e) => Err(format!(
                                                "Error exporting GIF: {:#}",
                                                e
                                            )),
                                        }
                                    });
                                }
                            }
                        }
                    }
                });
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
                // Frame the drawn pose.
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
                muted(
                    ui,
                    &format!(
                        "{} triangles · {} bones · drag to orbit · wheel to zoom",
                        draw_tris.len(),
                        mesh.parents.len()
                    ),
                );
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
                ui.add_space(8.0);
                muted(
                    ui,
                    "No mesh loaded. Select a .mdl or reference SMD and press Load model.",
                );
            }
        });
    }

    fn ui_edit(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::PENCIL_SIMPLE, "QC path", |ui| {
            path_field(
                ui,
                "QC file or folder",
                &mut self.edit_qc,
                "Select a .qc file (or folder) from the explorer or Browse.",
                PathTarget::EditQc,
            );
            ui.horizontal(|ui| {
                if ui.button(format!("{}  Use in Compile", ph::HAMMER)).clicked() {
                    self.compile_qc = self.edit_qc.clone();
                    self.settings.last_qc = self.edit_qc.clone();
                    let _ = crate::settings::save_settings(&self.settings);
                    self.set_tab(Tab::Compile);
                    self.status = "QC loaded in Compile".to_string();
                }
                if ui.button(format!("{}  Decompile", ph::ARROW_FAT_LINES_DOWN)).clicked() {
                    self.run_edit_decompile();
                }
                if ui.button(format!("{}  Open in system editor", ph::ARROW_SQUARE_OUT)).clicked() {
                    let path = self.edit_qc.clone();
                    match std::process::Command::new("xdg-open").arg(&path).spawn() {
                        Ok(_) => self.status = format!("Opening {}", path),
                        Err(e) => self.status = format!("Error opening editor: {}", e),
                    }
                }
                if ui.button(format!("{}  Reload preview", ph::ARROWS_CLOCKWISE)).clicked() {
                    match std::fs::read_to_string(self.edit_qc.trim()) {
                        Ok(t) => {
                            self.edit_preview = t;
                            self.status = format!("Loaded {}", self.edit_qc);
                        }
                        Err(e) => {
                            self.status = format!("Error reading QC: {}", e);
                            self.edit_preview.clear();
                        }
                    }
                }
            });
        });
        card(ui, ph::FILE_CODE, "QC contents", |ui| {
            if self.edit_preview.is_empty() {
                muted(
                    ui,
                    "Press Reload preview to show the selected QC file contents here.",
                );
            } else {
                ui.add(
                    egui::TextEdit::multiline(&mut self.edit_preview)
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(18)
                        .desired_width(f32::INFINITY),
                );
            }
        });
    }

    fn ui_patch(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::CUBE, "Target model", |ui| {
            path_field(
                ui,
                "MDL file or folder",
                &mut self.patch_mdl,
                "Patched copies are written as <name>_patched.mdl.",
                PathTarget::PatchMdl,
            );
            ui.checkbox(
                &mut self.patch_recursive,
                "Folder mode: include subfolders",
            );
        });
        card(ui, ph::PENCIL_SIMPLE, "Identity and illumination", |ui| {
            text_field(ui, "Internal MDL name", &mut self.patch_internal, "64-character internal name field.");
            ui.label(egui::RichText::new("Illumination position (X Y Z)").size(12.5).color(TEXT_MUTED));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.patch_illum_x).hint_text("X"));
                ui.add(egui::TextEdit::singleline(&mut self.patch_illum_y).hint_text("Y"));
                ui.add(egui::TextEdit::singleline(&mut self.patch_illum_z).hint_text("Z"));
            });
            ui.add_space(5.0);
            text_field(ui, "ANI file name", &mut self.patch_ani, "");
            text_field(ui, "CD material path", &mut self.patch_cd, "First CD material path.");
            text_field(ui, "Bodygroup name", &mut self.patch_bodygroup, "First bodygroup name.");
        });
        card(ui, ph::FLAG, "Flags", |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.patch_ambient, "Ambient Boost");
                ui.checkbox(&mut self.patch_opaque, "Opaque");
                ui.checkbox(&mut self.patch_mostly, "Mostly Opaque");
            });
        });
        card(ui, ph::CROSSHAIR, "Hitbox", |ui| {
            ui.checkbox(&mut self.patch_hb_enabled, "Edit first hitbox set");
            if self.patch_hb_enabled {
                ui.columns(2, |cols| {
                    text_field(&mut cols[0], "Hitbox index", &mut self.patch_hb_index, "");
                    text_field(&mut cols[1], "Group", &mut self.patch_hb_group, "");
                });
                text_field(ui, "Hitbox min (X Y Z)", &mut self.patch_hb_min, "Example: -8 -8 -8");
                text_field(ui, "Hitbox max (X Y Z)", &mut self.patch_hb_max, "Example: 8 8 8");
            }
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::WRENCH, "Patch MDL", !self.patch_mdl.trim().is_empty()) {
                self.run_patch();
            }
            muted(ui, "A new *_patched.mdl is written next to each input file.");
        });
    }

    fn ui_setup_games(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        card(ui, ph::GAME_CONTROLLER, "Game profiles", |ui| {
            let names: Vec<String> = self.settings.setups.iter().map(|s| s.name.clone()).collect();
            let mut changed = false;
            ui.horizontal_wrapped(|ui| {
                for (i, n) in names.into_iter().enumerate() {
                    if ui
                        .selectable_label(self.settings.selected_setup == i, n)
                        .clicked()
                    {
                        self.settings.selected_setup = i;
                        changed = true;
                    }
                }
            });
            if changed {
                self.load_setup_fields();
            }
            ui.horizontal(|ui| {
                if ui.button(format!("{}  Add", ph::PLUS)).clicked() {
                    self.sync_setup_fields();
                    let mut s = self.settings.selected().clone();
                    if s.name.trim().is_empty() {
                        s.name = "<New Game>".to_string();
                    }
                    self.settings.setups.push(s);
                    self.settings.selected_setup = self.settings.setups.len() - 1;
                    self.load_setup_fields();
                    self.save_settings();
                }
                if ui.button(format!("{}  Clone", ph::COPY)).clicked() {
                    self.sync_setup_fields();
                    let mut s = self.settings.selected().clone();
                    s.name = format!("Clone of {}", s.name);
                    self.settings.setups.push(s);
                    self.settings.selected_setup = self.settings.setups.len() - 1;
                    self.load_setup_fields();
                    self.save_settings();
                }
                if ui.button(format!("{}  Delete", ph::TRASH)).clicked() && self.settings.setups.len() > 1 {
                    let idx = self.settings.selected_setup;
                    self.settings.setups.remove(idx);
                    self.settings.selected_setup = idx.min(self.settings.setups.len() - 1);
                    self.load_setup_fields();
                    self.save_settings();
                }
                if ui.button(format!("{}  Save profile", ph::FLOPPY_DISK)).clicked() {
                    self.save_settings();
                }
            });
        });
        card(ui, ph::GEAR, "Selected game profile", |ui| {
            text_field(ui, "Name", &mut self.su_name, "");
            path_field(
                ui,
                "Game directory (gameinfo.txt)",
                &mut self.su_game,
                "Directory containing gameinfo.txt.",
                PathTarget::SetupGame,
            );
            path_field(
                ui,
                "studiomdl executable",
                &mut self.su_studiomdl,
                "",
                PathTarget::Executable,
            );
            text_field(ui, "Steam App ID", &mut self.su_appid, "");
            path_field(
                ui,
                "Game executable",
                &mut self.su_gameapp,
                "Used by Run game.",
                PathTarget::Executable,
            );
            text_field(ui, "Game executable options", &mut self.su_gameopts, "Passed after -game \"<dir>\".");
            let mut engine = self.su_engine.clone();
            if engine.trim().is_empty() {
                engine = "Source".to_string();
            }
            combo_field(
                ui,
                "setup_engine",
                "Engine",
                &mut engine,
                &[("GoldSource", "GoldSource"), ("Source", "Source"), ("Source 2", "Source 2")],
                "",
            );
            self.su_engine = engine;
            path_field(
                ui,
                "Mapping tool executable",
                &mut self.su_mapping,
                "",
                PathTarget::Executable,
            );
            path_field(
                ui,
                "Packer executable",
                &mut self.su_packer,
                "",
                PathTarget::Executable,
            );
            path_field(
                ui,
                "Viewer / external viewer executable",
                &mut self.su_viewer,
                "",
                PathTarget::Executable,
            );
            path_field(
                ui,
                "Unpacker executable",
                &mut self.su_unpacker,
                "",
                PathTarget::Executable,
            );
        });
        card(ui, ph::FOLDERS, "Libraries and macros", |ui| {
            ui.label(egui::RichText::new("Steam library paths (one per line)").size(12.5).color(TEXT_MUTED));
            ui.add(
                egui::TextEdit::multiline(&mut self.su_libraries)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(5.0);
            ui.label(egui::RichText::new("Macros ($NAME$=value, one per line)").size(12.5).color(TEXT_MUTED));
            ui.add(
                egui::TextEdit::multiline(&mut self.su_macros)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
        });
        card(ui, ph::PLAY, "Actions", |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(format!("{}  Run game", ph::GAME_CONTROLLER)).clicked() {
                    self.sync_setup_fields();
                    let sel = self.settings.selected().clone();
                    let game = PathBuf::from(&sel.game_dir);
                    let exe = PathBuf::from(&sel.game_app_path);
                    let opts = sel.game_app_options.clone();
                    let app = sel.app_id.clone();
                    self.run_async(ctx, "Run game", move || {
                        crate::gameapp::run_game_app(&game, &exe, &opts, &app, &[])
                            .map_err(|e| format!("{:#}", e))?;
                        Ok(format!(
                            "Game app {} finished for {}",
                            exe.display(),
                            game.display()
                        ))
                    });
                }
                if ui.button(format!("{}  Run mapping tool", ph::WRENCH)).clicked() {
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
                if ui.button(format!("{}  Auto-detect from libraries", ph::MAGNIFYING_GLASS)).clicked() {
                    self.sync_setup_fields();
                    let detected = crate::settings::autodetect_from_libraries(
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
                            existing.game_dir = g.game_dir.to_string_lossy().into_owned();
                            if !g.studiomdl.as_os_str().is_empty() {
                                existing.studiomdl = g.studiomdl.to_string_lossy().into_owned();
                            }
                            existing.name = g.name.clone();
                        } else {
                            self.settings.setups.push(crate::settings::GameSetup {
                                name: g.name.clone(),
                                game_dir: g.game_dir.to_string_lossy().into_owned(),
                                studiomdl: g.studiomdl.to_string_lossy().into_owned(),
                                app_id: g.app_id.clone(),
                                viewer: String::new(),
                                unpacker: String::new(),
                                engine: String::new(),
                                game_app_path: g.install_dir.to_string_lossy().into_owned(),
                                game_app_options: String::new(),
                                mapping_tool: String::new(),
                                packer: String::new(),
                            });
                        }
                    }
                    self.load_setup_fields();
                    self.save_settings();
                    self.status = if detected.is_empty() {
                        "Auto-detect: no games found in the configured libraries".to_string()
                    } else {
                        format!(
                            "Auto-detected {} game(s): {}",
                            detected.len(),
                            names.join(", ")
                        )
                    };
                }
                if ui.button(format!("{}  Create models folder tree (game VPKs)", ph::FOLDERS)).clicked() {
                    let path = self.su_game.trim();
                    if path.is_empty() {
                        self.status = "Create models folder tree: Game dir is empty".to_string();
                    } else {
                        match packages::create_models_folder_tree(Path::new(path)) {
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
        });
    }

    fn ui_options(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::SLIDERS, "Decompiler defaults", |ui| {
            ui.columns(2, |cols| {
                cols[0].checkbox(&mut self.settings.stricter_format, "Stricter SMD format (no indent on time lines)");
                cols[0].checkbox(&mut self.settings.debug_info, "Write decompile debug VMT comments");
                cols[0].checkbox(&mut self.settings.debug_info_files, "Write debug accessed-bytes files");
                cols[0].checkbox(&mut self.settings.bone_anim_subfolder, "Bone animations in <model>_anims subfolder");
                cols[0].checkbox(&mut self.settings.mixed_case, "Mixed-case QC keywords ($ModelName, $BodyGroup)");
                cols[1].checkbox(&mut self.settings.seqkv_as_sequence, "All sequences as single-line $sequence");
                cols[1].checkbox(&mut self.settings.skin_family_single_line, "QC skin families on single line");
                cols[1].checkbox(&mut self.settings.remove_path_from_smd_materials, "Move texture paths to $cdmaterials");
                cols[1].checkbox(&mut self.settings.qc_only_changed_materials, "Only changed materials in $texturegroup");
                cols[1].checkbox(&mut self.settings.prefix_file_names_with_model_name, "Prefix mesh names with model name");
            });
        });
        card(ui, ph::LIGHTNING, "Auto-open (files opened with CrowbarRS)", |ui| {
            ui.columns(2, |cols| {
                cols[0].checkbox(&mut self.settings.opt_auto_vpk, "VPK");
                combo_field(&mut cols[0], "oa_vpk", "VPK action", &mut self.settings.opt_auto_vpk_action,
                    &[("unpack", "Unpack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
                cols[0].checkbox(&mut self.settings.opt_auto_gma, "GMA");
                combo_field(&mut cols[0], "oa_gma", "GMA action", &mut self.settings.opt_auto_gma_action,
                    &[("unpack", "Unpack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
                cols[0].checkbox(&mut self.settings.opt_auto_fpx, "FPX (Unpack)");
                cols[0].checkbox(&mut self.settings.opt_auto_qc, "QC (Compile)");
                cols[1].checkbox(&mut self.settings.opt_auto_mdl, "MDL");
                cols[1].checkbox(&mut self.settings.opt_auto_mdl_preview, "  MDL for Preview");
                cols[1].checkbox(&mut self.settings.opt_auto_mdl_decompile, "  MDL for Decompile");
                cols[1].checkbox(&mut self.settings.opt_auto_mdl_view, "  MDL for View");
                combo_field(&mut cols[1], "oa_mdl", "MDL action", &mut self.settings.opt_auto_mdl_action,
                    &[("preview", "Preview"), ("decompile", "Decompile"), ("view", "View"), ("unknown", "Ignore")], "");
                combo_field(&mut cols[1], "oa_folder", "Folder action", &mut self.settings.opt_auto_folder_action,
                    &[("unpack", "Unpack"), ("decompile", "Decompile"), ("compile", "Compile"), ("pack", "Pack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
            });
        });
        card(ui, ph::CURSOR, "Drag-and-drop actions", |ui| {
            ui.columns(2, |cols| {
                combo_field(&mut cols[0], "dd_vpk", "VPK action", &mut self.settings.opt_drag_vpk_action,
                    &[("unpack", "Unpack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
                combo_field(&mut cols[0], "dd_gma", "GMA action", &mut self.settings.opt_drag_gma_action,
                    &[("unpack", "Unpack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
                cols[0].checkbox(&mut self.settings.opt_drag_mdl_preview, "MDL for Preview");
                cols[0].checkbox(&mut self.settings.opt_drag_mdl_decompile, "MDL for Decompile");
                cols[0].checkbox(&mut self.settings.opt_drag_mdl_view, "MDL for View");
                combo_field(&mut cols[1], "dd_mdl", "MDL action", &mut self.settings.opt_drag_mdl_action,
                    &[("preview", "Preview"), ("decompile", "Decompile"), ("view", "View"), ("unknown", "Ignore")], "");
                combo_field(&mut cols[1], "dd_folder", "Folder action", &mut self.settings.opt_drag_folder_action,
                    &[("unpack", "Unpack"), ("decompile", "Decompile"), ("compile", "Compile"), ("pack", "Pack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
            });
        });
        card(ui, ph::DESKTOP, "Windows shell integration", |ui| {
            ui.columns(2, |cols| {
                cols[0].checkbox(&mut self.settings.opt_ctx_menu, "Integrate context-menu items");
                cols[0].checkbox(&mut self.settings.opt_ctx_submenu, "Integrate as submenu");
                cols[0].checkbox(&mut self.settings.opt_open_with, "Open With CrowbarRS");
                cols[0].checkbox(&mut self.settings.opt_open_view_mdl, "View MDL file");
                cols[0].checkbox(&mut self.settings.opt_open_decompile_mdl, "Decompile MDL file");
                cols[1].checkbox(&mut self.settings.opt_open_decompile_folder, "Decompile folder");
                cols[1].checkbox(&mut self.settings.opt_open_decompile_folder_recursive, "Decompile folder and subfolders");
                cols[1].checkbox(&mut self.settings.opt_open_compile_qc, "Compile QC file");
                cols[1].checkbox(&mut self.settings.opt_open_compile_folder, "Compile folder");
                cols[1].checkbox(&mut self.settings.opt_open_compile_folder_recursive, "Compile folder and subfolders");
            });
            if ui.button(format!("{}  Apply file associations (.vpk/.gma/.fpx/.mdl/.qc)", ph::DESKTOP)).clicked() {
                let exe = std::env::current_exe()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_else(|_| "CrowbarRS".to_string());
                match crate::shell::apply_file_associations(&self.settings, &exe, None) {
                    Ok(ops) => {
                        self.status = format!(
                            "Applied {} file-association registry operation(s)",
                            ops.len()
                        )
                    }
                    Err(e) => self.status = format!("Error: {:#}", e),
                }
            }
        });
        card(ui, ph::FLOPPY_DISK, "Settings", |ui| {
            muted(
                ui,
                &format!("Settings file: {}", crate::settings::settings_path().display()),
            );
            if ui.button(format!("{}  Save settings", ph::FLOPPY_DISK)).clicked() {
                self.save_settings();
            }
        });
    }

    fn ui_update(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        card(ui, ph::INFO, "Current installation", |ui| {
            ui.label(format!("CrowbarRS version: {}", env!("CARGO_PKG_VERSION")));
            path_field(
                ui,
                "Download folder",
                &mut self.settings.update_download_path,
                "",
                PathTarget::UpdateDownload,
            );
        });
        card(ui, ph::SLIDERS, "Installation options", |ui| {
            ui.checkbox(
                &mut self.settings.update_to_new_path,
                "Update to a new folder (keep current version)",
            );
            if self.settings.update_to_new_path {
                path_field(
                    ui,
                    "New version folder",
                    &mut self.settings.update_download_path_new,
                    "",
                    PathTarget::UpdateNew,
                );
            }
            ui.checkbox(
                &mut self.settings.update_copy_settings,
                "Copy settings from current version to new version",
            );
        });
        card(ui, ph::PLAY, "Actions", |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(format!("{}  Check for update", ph::MAGNIFYING_GLASS)).clicked() {
                    self.run_update(ctx, "check");
                }
                if ui.button(format!("{}  Download update", ph::DOWNLOAD_SIMPLE)).clicked() {
                    self.run_update(ctx, "download");
                }
                if primary_action(ui, ph::ARROWS_CLOCKWISE, "Install update", true) {
                    self.run_update(ctx, "update");
                }
                if ui.button(format!("{}  Save settings", ph::FLOPPY_DISK)).clicked() {
                    self.save_settings();
                }
            });
            muted(
                ui,
                "The update launcher waits for CrowbarRS to close, replaces files and relaunches when applicable.",
            );
        });
    }

    fn central_ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let tab = self.tab;
        let (title, subtitle) = page_meta(tab);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .size(23.0)
                        .strong()
                        .color(TEXT_MAIN),
                );
                ui.label(
                    egui::RichText::new(subtitle)
                        .size(12.5)
                        .color(TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button(format!("{}  Save settings", ph::FLOPPY_DISK))
                    .on_hover_text("Write current options to the settings file")
                    .clicked()
                {
                    self.save_settings();
                }
                if self.pending.is_some() {
                    ui.spinner();
                    ui.colored_label(TEXT_MUTED, "Working…");
                } else {
                    ui.colored_label(TEXT_OK, egui::RichText::new(format!("{}  Ready", ph::CHECK_CIRCLE)).strong());
                }
            });
        });
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(10.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| match tab {
                Tab::Decompile => self.ui_decompile(ui),
                Tab::Compile => self.ui_compile(ctx, ui),
                Tab::Pack => self.ui_pack(ui),
                Tab::Unpack => self.ui_unpack(ui),
                Tab::Download => self.ui_download(ctx, ui),
                Tab::Publish => self.ui_publish(ctx, ui),
                Tab::View => self.ui_view(ctx, ui),
                Tab::Edit => self.ui_edit(ui),
                Tab::Patch => self.ui_patch(ui),
                Tab::SetupGames => self.ui_setup_games(ctx, ui),
                Tab::Options => self.ui_options(ui),
                Tab::Update => self.ui_update(ctx, ui),
            });
    }
}

fn page_title(tab: Tab) -> &'static str {
    page_meta(tab).0
}

fn page_meta(tab: Tab) -> (&'static str, &'static str) {
    match tab {
        Tab::Decompile => ("Decompile", "Decompile MDL into editable QC, mesh/physics SMDs, flexes and bone animations"),
        Tab::Compile => ("Compile", "Build MDL/VVD/VTX/PHY from QC with studiomdl++ and Crowbar++ options"),
        Tab::Edit => ("Edit QC", "Inspect, edit and route QC source files to Compile or Decompile"),
        Tab::Patch => ("Patch MDL", "Patch binary MDL names, flags, illumination, materials and hitboxes"),
        Tab::View => ("View / 3D", "Model inspector plus interactive SMD and animation preview"),
        Tab::Pack => ("Pack", "Package a folder as GMA (Garry's Mod), VPK (Source) or APK"),
        Tab::Unpack => ("Unpack", "Extract GMA, VPK, FPX, APK and HFS archives"),
        Tab::Download => ("Download", "Fetch Steam Workshop items with SteamCMD and unpack them"),
        Tab::Publish => ("Publish", "Publish or update Workshop addons with gmpublish or SteamCMD VDF"),
        Tab::SetupGames => ("Game Setups", "Manage game profiles, compiler/tool paths, libraries, macros and launches"),
        Tab::Options => ("Options", "Decompiler defaults, auto-open, drag-and-drop and Windows shell integration"),
        Tab::Update => ("Update", "Check, download and install CrowbarRS updates"),
    }
}

fn status_panel_ui(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::bottom("activity_log")
        .resizable(true)
        .default_height(96.0)
        .min_height(70.0)
        .frame(egui::Frame::none().fill(BG_PANEL).inner_margin(egui::Margin::same(10.0)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("{}  ACTIVITY LOG", ph::LIST_BULLETS))
                        .size(11.0)
                        .strong()
                        .color(egui::Color32::from_rgb(112, 126, 150)),
                );
                if app.pending.is_some() {
                    ui.spinner();
                    ui.label("working…");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(format!("{} Clear", ph::TRASH)).clicked() {
                        app.status.clear();
                    }
                    if ui
                        .add_enabled(!app.status.is_empty(), egui::Button::new(format!("{} Copy", ph::COPY)).small())
                        .clicked()
                    {
                        ui.output_mut(|o| o.copied_text = app.status.clone());
                    }
                });
            });
            ui.separator();
            let text = if app.status.is_empty() {
                "Ready. Use Browse… on any field or drop a file onto the window."
            } else {
                &app.status
            };
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(text)
                                .monospace()
                                .size(12.0)
                                .color(if text.starts_with("Error") {
                                    TEXT_ERR
                                } else {
                                    TEXT_MAIN
                                }),
                        )
                        .wrap(),
                    );
                });
        });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_pending(ctx);
        let dropped: Option<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .find_map(|f| f.path.clone())
        });
        if let Some(p) = dropped {
            self.apply_drop_path(&p, false);
        }
        self.sidebar_ui(ctx);
        status_panel_ui(self, ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_APP).inner_margin(egui::Margin::same(16.0)))
            .show(ctx, |ui| {
                self.central_ui(ctx, ui);
            });
            }
}
