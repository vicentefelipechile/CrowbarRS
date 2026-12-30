#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

use anyhow::Result;
use clap::{Parser, Subcommand};
use crowbar_rs::{decompile, packages, render, tools, viewer};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "CrowbarRS",
    version,
    about = "CrowbarRS — Rust port of Crowbar++ (Linux + Windows): Source model decompile/compile, pack/unpack, workshop tools"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Decompile a Source model (MDL + VTX/VVD companions) to QC + SMD
    Decompile {
        /// Model .mdl file (or folder of models)
        input: PathBuf,
        /// Output directory (default: resolved from --output-option/settings)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Output path option: work_folder or subfolder
        #[arg(long)]
        output_option: Option<String>,
        /// Subfolder name for subfolder option
        #[arg(long)]
        output_subfolder: Option<String>,
        /// Work folder for work_folder option
        #[arg(long)]
        work_path: Option<String>,
        /// Also decompile subfolders recursively
        #[arg(short, long)]
        recursive: bool,
        /// Do not write the .qc file
        #[arg(long)]
        no_qc: bool,
        /// Do not write reference mesh SMD (LOD0)
        #[arg(long)]
        no_reference_smd: bool,
        /// Do not write LOD mesh SMDs (LOD1+)
        #[arg(long)]
        no_lod_smd: bool,
        /// Do not write physics SMD
        #[arg(long)]
        no_physics_smd: bool,
        /// Do not write vertex animation VTA files
        #[arg(long)]
        no_vta: bool,
        /// Do not write bone animation SMDs
        #[arg(long)]
        no_bone_anim_smd: bool,
        /// Do not write GoldSrc texture BMP files
        #[arg(long)]
        no_texture_bmp: bool,
        /// Write the decompile log file
        #[arg(long)]
        log_file: bool,
        /// Keep texture path inside SMD material names
        #[arg(long)]
        keep_material_path: bool,
        /// Emit all skin family materials instead of only changed ones
        #[arg(long)]
        all_skinfamilies: bool,
        /// Do not emit $definebone lines in the QC
        #[arg(long)]
        no_definebone_lines: bool,
        /// Write debug info files and VMT comments
        #[arg(long)]
        debug_info: bool,
        /// Do not write the procedural bones .vrd file
        #[arg(long)]
        no_vrd: bool,
        /// Write <stem>_DeclareSequence.qci
        #[arg(long)]
        declare_sequence_qci: bool,
        /// Split QC groups into *_<group>.qci files with $include
        #[arg(long)]
        group_qci: bool,
        /// Put each model's outputs in its own subfolder
        #[arg(long)]
        folder_per_model: bool,
        /// Do not prefix mesh file names with the model name
        #[arg(long)]
        no_prefix_model_name: bool,
        /// Use non-Valve UV conversion (raw width/height)
        #[arg(long)]
        non_valve_uv: bool,
        /// Strict SMD formatting (times without leading spaces)
        #[arg(long)]
        stricter_format: bool,
        /// Non-strict SMD formatting (indent time lines)
        #[arg(long)]
        no_stricter_format: bool,
        /// Put bone animation SMDs in <model>_anims subfolder
        #[arg(long)]
        bone_anim_subfolder: bool,
        /// Write bone animation SMDs next to the QC
        #[arg(long)]
        no_bone_anim_subfolder: bool,
        /// Mixed-case QC keywords (DecompileQcUseMixedCaseForKeywords)
        #[arg(long)]
        mixed_case: bool,
        /// Emit all sequences as single-line $sequence (studiomdl++ compatible);
        /// sequences with keyvalues always use $sequence + keyvalues block
        #[arg(long)]
        seqkv_sequence: bool,
        /// Override MDL version used to pick the parser (0 = detect from file)
        #[arg(long)]
        override_version: Option<i32>,
    },
    /// Compile a QC with studiomdl (Crowbar++ Compile mode)
    Compile {
        qc: PathBuf,
        /// Game directory containing gameinfo.txt
        #[arg(short, long)]
        game: Option<PathBuf>,
        /// Output directory for the compiled model
        #[arg(short, long)]
        outdir: Option<PathBuf>,
        /// studiomdl executable (default: studiomdl++ / $STUDIOMDL_PATH)
        #[arg(long)]
        studiomdl: Option<PathBuf>,
        /// Compile OptionsText forwarded to studiomdl
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        options: String,
        /// Add -nop4 (default from settings)
        #[arg(long)]
        nop4: bool,
        /// Do not add -nop4
        #[arg(long)]
        no_nop4: bool,
        /// Add -verbose (default from settings)
        #[arg(long)]
        verbose: bool,
        /// Do not add -verbose
        #[arg(long)]
        no_verbose: bool,
        /// Write <qc> compile-log.txt
        #[arg(long)]
        log_file: bool,
        /// Extract $definebone lines from compiler output into a QCI
        #[arg(long)]
        define_bones: bool,
        /// DefineBones: create the QCI file (CompileOptionDefineBonesCreateFile)
        #[arg(long)]
        define_bones_create: bool,
        /// DefineBones: overwrite an existing QCI (CompileOptionDefineBonesOverwriteQciFile)
        #[arg(long)]
        define_bones_overwrite: bool,
        /// DefineBones: append $include to the QC (CompileOptionDefineBonesModifyQcFile)
        #[arg(long)]
        define_bones_modify_qc: bool,
        /// DefineBones QCI file name (default: DefineBones)
        #[arg(long)]
        qci_file: Option<String>,
        /// Auto-generate LOD SMDs and inject $lod blocks while compiling
        #[arg(long)]
        auto_lod: bool,
        /// Number of automatic LOD levels (1-3, default from settings)
        #[arg(long)]
        auto_lod_levels: Option<u32>,
        /// Comma-separated LOD switch distances in Hammer units,
        /// e.g. "300,500,800" (default from settings)
        #[arg(long)]
        auto_lod_distances: Option<String>,
        /// Output path option: game_models_folder, work_folder, subfolder
        #[arg(long)]
        output_option: Option<String>,
        /// Subfolder name for subfolder option
        #[arg(long)]
        output_subfolder: Option<String>,
        /// Work folder for work_folder option
        #[arg(long)]
        work_path: Option<String>,
        /// Folder mode: also compile subfolders recursively
        #[arg(long)]
        recursive: bool,
        /// Extra arguments forwarded to studiomdl
        #[arg(last = true)]
        extra: Vec<String>,
    },
    /// Render a model (.mdl or .smd) to a PNG image from the CLI
    #[command(visible_alias = "view")]
    Preview {
        /// Model file (.mdl or .smd)
        input: PathBuf,
        /// Output PNG path (default: <model>_preview.png in the current folder)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Image width in pixels
        #[arg(long, default_value_t = 1024)]
        width: u32,
        /// Image height in pixels
        #[arg(long, default_value_t = 768)]
        height: u32,
        /// Horizontal camera angle in radians
        #[arg(long, default_value_t = 2.4)]
        yaw: f32,
        /// Vertical camera angle in radians
        #[arg(long, default_value_t = 0.35)]
        pitch: f32,
        /// Zoom multiplier (1.0 = fit to image)
        #[arg(long, default_value_t = 1.0)]
        zoom: f32,
        /// Optional animation SMD to pose the mesh
        #[arg(long)]
        anim: Option<PathBuf>,
        /// Animation frame to render when --anim or --gmod-walk is used
        #[arg(long, default_value_t = 0)]
        frame: usize,
        /// Pose the playermodel with GMod's walking animation from the
        /// game's included player animation model (models/m_anm.mdl)
        #[arg(long)]
        gmod_walk: bool,
        /// GMod game folder (garrysmod directory with gameinfo.txt or
        /// garrysmod_dir.vpk); auto-detected from the model path when omitted
        #[arg(long)]
        game: Option<PathBuf>,
        /// GMod playermodel activity when --gmod-walk is used:
        /// walk, run, idle, crouchwalk, swim or jump
        #[arg(long, default_value = "walk")]
        activity: String,
        /// Disable jigglebone simulation (tail/hair/cloth stay in rest pose)
        #[arg(long, visible_alias = "disable-jigglbones")]
        disable_jigglebones: bool,
        /// Bodygroup selection: comma-separated model index per bodygroup
        /// (default: 0 for all), e.g. "0,0,1,0,0,0"
        #[arg(long)]
        bodygroups: Option<String>,
        /// Mesh LOD level to render (0 = highest detail, 1, 2, ...)
        #[arg(long, default_value_t = 0)]
        lod: usize,
        /// Also write a looping GIF of the whole animation (walk cycle)
        #[arg(long)]
        gif: Option<PathBuf>,
        /// Extra root folder searched for materials/ (VTF/VMT)
        #[arg(long)]
        textures: Option<PathBuf>,
    },
    /// Print model information (Crowbar++ View mode, text form)
    Info {
        input: PathBuf,
        /// Override the MDL version for parsing (ViewOverrideMdlVersion)
        #[arg(long)]
        override_version: Option<i32>,
    },
    /// Unpack a .gma, .vpk, .fpx or .apk package
    Unpack {
        input: PathBuf,
        /// Output directory (default: resolved from --output-option/settings)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Output path option: same_folder, subfolder, work_folder, game_addons
        #[arg(long)]
        output_option: Option<String>,
        /// Subfolder name for subfolder option
        #[arg(long)]
        output_subfolder: Option<String>,
        /// Work folder for work_folder option
        #[arg(long)]
        work_path: Option<String>,
        /// Unpack into a subfolder named after the package
        #[arg(long)]
        folder_per_package: bool,
        /// Keep the full in-package path (disable stripping the selected prefix)
        #[arg(long)]
        keep_full_path: bool,
        /// Selected relative path prefix to strip when keep_full_path is off
        #[arg(long, default_value = "")]
        strip_prefix: String,
        /// Write unpack-log.txt in the output folder
        #[arg(long)]
        log_file: bool,
        /// Folder mode: also descend into subfolders
        #[arg(long)]
        recursive: bool,
        /// Create models folder tree from the game's *.vpk files (UnpackFolderTree)
        #[arg(long)]
        models_tree: bool,
    },
    /// Pack a folder into .gma, .vpk or .apk
    Pack {
        input: PathBuf,
        output: PathBuf,
        /// Format: gma, vpk or apk (default from output extension, else gma)
        #[arg(short, long)]
        format: Option<String>,
        /// Multi-file VPK: directory file plus _NNN.vpk sibling archives
        #[arg(long)]
        multi_file: bool,
        /// Max bytes per sibling archive in multi-file mode (0 = one archive)
        #[arg(long, default_value_t = 0)]
        chunk_size: u64,
        /// GMA addon title: regenerates addon.json in the folder (like gmad Pack)
        #[arg(long)]
        gma_title: Option<String>,
        /// GMA addon tags, comma separated (regenerates addon.json)
        #[arg(long, default_value = "")]
        gma_tags: String,
        /// Pack OptionsText (recorded/forwarded in pack log)
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        options: String,
        /// Suppress whitelist warnings for non-addon files
        #[arg(long)]
        ignore_whitelist_warnings: bool,
        /// Write pack-log.txt next to the output
        #[arg(long)]
        log_file: bool,
        /// ParentFolder mode: pack every child folder of INPUT into OUTPUT directory
        #[arg(long)]
        parent_folder: bool,
    },
    /// Download a Steam Workshop item (SteamCMD)
    Download {
        item_id: u64,
        #[arg(long, default_value_t = 4000)]
        app_id: u32,
        #[arg(long)]
        steamcmd: Option<PathBuf>,
        /// Steam user (blank = anonymous)
        #[arg(long)]
        user: Option<String>,
        /// Copy downloaded .gma files to this output folder
        #[arg(long)]
        outdir: Option<PathBuf>,
        /// Unpack downloaded .gma files into the output folder
        #[arg(long)]
        unpack: bool,
        /// Item title override for the output file name
        #[arg(long)]
        title: Option<String>,
        /// Item update unix timestamp override for the output file name
        #[arg(long)]
        time_updated: Option<i64>,
        /// Use original file name instead of item ID
        #[arg(long)]
        no_item_id: bool,
        /// Do not prepend the item title
        #[arg(long)]
        no_title_prefix: bool,
        /// Do not append update date/time
        #[arg(long)]
        no_datetime: bool,
        /// Keep spaces instead of replacing them with underscores
        #[arg(long)]
        keep_spaces: bool,
        /// Use the configured output path option (Documents/Work folder) when --outdir is omitted
        #[arg(long)]
        use_output_option: bool,
        /// Convert downloaded GMod files to expected .gma (ProcessFileAfterDownload)
        #[arg(long)]
        convert_expected: bool,
        /// Disable post-download conversion
        #[arg(long)]
        no_convert_expected: bool,
        /// lzma executable used to decompress .lzma downloads
        #[arg(long)]
        lzma: Option<PathBuf>,
    },
    /// Publish an addon folder to the Workshop (gmpublish for GMod; SteamCMD VDF for VPK games)
    Publish {
        /// Addon folder (not needed with --list)
        folder: Option<PathBuf>,
        #[arg(long, default_value_t = 4000)]
        app_id: u32,
        #[arg(long, default_value_t = 0)]
        workshop_id: u64,
        #[arg(long, default_value = "")]
        title: String,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long, default_value = "")]
        changenote: String,
        #[arg(long, default_value = "")]
        tags: String,
        #[arg(long)]
        preview: Option<PathBuf>,
        /// gmpublish icon file (GMod 512x512 jpg)
        #[arg(long)]
        icon: Option<PathBuf>,
        /// List published items (gmpublish list, GMod)
        #[arg(long)]
        list: bool,
        #[arg(long, default_value_t = 0)]
        visibility: u32,
        #[arg(long)]
        steamcmd: Option<PathBuf>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        gmpublish: Option<PathBuf>,
        #[arg(last = true)]
        extra: Vec<String>,
    },
    /// Check/download/apply Crowbar++ updates (UpdateUserControl/Updater)
    Update {
        /// Only check the latest GitHub release
        #[arg(long)]
        check: bool,
        /// Download the update archive to the download folder
        #[arg(long)]
        download: bool,
        /// Download and extract the update (7z) into the update folder
        #[arg(long)]
        install: bool,
        /// Read releases/latest JSON from a local file instead of GitHub
        #[arg(long)]
        release_json: Option<PathBuf>,
        /// Current version override (default: crate version)
        #[arg(long)]
        current_version: Option<String>,
        /// Download folder override
        #[arg(long)]
        download_dir: Option<PathBuf>,
        /// Update extraction folder override
        #[arg(long)]
        update_dir: Option<PathBuf>,
        /// curl executable
        #[arg(long)]
        curl: Option<PathBuf>,
        /// 7z/7zr executable
        #[arg(long)]
        sevenz: Option<PathBuf>,
        /// Stage the in-place update but do not spawn the update launcher
        #[arg(long)]
        no_relaunch: bool,
    },
    /// Internal update launcher: wait for a PID, apply extracted files and relaunch
    UpdateLauncher {
        /// Process ID to wait for before replacing files
        #[arg(long)]
        wait_pid: u32,
        /// Extracted update folder
        #[arg(long)]
        source: PathBuf,
        /// Installation folder to update
        #[arg(long)]
        target: PathBuf,
        /// Executable to start after applying the update
        #[arg(long)]
        launch_exe: Option<PathBuf>,
        /// Settings file to copy into the updated folder
        #[arg(long)]
        settings_file: Option<PathBuf>,
        /// Do not start the new executable
        #[arg(long)]
        no_launch: bool,
        /// Maximum seconds to wait for wait_pid
        #[arg(long, default_value_t = 120)]
        timeout: u64,
    },
    /// Binary-patch an MDL (or a folder of MDLs) writing *_patched.mdl copies
    Patch {
        /// MDL file, or folder of MDLs (PatchMode File/Folder/Folder and subfolders)
        input: PathBuf,
        /// Internal MDL name
        #[arg(long)]
        internal_name: Option<String>,
        /// Illumination position X Y Z
        #[arg(long, num_args = 3, allow_hyphen_values = true, value_names = ["X", "Y", "Z"])]
        illum: Option<Vec<f32>>,
        /// ANI file name
        #[arg(long)]
        ani: Option<String>,
        /// First CD material path
        #[arg(long)]
        cdmaterial: Option<String>,
        /// First bodygroup name
        #[arg(long)]
        bodygroup: Option<String>,
        /// Set the ambient boost flag
        #[arg(long)]
        ambient_boost: bool,
        /// Set the opaque flag
        #[arg(long)]
        opaque: bool,
        /// Set the mostly opaque flag
        #[arg(long)]
        mostly_opaque: bool,
        /// Hitbox index in the first hitbox set
        #[arg(long, default_value_t = 0)]
        hitbox_index: usize,
        /// Hitbox group (enables hitbox patch with --hitbox-min/--hitbox-max)
        #[arg(long)]
        hitbox_group: Option<i32>,
        /// Hitbox min X Y Z
        #[arg(long, num_args = 3, allow_hyphen_values = true, value_names = ["X", "Y", "Z"])]
        hitbox_min: Option<Vec<f32>>,
        /// Hitbox max X Y Z
        #[arg(long, num_args = 3, allow_hyphen_values = true, value_names = ["X", "Y", "Z"])]
        hitbox_max: Option<Vec<f32>>,
        /// Folder mode: also patch subfolders recursively
        #[arg(short, long)]
        recursive: bool,
    },
    /// Resolve what Crowbar++ would do with an opened/dropped file (MainForm drop options)
    Open {
        input: PathBuf,
        /// Resolve as a drag-and-drop instead of an auto-open command-line argument
        #[arg(long)]
        drop: bool,
        /// Currently selected tab (for drag-and-drop overrides, e.g. unpack/publish/decompile)
        #[arg(long)]
        current_tab: Option<String>,
    },
    /// Temporarily add/restore a `Game` entry in gameinfo.txt SearchPaths (GameInfoTxtFile)
    GameInfo {
        /// gameinfo.txt path
        gameinfo: PathBuf,
        /// Insert this game path as the first SearchPaths Games entry
        #[arg(long)]
        set: Option<String>,
        /// Restore gameinfo.txt from its backup and remove the backup
        #[arg(long)]
        restore: bool,
        /// New game path name used for the backup file (default: crowbar)
        #[arg(long, default_value = "crowbar")]
        new_game: String,
    },
    /// Run the mapping tool with -nop4 -game "<game dir>" (MappingTool)
    Map {
        /// Game directory (or gameinfo.txt inside it)
        game: PathBuf,
        /// Mapping tool executable (default: selected game setup's mapping tool)
        #[arg(long)]
        tool: Option<PathBuf>,
        /// Extra arguments forwarded to the mapping tool
        #[arg(last = true)]
        extra: Vec<String>,
    },
    /// Run the game's executable with -game "<dir>" <GameAppOptions> (GameApp)
    GameApp {
        /// Game directory or gameinfo.txt (default: selected setup)
        #[arg(long)]
        game: Option<PathBuf>,
        /// Game executable (default: selected setup's GameApp path)
        #[arg(long)]
        exe: Option<PathBuf>,
        /// Game options string (default: selected setup's GameApp options)
        #[arg(long, allow_hyphen_values = true)]
        args: Option<String>,
        /// Steam App ID for SteamAppId/SteamGameId (default: selected setup)
        #[arg(long)]
        app_id: Option<String>,
        /// Extra arguments appended after the options string
        #[arg(last = true)]
        extra: Vec<String>,
    },
    /// Show/apply Windows file associations for .vpk/.gma/.fpx/.mdl/.qc (OptionsUserControl)
    FileAssociations {
        /// Executable path written to the association (default: current exe)
        #[arg(long)]
        exe: Option<PathBuf>,
        /// Execute the registry operations (Windows reg.exe)
        #[arg(long)]
        apply: bool,
        /// reg executable override (for tests/doubles)
        #[arg(long)]
        reg: Option<PathBuf>,
    },
    /// Delete a published Workshop item (requires --confirm; Steamworks UGC DeleteItem)
    DeleteItem {
        item_id: u64,
        /// Explicit confirmation (DeleteItemForm)
        #[arg(long)]
        confirm: bool,
    },
    /// Launch the graphical interface (default with no subcommand)
    Gui,
}

