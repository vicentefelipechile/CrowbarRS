// CrowbarRS GUI pages: sidebar navigation + file explorer, modal file
// browser, card-based tool pages and bottom activity log.

fn muted(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .font(f_reg(11.3))
            .color(TEXT_MUTED),
    );
}

fn field_label(ui: &mut egui::Ui, label: &str) {
    ui.label(
        egui::RichText::new(label)
            .font(f_med(11.2))
            .color(TEXT_MUTED),
    );
}

fn card(ui: &mut egui::Ui, icon: &str, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(icon)
                        .font(egui::FontId::new(15.5, egui::FontFamily::Name("icons".into())))
                        .color(ACCENT),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(title)
                        .font(f_semi(14.0))
                        .color(TEXT_MAIN),
                );
            });
            ui.add_space(10.0);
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
    field_label(ui, label);
    ui.horizontal(|ui| {
        let btn_w = 116.0_f32;
        let edit_w = (ui.available_width() - btn_w - 8.0).max(100.0);
        ui.allocate_ui_with_layout(
            egui::vec2(edit_w, 30.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(edit_w);
                ui.set_max_width(edit_w);
                rs_singleline_styled(ui, value, "Enter path or use Browse…", edit_w);
            },
        );
        if rs_button_sized(ui, format!("{}  Browse…", ph::FOLDER_OPEN), btn_w, 30.0).clicked() {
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
    ui.add_space(6.0);
}

fn text_field(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    field_label(ui, label);
    let w = ui.available_width();
    rs_singleline_styled(ui, value, hint, w);
    ui.add_space(6.0);
}

fn combo_field(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    value: &mut String,
    options: &[(&str, &str)],
    hint: &str,
) {
    field_label(ui, label);
    let w = ui.available_width().clamp(160.0, 420.0);
    rs_combo(ui, id, value, options, w);
    if !hint.is_empty() {
        muted(ui, hint);
    }
    ui.add_space(6.0);
}

fn primary_action(ui: &mut egui::Ui, icon: &str, label: &str, enabled: bool) -> bool {
    rs_primary_text(ui, &format!("{}  {}", icon, label), enabled)
}

fn nav_item(ui: &mut egui::Ui, selected: bool, icon: &str, title: &str, desc: &str) -> bool {
    let h = 33.0;
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), h),
        egui::Sense::click(),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let id = ui.id().with((
        "nav",
        title,
        rect.left().round() as i32,
        rect.top().round() as i32,
    ));
    let hover_t = ui.ctx().animate_bool_with_time(id, resp.hovered(), 0.1);
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let fill = if selected {
            BG_CARD_TOP
        } else if hover_t > 0.01 {
            let t = hover_t;
            egui::Color32::from_rgb(
                (BG_PANEL.r() as f32 + (BG_CARD.r() as f32 - BG_PANEL.r() as f32) * t) as u8,
                (BG_PANEL.g() as f32 + (BG_CARD.g() as f32 - BG_PANEL.g() as f32) * t) as u8,
                (BG_PANEL.b() as f32 + (BG_CARD.b() as f32 - BG_PANEL.b() as f32) * t) as u8,
            )
        } else {
            egui::Color32::TRANSPARENT
        };
        if fill != egui::Color32::TRANSPARENT {
            p.rect_filled(rect, egui::Rounding::same(6.0), fill);
        }
        let icon_color = if selected {
            ACCENT
        } else {
            mix(TEXT_DIM, TEXT_MUTED, hover_t)
        };
        let text_color = if selected {
            egui::Color32::WHITE
        } else {
            mix(TEXT_MUTED, TEXT_MAIN, hover_t)
        };
        let icon_font = egui::FontId::new(16.0, egui::FontFamily::Name("icons".into()));
        let ig = p.layout_no_wrap(icon.to_owned(), icon_font, icon_color);
        p.galley(
            egui::pos2(rect.left() + 15.0, rect.center().y - ig.size().y * 0.5),
            ig,
            icon_color,
        );
        let tg = p.layout_no_wrap(title.to_owned(), f_med(13.2), text_color);
        p.galley(
            egui::pos2(rect.left() + 41.0, rect.center().y - tg.size().y * 0.5),
            tg,
            text_color,
        );
    }
    let clicked = resp.clicked();
    resp.on_hover_text(desc);
    if clicked {
        sound::play(Sfx::Select);
    }
    clicked
}

fn nav_group(ui: &mut egui::Ui, label: &str) {
    ui.add_space(10.0);
    let galley = spaced_galley(ui, label, f_semi(9.3), TEXT_DIM, 1.4);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 16.0),
        egui::Sense::hover(),
    );
    let pos = egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y * 0.5);
    ui.painter().galley(pos, galley, TEXT_DIM);
    ui.add_space(2.0);
}

