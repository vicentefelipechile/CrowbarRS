use anyhow::Result;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct GameSetup {
    pub name: String,
    pub game_dir: String,
    pub studiomdl: String,
    pub app_id: String,
    pub viewer: String,
    pub unpacker: String,
    pub engine: String,
    pub game_app_path: String,
    pub game_app_options: String,
    pub mapping_tool: String,
    pub packer: String,
}

/// Expand $NAME$ macro tokens in a path (GetProcessedPathFileName).
pub fn expand_macros(path: &str, macros: &[(String, String)]) -> String {
    let mut out = path.to_string();
    for (k, v) in macros {
        out = out.replace(&format!("${}$", k), v);
    }
    out
}

impl Default for GameSetup {
    fn default() -> Self {
        Self {
            name: "Garry's Mod".to_string(),
            game_dir: String::new(),
            studiomdl: String::new(),
            app_id: "4000".to_string(),
            viewer: String::new(),
            unpacker: String::new(),
            engine: String::new(),
            game_app_path: String::new(),
            game_app_options: String::new(),
            mapping_tool: String::new(),
            packer: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub setups: Vec<GameSetup>,
    pub selected_setup: usize,
    pub stricter_format: bool,
    pub debug_info: bool,
    pub bone_anim_subfolder: bool,
    pub mixed_case: bool,
    pub seqkv_as_sequence: bool,
    pub skin_family_single_line: bool,
    pub out_qc: bool,
    pub out_reference_smd: bool,
    pub out_lod_smd: bool,
    pub out_physics_smd: bool,
    pub out_vta: bool,
    pub out_bone_anim_smd: bool,
    pub out_texture_bmp: bool,
    pub out_log: bool,
    pub remove_path_from_smd_materials: bool,
    pub qc_only_changed_materials: bool,
    pub qc_include_define_bone_lines: bool,
    pub debug_info_files: bool,
    pub procedural_bones_vrd: bool,
    pub declare_sequence_qci: bool,
    pub group_into_qci: bool,
    pub folder_for_each_model: bool,
    pub prefix_file_names_with_model_name: bool,
    pub use_non_valve_uv_conversion: bool,
    pub compile_options_text: String,
    pub compile_nop4: bool,
    pub compile_verbose: bool,
    pub compile_log: bool,
    pub compile_define_bones: bool,
    pub compile_define_bones_create_file: bool,
    pub compile_define_bones_overwrite_qci: bool,
    pub compile_define_bones_modify_qc: bool,
    pub compile_qci_file_name: String,
    pub compile_auto_lod: bool,
    pub compile_auto_lod_levels: String,
    pub compile_auto_lod_distances: String,
    pub pack_options_text: String,
    pub pack_ignore_whitelist_warnings: bool,
    pub pack_log: bool,
    pub pack_multi_vpk: bool,
    pub pack_gma_title: String,
    pub pack_gma_tags: String,
    pub download_use_item_id: bool,
    pub download_prepend_title: bool,
    pub download_append_datetime: bool,
    pub download_replace_spaces: bool,
    pub download_convert_expected: bool,
    pub update_download_path: String,
    pub update_to_new_path: bool,
    pub update_download_path_new: String,
    pub update_copy_settings: bool,
    pub unpack_output_option: String,
    pub unpack_output_subfolder_name: String,
    pub unpack_output_work_path: String,
    pub download_output_option: String,
    pub download_work_path: String,
    pub pack_mode: String,
    pub pack_output_option: String,
    pub pack_output_parent_path: String,
    pub pack_work_path: String,
    pub decompile_output_option: String,
    pub decompile_output_subfolder_name: String,
    pub decompile_output_work_path: String,
    pub compile_output_option: String,
    pub compile_output_subfolder_name: String,
    pub compile_output_work_path: String,
    pub compile_recursive: bool,
    pub decompile_override_version: i32,
    pub last_qc: String,
    pub steam_libraries: Vec<String>,
    pub macros: Vec<(String, String)>,
    pub opt_auto_vpk: bool,
    pub opt_auto_vpk_action: String,
    pub opt_auto_gma: bool,
    pub opt_auto_gma_action: String,
    pub opt_auto_fpx: bool,
    pub opt_auto_mdl: bool,
    pub opt_auto_mdl_preview: bool,
    pub opt_auto_mdl_decompile: bool,
    pub opt_auto_mdl_view: bool,
    pub opt_auto_mdl_action: String,
    pub opt_auto_qc: bool,
    pub opt_auto_folder_action: String,
    pub opt_drag_vpk_action: String,
    pub opt_drag_gma_action: String,
    pub opt_drag_mdl_preview: bool,
    pub opt_drag_mdl_decompile: bool,
    pub opt_drag_mdl_view: bool,
    pub opt_drag_mdl_action: String,
    pub opt_drag_folder_action: String,
    pub opt_ctx_menu: bool,
    pub opt_ctx_submenu: bool,
    pub opt_open_with: bool,
    pub opt_open_view_mdl: bool,
    pub opt_open_decompile_mdl: bool,
    pub opt_open_decompile_folder: bool,
    pub opt_open_decompile_folder_recursive: bool,
    pub opt_open_compile_qc: bool,
    pub opt_open_compile_folder: bool,
    pub opt_open_compile_folder_recursive: bool,
    pub ui_sounds: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            setups: vec![GameSetup::default()],
            selected_setup: 0,
            stricter_format: true,
            debug_info: false,
            bone_anim_subfolder: true,
            mixed_case: false,
            seqkv_as_sequence: false,
            skin_family_single_line: true,
            out_qc: true,
            out_reference_smd: true,
            out_lod_smd: true,
            out_physics_smd: true,
            out_vta: true,
            out_bone_anim_smd: true,
            out_texture_bmp: true,
            out_log: false,
            remove_path_from_smd_materials: true,
            qc_only_changed_materials: true,
            qc_include_define_bone_lines: true,
            debug_info_files: false,
            procedural_bones_vrd: true,
            declare_sequence_qci: false,
            group_into_qci: false,
            folder_for_each_model: false,
            prefix_file_names_with_model_name: true,
            use_non_valve_uv_conversion: false,
            compile_options_text: String::new(),
            compile_nop4: true,
            compile_verbose: true,
            compile_log: false,
            compile_define_bones: false,
            compile_define_bones_create_file: false,
            compile_define_bones_overwrite_qci: false,
            compile_define_bones_modify_qc: false,
            compile_qci_file_name: "DefineBones".to_string(),
            compile_auto_lod: false,
            compile_auto_lod_levels: "2".to_string(),
            compile_auto_lod_distances: "300,500,800".to_string(),
            pack_options_text: String::new(),
            pack_ignore_whitelist_warnings: false,
            pack_log: false,
            pack_multi_vpk: false,
            pack_gma_title: String::new(),
            pack_gma_tags: String::new(),
            download_use_item_id: true,
            download_prepend_title: true,
            download_append_datetime: true,
            download_replace_spaces: true,
            download_convert_expected: true,
            update_download_path: home_dir_string(),
            update_to_new_path: false,
            update_download_path_new: home_dir_string(),
            update_copy_settings: true,
            unpack_output_option: "same_folder".to_string(),
            unpack_output_subfolder_name: "unpacked".to_string(),
            unpack_output_work_path: home_dir_string(),
            download_output_option: "documents_folder".to_string(),
            download_work_path: home_dir_string(),
            pack_mode: "folder".to_string(),
            pack_output_option: "parent_folder".to_string(),
            pack_output_parent_path: String::new(),
            pack_work_path: home_dir_string(),
            decompile_output_option: "work_folder".to_string(),
            decompile_output_subfolder_name: "decompiled".to_string(),
            decompile_output_work_path: home_dir_string(),
            compile_output_option: "game_models_folder".to_string(),
            compile_output_subfolder_name: "compiled".to_string(),
            compile_output_work_path: home_dir_string(),
            compile_recursive: false,
            decompile_override_version: 0,
            last_qc: String::new(),
            steam_libraries: Vec::new(),
            macros: Vec::new(),
            opt_auto_vpk: true,
            opt_auto_vpk_action: "unpack".to_string(),
            opt_auto_gma: true,
            opt_auto_gma_action: "unpack".to_string(),
            opt_auto_fpx: true,
            opt_auto_mdl: true,
            opt_auto_mdl_preview: false,
            opt_auto_mdl_decompile: true,
            opt_auto_mdl_view: false,
            opt_auto_mdl_action: "decompile".to_string(),
            opt_auto_qc: true,
            opt_auto_folder_action: "decompile".to_string(),
            opt_drag_vpk_action: "unpack".to_string(),
            opt_drag_gma_action: "unpack".to_string(),
            opt_drag_mdl_preview: false,
            opt_drag_mdl_decompile: true,
            opt_drag_mdl_view: false,
            opt_drag_mdl_action: "decompile".to_string(),
            opt_drag_folder_action: "decompile".to_string(),
            opt_ctx_menu: true,
            opt_ctx_submenu: true,
            opt_open_with: true,
            opt_open_view_mdl: true,
            opt_open_decompile_mdl: true,
            opt_open_decompile_folder: true,
            opt_open_decompile_folder_recursive: true,
            opt_open_compile_qc: true,
            opt_open_compile_folder: true,
            opt_open_compile_folder_recursive: true,
            ui_sounds: true,
        }
    }
}