fn decompile_one(
    input: &PathBuf,
    output: &PathBuf,
    settings: &crowbar_rs::settings::Settings,
) -> Result<()> {
    let r = decompile::decompile_model_with_settings(input, output, settings)?;
    println!(
        "decompiled {} -> {} ({} triangles, {} vertices, {} physics faces)",
        input.display(),
        r.qc_path.display(),
        r.triangle_count,
        r.vertex_count,
        r.physics_faces
    );
    Ok(())
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        None | Some(Command::Gui) => {
            #[cfg(feature = "gui")]
            {
                crowbar_rs::gui::detach_terminal_if_needed();
                crowbar_rs::gui::launch();
                Ok(())
            }
            #[cfg(not(feature = "gui"))]
            {
                println!(
                    "CrowbarRS: GUI not built in this binary.\n\
                     Rebuild with --features gui, or use a subcommand (see --help)."
                );
                Ok(())
            }
        }
        Some(Command::Decompile {
            input,
            output,
            output_option,
            output_subfolder,
            work_path,
            recursive,
            no_qc,
            no_reference_smd,
            no_lod_smd,
            no_physics_smd,
            no_vta,
            no_bone_anim_smd,
            no_texture_bmp,
            log_file,
            keep_material_path,
            all_skinfamilies,
            no_definebone_lines,
            debug_info,
            no_vrd,
            declare_sequence_qci,
            group_qci,
            folder_per_model,
            no_prefix_model_name,
            non_valve_uv,
            stricter_format,
            no_stricter_format,
            bone_anim_subfolder,
            no_bone_anim_subfolder,
            mixed_case,
            seqkv_sequence,
            override_version,
        }) => {
            let mut settings = crowbar_rs::settings::load_settings();
            if let Some(v) = override_version {
                settings.decompile_override_version = v;
            }
            if stricter_format {
                settings.stricter_format = true;
            }
            if no_stricter_format {
                settings.stricter_format = false;
            }
            if bone_anim_subfolder {
                settings.bone_anim_subfolder = true;
            }
            if no_bone_anim_subfolder {
                settings.bone_anim_subfolder = false;
            }
            if mixed_case {
                settings.mixed_case = true;
            }
            if seqkv_sequence {
                settings.seqkv_as_sequence = true;
            }
            if let Some(o) = output_option {
                settings.decompile_output_option = o;
            }
            if let Some(sub) = output_subfolder {
                settings.decompile_output_subfolder_name = sub;
            }
            if let Some(w) = work_path {
                settings.decompile_output_work_path = w;
            }
            let output = crowbar_rs::settings::resolve_decompile_output(
                &input,
                output.as_deref(),
                &settings,
            );
            if no_vrd {
                settings.procedural_bones_vrd = false;
            }
            if declare_sequence_qci {
                settings.declare_sequence_qci = true;
            }
            if group_qci {
                settings.group_into_qci = true;
            }
            if folder_per_model {
                settings.folder_for_each_model = true;
            }
            if no_prefix_model_name {
                settings.prefix_file_names_with_model_name = false;
            }
            if non_valve_uv {
                settings.use_non_valve_uv_conversion = true;
            }
            if keep_material_path {
                settings.remove_path_from_smd_materials = false;
            }
            if all_skinfamilies {
                settings.qc_only_changed_materials = false;
            }
            if no_definebone_lines {
                settings.qc_include_define_bone_lines = false;
            }
            if debug_info {
                settings.debug_info_files = true;
            }
            if no_qc {
                settings.out_qc = false;
            }
            if no_reference_smd {
                settings.out_reference_smd = false;
            }
            if no_lod_smd {
                settings.out_lod_smd = false;
            }
            if no_physics_smd {
                settings.out_physics_smd = false;
            }
            if no_vta {
                settings.out_vta = false;
            }
            if no_bone_anim_smd {
                settings.out_bone_anim_smd = false;
            }
            if no_texture_bmp {
                settings.out_texture_bmp = false;
            }
            if log_file {
                settings.out_log = true;
            }
            if input.is_dir() {
                let mut count = 0usize;
                let mut stack = vec![input.clone()];
                while let Some(dir) = stack.pop() {
                    for e in std::fs::read_dir(&dir)? {
                        let p = e?.path();
                        if p.is_dir() && recursive {
                            stack.push(p);
                        } else if p.extension().map(|s| s == "mdl").unwrap_or(false) {
                            decompile_one(&p, &output, &settings)?;
                            count += 1;
                        }
                    }
                }
                println!("decompiled {} model(s)", count);
            } else {
                decompile_one(&input, &output, &settings)?;
            }
            Ok(())
        }
        Some(Command::Compile {
            qc,
            game,
            outdir,
            studiomdl,
            options,
            nop4,
            no_nop4,
            verbose,
            no_verbose,
            log_file,
            define_bones,
            define_bones_create,
            define_bones_overwrite,
            define_bones_modify_qc,
            qci_file,
            auto_lod,
            auto_lod_levels,
            auto_lod_distances,
            output_option,
            output_subfolder,
            work_path,
            recursive,
            extra,
        }) => {
            let mut s = crowbar_rs::settings::load_settings();
            if let Some(o) = output_option {
                s.compile_output_option = o;
            }
            if let Some(sub) = output_subfolder {
                s.compile_output_subfolder_name = sub;
            }
            if let Some(w) = work_path {
                s.compile_output_work_path = w;
            }
            let compile_dir = qc.is_dir();
            let recursive = recursive || s.compile_recursive;
            let opts = tools::CompileOptions {
                options_text: if options.is_empty() {
                    s.compile_options_text.clone()
                } else {
                    options
                },
                nop4: if no_nop4 {
                    false
                } else {
                    nop4 || s.compile_nop4
                },
                verbose: if no_verbose {
                    false
                } else {
                    verbose || s.compile_verbose
                },
                log_file: log_file || s.compile_log,
                define_bones: define_bones || s.compile_define_bones,
                define_bones_create_file: define_bones_create
                    || s.compile_define_bones_create_file
                    || (define_bones || s.compile_define_bones),
                define_bones_overwrite_qci: define_bones_overwrite
                    || s.compile_define_bones_overwrite_qci,
                define_bones_modify_qc: define_bones_modify_qc
                    || s.compile_define_bones_modify_qc,
                qci_file_name: qci_file.unwrap_or_else(|| s.compile_qci_file_name.clone()),
                auto_lod: auto_lod || s.compile_auto_lod,
                auto_lod_levels: auto_lod_levels
                    .unwrap_or_else(|| s.compile_auto_lod_levels.parse().unwrap_or(2))
                    .clamp(1, 3),
                auto_lod_distances: match auto_lod_distances {
                    Some(text) => crowbar_rs::autolod::parse_lod_distances(&text)?,
                    None => crowbar_rs::autolod::parse_lod_distances(
                        &s.compile_auto_lod_distances,
                    )
                    .unwrap_or_else(|_| crowbar_rs::autolod::default_lod_distances()),
                },
            };
            if compile_dir {
                let results = tools::compile_folder_with_options(
                    &qc,
                    recursive,
                    game.as_deref(),
                    outdir.as_deref(),
                    studiomdl.as_deref(),
                    &extra,
                    &opts,
                    &s,
                )?;
                println!(
                    "compiled {} QC file(s) from {} ({})",
                    results.len(),
                    qc.display(),
                    if recursive {
                        "folder and subfolders"
                    } else {
                        "folder"
                    }
                );
                for (q, out) in results {
                    if let Some(qci) = out.qci_path {
                        println!("wrote definebones QCI: {}", qci.display());
                    }
                    if let Some(l) = out.log_path {
                        println!("wrote compile log: {}", l.display());
                    }
                    for lod in &out.auto_lod_files {
                        println!("generated auto-LOD: {}", lod.display());
                    }
                    let _ = q;
                }
            } else {
                let resolved_out = crowbar_rs::settings::resolve_compile_output(
                    &qc,
                    outdir.as_deref(),
                    game.as_deref(),
                    &s,
                );
                let out = tools::compile_qc_with_options(
                    &qc,
                    game.as_deref(),
                    Some(resolved_out.as_path()),
                    studiomdl.as_deref(),
                    &extra,
                    &opts,
                )?;
                if let Some(q) = out.qci_path {
                    println!("wrote definebones QCI: {}", q.display());
                }
                if let Some(l) = out.log_path {
                    println!("wrote compile log: {}", l.display());
                }
                for lod in &out.auto_lod_files {
                    println!("generated auto-LOD: {}", lod.display());
                }
            }
            Ok(())
        }
        Some(Command::Preview {
            input,
            output,
            width,
            height,
            yaw,
            pitch,
            zoom,
            anim,
            frame,
            gmod_walk,
            game,
            activity,
            disable_jigglebones,
            bodygroups,
            lod,
            gif,
            textures,
        }) => {
            if let Some(root) = &textures {
                std::env::set_var("CROWBARRS_TEXTURES", root);
            }
            let bg: Option<Vec<usize>> = match &bodygroups {
                Some(s) => {
                    let mut v = Vec::new();
                    for part in s.split(',') {
                        let part = part.trim();
                        if part.is_empty() {
                            continue;
                        }
                        v.push(part.parse::<usize>().map_err(|_| {
                            anyhow::anyhow!(
                                "invalid --bodygroups entry '{}' (expected comma-separated integers)",
                                part
                            )
                        })?);
                    }
                    Some(v)
                }
                None => None,
            };
            let mut mesh = viewer::load_preview_mesh_with_options(&input, bg.as_deref(), lod)?;
            let mut gmod_anim: Option<crowbar_rs::playermodel::GmodAnim> = None;
            let mut plain_clip: Option<viewer::AnimClip> = None;
            let mut plain_jiggle_bones = 0usize;
            if gmod_walk {
                let ext = input
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if ext != "mdl" {
                    anyhow::bail!("--gmod-walk requires an .mdl playermodel input");
                }
                let ga = crowbar_rs::playermodel::load_gmod_anim(
                    &input,
                    game.as_deref(),
                    &activity,
                    Some(&mesh),
                    !disable_jigglebones,
                )?;
                gmod_anim = Some(ga);
            } else if let Some(anim_path) = &anim {
                let mut clip = viewer::load_animation_smd(anim_path)?;
                if !disable_jigglebones {
                    let ext = input
                        .extension()
                        .map(|e| e.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    if ext == "mdl" {
                        if let Ok(data) = std::fs::read(&input) {
                            if let Ok(mdl) = crowbar_rs::mdl::Mdl::parse(&data) {
                                plain_jiggle_bones = crowbar_rs::jiggle::simulate_jigglebones(
                                    Some(&mesh),
                                    &mdl.bones,
                                    &mut clip.frames,
                                    clip.fps,
                                );
                            }
                        }
                    }
                }
                plain_clip = Some(clip);
            } else if gif.is_some() {
                anyhow::bail!("--gif requires --gmod-walk or --anim");
            }
            let clip_ref: Option<&viewer::AnimClip> = if let Some(g) = gmod_anim.as_ref() {
                Some(&g.clip)
            } else {
                plain_clip.as_ref()
            };
            let tris = if let Some(clip) = clip_ref {
                if frame >= clip.frames.len() {
                    anyhow::bail!(
                        "animation frame {} is out of range ({} frame(s))",
                        frame,
                        clip.frames.len()
                    );
                }
                if let Some((c, r)) = viewer::clip_bounds(&mesh, clip) {
                    mesh.center = c;
                    mesh.radius = r;
                }
                viewer::skin_frame(&mesh, clip, frame)
            } else {
                mesh.tris.clone()
            };
            let w = width.clamp(16, 8192);
            let h = height.clamp(16, 8192);
            let opts = render::RenderOptions {
                width: w,
                height: h,
                yaw,
                pitch,
                zoom,
            };
            let image = render::render_mesh(&mesh, &tris, opts);
            let out_path = output.unwrap_or_else(|| {
                let stem = input
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "model".to_string());
                PathBuf::from(format!("{}_preview.png", stem))
            });
            render::save_png(&out_path, w, h, &image)?;
            let mats: std::collections::BTreeSet<&str> = mesh
                .materials
                .iter()
                .map(|s| s.as_str())
                .filter(|s| !s.is_empty())
                .collect();
            println!("preview: {}", input.display());
            if let Some(g) = &gmod_anim {
                println!(
                    "  gmod animation: {} / sequence '{}' / '{}' ({:.0} fps, {} frames) from {}",
                    g.activity,
                    g.sequence,
                    g.animation,
                    g.fps,
                    g.clip.frames.len(),
                    g.source
                );
                println!(
                    "  retargeted bones: {}/{} matched by name",
                    g.matched_bones, g.target_bones
                );
                if disable_jigglebones {
                    println!("  jigglebones: disabled");
                } else {
                    println!("  jigglebones: {} simulated", g.jiggle_bones);
                }
            } else if plain_clip.is_some() && (disable_jigglebones || plain_jiggle_bones > 0) {
                if disable_jigglebones {
                    println!("  jigglebones: disabled");
                } else {
                    println!("  jigglebones: {} simulated", plain_jiggle_bones);
                }
            }
            if lod > 0 {
                println!("  LOD: {}", lod);
            }
            println!(
                "  {} triangles, {} bones, {} material(s), {} texture(s) loaded",
                tris.len(),
                mesh.parents.len(),
                mats.len(),
                mesh.textures.len()
            );
            if mesh.textures.is_empty() && !mats.is_empty() {
                println!(
                    "  note: no VTF/VMT textures found; rendered with flat material colours (use --textures <root>)"
                );
            }
            println!("  image: {} ({}x{})", out_path.display(), w, h);
            if let Some(gif_path) = gif {
                let clip = clip_ref.ok_or_else(|| {
                    anyhow::anyhow!("--gif requires --gmod-walk or --anim")
                })?;
                let mut frames: Vec<Vec<u8>> = Vec::with_capacity(clip.frames.len());
                for fi in 0..clip.frames.len() {
                    let ftris = viewer::skin_frame(&mesh, clip, fi);
                    frames.push(render::render_mesh(&mesh, &ftris, opts));
                }
                let fps = if clip.fps > 0.0 { clip.fps } else { 30.0 };
                let delay_cs = ((100.0 / fps).round() as u16).max(1);
                crowbar_rs::gif::save_gif(&gif_path, w, h, &frames, delay_cs)?;
                println!(
                    "  gif: {} ({} frames, {:.0} fps, loop)",
                    gif_path.display(),
                    frames.len(),
                    fps
                );
            }
            Ok(())
        }
        Some(Command::Info {
            input,
            override_version,
        }) => {
            print!(
                "{}",
                match override_version {
                    Some(v) => decompile::model_info_with_override(&input, Some(v))?,
                    None => decompile::model_info(&input)?,
                }
            );
            Ok(())
        }
        Some(Command::Unpack {
            input,
            output,
            output_option,
            output_subfolder,
            work_path,
            folder_per_package,
            keep_full_path,
            strip_prefix,
            log_file,
            recursive,
            models_tree,
        }) => {
            if models_tree {
                let t = packages::create_models_folder_tree(&input)?;
                println!(
                    "models folder tree in {}: {} package(s) scanned ({} failed), {} models/ entries, {} folder(s) created",
                    input.display(),
                    t.packages_scanned,
                    t.packages_failed,
                    t.model_entries,
                    t.dirs_created
                );
                return Ok(());
            }
            let mut settings = crowbar_rs::settings::load_settings();
            if let Some(o) = output_option {
                settings.unpack_output_option = o;
            }
            if let Some(s) = output_subfolder {
                settings.unpack_output_subfolder_name = s;
            }
            if let Some(w) = work_path {
                settings.unpack_output_work_path = w;
            }
            let resolved = crowbar_rs::settings::resolve_unpack_output(
                &input,
                output.as_deref(),
                &settings,
            );
            let output = resolved;
            let opts = packages::UnpackOptions {
                folder_per_package,
                keep_full_path,
                selected_relative_path: strip_prefix,
                log_file,
                append_log: false,
            };
            if input.is_dir() {
                let (pkgs, files) =
                    packages::unpack_folder(&input, &output, recursive, &opts)?;
                println!(
                    "unpacked {} file(s) from {} package(s) in {} ({})",
                    files,
                    pkgs,
                    input.display(),
                    if recursive {
                        "folder and subfolders"
                    } else {
                        "folder"
                    }
                );
            } else {
                let n = packages::unpack_package_with(&input, &output, &opts)?;
                println!("unpacked {} file(s) from {}", n, input.display());
            }
            Ok(())
        }
        Some(Command::Pack {
            input,
            output,
            format,
            multi_file,
            chunk_size,
            gma_title,
            gma_tags,
            options,
            ignore_whitelist_warnings,
            log_file,
            parent_folder,
        }) => {
            let s = crowbar_rs::settings::load_settings();
            // Crowbar++ persists these Pack options in AppSettings and
            // uses them as defaults for the Pack form.
            let explicit_multi_file = multi_file;
            let multi_file = multi_file || s.pack_multi_vpk;
            let gma_title = gma_title.or_else(|| {
                if s.pack_gma_title.trim().is_empty() {
                    None
                } else {
                    Some(s.pack_gma_title.clone())
                }
            });
            let gma_tags = if gma_tags.trim().is_empty() {
                s.pack_gma_tags.clone()
            } else {
                gma_tags
            };
            if parent_folder {
                let popts = tools::PackOptions {
                    options_text: if options.is_empty() {
                        s.pack_options_text.clone()
                    } else {
                        options
                    },
                    ignore_whitelist_warnings: ignore_whitelist_warnings
                        || s.pack_ignore_whitelist_warnings,
                    log_file: log_file || s.pack_log,
                    vpk_chunk_size: chunk_size,
                };
                let multi = multi_file || format.as_deref() == Some("vpk");
                let produced =
                    tools::pack_parent_folder_with_options(&input, &output, multi, &popts)?;
                println!(
                    "packed {} child folder(s) into {}",
                    produced.len(),
                    output.display()
                );
                return Ok(());
            }
            let fmt = format.or_else(|| {
                output
                    .extension()
                    .map(|s| s.to_string_lossy().to_lowercase())
            });
            let mut out_path = match fmt.as_deref() {
                Some(f) => {
                    let mut p = output.clone();
                    p.set_extension(f);
                    p
                }
                None => output.clone(),
            };
            let out_is_vpk = fmt.as_deref() == Some("vpk")
                || out_path
                    .extension()
                    .map(|e| e.eq_ignore_ascii_case("vpk"))
                    .unwrap_or(false);
            if multi_file && (explicit_multi_file || out_is_vpk) {
                if out_path
                    .extension()
                    .map(|e| !e.eq_ignore_ascii_case("vpk"))
                    .unwrap_or(true)
                {
                    out_path.set_extension("vpk");
                }
                let popts = tools::PackOptions {
                    options_text: if options.is_empty() {
                        s.pack_options_text.clone()
                    } else {
                        options
                    },
                    ignore_whitelist_warnings: ignore_whitelist_warnings
                        || s.pack_ignore_whitelist_warnings,
                    log_file: log_file || s.pack_log,
                    vpk_chunk_size: chunk_size,
                };
                let n = tools::pack_package_with_options(&input, &out_path, true, &popts)?;
                let dir_path = packages::normalize_dir_vpk_path(&out_path);
                println!("packed {} file(s) -> {} (+ sibling archives)", n, dir_path.display());
                return Ok(());
            }
            // Crowbar++ Pack GMA (gmad) regenerates addon.json from the
            // title/tags fields before packing.
            let is_gma = matches!(out_path.extension().and_then(|e| e.to_str()), None | Some("gma"))
                || fmt.as_deref() == Some("gma");
            if is_gma && (gma_title.is_some() || !gma_tags.trim().is_empty()) {
                let title = gma_title
                    .filter(|t| !t.trim().is_empty())
                    .unwrap_or_else(|| {
                        input
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "addon".to_string())
                    });
                let tags: Vec<String> = gma_tags
                    .split(',')
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .collect();
                let p = tools::create_addon_json(&input, &title, &tags)?;
                println!("wrote addon.json: {}", p.display());
            }
            let popts = tools::PackOptions {
                options_text: if options.is_empty() {
                    s.pack_options_text.clone()
                } else {
                    options
                },
                ignore_whitelist_warnings: ignore_whitelist_warnings
                    || s.pack_ignore_whitelist_warnings,
                log_file: log_file || s.pack_log,
                vpk_chunk_size: 0,
            };
            let n = tools::pack_package_with_options(&input, &out_path, false, &popts)?;
            println!("packed {} file(s) -> {}", n, out_path.display());
            Ok(())
        }
        Some(Command::Download {
            item_id,
            app_id,
            steamcmd,
            user,
            outdir,
            unpack,
            title,
            time_updated,
            no_item_id,
            no_title_prefix,
            no_datetime,
            keep_spaces,
            use_output_option,
            convert_expected,
            no_convert_expected,
            lzma,
        }) => {
            let s = crowbar_rs::settings::load_settings();
            let outdir_resolved = if outdir.is_none() && use_output_option {
                Some(crowbar_rs::settings::resolve_download_output(&s))
            } else {
                outdir.clone()
            };
            let naming = tools::DownloadNameOptions {
                use_item_id: s.download_use_item_id && !no_item_id,
                prepend_title: s.download_prepend_title && !no_title_prefix,
                append_datetime: s.download_append_datetime && !no_datetime,
                replace_spaces: s.download_replace_spaces && !keep_spaces,
            };
            let post = tools::DownloadPostOptions {
                convert_expected: if no_convert_expected {
                    false
                } else {
                    convert_expected || s.download_convert_expected
                },
                lzma_exe: lzma,
            };
            let out = tools::download_workshop_full_with_post_options(
                app_id,
                item_id,
                user.as_deref(),
                steamcmd.as_deref(),
                outdir_resolved.as_deref(),
                unpack,
                &naming,
                title.as_deref(),
                time_updated,
                &post,
            )?;
            println!(
                "downloaded Workshop item {} (app {}): {} .gma file(s), content dir {}",
                item_id,
                app_id,
                out.gma_files.len(),
                out.item_dir
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "not found".to_string())
            );
            Ok(())
        }
        Some(Command::Publish {
            folder,
            app_id,
            workshop_id,
            title,
            description,
            changenote,
            tags,
            preview,
            icon,
            list,
            visibility,
            steamcmd,
            user,
            gmpublish,
            extra,
        }) => {
            let _ = extra;
            let tag_list: Vec<String> = tags
                .split(',')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect();
            if list {
                if app_id != 4000 {
                    anyhow::bail!("--list is only available for GMod via gmpublish list");
                }
                let out = tools::list_workshop_gmpublish(gmpublish.as_deref())?;
                print!("{}", out);
            } else if app_id != 4000 {
                let folder = folder
                    .ok_or_else(|| anyhow::anyhow!("<FOLDER> is required for publish"))?;
                let msg = tools::publish_workshop_steamcmd(
                    app_id,
                    workshop_id,
                    &folder,
                    preview.as_deref(),
                    visibility,
                    &title,
                    &description,
                    &changenote,
                    &tag_list,
                    steamcmd.as_deref(),
                    user.as_deref(),
                )?;
                println!("{}", msg);
            } else {
                let folder = folder
                    .ok_or_else(|| anyhow::anyhow!("<FOLDER> is required for publish"))?;
                let icon_path = icon.as_deref().or(preview.as_deref());
                let title_opt = if title.trim().is_empty() {
                    None
                } else {
                    Some(title.as_str())
                };
                let msg = tools::publish_workshop_gmpublish(
                    &folder,
                    workshop_id,
                    title_opt,
                    &tag_list,
                    icon_path,
                    &changenote,
                    gmpublish.as_deref(),
                )?;
                println!("{}", msg);
            }
            Ok(())
        }
        Some(Command::Update {
            check,
            download,
            install,
            release_json,
            current_version,
            download_dir,
            update_dir,
            curl,
            sevenz,
            no_relaunch,
        }) => {
            let s = crowbar_rs::settings::load_settings();
            let current = current_version
                .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
            let json = match release_json {
                Some(p) => std::fs::read_to_string(&p)?,
                None => crowbar_rs::updater::fetch_latest_release_json(
                    crowbar_rs::updater::DEFAULT_RELEASE_URL,
                    crowbar_rs::updater::USER_AGENT,
                    curl.as_deref(),
                )?,
            };
            let status = crowbar_rs::updater::check_release_status(
                &current,
                &json,
                download || install,
                install,
            );
            println!("{}", status.status_message);
            if let Some(rel) = &status.release {
                if !rel.body.trim().is_empty() {
                    println!("Crowbar++ {}", rel.version);
                    println!("{}", rel.body.trim());
                }
            }
            let do_download = download || install;
            if check || !do_download {
                return Ok(());
            }
            if !status.update_available {
                anyhow::bail!("no update available");
            }
            let Some(asset) = status.release.as_ref().and_then(|r| r.asset.clone()) else {
                anyhow::bail!("release has no Crowbar_*.7z asset");
            };
            let dl_dir = download_dir.unwrap_or_else(|| {
                if s.update_download_path.trim().is_empty() {
                    PathBuf::from(&s.update_download_path)
                } else {
                    PathBuf::from(&s.update_download_path)
                }
            });
            let archive =
                crowbar_rs::updater::download_release_asset(&asset, &dl_dir, curl.as_deref())?;
            println!("downloaded update archive: {}", archive.display());
            if install {
                let to_new_path = update_dir.is_some()
                    || (s.update_to_new_path && !s.update_download_path_new.trim().is_empty());
                if to_new_path {
                    let target = update_dir.unwrap_or_else(|| {
                        PathBuf::from(&s.update_download_path_new)
                    });
                    let out = crowbar_rs::updater::extract_update_archive(
                        &archive,
                        &target,
                        sevenz.as_deref(),
                    )?;
                    println!("extracted update into {}", target.display());
                    if !out.trim().is_empty() {
                        println!("{}", out.trim());
                    }
                    if s.update_copy_settings {
                        if let Some(p) =
                            crowbar_rs::updater::copy_settings_to_update_dir(&target)?
                        {
                            println!("copied settings to {}", p.display());
                        }
                    }
                } else {
                    let cur_exe = std::env::current_exe()?;
                    let install_dir = cur_exe
                        .parent()
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(|| dl_dir.clone());
                    let stem = archive
                        .file_stem()
                        .map(|x| x.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "update".to_string());
                    let staging = crowbar_rs::updater::tested_path_dir(
                        &dl_dir.join(format!("{}_extracted", stem)),
                    );
                    let out = crowbar_rs::updater::extract_update_archive(
                        &archive,
                        &staging,
                        sevenz.as_deref(),
                    )?;
                    println!("extracted update into staging folder {}", staging.display());
                    if !out.trim().is_empty() {
                        println!("{}", out.trim());
                    }
                    let exe_name = cur_exe
                        .file_name()
                        .map(|x| x.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "CrowbarRS".to_string());
                    let launch_exe = if staging.join(&exe_name).is_file() {
                        Some(install_dir.join(&exe_name))
                    } else {
                        None
                    };
                    let settings_file = if s.update_copy_settings {
                        let p = crowbar_rs::settings::settings_path();
                        if p.is_file() { Some(p) } else { None }
                    } else {
                        None
                    };
                    if no_relaunch {
                        println!(
                            "update staged in {}; launcher not started (--no-relaunch); install dir {}",
                            staging.display(),
                            install_dir.display()
                        );
                    } else {
                        let pid = crowbar_rs::updater::spawn_update_launcher(
                            &staging,
                            &install_dir,
                            launch_exe.as_deref(),
                            settings_file.as_deref(),
                        )?;
                        println!(
                            "started update launcher (pid {}); waiting for this process (pid {}) before replacing {} and relaunching",
                            pid,
                            std::process::id(),
                            install_dir.display()
                        );
                    }
                }
            }
            Ok(())
        }
        Some(Command::Patch {
            input,
            internal_name,
            illum,
            ani,
            cdmaterial,
            bodygroup,
            ambient_boost,
            opaque,
            mostly_opaque,
            hitbox_index,
            hitbox_group,
            hitbox_min,
            hitbox_max,
            recursive,
        }) => {
            let to3 = |v: Vec<f32>| [v[0], v[1], v[2]];
            let hitbox = match (hitbox_group, hitbox_min, hitbox_max) {
                (Some(g), Some(mn), Some(mx)) => Some((hitbox_index, g, to3(mn), to3(mx))),
                (None, None, None) => None,
                _ => anyhow::bail!("--hitbox-group, --hitbox-min and --hitbox-max must be given together"),
            };
            let opts = crowbar_rs::patch::PatchOptions {
                internal_name,
                illum: illum.map(to3),
                ani_name: ani,
                cdmaterial,
                bodygroup_name: bodygroup,
                ambient_boost,
                opaque,
                mostly_opaque,
                hitbox,
            };
            let results = crowbar_rs::patch::patch_input(&input, recursive, &opts)?;
            for (src, dst, log) in &results {
                println!("patched {} -> {} ({} change(s))", src.display(), dst.display(), log.len());
                for l in log {
                    println!("  {}", l);
                }
            }
            println!("patched {} model(s)", results.len());
            Ok(())
        }
        Some(Command::Open {
            input,
            drop,
            current_tab,
        }) => {
            let s = crowbar_rs::settings::load_settings();
            let r = crowbar_rs::options::resolve_drop_path(
                &input,
                !drop,
                current_tab.as_deref(),
                &s,
            );
            println!("action: {}", r.action);
            println!("tab: {}", r.tab);
            for (k, v) in &r.values {
                println!("{}: {}", k, v);
            }
            Ok(())
        }
        Some(Command::UpdateLauncher {
            wait_pid,
            source,
            target,
            launch_exe,
            settings_file,
            no_launch,
            timeout,
        }) => {
            let gone = crowbar_rs::updater::wait_for_pid_exit(
                wait_pid,
                std::time::Duration::from_secs(timeout),
            );
            if !gone {
                anyhow::bail!(
                    "timed out after {}s waiting for process {} to exit",
                    timeout,
                    wait_pid
                );
            }
            let n = crowbar_rs::updater::apply_extracted_update(&source, &target)?;
            println!("applied {} updated file(s) to {}", n, target.display());
            if let Some(sf) = &settings_file {
                if sf.is_file() {
                    let dst = target.join("settings.txt");
                    std::fs::copy(sf, &dst)?;
                    println!("copied settings to {}", dst.display());
                }
            }
            if !no_launch {
                if let Some(exe) = &launch_exe {
                    let child = std::process::Command::new(exe)
                        .current_dir(&target)
                        .spawn()
                        .map_err(|e| {
                            anyhow::anyhow!("could not relaunch {}: {}", exe.display(), e)
                        })?;
                    println!(
                        "relaunched {} (pid {})",
                        exe.display(),
                        child.id()
                    );
                }
            }
            Ok(())
        }
        Some(Command::GameInfo {
            gameinfo,
            set,
            restore,
            new_game,
        }) => {
            if set.is_none() && !restore {
                anyhow::bail!("nothing to do (use --set <GAME> or --restore)");
            }
            if let Some(path) = set {
                let modified =
                    crowbar_rs::gameinfo::write_new_game_path(&gameinfo, &path)?;
                println!(
                    "{}",
                    if modified {
                        format!(
                            "updated {} (Game {} inserted; backup {})",
                            gameinfo.display(),
                            path,
                            crowbar_rs::gameinfo::backup_path(&gameinfo, &path).display()
                        )
                    } else {
                        format!(
                            "{} unchanged (already has Game {} or no SearchPaths)",
                            gameinfo.display(),
                            path
                        )
                    }
                );
            }
            if restore {
                let restored =
                    crowbar_rs::gameinfo::restore_game_info_file(&gameinfo, &new_game)?;
                println!(
                    "{}",
                    if restored {
                        format!("restored {} from backup", gameinfo.display())
                    } else {
                        format!("no backup for {}", gameinfo.display())
                    }
                );
            }
            Ok(())
        }
        Some(Command::Map {
            game,
            tool,
            extra,
        }) => {
            let s = crowbar_rs::settings::load_settings();
            let tool_path = match tool {
                Some(p) => p,
                None => {
                    let p = PathBuf::from(&s.selected().mapping_tool);
                    if p.as_os_str().is_empty() {
                        anyhow::bail!(
                            "no mapping tool given and the selected game setup has none configured"
                        );
                    }
                    p
                }
            };
            tools::run_mapping_tool(&game, &tool_path, &extra)?;
            println!(
                "mapping tool {} finished for {}",
                tool_path.display(),
                game.display()
            );
            Ok(())
        }
        Some(Command::GameApp {
            game,
            exe,
            args,
            app_id,
            extra,
        }) => {
            let s = crowbar_rs::settings::load_settings();
            let sel = s.selected();
            let game_path = game.unwrap_or_else(|| PathBuf::from(&sel.game_dir));
            let game_app_path = match exe {
                Some(p) => p,
                None => PathBuf::from(&sel.game_app_path),
            };
            let options = args.unwrap_or_else(|| sel.game_app_options.clone());
            let app = app_id.unwrap_or_else(|| sel.app_id.clone());
            crowbar_rs::gameapp::run_game_app(
                &game_path,
                &game_app_path,
                &options,
                &app,
                &extra,
            )?;
            println!(
                "game app {} finished for {}",
                game_app_path.display(),
                game_path.display()
            );
            Ok(())
        }
        Some(Command::FileAssociations { exe, apply, reg }) => {
            let s = crowbar_rs::settings::load_settings();
            let exe_path = match exe {
                Some(p) => p,
                None => std::env::current_exe()?,
            };
            let exe_s = exe_path.to_string_lossy().into_owned();
            if apply {
                let ops = crowbar_rs::shell::apply_file_associations(
                    &s,
                    &exe_s,
                    reg.as_deref(),
                )?;
                for op in &ops {
                    println!("{}", op.display_line());
                }
                println!("applied {} registry operation(s)", ops.len());
            } else {
                let ops = crowbar_rs::shell::plan_file_associations(
                    &s,
                    &exe_s,
                    reg.as_deref(),
                );
                for op in &ops {
                    println!("{}", op.display_line());
                }
                println!("{} registry operation(s) planned", ops.len());
            }
            Ok(())
        }
        Some(Command::DeleteItem { item_id, confirm }) => {
            let msg = tools::delete_workshop_item(item_id, confirm)?;
            println!("{}", msg);
            Ok(())
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("CrowbarRS: {:#}", e);
        std::process::exit(1);
    }
}