impl App {
    fn sidebar_ui(&mut self, ctx: &egui::Context) {
        let mut chosen_tab: Option<Tab> = None;
        let icon_tex = self.icon_tex.clone();
        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(252.0)
            .width_range(236.0..=340.0)
            .frame(
                egui::Frame::none()
                    .fill(BG_PANEL)
                    .stroke(egui::Stroke::NONE)
                    .inner_margin(egui::Margin {
                        left: 12.0,
                        right: 12.0,
                        top: 14.0,
                        bottom: 12.0,
                    }),
            )
            .show(ctx, |ui| {
                // subtle right edge line
                let panel_rect = ui.max_rect().expand2(egui::vec2(12.0, 14.0));
                ui.painter().line_segment(
                    [
                        egui::pos2(panel_rect.right(), panel_rect.top()),
                        egui::pos2(panel_rect.right(), panel_rect.bottom()),
                    ],
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(21, 29, 41)),
                );

                // brand block with the mascot face as the app mark
                ui.horizontal(|ui| {
                    let (logo_rect, _) =
                        ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
                    if let Some(tex) = &icon_tex {
                        ui.put(
                            logo_rect,
                            egui::Image::new(egui::load::SizedTexture::new(
                                tex.id(),
                                logo_rect.size(),
                            ))
                            .rounding(egui::Rounding::same(10.0)),
                        );
                    } else {
                        ui.painter().rect_filled(
                            logo_rect,
                            egui::Rounding::same(11.0),
                            ACCENT_DIM,
                        );
                        ui.painter().text(
                            logo_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            ph::CUBE_TRANSPARENT,
                            egui::FontId::new(24.0, egui::FontFamily::Name("icons".into())),
                            ACCENT_HI,
                        );
                    }
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        let mut job = egui::text::LayoutJob::default();
                        job.append(
                            "CROWBAR",
                            0.0,
                            egui::TextFormat {
                                font_id: f_bold(19.0),
                                color: TEXT_MAIN,
                                extra_letter_spacing: 0.6,
                                valign: egui::Align::Center,
                                ..Default::default()
                            },
                        );
                        job.append(
                            "RS",
                            0.0,
                            egui::TextFormat {
                                font_id: f_bold(19.0),
                                color: ACCENT,
                                extra_letter_spacing: 0.6,
                                valign: egui::Align::Center,
                                ..Default::default()
                            },
                        );
                        let galley = ui.fonts(|f| f.layout_job(job));
                        ui.add(egui::Label::new(galley).selectable(false));
                    });
                });
                ui.add_space(10.0);
                rs_separator(ui);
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
                        &[(ph::EYE, "View / 3D", "Model info and 3D preview", Tab::View)],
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
                if footer_y > 34.0 {
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        ui.label(
                            egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .font(f_mono(9.5))
                                .color(TEXT_DIM),
                        );
                        ui.label(
                            egui::RichText::new("Drop a file onto the window to open it")
                                .font(f_reg(10.0))
                                .color(TEXT_DIM),
                        );
                    });
                }
            });
        if let Some(t) = chosen_tab {
            self.set_tab(t);
        }
    }

    // ------------------------------------------------------------ pages

    fn ui_decompile(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::PACKAGE, "Source model", |ui| {
            path_field(
                ui,
                "MDL file or folder",
                &mut self.input,
                "Select a .mdl file, or a folder (use recursive processing below for subfolders).",
                PathTarget::Input,
            );
            ui.horizontal(|ui| {
                if rs_button(ui, format!("{}  Choose folder…", ph::FOLDER_OPEN))
                    .clicked()
                {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.input = p.to_string_lossy().into_owned();
                    }
                }
                rs_checkbox(ui, &mut self.settings.stricter_format, "Stricter SMD format");
                rs_checkbox(ui, &mut self.settings.mixed_case, "Mixed-case QC keywords");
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
                if rs_button(ui, format!("{}  Resolve", ph::ARROW_RIGHT)).clicked() {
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
                rs_checkbox(&mut cols[0], &mut self.settings.out_qc, "QC file (.qc)");
                rs_checkbox(&mut cols[0], &mut self.settings.out_reference_smd, "Reference mesh SMD (LOD0)");
                rs_checkbox(&mut cols[0], &mut self.settings.out_lod_smd, "LOD mesh SMDs");
                rs_checkbox(&mut cols[0], &mut self.settings.out_bone_anim_smd, "Bone animation SMDs");
                rs_checkbox(&mut cols[0], &mut self.settings.bone_anim_subfolder, "  animations in subfolder");
                rs_checkbox(&mut cols[0], &mut self.settings.out_physics_smd, "Physics mesh SMD");
                rs_checkbox(&mut cols[0], &mut self.settings.out_vta, "Vertex animation VTA files");
                rs_checkbox(&mut cols[0], &mut self.settings.out_texture_bmp, "Texture BMP files");
                rs_checkbox(&mut cols[1], &mut self.settings.out_log, "Decompile log file");
                rs_checkbox(&mut cols[1], &mut self.settings.debug_info, "Debug info VMT comments");
                rs_checkbox(&mut cols[1], &mut self.settings.debug_info_files, "Debug accessed-bytes files");
                rs_checkbox(&mut cols[1], &mut self.settings.procedural_bones_vrd, "Procedural bones VRD");
                rs_checkbox(&mut cols[1], &mut self.settings.declare_sequence_qci, "DeclareSequence QCI");
                rs_checkbox(&mut cols[1], &mut self.settings.group_into_qci, "Group QC into QCI files");
                rs_checkbox(&mut cols[1], &mut self.settings.folder_for_each_model, "Folder for each model");
                rs_checkbox(&mut cols[1], &mut self.settings.seqkv_as_sequence, "All sequences as $sequence");
            });
        });
        card(ui, ph::SLIDERS, "QC and material options", |ui| {
            ui.columns(2, |cols| {
                rs_checkbox(&mut cols[0], 
                    &mut self.settings.remove_path_from_smd_materials,
                    "Move texture paths to $cdmaterials",
                );
                rs_checkbox(&mut cols[0], 
                    &mut self.settings.qc_only_changed_materials,
                    "Only changed materials in $texturegroup",
                );
                rs_checkbox(&mut cols[0], 
                    &mut self.settings.qc_include_define_bone_lines,
                    "Include $definebone lines in QC",
                );
                rs_checkbox(&mut cols[0], 
                    &mut self.settings.use_non_valve_uv_conversion,
                    "Non-Valve UV conversion",
                );
                rs_checkbox(&mut cols[1], 
                    &mut self.settings.prefix_file_names_with_model_name,
                    "Prefix mesh names with model name",
                );
                rs_checkbox(&mut cols[1], 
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
            rs_checkbox(ui, 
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
                if rs_button(ui, format!("{}  Resolve output dir", ph::ARROW_RIGHT)).clicked() {
                    resolve = true;
                }
                if rs_button(ui, format!("{}  Select game folder…", ph::FOLDER_OPEN))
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
            rs_checkbox(ui, 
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
                rs_checkbox(&mut cols[0], &mut self.settings.compile_nop4, "-nop4");
                rs_checkbox(&mut cols[0], &mut self.settings.compile_verbose, "-verbose");
                rs_checkbox(&mut cols[0], &mut self.settings.compile_log, "Write compile-log.txt");
                rs_checkbox(&mut cols[1], 
                    &mut self.settings.compile_define_bones,
                    "Extract $definebone from compiler output",
                );
                rs_checkbox(&mut cols[1], 
                    &mut self.settings.compile_define_bones_create_file,
                    "DefineBones: create QCI file",
                );
                rs_checkbox(&mut cols[1], 
                    &mut self.settings.compile_define_bones_overwrite_qci,
                    "DefineBones: overwrite existing QCI",
                );
                rs_checkbox(&mut cols[1], 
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
            rs_checkbox(ui, 
                &mut self.settings.pack_multi_vpk,
                "Multi-file VPK (_dir.vpk + _000.vpk sibling archives)",
            );
            let mut parent_mode = self
                .settings
                .pack_mode
                .eq_ignore_ascii_case("parent_folder");
            if rs_checkbox(
                ui,
                &mut parent_mode,
                "Parent folder mode: pack every child folder",
            ) {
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
                rs_checkbox(ui, 
                    &mut self.settings.pack_ignore_whitelist_warnings,
                    "Ignore whitelist warnings",
                );
                rs_checkbox(ui, &mut self.settings.pack_log, "Write pack-log.txt");
            });
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::PACKAGE, "Pack", !self.input.trim().is_empty() && !self.output.trim().is_empty()) {
                self.run_pack();
            }
            muted(ui, "Output file extension selects the archive format.");
        });
    }

    fn ui_unpack(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        card(ui, ph::ARCHIVE, "Package and destination", |ui| {
            path_field(
                ui,
                "Package file",
                &mut self.input,
                "Select a .gma/.vpk/.fpx/.apk/.hfs package (or pick a folder below).",
                PathTarget::UnpackPackage,
            );
            ui.horizontal(|ui| {
                rs_checkbox(ui, 
                    &mut self.unpack_recursive,
                    "Folder mode: include subfolders",
                );
                if rs_button(ui, format!("{}  Select folder…", ph::FOLDER_OPEN))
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
            if rs_button(ui, format!("{}  Resolve output folder", ph::ARROW_RIGHT)).clicked() {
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
            rs_checkbox(ui, 
                &mut self.unpack_folder_per_package,
                "Unpack into a folder for each package",
            );
            rs_checkbox(ui, 
                &mut self.unpack_keep_full_path,
                "Keep full path inside package",
            );
            text_field(ui, "Strip path prefix", &mut self.unpack_strip_prefix, "Relative path prefix to remove when Keep full path is off.");
            rs_checkbox(ui, &mut self.unpack_log_file, "Write unpack-log.txt");
        });
        ui.horizontal(|ui| {
            if primary_action(ui, ph::FOLDER_OPEN, "Unpack", !self.input.trim().is_empty()) {
                self.run_unpack(ctx);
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
            let profiles: Vec<(String, String)> = crate::games::STEAM_APP_INFOS
                .iter()
                .map(|g| (g.app_id.to_string(), format!("{} ({})", g.name, g.app_id)))
                .collect();
            let profile_opts: Vec<(&str, &str)> = profiles
                .iter()
                .map(|(a, b)| (a.as_str(), b.as_str()))
                .collect();
            field_label(ui, "Game profile");
            rs_combo(ui, "dl_profile", &mut self.ws_app, &profile_opts, 380.0);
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
            if rs_button(ui, format!("{}  Resolve output folder", ph::ARROW_RIGHT)).clicked() {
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
            rs_checkbox(ui, &mut self.ws_unpack, "Unpack downloaded package after download");
            rs_checkbox(ui, 
                &mut self.settings.download_convert_expected,
                "Convert to expected file or folder (GMod .lzma to .gma)",
            );
            rs_separator(ui);
            ui.label(egui::RichText::new("File name options").strong());
            ui.columns(2, |cols| {
                rs_checkbox(&mut cols[0], &mut self.settings.download_use_item_id, "Use item ID as file name");
                rs_checkbox(&mut cols[0], &mut self.settings.download_prepend_title, "Prepend item title");
                rs_checkbox(&mut cols[1], &mut self.settings.download_append_datetime, "Append update date/time");
                rs_checkbox(&mut cols[1], &mut self.settings.download_replace_spaces, "Replace spaces with underscores");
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
                if rs_button(ui, format!("{}  Read addon.json", ph::FILE_CODE)).clicked() {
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
                            self.log_ok(format!("Loaded {}", p.display()));
                        }
                        Err(e) => self.log_error(format!("Error: {:#}", e)),
                    }
                }
                if rs_button(ui, format!("{}  Read workshop item metadata", ph::GLOBE)).clicked() {
                    self.log_info("Use Download to inspect Workshop items; Read addon.json reads local metadata.");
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
            field_label(ui, "Description");
            rs_text_area(ui, &mut self.ws_desc, 3, false);
            ui.add_space(6.0);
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
                if rs_button(ui, format!("{}  List published items (gmpublish list)", ph::GLOBE)).clicked() {
                    let tool = opt_path(&self.ws_gmpublish);
                    match tools::list_workshop_gmpublish(tool.as_deref()) {
                        Ok(out) => self.log_ok(out.trim().to_string()),
                        Err(e) => self.log_error(format!("Error: {:#}", e)),
                    }
                }
                rs_checkbox(ui, 
                    &mut self.ws_confirm_delete,
                    "Confirm delete (DeleteItemForm)",
                );
                if rs_danger_button(ui, format!("{}  Delete item…", ph::TRASH), true).clicked() {
                    let id: u64 = self.ws_pub_id.trim().parse().unwrap_or(0);
                    match tools::delete_workshop_item(id, self.ws_confirm_delete) {
                        Ok(m) => self.log_ok(m),
                        Err(e) => self.log_error(format!("Error: {:#}", e)),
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
        card(ui, ph::PACKAGE, "Model", |ui| {
            path_field(
                ui,
                "Model file (MDL) or reference SMD",
                &mut self.view_smd,
                "Select a compiled .mdl or a decompiled reference .smd.",
                PathTarget::ViewSmd,
            );
            ui.horizontal_wrapped(|ui| {
                if rs_button(ui, format!("{}  Load model", ph::PACKAGE)).clicked() {
                    let path = PathBuf::from(self.view_smd.trim());
                    match crate::viewer::load_preview_mesh(&path) {
                        Ok(m) => {
                            let msg = format!(
                                "Loaded {} ({} triangles, radius {:.2})",
                                self.view_smd,
                                m.tris.len(),
                                m.radius
                            );
                            self.view_mesh_ver += 1;
                            self.view_mesh = Some(m);
                            self.view_clip = None;
                            self.view_clip_ver += 1;
                            self.view_gmod_loaded = false;
                            self.view_anim_info.clear();
                            self.view_playing = false;
                            self.finish_status(msg);
                        }
                        Err(e) => {
                            self.view_mesh = None;
                            self.view_mesh_ver += 1;
                            self.view_clip = None;
                            self.view_clip_ver += 1;
                            self.finish_status(format!("Error loading model: {:#}", e));
                        }
                    }
                }
                let summary = match &self.view_mesh {
                    Some(m) => format!(
                        "{} triangles · {} bones",
                        m.tris.len(),
                        m.parents.len()
                    ),
                    None => "No model loaded".to_string(),
                };
                muted(ui, &summary);
            });
            ui.add_space(6.0);
            rs_separator(ui);
            ui.add_space(6.0);
            let mut ver = self.view_override_version.clone();
            if ver.trim().is_empty() {
                ver = "0".to_string();
            }
            ui.horizontal_wrapped(|ui| {
                if rs_button(ui, format!("{}  Model info", ph::MAGNIFYING_GLASS)).clicked() {
                    self.run_info();
                }
                field_label(ui, "MDL version");
                rs_combo(
                    ui,
                    "view_override",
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
                    190.0,
                );
                if !self.info_text.is_empty()
                    && rs_button(ui, format!("{}  Clear info", ph::X)).clicked()
                {
                    self.info_text.clear();
                }
            });
            self.view_override_version = ver;
            if !self.info_text.is_empty() {
                ui.add_space(6.0);
                rs_text_area(ui, &mut self.info_text, 9, true);
            }
        });
        card(ui, ph::PLAY, "Animation", |ui| {
            path_field(
                ui,
                "Animation SMD",
                &mut self.view_anim,
                "Auto-loads as soon as a valid .smd file is selected.",
                PathTarget::ViewAnim,
            );
            let anim_path = self.view_anim.trim().to_string();
            if anim_path != self.view_anim_loaded {
                self.view_anim_loaded = anim_path.clone();
                if !anim_path.is_empty() && Path::new(&anim_path).is_file() {
                    self.load_smd_animation_path(&anim_path);
                }
            }
            ui.add_space(4.0);
            path_field(
                ui,
                "GMod game folder (garrysmod)",
                &mut self.view_game,
                "Optional: auto-detected from the model path. Source of models/m_anm.mdl (loose or game VPK).",
                PathTarget::ViewGame,
            );
            ui.horizontal_wrapped(|ui| {
                let acts = [
                    ("walk", "walk"),
                    ("run", "run"),
                    ("idle", "idle"),
                    ("crouchwalk", "crouchwalk"),
                    ("crouchidle", "crouchidle"),
                    ("swim", "swim"),
                    ("jump", "jump"),
                ];
                field_label(ui, "Activity");
                let prev_activity = self.view_activity.clone();
                rs_combo(ui, "view_gmod_activity", &mut self.view_activity, &acts, 138.0);
                if self.view_activity != prev_activity {
                    self.auto_load_gmod_animation();
                }
                let prev_jiggle = self.view_jigglebones;
                rs_checkbox(ui, &mut self.view_jigglebones, "Simular jigglebones");
                if self.view_jigglebones != prev_jiggle && self.view_gmod_loaded {
                    self.auto_load_gmod_animation();
                }
                if self.view_clip.is_some()
                    && rs_button(ui, format!("{}  Clear animation", ph::X)).clicked()
                {
                    self.view_clip = None;
                    self.view_clip_ver += 1;
                    self.view_gmod_loaded = false;
                    self.view_playing = false;
                    self.view_frame = 0.0;
                    self.view_anim_info.clear();
                }
            });
            if !self.view_anim_info.is_empty() {
                muted(ui, &self.view_anim_info);
            } else {
                muted(
                    ui,
                    "Load a model, then pick an Activity to load its GMod animation automatically.",
                );
            }
            ui.add_space(6.0);
            if let Some(clip) = self.view_clip.clone() {
                let fps = if clip.fps > 0.0 { clip.fps } else { 30.0 };
                let max_frame = (clip.frames.len().saturating_sub(1)) as f32;
                ui.horizontal_wrapped(|ui| {
                    let play_label = if self.view_playing {
                        format!("{}  Pause", ph::PAUSE)
                    } else {
                        format!("{}  Play", ph::PLAY)
                    };
                    if rs_button(ui, play_label).clicked() {
                        self.view_playing = !self.view_playing;
                        if self.view_playing {
                            self.view_time = self.view_frame / fps;
                        }
                    }
                    ui.add_space(4.0);
                    field_label(ui, "Frame");
                    rs_slider(
                        ui,
                        &mut self.view_frame,
                        0.0..=(max_frame.max(0.0001)),
                        190.0,
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{:>3} / {}",
                            self.view_frame.round() as i64,
                            clip.frames.len().saturating_sub(1)
                        ))
                        .font(f_mono(11.0))
                        .color(TEXT_MUTED),
                    );
                    muted(ui, &format!("{:.0} fps", fps));
                });
                if self.view_playing && clip.frames.len() > 1 {
                    self.view_time += ctx.input(|i| i.predicted_dt);
                    let f = (self.view_time * fps) as usize % clip.frames.len();
                    self.view_frame = f as f32;
                    ctx.request_repaint_after(Duration::from_millis(33));
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if rs_button(ui, format!("{}  Export PNG (frame)", ph::DOWNLOAD_SIMPLE))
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
                                    self.log_warn("Load a model first");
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
                                            self.log_ok(format!(
                                                "PNG exported: {} (frame {})",
                                                path.display(),
                                                frame
                                            ));
                                        }
                                        Err(e) => {
                                            self.log_error(format!(
                                                "Error exporting PNG: {:#}",
                                                e
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if rs_button(ui, format!("{}  Export GIF (loop)", ph::DOWNLOAD_SIMPLE))
                        .clicked()
                    {
                        let stem = Path::new(self.view_smd.trim())
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("model")
                            .to_string();
                        let default_name = format!("{}_{}.gif", stem, self.view_activity);
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Animated GIF", &["gif"])
                            .set_file_name(&default_name)
                            .save_file()
                        {
                            match self.view_mesh.clone() {
                                None => {
                                    self.log_warn("Load a model first");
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
        });
    }

    fn viewport_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("viewport_panel")
            .resizable(true)
            .default_width(560.0)
            .width_range(340.0..=1000.0)
            .frame(
                egui::Frame::none()
                    .fill(BG_PANEL)
                    .inner_margin(egui::Margin {
                        left: 12.0,
                        right: 12.0,
                        top: 14.0,
                        bottom: 12.0,
                    }),
            )
            .show(ctx, |ui| {
                let panel_rect = ui.max_rect().expand2(egui::vec2(12.0, 14.0));
                ui.painter().line_segment(
                    [
                        egui::pos2(panel_rect.left(), panel_rect.top()),
                        egui::pos2(panel_rect.left(), panel_rect.bottom()),
                    ],
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(21, 29, 41)),
                );
                ui.horizontal(|ui| {
                    let title = match &self.view_mesh {
                        Some(m) => format!(
                            "3D VIEWPORT  ·  {} triangles  ·  {} bones",
                            m.tris.len(),
                            m.parents.len()
                        ),
                        None => "3D VIEWPORT".to_string(),
                    };
                    ui.label(
                        egui::RichText::new(title)
                            .font(f_semi(10.0))
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if rs_small_button(ui, format!("{}  Reset view", ph::ARROWS_CLOCKWISE))
                            .clicked()
                        {
                            self.view_yaw = 2.4;
                            self.view_pitch = 0.35;
                            self.view_zoom = 1.0;
                        }
                    });
                });
                ui.add_space(6.0);
                let avail = ui.available_size();
                let (rect, resp) = ui.allocate_exact_size(avail, egui::Sense::drag());
                if resp.dragged() {
                    let d = resp.drag_delta();
                    self.view_yaw += d.x * 0.01;
                    self.view_pitch = (self.view_pitch + d.y * 0.01).clamp(-1.45, 1.45);
                }
                if resp.hovered() {
                    if resp.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    } else {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }
                    let dy = ui.input(|i| i.smooth_scroll_delta.y);
                    if dy != 0.0 {
                        self.view_zoom = (self.view_zoom * (1.0 + dy * 0.001)).clamp(0.2, 8.0);
                    }
                }
                if self.view_mesh.is_some() {
                    let ppp = ctx.pixels_per_point().clamp(1.0, 2.0);
                    let mut rw = (rect.width() * ppp).round().max(64.0) as u32;
                    let mut rh = (rect.height() * ppp).round().max(64.0) as u32;
                    const MAX_PIXELS: u32 = 650_000;
                    let pixels = rw.saturating_mul(rh);
                    if pixels > MAX_PIXELS {
                        let s = (MAX_PIXELS as f32 / pixels as f32).sqrt();
                        rw = ((rw as f32 * s) as u32).max(64);
                        rh = ((rh as f32 * s) as u32).max(64);
                    }
                    let frame_idx = self.view_frame.round().max(0.0) as usize;
                    let key = (
                        rw,
                        rh,
                        self.view_yaw.to_bits(),
                        self.view_pitch.to_bits(),
                        self.view_zoom.to_bits(),
                        frame_idx as u32,
                        self.view_mesh_ver,
                        self.view_clip_ver,
                    );
                    if self.view_render_key != Some(key) {
                        let image = {
                            let mesh = self.view_mesh.as_ref().unwrap();
                            let draw_tris = match &self.view_clip {
                                Some(clip) => {
                                    crate::viewer::skin_frame(mesh, clip, frame_idx)
                                }
                                None => mesh.tris.clone(),
                            };
                            let opts = crate::render::RenderOptions {
                                width: rw,
                                height: rh,
                                yaw: self.view_yaw,
                                pitch: self.view_pitch,
                                zoom: self.view_zoom,
                            };
                            let rgba = crate::render::render_mesh(mesh, &draw_tris, opts);
                            egui::ColorImage::from_rgba_unmultiplied(
                                [rw as usize, rh as usize],
                                &rgba,
                            )
                        };
                        if let Some(tex) = &mut self.view_tex {
                            tex.set(image, egui::TextureOptions::LINEAR);
                        } else {
                            self.view_tex = Some(ctx.load_texture(
                                "view-3d",
                                image,
                                egui::TextureOptions::LINEAR,
                            ));
                        }
                        self.view_render_key = Some(key);
                    }
                    if let Some(tex) = &self.view_tex {
                        ui.painter().image(
                            tex.id(),
                            rect,
                            egui::Rect::from_min_max(
                                egui::pos2(0.0, 0.0),
                                egui::pos2(1.0, 1.0),
                            ),
                            egui::Color32::WHITE,
                        );
                    }
                    ui.painter().rect_stroke(
                        rect,
                        egui::Rounding::same(6.0),
                        egui::Stroke::new(1.0_f32, BORDER_HI),
                    );
                } else {
                    ui.painter().rect_filled(
                        rect,
                        egui::Rounding::same(6.0),
                        egui::Color32::from_rgb(6, 9, 14),
                    );
                    ui.painter().rect_stroke(
                        rect,
                        egui::Rounding::same(6.0),
                        egui::Stroke::new(1.0_f32, BORDER),
                    );
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "No model loaded\nDrag a .mdl/.smd here or press Load model",
                        f_reg(12.0),
                        TEXT_MUTED,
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
                if rs_button(ui, format!("{}  Use in Compile", ph::HAMMER)).clicked() {
                    self.compile_qc = self.edit_qc.clone();
                    self.settings.last_qc = self.edit_qc.clone();
                    let _ = crate::settings::save_settings(&self.settings);
                    self.set_tab(Tab::Compile);
                    self.log_ok("QC loaded in Compile");
                }
                if rs_button(ui, format!("{}  Decompile", ph::ARROW_FAT_LINES_DOWN)).clicked() {
                    self.run_edit_decompile();
                }
                if rs_button(ui, format!("{}  Open in system editor", ph::ARROW_SQUARE_OUT)).clicked() {
                    let path = self.edit_qc.clone();
                    match std::process::Command::new("xdg-open").arg(&path).spawn() {
                        Ok(_) => self.log_info(format!("Opening {}", path)),
                        Err(e) => self.log_error(format!("Error opening editor: {}", e)),
                    }
                }
                if rs_button(ui, format!("{}  Reload preview", ph::ARROWS_CLOCKWISE)).clicked() {
                    match std::fs::read_to_string(self.edit_qc.trim()) {
                        Ok(t) => {
                            self.edit_preview = t;
                            self.log_ok(format!("Loaded {}", self.edit_qc));
                        }
                        Err(e) => {
                            self.log_error(format!("Error reading QC: {}", e));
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
                rs_text_area(ui, &mut self.edit_preview, 18, true);
            }
        });
    }

    fn ui_patch(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::PACKAGE, "Target model", |ui| {
            path_field(
                ui,
                "MDL file or folder",
                &mut self.patch_mdl,
                "Patched copies are written as <name>_patched.mdl.",
                PathTarget::PatchMdl,
            );
            rs_checkbox(ui, 
                &mut self.patch_recursive,
                "Folder mode: include subfolders",
            );
        });
        card(ui, ph::PENCIL_SIMPLE, "Identity and illumination", |ui| {
            text_field(ui, "Internal MDL name", &mut self.patch_internal, "64-character internal name field.");
            field_label(ui, "Illumination position (X Y Z)");
            ui.horizontal(|ui| {
                rs_singleline_styled(ui, &mut self.patch_illum_x, "X", 92.0);
                rs_singleline_styled(ui, &mut self.patch_illum_y, "Y", 92.0);
                rs_singleline_styled(ui, &mut self.patch_illum_z, "Z", 92.0);
            });
            ui.add_space(8.0);
            text_field(ui, "ANI file name", &mut self.patch_ani, "");
            text_field(ui, "CD material path", &mut self.patch_cd, "First CD material path.");
            text_field(ui, "Bodygroup name", &mut self.patch_bodygroup, "First bodygroup name.");
        });
        card(ui, ph::FLAG, "Flags", |ui| {
            ui.horizontal(|ui| {
                rs_checkbox(ui, &mut self.patch_ambient, "Ambient Boost");
                rs_checkbox(ui, &mut self.patch_opaque, "Opaque");
                rs_checkbox(ui, &mut self.patch_mostly, "Mostly Opaque");
            });
        });
        card(ui, ph::CROSSHAIR, "Hitbox", |ui| {
            rs_checkbox(ui, &mut self.patch_hb_enabled, "Edit first hitbox set");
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
                    if rs_selectable(ui, self.settings.selected_setup == i, n) {
                        self.settings.selected_setup = i;
                        changed = true;
                    }
                }
            });
            if changed {
                self.load_setup_fields();
            }
            ui.horizontal(|ui| {
                if rs_button(ui, format!("{}  Add", ph::PLUS)).clicked() {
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
                if rs_button(ui, format!("{}  Clone", ph::COPY)).clicked() {
                    self.sync_setup_fields();
                    let mut s = self.settings.selected().clone();
                    s.name = format!("Clone of {}", s.name);
                    self.settings.setups.push(s);
                    self.settings.selected_setup = self.settings.setups.len() - 1;
                    self.load_setup_fields();
                    self.save_settings();
                }
                if rs_button(ui, format!("{}  Delete", ph::TRASH)).clicked() && self.settings.setups.len() > 1 {
                    let idx = self.settings.selected_setup;
                    self.settings.setups.remove(idx);
                    self.settings.selected_setup = idx.min(self.settings.setups.len() - 1);
                    self.load_setup_fields();
                    self.save_settings();
                }
                if rs_button(ui, format!("{}  Save profile", ph::FLOPPY_DISK)).clicked() {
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
            field_label(ui, "Steam library paths (one per line)");
            rs_text_area(ui, &mut self.su_libraries, 3, true);
            ui.add_space(8.0);
            field_label(ui, "Macros ($NAME$=value, one per line)");
            rs_text_area(ui, &mut self.su_macros, 3, true);
        });
        card(ui, ph::PLAY, "Actions", |ui| {
            ui.horizontal_wrapped(|ui| {
                if rs_button(ui, format!("{}  Run game", ph::GAME_CONTROLLER)).clicked() {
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
                if rs_button(ui, format!("{}  Run mapping tool", ph::WRENCH)).clicked() {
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
                if rs_button(ui, format!("{}  Auto-detect from libraries", ph::MAGNIFYING_GLASS)).clicked() {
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
                    if detected.is_empty() {
                        self.log_warn("Auto-detect: no games found in the configured libraries");
                    } else {
                        self.log_ok(format!(
                            "Auto-detected {} game(s): {}",
                            detected.len(),
                            names.join(", ")
                        ));
                    }
                }
                if rs_button(ui, format!("{}  Create models folder tree (game VPKs)", ph::FOLDERS)).clicked() {
                    let path = self.su_game.trim();
                    if path.is_empty() {
                        self.log_warn("Create models folder tree: Game dir is empty");
                    } else {
                        match packages::create_models_folder_tree(Path::new(path)) {
                            Ok(t) => {
                                self.log_ok(format!(
                                    "Models folder tree: {} package(s), {} models/ entries, {} folder(s) created",
                                    t.packages_scanned, t.model_entries, t.dirs_created
                                ));
                            }
                            Err(e) => self.log_error(format!("Error: {:#}", e)),
                        }
                    }
                }
            });
        });
    }

    fn ui_options(&mut self, ui: &mut egui::Ui) {
        card(ui, ph::SPEAKER_HIGH, "Interface and feedback", |ui| {
            rs_checkbox(
                ui,
                &mut self.settings.ui_sounds,
                "UI sounds (selection ticks and completion chimes)",
            );
            muted(
                ui,
                "Plays a soft tick when selecting workspaces or options and a short chime when a task completes. Toggle off with CROWBARRS_NO_SOUND=1 in the environment.",
            );
        });
        card(ui, ph::SLIDERS, "Decompiler defaults", |ui| {
            ui.columns(2, |cols| {
                rs_checkbox(&mut cols[0], &mut self.settings.stricter_format, "Stricter SMD format (no indent on time lines)");
                rs_checkbox(&mut cols[0], &mut self.settings.debug_info, "Write decompile debug VMT comments");
                rs_checkbox(&mut cols[0], &mut self.settings.debug_info_files, "Write debug accessed-bytes files");
                rs_checkbox(&mut cols[0], &mut self.settings.bone_anim_subfolder, "Bone animations in <model>_anims subfolder");
                rs_checkbox(&mut cols[0], &mut self.settings.mixed_case, "Mixed-case QC keywords ($ModelName, $BodyGroup)");
                rs_checkbox(&mut cols[1], &mut self.settings.seqkv_as_sequence, "All sequences as single-line $sequence");
                rs_checkbox(&mut cols[1], &mut self.settings.skin_family_single_line, "QC skin families on single line");
                rs_checkbox(&mut cols[1], &mut self.settings.remove_path_from_smd_materials, "Move texture paths to $cdmaterials");
                rs_checkbox(&mut cols[1], &mut self.settings.qc_only_changed_materials, "Only changed materials in $texturegroup");
                rs_checkbox(&mut cols[1], &mut self.settings.prefix_file_names_with_model_name, "Prefix mesh names with model name");
            });
        });
        card(ui, ph::LIGHTNING, "Auto-open (files opened with CrowbarRS)", |ui| {
            ui.columns(2, |cols| {
                rs_checkbox(&mut cols[0], &mut self.settings.opt_auto_vpk, "VPK");
                combo_field(&mut cols[0], "oa_vpk", "VPK action", &mut self.settings.opt_auto_vpk_action,
                    &[("unpack", "Unpack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_auto_gma, "GMA");
                combo_field(&mut cols[0], "oa_gma", "GMA action", &mut self.settings.opt_auto_gma_action,
                    &[("unpack", "Unpack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_auto_fpx, "FPX (Unpack)");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_auto_qc, "QC (Compile)");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_auto_mdl, "MDL");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_auto_mdl_preview, "  MDL for Preview");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_auto_mdl_decompile, "  MDL for Decompile");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_auto_mdl_view, "  MDL for View");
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
                rs_checkbox(&mut cols[0], &mut self.settings.opt_drag_mdl_preview, "MDL for Preview");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_drag_mdl_decompile, "MDL for Decompile");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_drag_mdl_view, "MDL for View");
                combo_field(&mut cols[1], "dd_mdl", "MDL action", &mut self.settings.opt_drag_mdl_action,
                    &[("preview", "Preview"), ("decompile", "Decompile"), ("view", "View"), ("unknown", "Ignore")], "");
                combo_field(&mut cols[1], "dd_folder", "Folder action", &mut self.settings.opt_drag_folder_action,
                    &[("unpack", "Unpack"), ("decompile", "Decompile"), ("compile", "Compile"), ("pack", "Pack"), ("publish", "Publish"), ("unknown", "Ignore")], "");
            });
        });
        card(ui, ph::DESKTOP, "Windows shell integration", |ui| {
            ui.columns(2, |cols| {
                rs_checkbox(&mut cols[0], &mut self.settings.opt_ctx_menu, "Integrate context-menu items");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_ctx_submenu, "Integrate as submenu");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_open_with, "Open With CrowbarRS");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_open_view_mdl, "View MDL file");
                rs_checkbox(&mut cols[0], &mut self.settings.opt_open_decompile_mdl, "Decompile MDL file");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_open_decompile_folder, "Decompile folder");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_open_decompile_folder_recursive, "Decompile folder and subfolders");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_open_compile_qc, "Compile QC file");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_open_compile_folder, "Compile folder");
                rs_checkbox(&mut cols[1], &mut self.settings.opt_open_compile_folder_recursive, "Compile folder and subfolders");
            });
            if rs_button(ui, format!("{}  Apply file associations (.vpk/.gma/.fpx/.mdl/.qc)", ph::DESKTOP)).clicked() {
                let exe = std::env::current_exe()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_else(|_| "CrowbarRS".to_string());
                match crate::shell::apply_file_associations(&self.settings, &exe, None) {
                    Ok(ops) => {
                        self.log_ok(format!(
                            "Applied {} file-association registry operation(s)",
                            ops.len()
                        ));
                    }
                    Err(e) => self.log_error(format!("Error: {:#}", e)),
                }
            }
        });
        card(ui, ph::FLOPPY_DISK, "Settings", |ui| {
            muted(
                ui,
                &format!("Settings file: {}", crate::settings::settings_path().display()),
            );
            if rs_button(ui, format!("{}  Save settings", ph::FLOPPY_DISK)).clicked() {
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
            rs_checkbox(ui, 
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
            rs_checkbox(ui, 
                &mut self.settings.update_copy_settings,
                "Copy settings from current version to new version",
            );
        });
        card(ui, ph::PLAY, "Actions", |ui| {
            ui.horizontal_wrapped(|ui| {
                if rs_button(ui, format!("{}  Check for update", ph::MAGNIFYING_GLASS)).clicked() {
                    self.run_update(ctx, "check");
                }
                if rs_button(ui, format!("{}  Download update", ph::DOWNLOAD_SIMPLE)).clicked() {
                    self.run_update(ctx, "download");
                }
                if primary_action(ui, ph::ARROWS_CLOCKWISE, "Install update", true) {
                    self.run_update(ctx, "update");
                }
                if rs_button(ui, format!("{}  Save settings", ph::FLOPPY_DISK)).clicked() {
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
                        .font(f_bold(25.0))
                        .color(TEXT_MAIN),
                );
                ui.label(
                    egui::RichText::new(subtitle)
                        .font(f_reg(12.3))
                        .color(TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if rs_button(ui, format!("{}  Save settings", ph::FLOPPY_DISK))
                    .on_hover_text("Write current options to the settings file")
                    .clicked()
                {
                    self.save_settings();
                }
            });
        });
        ui.add_space(16.0);
        egui::ScrollArea::vertical()
            .id_salt(("page_scroll", title))
            .auto_shrink([false, false])
            .show(ui, |ui| match tab {
                Tab::Decompile => self.ui_decompile(ui),
                Tab::Compile => self.ui_compile(ctx, ui),
                Tab::Pack => self.ui_pack(ui),
                Tab::Unpack => self.ui_unpack(ctx, ui),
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
        .default_height(132.0)
        .min_height(92.0)
        .frame(
            egui::Frame::none()
                .fill(BG_PANEL)
                .inner_margin(egui::Margin {
                    left: 14.0,
                    right: 14.0,
                    top: 10.0,
                    bottom: 12.0,
                }),
        )
        .show(ctx, |ui| {
            // top divider with accent marker
            let top_rect = egui::Rect::from_min_size(
                egui::pos2(ui.max_rect().left() - 14.0, ui.max_rect().top() - 10.0),
                egui::vec2(ui.max_rect().width() + 28.0, 1.0),
            );
            ui.painter().rect_filled(
                top_rect,
                egui::Rounding::ZERO,
                egui::Color32::from_rgb(28, 39, 55),
            );
            ui.horizontal(|ui| {
                let (icon_r, _) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                ui.painter().text(
                    icon_r.center(),
                    egui::Align2::CENTER_CENTER,
                    ph::TERMINAL_WINDOW,
                    egui::FontId::new(15.0, egui::FontFamily::Name("icons".into())),
                    ACCENT_HI,
                );
                let g = spaced_galley(ui, "ACTIVITY LOG", f_semi(10.2), TEXT_MUTED, 1.2);
                ui.add(egui::Label::new(g).selectable(false));
                if app.pending.is_some() {
                    ui.add_space(6.0);
                    let sctx = ui.ctx().clone();
                    rs_spinner(ui, &sctx, 14.0);
                }
                let copy_all: String = app
                    .log
                    .iter()
                    .map(|e| format!("[{}] {:<5} {}\n", e.time, e.level.tag(), e.text))
                    .collect();
                let mut clear_log = false;
                let mut copy_log = false;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if rs_small_button(ui, format!("{}  Clear", ph::TRASH)).clicked() {
                        clear_log = true;
                    }
                    if rs_small_button_enabled(
                        ui,
                        format!("{}  Copy", ph::COPY),
                        !app.log.is_empty(),
                    ) {
                        copy_log = true;
                    }
                });
                if clear_log {
                    app.log.clear();
                }
                if copy_log && !copy_all.is_empty() {
                    ui.output_mut(|o| o.copied_text = copy_all);
                }
            });
            ui.add_space(6.0);
            let fill = egui::Frame::none()
                .fill(BG_FIELD)
                .stroke(egui::Stroke::new(1.0_f32, BORDER))
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(11.0, 8.0));
            fill.show(ui, |ui| {
                ui.set_width(ui.available_width());
                let h = ui.available_height().max(38.0);
                ui.set_min_height(h);
                egui::ScrollArea::vertical()
                    .id_salt("log_scroll")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if app.log.is_empty() {
                            ui.label(
                                egui::RichText::new(
                                    "Ready. Choose a workspace, browse for files or drop a file onto the window.",
                                )
                                .font(f_mono(11.5))
                                .color(TEXT_MUTED),
                            );
                        }
                        for e in &app.log {
                            let level_color = e.level.color();
                            let text_color = match e.level {
                                LogLevel::Info => TEXT_MAIN,
                                _ => level_color,
                            };
                            let mut job = egui::text::LayoutJob::default();
                            job.append(
                                &format!("{} ", e.time),
                                0.0,
                                egui::TextFormat {
                                    font_id: f_mono(10.8),
                                    color: TEXT_DIM,
                                    valign: egui::Align::Center,
                                    ..Default::default()
                                },
                            );
                            job.append(
                                &format!("{:<5} ", e.level.tag()),
                                0.0,
                                egui::TextFormat {
                                    font_id: f_mono(10.8),
                                    color: level_color,
                                    valign: egui::Align::Center,
                                    ..Default::default()
                                },
                            );
                            job.append(
                                &e.text,
                                0.0,
                                egui::TextFormat {
                                    font_id: f_mono(11.5),
                                    color: text_color,
                                    valign: egui::Align::Center,
                                    ..Default::default()
                                },
                            );
                            ui.add(egui::Label::new(job).wrap());
                        }
                    });
            });
        });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        sound::set_enabled(self.settings.ui_sounds);
        self.poll_pending(ctx);
        let dropped: Option<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .find_map(|f| f.path.clone())
        });
        if let Some(p) = dropped {
            sound::play(Sfx::Select);
            self.apply_drop_path(&p, false);
        }
        self.sidebar_ui(ctx);
        status_panel_ui(self, ctx);
        if self.tab == Tab::View {
            self.viewport_panel(ctx);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_APP).inner_margin(egui::Margin {
                left: 20.0,
                right: 20.0,
                top: 16.0,
                bottom: 14.0,
            }))
            .show(ctx, |ui| {
                self.central_ui(ctx, ui);
            });
    }
}