pub fn settings_path() -> PathBuf {
    if let Ok(p) = std::env::var("CROWBARRS_SETTINGS") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("CrowbarRS")
        .join("settings.txt")
}

fn parse_bool(v: &str) -> bool {
    v == "1" || v.eq_ignore_ascii_case("true")
}

pub fn load_settings() -> Settings {
    let mut s = Settings::default();
    let path = settings_path();
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => return s,
    };
    let mut setups: Vec<GameSetup> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("selected=") {
            s.selected_setup = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("stricter=") {
            s.stricter_format = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("debuginfo=") {
            s.debug_info = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("anims_subfolder=") {
            s.bone_anim_subfolder = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("mixedcase=") {
            s.mixed_case = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("seqkvsequence=") {
            s.seqkv_as_sequence = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("skinfamilysingleline=") {
            s.skin_family_single_line = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("outqc=") {
            s.out_qc = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("outrefsmd=") {
            s.out_reference_smd = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("outlodsms=") {
            s.out_lod_smd = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("outphysicssmd=") {
            s.out_physics_smd = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("outvta=") {
            s.out_vta = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("outboneanimsmd=") {
            s.out_bone_anim_smd = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("outtexturebmp=") {
            s.out_texture_bmp = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("outlog=") {
            s.out_log = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("removepathsmd=") {
            s.remove_path_from_smd_materials = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("onlychangedmaterials=") {
            s.qc_only_changed_materials = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("qcdefinebones=") {
            s.qc_include_define_bone_lines = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("debuginfofiles=") {
            s.debug_info_files = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("proceduralbonesvrd=") {
            s.procedural_bones_vrd = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("declaresequenceqci=") {
            s.declare_sequence_qci = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("groupintoqci=") {
            s.group_into_qci = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("folderforeachemodel=") {
            s.folder_for_each_model = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("prefixwithmodelname=") {
            s.prefix_file_names_with_model_name = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("nonvalveuv=") {
            s.use_non_valve_uv_conversion = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compileoptions=") {
            s.compile_options_text = v.to_string();
        } else if let Some(v) = line.strip_prefix("compilenop4=") {
            s.compile_nop4 = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compileverbose=") {
            s.compile_verbose = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compilelog=") {
            s.compile_log = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compiledefinebones=") {
            s.compile_define_bones = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compiledefinebonescreate=") {
            s.compile_define_bones_create_file = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compiledefinebonesoverwrite=") {
            s.compile_define_bones_overwrite_qci = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compiledefinebonesmodifyqc=") {
            s.compile_define_bones_modify_qc = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compileqcifile=") {
            s.compile_qci_file_name = v.to_string();
        } else if let Some(v) = line.strip_prefix("compileautolodlevels=") {
            let val = v.trim();
            s.compile_auto_lod_levels = if matches!(val, "1" | "2" | "3") {
                val.to_string()
            } else {
                "2".to_string()
            };
        } else if let Some(v) = line.strip_prefix("compileautolod=") {
            s.compile_auto_lod = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compileautoloddistances=") {
            let val = v.trim();
            if crate::autolod::parse_lod_distances(val).is_ok() {
                s.compile_auto_lod_distances = val.to_string();
            }
        } else if let Some(v) = line.strip_prefix("packoptions=") {
            s.pack_options_text = v.to_string();
        } else if let Some(v) = line.strip_prefix("packignorewhitelist=") {
            s.pack_ignore_whitelist_warnings = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("packlog=") {
            s.pack_log = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("packmultifilevpk=") {
            s.pack_multi_vpk = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("packgmatitle=") {
            s.pack_gma_title = v.to_string();
        } else if let Some(v) = line.strip_prefix("packgmatags=") {
            s.pack_gma_tags = v.to_string();
        } else if let Some(v) = line.strip_prefix("dluseid=") {
            s.download_use_item_id = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("dlprependtitle=") {
            s.download_prepend_title = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("dlappenddatetime=") {
            s.download_append_datetime = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("dlreplacespaces=") {
            s.download_replace_spaces = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("dlconvertexpected=") {
            s.download_convert_expected = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("updatedownloadpath=") {
            s.update_download_path = v.to_string();
        } else if let Some(v) = line.strip_prefix("updatetonewpath=") {
            s.update_to_new_path = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("updateupdatedownloadpath=") {
            s.update_download_path_new = v.to_string();
        } else if let Some(v) = line.strip_prefix("updatecopysettings=") {
            s.update_copy_settings = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("unpackoutputoption=") {
            s.unpack_output_option = v.to_string();
        } else if let Some(v) = line.strip_prefix("unpackoutputsubfolder=") {
            s.unpack_output_subfolder_name = v.to_string();
        } else if let Some(v) = line.strip_prefix("unpackoutputworkpath=") {
            s.unpack_output_work_path = v.to_string();
        } else if let Some(v) = line.strip_prefix("downloadoutputoption=") {
            s.download_output_option = v.to_string();
        } else if let Some(v) = line.strip_prefix("downloadworkpath=") {
            s.download_work_path = v.to_string();
        } else if let Some(v) = line.strip_prefix("packmode=") {
            s.pack_mode = v.to_string();
        } else if let Some(v) = line.strip_prefix("packoutputoption=") {
            s.pack_output_option = v.to_string();
        } else if let Some(v) = line.strip_prefix("packoutputparentpath=") {
            s.pack_output_parent_path = v.to_string();
        } else if let Some(v) = line.strip_prefix("packworkpath=") {
            s.pack_work_path = v.to_string();
        } else if let Some(v) = line.strip_prefix("decompileoutputoption=") {
            s.decompile_output_option = v.to_string();
        } else if let Some(v) = line.strip_prefix("decompileoutputsubfolder=") {
            s.decompile_output_subfolder_name = v.to_string();
        } else if let Some(v) = line.strip_prefix("decompileoutputworkpath=") {
            s.decompile_output_work_path = v.to_string();
        } else if let Some(v) = line.strip_prefix("uisounds=") {
            s.ui_sounds = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("compileoutputoption=") {
            s.compile_output_option = v.to_string();
        } else if let Some(v) = line.strip_prefix("compileoutputsubfolder=") {
            s.compile_output_subfolder_name = v.to_string();
        } else if let Some(v) = line.strip_prefix("compileoutputworkpath=") {
            s.compile_output_work_path = v.to_string();
        } else if let Some(v) = line.strip_prefix("overrideversion=") {
            s.decompile_override_version = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("compilerecursive=") {
            s.compile_recursive = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("lastqc=") {
            s.last_qc = v.to_string();
        } else if let Some(v) = line.strip_prefix("setup|") {
            let parts: Vec<&str> = v.split('|').collect();
            let get = |i: usize| parts.get(i).copied().unwrap_or("").to_string();
            setups.push(GameSetup {
                name: get(0),
                game_dir: get(1),
                studiomdl: get(2),
                app_id: if get(3).is_empty() {
                    "4000".to_string()
                } else {
                    get(3)
                },
                viewer: get(4),
                unpacker: get(5),
                engine: get(6),
                game_app_path: get(7),
                game_app_options: get(8),
                mapping_tool: get(9),
                packer: get(10),
            });
        } else if let Some(v) = line.strip_prefix("library=") {
            s.steam_libraries.push(v.to_string());
        } else if let Some(v) = line.strip_prefix("opt_auto_vpk=") {
            s.opt_auto_vpk = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_auto_vpk_action=") {
            s.opt_auto_vpk_action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("opt_auto_gma=") {
            s.opt_auto_gma = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_auto_gma_action=") {
            s.opt_auto_gma_action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("opt_auto_fpx=") {
            s.opt_auto_fpx = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_auto_mdl=") {
            s.opt_auto_mdl = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_auto_mdl_preview=") {
            s.opt_auto_mdl_preview = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_auto_mdl_decompile=") {
            s.opt_auto_mdl_decompile = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_auto_mdl_view=") {
            s.opt_auto_mdl_view = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_auto_mdl_action=") {
            s.opt_auto_mdl_action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("opt_auto_qc=") {
            s.opt_auto_qc = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_auto_folder_action=") {
            s.opt_auto_folder_action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("opt_drag_vpk_action=") {
            s.opt_drag_vpk_action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("opt_drag_gma_action=") {
            s.opt_drag_gma_action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("opt_drag_mdl_preview=") {
            s.opt_drag_mdl_preview = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_drag_mdl_decompile=") {
            s.opt_drag_mdl_decompile = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_drag_mdl_view=") {
            s.opt_drag_mdl_view = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_drag_mdl_action=") {
            s.opt_drag_mdl_action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("opt_drag_folder_action=") {
            s.opt_drag_folder_action = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("opt_ctx_menu=") {
            s.opt_ctx_menu = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_ctx_submenu=") {
            s.opt_ctx_submenu = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_open_with=") {
            s.opt_open_with = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_open_view_mdl=") {
            s.opt_open_view_mdl = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_open_decompile_mdl=") {
            s.opt_open_decompile_mdl = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_open_decompile_folder=") {
            s.opt_open_decompile_folder = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_open_decompile_folder_recursive=") {
            s.opt_open_decompile_folder_recursive = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_open_compile_qc=") {
            s.opt_open_compile_qc = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_open_compile_folder=") {
            s.opt_open_compile_folder = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("opt_open_compile_folder_recursive=") {
            s.opt_open_compile_folder_recursive = parse_bool(v.trim());
        } else if let Some(v) = line.strip_prefix("macro|") {
            let mut it = v.splitn(2, '|');
            let n = it.next().unwrap_or("").to_string();
            let val = it.next().unwrap_or("").to_string();
            if !n.is_empty() {
                s.macros.push((n, val));
            }
        }
    }
    if !setups.is_empty() {
        s.setups = setups;
    }
    if s.selected_setup >= s.setups.len() {
        s.selected_setup = 0;
    }
    s
}

pub fn save_settings(s: &Settings) -> Result<()> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut out = String::new();
    out.push_str(&format!("selected={}\n", s.selected_setup));
    out.push_str(&format!(
        "stricter={}\n",
        if s.stricter_format { 1 } else { 0 }
    ));
    out.push_str(&format!("debuginfo={}\n", if s.debug_info { 1 } else { 0 }));
    out.push_str(&format!(
        "anims_subfolder={}\n",
        if s.bone_anim_subfolder { 1 } else { 0 }
    ));
    out.push_str(&format!("mixedcase={}\n", if s.mixed_case { 1 } else { 0 }));
    out.push_str(&format!(
        "seqkvsequence={}\n",
        if s.seqkv_as_sequence { 1 } else { 0 }
    ));
    out.push_str(&format!(
        "skinfamilysingleline={}\n",
        if s.skin_family_single_line { 1 } else { 0 }
    ));
    for (key, val) in [
        ("removepathsmd", s.remove_path_from_smd_materials),
        ("onlychangedmaterials", s.qc_only_changed_materials),
        ("qcdefinebones", s.qc_include_define_bone_lines),
        ("debuginfofiles", s.debug_info_files),
        ("proceduralbonesvrd", s.procedural_bones_vrd),
        ("declaresequenceqci", s.declare_sequence_qci),
        ("groupintoqci", s.group_into_qci),
        ("folderforeachemodel", s.folder_for_each_model),
        ("prefixwithmodelname", s.prefix_file_names_with_model_name),
        ("nonvalveuv", s.use_non_valve_uv_conversion),
        ("outqc", s.out_qc),
        ("outrefsmd", s.out_reference_smd),
        ("outlodsms", s.out_lod_smd),
        ("outphysicssmd", s.out_physics_smd),
        ("outvta", s.out_vta),
        ("outboneanimsmd", s.out_bone_anim_smd),
        ("outtexturebmp", s.out_texture_bmp),
        ("outlog", s.out_log),
    ] {
        out.push_str(&format!("{}={}\n", key, if val { 1 } else { 0 }));
    }
    out.push_str(&format!(
        "compileoptions={}\n",
        s.compile_options_text.replace('\n', " ")
    ));
    out.push_str(&format!(
        "compilenop4={}\ncompileverbose={}\ncompilelog={}\ncompiledefinebones={}\ncompiledefinebonescreate={}\ncompiledefinebonesoverwrite={}\ncompiledefinebonesmodifyqc={}\ncompileqcifile={}\ncompileautolod={}\ncompileautolodlevels={}\ncompileautoloddistances={}\n",
        if s.compile_nop4 { 1 } else { 0 },
        if s.compile_verbose { 1 } else { 0 },
        if s.compile_log { 1 } else { 0 },
        if s.compile_define_bones { 1 } else { 0 },
        if s.compile_define_bones_create_file { 1 } else { 0 },
        if s.compile_define_bones_overwrite_qci { 1 } else { 0 },
        if s.compile_define_bones_modify_qc { 1 } else { 0 },
        s.compile_qci_file_name.replace('\n', " "),
        if s.compile_auto_lod { 1 } else { 0 },
        s.compile_auto_lod_levels,
        s.compile_auto_lod_distances
    ));
    out.push_str(&format!(
        "packoptions={}\npackignorewhitelist={}\npacklog={}\npackmultifilevpk={}\npackgmatitle={}\npackgmatags={}\n",
        s.pack_options_text.replace('\n', " "),
        if s.pack_ignore_whitelist_warnings { 1 } else { 0 },
        if s.pack_log { 1 } else { 0 },
        if s.pack_multi_vpk { 1 } else { 0 },
        s.pack_gma_title.replace('\n', " "),
        s.pack_gma_tags.replace('\n', " ")
    ));
    out.push_str(&format!(
        "dluseid={}\ndlprependtitle={}\ndlappenddatetime={}\ndlreplacespaces={}\ndlconvertexpected={}\n",
        if s.download_use_item_id { 1 } else { 0 },
        if s.download_prepend_title { 1 } else { 0 },
        if s.download_append_datetime { 1 } else { 0 },
        if s.download_replace_spaces { 1 } else { 0 },
        if s.download_convert_expected { 1 } else { 0 }
    ));
    out.push_str(&format!(
        "updatedownloadpath={}\nupdatetonewpath={}\nupdateupdatedownloadpath={}\nupdatecopysettings={}\n",
        s.update_download_path.replace('\n', " "),
        if s.update_to_new_path { 1 } else { 0 },
        s.update_download_path_new.replace('\n', " "),
        if s.update_copy_settings { 1 } else { 0 }
    ));
    out.push_str(&format!(
        "unpackoutputoption={}\nunpackoutputsubfolder={}\nunpackoutputworkpath={}\n",
        s.unpack_output_option.replace('\n', " "),
        s.unpack_output_subfolder_name.replace('\n', " "),
        s.unpack_output_work_path.replace('\n', " ")
    ));
    out.push_str(&format!(
        "downloadoutputoption={}\ndownloadworkpath={}\n",
        s.download_output_option.replace('\n', " "),
        s.download_work_path.replace('\n', " ")
    ));
    out.push_str(&format!(
        "packmode={}\npackoutputoption={}\npackoutputparentpath={}\npackworkpath={}\n",
        s.pack_mode.replace('\n', " "),
        s.pack_output_option.replace('\n', " "),
        s.pack_output_parent_path.replace('\n', " "),
        s.pack_work_path.replace('\n', " ")
    ));
    out.push_str(&format!(
        "decompileoutputoption={}\ndecompileoutputsubfolder={}\ndecompileoutputworkpath={}\n",
        s.decompile_output_option.replace('\n', " "),
        s.decompile_output_subfolder_name.replace('\n', " "),
        s.decompile_output_work_path.replace('\n', " ")
    ));
    out.push_str(&format!(
        "compileoutputoption={}\ncompileoutputsubfolder={}\ncompileoutputworkpath={}\noverrideversion={}\ncompilerecursive={}\n",
        s.compile_output_option.replace('\n', " "),
        s.compile_output_subfolder_name.replace('\n', " "),
        s.compile_output_work_path.replace('\n', " "),
        s.decompile_override_version,
        if s.compile_recursive { 1 } else { 0 }
    ));
    out.push_str(&format!("lastqc={}\n", s.last_qc.replace('\n', " ")));
    out.push_str(&format!("uisounds={}\n", if s.ui_sounds { 1 } else { 0 }));
    for g in &s.setups {
        let clean = |t: &str| t.replace(['|', '\n'], " ");
        out.push_str(&format!(
            "setup|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n",
            clean(&g.name),
            clean(&g.game_dir),
            clean(&g.studiomdl),
            clean(&g.app_id),
            clean(&g.viewer),
            clean(&g.unpacker),
            clean(&g.engine),
            clean(&g.game_app_path),
            clean(&g.game_app_options),
            clean(&g.mapping_tool),
            clean(&g.packer)
        ));
    }
    for lib in &s.steam_libraries {
        out.push_str(&format!("library={}\n", lib.replace('\n', " ")));
    }
    for (n, v) in &s.macros {
        out.push_str(&format!(
            "macro|{}|{}\n",
            n.replace(['|', '\n'], " "),
            v.replace(['|', '\n'], " ")
        ));
    }
    out.push_str(&format!("opt_auto_vpk={}\n", if s.opt_auto_vpk { 1 } else { 0 }));
    out.push_str(&format!("opt_auto_vpk_action={}\n", s.opt_auto_vpk_action.replace('\n', " ")));
    out.push_str(&format!("opt_auto_gma={}\n", if s.opt_auto_gma { 1 } else { 0 }));
    out.push_str(&format!("opt_auto_gma_action={}\n", s.opt_auto_gma_action.replace('\n', " ")));
    out.push_str(&format!("opt_auto_fpx={}\n", if s.opt_auto_fpx { 1 } else { 0 }));
    out.push_str(&format!("opt_auto_mdl={}\n", if s.opt_auto_mdl { 1 } else { 0 }));
    out.push_str(&format!("opt_auto_mdl_preview={}\n", if s.opt_auto_mdl_preview { 1 } else { 0 }));
    out.push_str(&format!("opt_auto_mdl_decompile={}\n", if s.opt_auto_mdl_decompile { 1 } else { 0 }));
    out.push_str(&format!("opt_auto_mdl_view={}\n", if s.opt_auto_mdl_view { 1 } else { 0 }));
    out.push_str(&format!("opt_auto_mdl_action={}\n", s.opt_auto_mdl_action.replace('\n', " ")));
    out.push_str(&format!("opt_auto_qc={}\n", if s.opt_auto_qc { 1 } else { 0 }));
    out.push_str(&format!("opt_auto_folder_action={}\n", s.opt_auto_folder_action.replace('\n', " ")));
    out.push_str(&format!("opt_drag_vpk_action={}\n", s.opt_drag_vpk_action.replace('\n', " ")));
    out.push_str(&format!("opt_drag_gma_action={}\n", s.opt_drag_gma_action.replace('\n', " ")));
    out.push_str(&format!("opt_drag_mdl_preview={}\n", if s.opt_drag_mdl_preview { 1 } else { 0 }));
    out.push_str(&format!("opt_drag_mdl_decompile={}\n", if s.opt_drag_mdl_decompile { 1 } else { 0 }));
    out.push_str(&format!("opt_drag_mdl_view={}\n", if s.opt_drag_mdl_view { 1 } else { 0 }));
    out.push_str(&format!("opt_drag_mdl_action={}\n", s.opt_drag_mdl_action.replace('\n', " ")));
    out.push_str(&format!("opt_drag_folder_action={}\n", s.opt_drag_folder_action.replace('\n', " ")));
    out.push_str(&format!("opt_ctx_menu={}\n", if s.opt_ctx_menu { 1 } else { 0 }));
    out.push_str(&format!("opt_ctx_submenu={}\n", if s.opt_ctx_submenu { 1 } else { 0 }));
    out.push_str(&format!("opt_open_with={}\n", if s.opt_open_with { 1 } else { 0 }));
    out.push_str(&format!("opt_open_view_mdl={}\n", if s.opt_open_view_mdl { 1 } else { 0 }));
    out.push_str(&format!("opt_open_decompile_mdl={}\n", if s.opt_open_decompile_mdl { 1 } else { 0 }));
    out.push_str(&format!("opt_open_decompile_folder={}\n", if s.opt_open_decompile_folder { 1 } else { 0 }));
    out.push_str(&format!("opt_open_decompile_folder_recursive={}\n", if s.opt_open_decompile_folder_recursive { 1 } else { 0 }));
    out.push_str(&format!("opt_open_compile_qc={}\n", if s.opt_open_compile_qc { 1 } else { 0 }));
    out.push_str(&format!("opt_open_compile_folder={}\n", if s.opt_open_compile_folder { 1 } else { 0 }));
    out.push_str(&format!("opt_open_compile_folder_recursive={}\n", if s.opt_open_compile_folder_recursive { 1 } else { 0 }));
    std::fs::write(&path, out)?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct DetectedGame {
    pub app_id: String,
    pub name: String,
    pub install_dir: PathBuf,
    pub game_dir: PathBuf,
    pub studiomdl: PathBuf,
}

fn acf_value(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let pos = text.find(&needle)?;
    let rest = &text[pos + needle.len()..];
    let q1 = rest.find('"')?;
    let rest2 = &rest[q1 + 1..];
    let q2 = rest2.find('"')?;
    Some(rest2[..q2].to_string())
}

fn find_gameinfo(install: &std::path::Path, installdir: &str) -> PathBuf {
    let mut subdirs: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(install) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                subdirs.push(p);
            }
        }
    }
    subdirs.sort();
    for d in &subdirs {
        if d.file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case(installdir))
            .unwrap_or(false)
            && d.join("gameinfo.txt").exists()
        {
            return d.clone();
        }
    }
    if install.join("gameinfo.txt").exists() {
        return install.to_path_buf();
    }
    for d in &subdirs {
        if d.join("gameinfo.txt").exists() {
            return d.clone();
        }
    }
    install.to_path_buf()
}

fn find_studiomdl(install: &std::path::Path) -> PathBuf {
    for cand in [
        "bin/studiomdl.exe",
        "bin/studiomdl",
        "bin/linux64/studiomdl",
        "bin/linux32/studiomdl",
    ] {
        let p = install.join(cand);
        if p.exists() {
            return p;
        }
    }
    let bin = install.join("bin");
    let mut stack = vec![bin];
    let mut found: Vec<PathBuf> = Vec::new();
    let mut depth = 0;
    while let Some(d) = stack.pop() {
        depth += 1;
        if depth > 8 {
            break;
        }
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.file_name()
                    .map(|n| n.to_string_lossy().to_lowercase().starts_with("studiomdl"))
                    .unwrap_or(false)
                {
                    found.push(p);
                }
            }
        }
    }
    found.sort();
    found.into_iter().next().unwrap_or_default()
}

/// Scan Steam library folders for appmanifest_*.acf entries and
/// resolve each game's gameinfo dir and studiomdl executable.
pub fn autodetect_from_libraries(libraries: &[String]) -> Vec<DetectedGame> {
    let mut out: Vec<DetectedGame> = Vec::new();
    for lib in libraries {
        let libpath = PathBuf::from(lib.trim());
        if lib.trim().is_empty() {
            continue;
        }
        let steamapps = if libpath
            .file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case("steamapps"))
            .unwrap_or(false)
        {
            libpath.clone()
        } else {
            libpath.join("steamapps")
        };
        if !steamapps.is_dir() {
            continue;
        }
        let mut manifests: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&steamapps) {
            for e in rd.flatten() {
                let p = e.path();
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                if name.starts_with("appmanifest_") && name.ends_with(".acf") {
                    manifests.push(p);
                }
            }
        }
        manifests.sort();
        for mf in manifests {
            let text = match std::fs::read_to_string(&mf) {
                Ok(t) => t,
                Err(_) => continue,
            };
            let app_id = acf_value(&text, "appid").unwrap_or_default();
            if app_id.is_empty() || out.iter().any(|g| g.app_id == app_id) {
                continue;
            }
            let installdir = acf_value(&text, "installdir").unwrap_or_default();
            if installdir.is_empty() {
                continue;
            }
            let name = acf_value(&text, "name")
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    // Fall back to the known Crowbar++ game profile
                    // name when the manifest has no display name.
                    app_id
                        .parse::<u32>()
                        .ok()
                        .and_then(crate::games::info_for_app)
                        .map(|g| g.name.to_string())
                        .unwrap_or_else(|| installdir.clone())
                });
            let install = steamapps.join("common").join(&installdir);
            let install = if install.is_dir() {
                install
            } else {
                // Flat dedicated-server layout: the library root
                // itself is the install (gameinfo.txt below it).
                let gd = find_gameinfo(&libpath, &installdir);
                if gd == libpath && !libpath.join("gameinfo.txt").exists() {
                    continue;
                }
                libpath.clone()
            };
            let game_dir = find_gameinfo(&install, &installdir);
            let studiomdl = find_studiomdl(&install);
            out.push(DetectedGame {
                app_id,
                name,
                install_dir: install,
                game_dir,
                studiomdl,
            });
        }
    }
    out
}

impl Settings {
    pub fn selected(&self) -> &GameSetup {
        &self.setups[self.selected_setup.min(self.setups.len().saturating_sub(1))]
    }
}

fn home_dir_string() -> String {
    std::env::var("HOME").unwrap_or_else(|_| ".".to_string())
}

/// Resolve the Unpack output directory per Crowbar++ Unpacker.GetOutputPath:
/// SameFolder = package's folder, Subfolder = package's folder + subfolder
/// name, WorkFolder = UnpackOutputFullPath, GameAddonsFolder = selected
/// game setup's `addons` folder. An explicit CLI/GUI output wins when given.
pub fn resolve_unpack_output(
    input: &std::path::Path,
    explicit: Option<&std::path::Path>,
    settings: &Settings,
) -> PathBuf {
    if let Some(p) = explicit {
        if !p.as_os_str().is_empty() {
            return p.to_path_buf();
        }
    }
    let package_dir = if input.is_dir() {
        input.to_path_buf()
    } else {
        input
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    };
    match settings.unpack_output_option.trim().to_lowercase().as_str() {
        "subfolder" => {
            let name = if settings.unpack_output_subfolder_name.trim().is_empty() {
                "unpacked".to_string()
            } else {
                settings.unpack_output_subfolder_name.trim().to_string()
            };
            package_dir.join(name)
        }
        "work_folder" | "full_path" | "workfolder" => {
            let p = settings.unpack_output_work_path.trim();
            if p.is_empty() {
                package_dir
            } else {
                PathBuf::from(p)
            }
        }
        "game_addons" | "gameaddons" | "game_addons_folder" => {
            let g = settings.selected();
            if !g.game_dir.trim().is_empty() {
                PathBuf::from(g.game_dir.trim()).join("addons")
            } else {
                package_dir
            }
        }
        _ => package_dir,
    }
}

/// Resolve the Download output directory per Crowbar++ DownloadUserControl:
/// Documents folder (`$HOME/Documents`) or configured Work folder.
pub fn resolve_download_output(settings: &Settings) -> PathBuf {
    match settings.download_output_option.trim().to_lowercase().as_str() {
        "work_folder" | "workfolder" => {
            let p = settings.download_work_path.trim();
            if p.is_empty() {
                PathBuf::from(home_dir_string())
            } else {
                PathBuf::from(p)
            }
        }
        _ => {
            let mut h = if settings.download_work_path.trim().is_empty() {
                PathBuf::from(home_dir_string())
            } else {
                // Documents folder is relative to HOME, like the ++
                // Environment.SpecialFolder.MyDocuments.
                PathBuf::from(home_dir_string())
            };
            h.push("Documents");
            h
        }
    }
}

/// Resolve the Decompile output folder per Crowbar++ Decompiler.GetOutputPath:
/// WorkFolder = DecompileOutputFullPath, Subfolder = MDL's folder (or the
/// MDL folder itself when input is a directory) + subfolder name.
pub fn resolve_decompile_output(
    input: &std::path::Path,
    explicit: Option<&std::path::Path>,
    settings: &Settings,
) -> PathBuf {
    if let Some(p) = explicit {
        if !p.as_os_str().is_empty() {
            return p.to_path_buf();
        }
    }
    let work = {
        let p = settings.decompile_output_work_path.trim();
        if p.is_empty() {
            home_dir_string()
        } else {
            p.to_string()
        }
    };
    match settings
        .decompile_output_option
        .trim()
        .to_lowercase()
        .as_str()
    {
        "subfolder" => {
            if input.exists() {
                let base = if input.is_dir() {
                    input.to_path_buf()
                } else {
                    input
                        .parent()
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(|| PathBuf::from("."))
                };
                let name = if settings.decompile_output_subfolder_name.trim().is_empty() {
                    "decompiled".to_string()
                } else {
                    settings.decompile_output_subfolder_name.trim().to_string()
                };
                base.join(name)
            } else {
                PathBuf::from(work)
            }
        }
        _ => PathBuf::from(work),
    }
}

/// Resolve the Compile output folder per Crowbar++ Compiler.GetOutputPath:
/// GameModelsFolder = <game dir>/models (from -game or the selected setup),
/// WorkFolder = CompileOutputFullPath, Subfolder = QC's folder + name.
pub fn resolve_compile_output(
    qc: &std::path::Path,
    explicit: Option<&std::path::Path>,
    game_dir_override: Option<&std::path::Path>,
    settings: &Settings,
) -> PathBuf {
    if let Some(p) = explicit {
        if !p.as_os_str().is_empty() {
            return p.to_path_buf();
        }
    }
    let work = {
        let p = settings.compile_output_work_path.trim();
        if p.is_empty() {
            home_dir_string()
        } else {
            p.to_string()
        }
    };
    match settings.compile_output_option.trim().to_lowercase().as_str() {
        "game_models_folder" | "gamemodelsfolder" => {
            let g = game_dir_override
                .map(|p| p.to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .or_else(|| {
                    let gd = settings.selected().game_dir.trim().to_string();
                    if gd.is_empty() {
                        None
                    } else {
                        Some(PathBuf::from(gd))
                    }
                });
            match g {
                Some(d) => d.join("models"),
                None => PathBuf::from(work),
            }
        }
        "subfolder" => {
            if qc.exists() {
                let base = if qc.is_dir() {
                    qc.to_path_buf()
                } else {
                    qc.parent()
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(|| PathBuf::from("."))
                };
                let name = if settings.compile_output_subfolder_name.trim().is_empty() {
                    "compiled".to_string()
                } else {
                    settings.compile_output_subfolder_name.trim().to_string()
                };
                base.join(name)
            } else {
                PathBuf::from(work)
            }
        }
        _ => PathBuf::from(work),
    }
}

/// Resolve the Pack output folder per Crowbar++ Packer.GetOutputPath:
/// ParentFolder uses PackOutputParentPath (defaulting to input parent
/// folder when empty), otherwise PackOutputPath/work folder.
pub fn resolve_pack_output(
    input: &std::path::Path,
    explicit: Option<&std::path::Path>,
    settings: &Settings,
) -> PathBuf {
    if let Some(p) = explicit {
        if !p.as_os_str().is_empty() {
            return p.to_path_buf();
        }
    }
    match settings.pack_output_option.trim().to_lowercase().as_str() {
        "parent_folder" | "parentfolder" => {
            if !settings.pack_output_parent_path.trim().is_empty() {
                PathBuf::from(settings.pack_output_parent_path.trim())
            } else if settings.pack_mode.trim().eq_ignore_ascii_case("parent_folder") {
                input.to_path_buf()
            } else {
                input
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| PathBuf::from("."))
            }
        }
        _ => {
            let p = settings.pack_work_path.trim();
            if p.is_empty() {
                PathBuf::from(".")
            } else {
                PathBuf::from(p)
            }
        }
    }
}
