use anyhow::{bail, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn find_tool(env_var: &str, candidates: &[&str]) -> PathBuf {
    if let Ok(v) = std::env::var(env_var) {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    for c in candidates {
        if Path::new(c).exists() {
            return PathBuf::from(c);
        }
    }
    PathBuf::from(candidates.first().copied().unwrap_or("studiomdl"))
}

pub(crate) fn runstatus(cmd: &mut Command, what: &str) -> Result<()> {
    let status = cmd
        .status()
        .map_err(|e| anyhow::anyhow!("could not run {}: {}", what, e))?;
    if !status.success() {
        bail!("{} exited with {}", what, status);
    }
    Ok(())
}

/// Options for Crowbar++ Compile mode: OptionsText forwarded to
/// studiomdl, -nop4/-verbose toggles, compile log and DefineBones QCI
/// extraction from compiler output.
#[derive(Debug, Clone)]
pub struct CompileOptions {
    pub options_text: String,
    pub nop4: bool,
    pub verbose: bool,
    pub log_file: bool,
    pub define_bones: bool,
    pub define_bones_create_file: bool,
    pub define_bones_overwrite_qci: bool,
    pub define_bones_modify_qc: bool,
    pub qci_file_name: String,
    pub auto_lod: bool,
    pub auto_lod_levels: u32,
    pub auto_lod_distances: Vec<f32>,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            options_text: String::new(),
            nop4: false,
            verbose: false,
            log_file: false,
            define_bones: false,
            define_bones_create_file: false,
            define_bones_overwrite_qci: false,
            define_bones_modify_qc: false,
            qci_file_name: "DefineBones".to_string(),
            auto_lod: false,
            auto_lod_levels: 2,
            auto_lod_distances: crate::autolod::default_lod_distances(),
        }
    }
}

/// Split a compiler OptionsText into arguments, honouring double quotes.
pub fn split_options_text(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for c in text.chars() {
        match c {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[derive(Debug, Clone, Default)]
pub struct CompileOutcome {
    pub output: String,
    pub qci_path: Option<PathBuf>,
    pub log_path: Option<PathBuf>,
    pub auto_lod_files: Vec<PathBuf>,
}

/// Crowbar++ Compile mode: front-end over studiomdl (configured tool,
/// `studiomdl++` from tools++ by default).
pub fn compile_qc(
    qc: &Path,
    game: Option<&Path>,
    out_dir: Option<&Path>,
    studiomdl: Option<&Path>,
    extra: &[String],
) -> Result<()> {
    compile_qc_with_options(
        qc,
        game,
        out_dir,
        studiomdl,
        extra,
        &CompileOptions::default(),
    )?;
    Ok(())
}

/// On Linux studiomdl++ treats backslashes in `$modelname` as literal
/// filename characters ("Error opening .../gbonn\concha.dx90.vtx" and
/// `sh: md: not found`), while forward slashes work and produce the
/// proper subdirectories. Returns the normalized QC text when the
/// `$modelname` line contains backslashes.
pub fn normalize_modelname_slashes(qc_text: &str) -> Option<String> {
    let mut changed = false;
    let mut out = String::with_capacity(qc_text.len());
    for line in qc_text.split_inclusive('\n') {
        let t = line.trim_start();
        if t.len() >= 10 && t[..10].eq_ignore_ascii_case("$modelname") && t.contains('\\') {
            out.push_str(&line.replace('\\', "/"));
            changed = true;
        } else {
            out.push_str(line);
        }
    }
    if changed {
        Some(out)
    } else {
        None
    }
}

/// Compile with Crowbar++ Compile settings applied: game path, -outdir,
/// OptionsText, -nop4/-verbose, compile-log.txt and DefineBones QCI.
pub fn compile_qc_with_options(
    qc: &Path,
    game: Option<&Path>,
    out_dir: Option<&Path>,
    studiomdl: Option<&Path>,
    extra: &[String],
    opts: &CompileOptions,
) -> Result<CompileOutcome> {
    let qc_dir_pre = qc.parent().unwrap_or_else(|| Path::new("."));
    let qci_name_early = {
        let mut name = if opts.qci_file_name.trim().is_empty() {
            "DefineBones".to_string()
        } else {
            opts.qci_file_name.trim().to_string()
        };
        if Path::new(&name).extension().is_none() {
            name.push_str(".qci");
        }
        name
    };
    let qci_path_early = qc_dir_pre.join(&qci_name_early);
    // CompilerInputsAreValid: existing DefineBones QCI blocks the compile
    // unless OverwriteQciFile is enabled.
    if opts.define_bones
        && opts.define_bones_create_file
        && qci_path_early.exists()
        && !opts.define_bones_overwrite_qci
    {
        bail!(
            "DefineBones file, \"{}\", already exists (enable OverwriteQciFile to replace it)",
            qci_path_early.display()
        );
    }
    let tool = studiomdl
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| find_tool("STUDIOMDL_PATH", &["studiomdl++", "studiomdl"]));
    let mut cmd = Command::new(&tool);
    if let Some(g) = game {
        cmd.arg("-game").arg(g);
    }
    if let Some(o) = out_dir {
        cmd.arg("-outdir").arg(o);
    }
    let mut opt_args = split_options_text(&opts.options_text);
    if opts.nop4 && !opt_args.iter().any(|a| a == "-nop4") {
        opt_args.push("-nop4".to_string());
    }
    if opts.verbose && !opt_args.iter().any(|a| a == "-verbose") {
        opt_args.push("-verbose".to_string());
    }
    cmd.args(&opt_args);
    cmd.args(extra);
    // Auto-LOD generation rewrites a temporary QC in place and simplifies
    // every model SMD to <name>_lodN.smd. The original QC is restored after
    // the compiler exits, on success or failure.
    let original_qc = std::fs::read_to_string(qc).ok();
    let mut working_qc = original_qc.clone();
    let mut auto_lod_files: Vec<PathBuf> = Vec::new();
    if opts.auto_lod {
        if let Some(orig) = &original_qc {
            let res = crate::autolod::generate_auto_lod_for_qc_with_distances(
                qc,
                orig,
                opts.auto_lod_levels,
                &opts.auto_lod_distances,
            )?;
            auto_lod_files = res.generated;
            if !res.skipped {
                working_qc = Some(res.qc_text);
            }
        }
    }
    // Linux studiomdl++ needs forward slashes in $modelname. It also
    // derives the model name from the QC file name, so the normalized
    // QC must keep the original path: swap content, compile, restore.
    if cfg!(unix) {
        if let Some(text) = &working_qc {
            if let Some(fixed) = normalize_modelname_slashes(text) {
                working_qc = Some(fixed);
            }
        }
    }
    let mut restore_qc: Option<String> = None;
    if let (Some(orig), Some(work)) = (&original_qc, &working_qc) {
        if work != orig && std::fs::write(qc, work).is_ok() {
            restore_qc = Some(orig.clone());
        }
    }
    cmd.arg(qc);
    let output = cmd
        .output()
        .map_err(|e| anyhow::anyhow!("could not run studiomdl: {}", e));
    if let Some(original) = restore_qc {
        let _ = std::fs::write(qc, original);
    }
    let output = output?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if !stdout.is_empty() {
        print!("{}", stdout);
    }
    if !stderr.is_empty() {
        eprint!("{}", stderr);
    }
    let combined = if stderr.is_empty() {
        stdout.clone()
    } else if stdout.is_empty() {
        stderr.clone()
    } else {
        format!("{}{}", stdout, stderr)
    };
    let qc_dir = qc.parent().unwrap_or_else(|| Path::new("."));
    let qc_stem = qc
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "model".to_string());
    let mut outcome = CompileOutcome {
        output: combined.clone(),
        qci_path: None,
        log_path: None,
        auto_lod_files,
    };
    if opts.log_file {
        std::fs::create_dir_all(qc_dir)?;
        let log_path = qc_dir.join(format!("{} compile-log.txt", qc_stem));
        let mut log = String::new();
        log.push_str(&format!(
            "// CrowbarRS compile log: {}\n// args: {:?}\n",
            qc.display(),
            opt_args
        ));
        log.push_str(&combined);
        std::fs::write(&log_path, log)?;
        outcome.log_path = Some(log_path);
    }
    if !output.status.success() {
        bail!(
            "studiomdl exited with {}: {}",
            output.status,
            combined.lines().rev().take(3).collect::<Vec<_>>().join(" | ")
        );
    }
    if opts.define_bones {
        let lines: Vec<&str> = combined
            .lines()
            .map(|l| l.trim())
            .filter(|l| l.starts_with("$definebone"))
            .collect();
        if !lines.is_empty() && opts.define_bones_create_file {
            std::fs::create_dir_all(qc_dir)?;
            let qci_path = qc_dir.join(&qci_name_early);
            let mut text = String::new();
            for l in lines {
                text.push_str(l);
                text.push('\n');
            }
            std::fs::write(&qci_path, text)?;
            if opts.define_bones_modify_qc {
                // InsertAnIncludeFileCommand: append $include "<relative qci>".
                let rel_include = qci_path
                    .strip_prefix(qc_dir)
                    .ok()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_else(|| qci_name_early.clone());
                let line = format!("$include \"{}\"", rel_include);
                if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(qc) {
                    use std::io::Write as _;
                    let _ = writeln!(f, "\n{}", line);
                }
            }
            outcome.qci_path = Some(qci_path);
        }
    }
    Ok(outcome)
}

/// Crowbar++ Pack ParentFolder mode: pack every child folder of `parent`
/// into `out_dir` as `<child>.gma` (or `.vpk` multi-file), applying
/// PackOptions. Returns the produced package paths.
pub fn pack_parent_folder_with_options(
    parent: &Path,
    out_dir: &Path,
    multi_file: bool,
    opts: &PackOptions,
) -> Result<Vec<PathBuf>> {
    if !parent.is_dir() {
        bail!("pack parent folder does not exist: {}", parent.display());
    }
    std::fs::create_dir_all(out_dir)?;
    let mut children: Vec<PathBuf> = std::fs::read_dir(parent)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    children.sort();
    let mut produced: Vec<PathBuf> = Vec::new();
    let mut log_entries: Vec<String> = Vec::new();
    for child in &children {
        let Some(name) = child.file_name() else { continue };
        let stem = name.to_string_lossy();
        let ext = if multi_file { "vpk" } else { "gma" };
        let out_path = out_dir.join(format!("{}.{}", stem, ext));
        let mut child_opts = opts.clone();
        child_opts.log_file = false;
        pack_package_with_options(child, &out_path, multi_file, &child_opts)?;
        log_entries.push(format!(
            "packed folder: {} -> {}",
            child.display(),
            out_path.display()
        ));
        produced.push(out_path);
    }
    if opts.log_file {
        let log_path = out_dir.join("pack-log.txt");
        let mut log = String::from("// CrowbarRS pack-log (ParentFolder mode)\n");
        log.push_str(&format!("parent: {}\n", parent.display()));
        log.push_str(&format!("options: {}\n", opts.options_text));
        if !opts.options_text.trim().is_empty() {
            log.push_str(&format!(
                "forwarded options: {}\n",
                split_options_text(&opts.options_text).join(" ")
            ));
        }
        for e in &log_entries {
            log.push_str(e);
            log.push('\n');
        }
        std::fs::write(log_path, log)?;
    }
    Ok(produced)
}

/// Crowbar++ Compile folder modes (Folder / Folder and subfolders):
/// compile every .qc in `folder` (recursively when asked), resolving the
/// output directory per QC with CompileOutputPathOptions.
pub fn compile_folder_with_options(
    folder: &Path,
    recursive: bool,
    game: Option<&Path>,
    out_dir: Option<&Path>,
    studiomdl: Option<&Path>,
    extra: &[String],
    opts: &CompileOptions,
    settings: &crate::settings::Settings,
) -> Result<Vec<(PathBuf, CompileOutcome)>> {
    if !folder.is_dir() {
        bail!("compile folder does not exist: {}", folder.display());
    }
    fn walk(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> Result<()> {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
            .flatten()
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                if recursive {
                    walk(&p, true, out)?;
                }
            } else if p
                .extension()
                .map(|e| e.eq_ignore_ascii_case("qc"))
                .unwrap_or(false)
            {
                out.push(p);
            }
        }
        Ok(())
    }
    let mut qcs = Vec::new();
    walk(folder, recursive, &mut qcs)?;
    let outcomes = crate::packages::parallel_for(qcs.len(), |i| {
        let qc = &qcs[i];
        let od = crate::settings::resolve_compile_output(qc, out_dir, game, settings);
        compile_qc_with_options(qc, game, Some(&od), studiomdl, extra, opts)
            .map(|outcome| (qc.clone(), outcome))
            .map_err(|e| format!("{}: {:#}", qc.display(), e))
    });
    let mut results = Vec::with_capacity(outcomes.len());
    for res in outcomes {
        match res {
            Ok(pair) => results.push(pair),
            Err(e) => bail!("{}", e),
        }
    }
    Ok(results)
}

/// Crowbar++ MappingTool: check the tool exists and run it with
/// `-nop4 -game "<game dir>"` (game path is the folder containing
/// gameinfo.txt, or the folder itself).
pub fn run_mapping_tool(
    game_path: &Path,
    mapping_tool: &Path,
    extra: &[String],
) -> Result<()> {
    if !mapping_tool.exists() {
        bail!(
            "The mapping tool, \"{}\", does not exist.",
            mapping_tool.display()
        );
    }
    let game_dir = if game_path.is_file() {
        game_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
    } else {
        game_path
    };
    let mut cmd = Command::new(mapping_tool);
    cmd.arg("-nop4").arg("-game").arg(game_dir);
    cmd.args(extra);
    runstatus(&mut cmd, "mapping tool")
}

/// Options for Crowbar++ Pack mode: OptionsText forwarded/recorded,
/// whitelist warning suppression and pack-log.txt.
#[derive(Debug, Clone, Default)]
pub struct PackOptions {
    pub options_text: String,
    pub ignore_whitelist_warnings: bool,
    pub log_file: bool,
    pub vpk_chunk_size: u64,
}

/// Native pack wrapper applying Crowbar++ Pack settings: options text,
/// whitelist warnings (or their suppression) and pack-log.txt.
pub fn pack_package_with_options(
    folder: &Path,
    out_path: &Path,
    multi_file: bool,
    opts: &PackOptions,
) -> Result<usize> {
    if !folder.is_dir() {
        bail!("pack input folder does not exist: {}", folder.display());
    }
    let n = if multi_file {
        crate::packages::vpk_pack_multi(folder, out_path, opts.vpk_chunk_size)?
    } else {
        crate::packages::pack_package(folder, out_path)?
    };
    if opts.log_file || !opts.ignore_whitelist_warnings {
        let mut files: Vec<String> = Vec::new();
        fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
            if let Ok(rd) = std::fs::read_dir(dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        walk(&p, root, out);
                    } else if let Ok(rel) = p.strip_prefix(root) {
                        out.push(rel.to_string_lossy().replace('\\', "/"));
                    }
                }
            }
        }
        walk(folder, folder, &mut files);
        files.sort();
        let bad_ext = |f: &str| -> bool {
            let ext = f.rsplit('.').next().unwrap_or("").to_lowercase();
            matches!(ext.as_str(), "psd" | "blend" | "max" | "zip" | "rar" | "7z" | "exe" | "dll")
        };
        let warnings: Vec<String> = files
            .iter()
            .filter(|f| bad_ext(f))
            .map(|f| format!("WARNING: file outside typical addon whitelist: {}", f))
            .collect();
        if !opts.ignore_whitelist_warnings {
            for w in &warnings {
                eprintln!("{}", w);
            }
        }
        if opts.log_file {
            let dir = out_path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            std::fs::create_dir_all(dir)?;
            let log_path = dir.join("pack-log.txt");
            let mut log = String::new();
            log.push_str("// CrowbarRS pack-log\n");
            log.push_str(&format!("input: {}\n", folder.display()));
            log.push_str(&format!("output: {}\n", out_path.display()));
            log.push_str(&format!("packed files: {}\n", n));
            log.push_str(&format!("options: {}\n", opts.options_text));
            if !opts.options_text.trim().is_empty() {
                log.push_str(&format!(
                    "forwarded options: {}\n",
                    split_options_text(&opts.options_text).join(" ")
                ));
            }
            if !opts.ignore_whitelist_warnings {
                for w in &warnings {
                    log.push_str(w);
                    log.push('\n');
                }
            }
            for f in &files {
                log.push_str(&format!("file: {}\n", f));
            }
            std::fs::write(&log_path, log)?;
        }
    }
    Ok(n)
}

/// SteamCMD argument plan for a Workshop download (login user or
/// anonymous; a cached SteamCMD login is reused when a user is given).
pub fn download_plan(app_id: u32, item_id: u64, user: Option<&str>) -> Vec<String> {
    vec![
        "+@ShutdownOnFailedCommand".to_string(),
        "1".to_string(),
        "+login".to_string(),
        user.filter(|u| !u.trim().is_empty()).unwrap_or("anonymous").to_string(),
        "+workshop_download_item".to_string(),
        app_id.to_string(),
        item_id.to_string(),
        "+quit".to_string(),
    ]
}

/// Locate downloaded Workshop content for an item under the usual
/// SteamCMD roots relative to a steamcmd executable path.
pub fn find_workshop_content(
    app_id: u32,
    item_id: u64,
    steamcmd_exe: &Path,
) -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(v) = std::env::var("STEAMCMD_DIR") {
        if !v.is_empty() {
            roots.push(PathBuf::from(v));
        }
    }
    let exe = std::fs::canonicalize(steamcmd_exe).unwrap_or_else(|_| steamcmd_exe.to_path_buf());
    if let Some(dir) = exe.parent() {
        roots.push(dir.to_path_buf());
        if let Some(parent) = dir.parent() {
            roots.push(parent.to_path_buf());
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        roots.push(PathBuf::from(&home).join("Steam"));
        roots.push(PathBuf::from(&home).join(".steam/steam"));
        roots.push(PathBuf::from(&home).join(".local/share/Steam"));
    }
    roots.push(PathBuf::from("/home/gmod/servidor"));
    for root in roots {
        let cand = root
            .join("steamapps/workshop/content")
            .join(app_id.to_string())
            .join(item_id.to_string());
        if cand.is_dir() {
            return Some(cand);
        }
    }
    None
}

/// Destination file name when copying downloaded .gma files out:
/// Garry's Mod items with a single .gma are renamed `<item id>.gma`
/// (matches Crowbar++ GarrysModSteamAppInfo.ProcessFileAfterDownload).
pub fn gma_destination_name(app_id: u32, item_id: u64, original: &str, gma_count: usize) -> String {
    if app_id == 4000 && gma_count == 1 {
        format!("{}.gma", item_id)
    } else {
        original.to_string()
    }
}

#[derive(Debug, Clone)]
pub struct DownloadOutcome {
    pub item_dir: Option<PathBuf>,
    pub gma_files: Vec<PathBuf>,
}

/// Crowbar++ Download mode: fetch a Workshop item via SteamCMD,
/// locate the content, optionally copy .gma files out and unpack.
pub fn download_workshop_full(
    app_id: u32,
    item_id: u64,
    user: Option<&str>,
    steamcmd: Option<&Path>,
    out_dir: Option<&Path>,
    unpack: bool,
) -> Result<DownloadOutcome> {
    let tool = steamcmd
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| find_tool("STEAMCMD_PATH", &["steamcmd", "/usr/games/steamcmd"]));
    let mut cmd = Command::new(&tool);
    cmd.args(download_plan(app_id, item_id, user));
    runstatus(&mut cmd, "steamcmd")?;

    let item_dir = find_workshop_content(app_id, item_id, &tool);
    let mut gma_files: Vec<PathBuf> = Vec::new();
    if let Some(dir) = &item_dir {
        let mut stack = vec![dir.clone()];
        while let Some(d) = stack.pop() {
            if let Ok(rd) = std::fs::read_dir(&d) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        stack.push(p);
                    } else if p.extension().map(|x| x.eq_ignore_ascii_case("gma")).unwrap_or(false) {
                        gma_files.push(p);
                    }
                }
            }
        }
        gma_files.sort();
    }
    if let Some(out) = out_dir {
        std::fs::create_dir_all(out)?;
        // Garry's Mod single-.gma items: the ++ moves the lone .gma to
        // `<item id>.gma` next to its download folder
        // (GarrysModSteamAppInfo.ProcessFileAfterDownload).
        let mut copied: Vec<PathBuf> = Vec::new();
        for g in &gma_files {
            let Some(name) = g.file_name() else { continue };
            let original = name.to_string_lossy().into_owned();
            let dest = out.join(gma_destination_name(
                app_id,
                item_id,
                &original,
                gma_files.len(),
            ));
            std::fs::copy(g, &dest)?;
            copied.push(dest);
        }
        if unpack {
            for g in &copied {
                let stem = g
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "addon".to_string());
                let dest_dir = out.join(stem);
                crate::packages::gma_unpack(g, &dest_dir)?;
            }
        }
    }
    Ok(DownloadOutcome {
        item_dir,
        gma_files,
    })
}

/// Download output naming options (Crowbar++ DownloadUserControl
/// GetOutputFileName settings).
#[derive(Debug, Clone)]
pub struct DownloadNameOptions {
    pub use_item_id: bool,
    pub prepend_title: bool,
    pub append_datetime: bool,
    pub replace_spaces: bool,
}

impl Default for DownloadNameOptions {
    fn default() -> Self {
        Self {
            use_item_id: true,
            prepend_title: true,
            append_datetime: true,
            replace_spaces: true,
        }
    }
}

/// Format a unix timestamp as the ++'s `yyyy-MM-dd-HHmm` (UTC).
pub fn format_unix_utc(ts: i64) -> String {
    let days = ts.div_euclid(86400);
    let secs = ts.rem_euclid(86400);
    // Howard Hinnant civil_from_days.
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02}-{:02}{:02}",
        y,
        m,
        d,
        secs / 3600,
        (secs % 3600) / 60
    )
}

/// GetOutputFileName from the decompiled ++ DownloadUserControl:
/// [title_] (itemID | original stem) [_yyyy-MM-dd-HHmm] .ext,
/// then spaces/colons to underscores when requested and invalid file
/// characters removed.
pub fn download_output_file_name(
    title: &str,
    item_id: u64,
    given_file_name: &str,
    time_updated: i64,
    opts: &DownloadNameOptions,
) -> String {
    let prefix = if opts.prepend_title && !title.trim().is_empty() {
        format!("{title}_")
    } else {
        String::new()
    };
    let given_path = Path::new(given_file_name);
    let stem = given_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| given_file_name.to_string());
    let middle = if opts.use_item_id {
        item_id.to_string()
    } else {
        stem
    };
    let suffix = if opts.append_datetime && time_updated > 0 {
        format!("_{}", format_unix_utc(time_updated))
    } else {
        String::new()
    };
    let ext = given_path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let mut name = format!("{}{}{}{}", prefix, middle, suffix, ext);
    if opts.replace_spaces {
        name = name.replace(' ', "_");
    }
    name = name.replace(':', "_");
    // GetCleanPathFileName(returnFullPathFileName=false): strip path
    // separators / invalid characters and replace backslash with '_'.
    let cleaned: String = name
        .chars()
        .map(|c| {
            if ['/', '\\', '<', '>', '"', '|', '?', '*'].contains(&c) {
                '_'
            } else if (c as u32) < 32 {
                '\0'
            } else {
                c
            }
        })
        .filter(|c| *c != '\0')
        .collect();
    cleaned.replace('\\', "_")
}


/// FileManager.GetTestedPathFileName: append (1), (2)... when the target
/// already exists.
pub(crate) fn tested_path_file(path: &Path) -> PathBuf {
    PathBuf::from(crate::filemanager::get_tested_path_file_name(
        &path.to_string_lossy(),
    ))
}

/// GarrysModSteamAppInfo.ProcessFileAfterDownload (Crowbar++ "Convert to
/// expected file or folder"):
/// - Directory with exactly one *.gma: move it to "<folder name>.gma"
///   next to the folder (unique via GetTestedPathFileName) and remove the
///   now-empty folder. Otherwise return the folder unchanged.
/// - File: rename to "<stem>.lzma", decompress with `lzma d <lzma> <gma>`,
///   delete the .lzma and return the .gma path.
pub fn process_file_after_download_gmod(
    path: &Path,
    lzma_exe: Option<&Path>,
) -> Result<PathBuf> {
    if path.is_dir() {
        let mut gmas: Vec<PathBuf> = std::fs::read_dir(path)?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .map(|e| e.eq_ignore_ascii_case("gma"))
                        .unwrap_or(false)
            })
            .collect();
        gmas.sort();
        if gmas.len() == 1 {
            let folder_name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "addon".to_string());
            let parent = path.parent().unwrap_or_else(|| Path::new("."));
            let target = tested_path_file(&parent.join(format!("{}.gma", folder_name)));
            std::fs::rename(&gmas[0], &target)?;
            // Directory.Delete only succeeds when empty, like the ++.
            let _ = std::fs::remove_dir(path);
            return Ok(target);
        }
        return Ok(path.to_path_buf());
    }
    if !path.exists() {
        anyhow::bail!("downloaded path does not exist: {}", path.display());
    }
    let lzma_path = path.with_extension("lzma");
    if path != lzma_path {
        std::fs::rename(path, &lzma_path)?;
    }
    let gma_path = lzma_path.with_extension("gma");
    if gma_path.exists() {
        let _ = std::fs::remove_file(&gma_path);
    }
    let tool = lzma_exe
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| find_tool("LZMA_PATH", &["lzma", "lzma.exe"]));
    if cfg!(unix) {
        // Linux/xz lzma: `lzma -d -c <in>` to stdout (no `d in out`).
        let output = Command::new(&tool)
            .args(["-d", "-c"])
            .arg(&lzma_path)
            .output()
            .map_err(|e| anyhow::anyhow!("could not run lzma ({}): {}", tool.display(), e))?;
        if !output.status.success() {
            anyhow::bail!(
                "lzma decompress failed with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        std::fs::write(&gma_path, &output.stdout)?;
    } else {
        // Crowbar++ lzma.exe (LZMA SDK): `lzma d <in> <out>`.
        let output = Command::new(&tool)
            .arg("d")
            .arg(&lzma_path)
            .arg(&gma_path)
            .output()
            .map_err(|e| anyhow::anyhow!("could not run lzma ({}): {}", tool.display(), e))?;
        if !output.status.success() {
            anyhow::bail!(
                "lzma decompress failed with {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
    }
    let _ = std::fs::remove_file(&lzma_path);
    Ok(gma_path)
}

/// Post-download options (DownloadUserControl "Convert to expected file
/// or folder" + optional lzma executable override).
#[derive(Debug, Clone, Default)]
pub struct DownloadPostOptions {
    pub convert_expected: bool,
    pub lzma_exe: Option<PathBuf>,
}

/// Download with the ++ naming options applied. GMA title/timestamp are
/// read from the downloaded GMA header when no override is given; both
/// .gma and .vpk content is copied to out_dir and optionally unpacked.
pub fn download_workshop_full_with_options(
    app_id: u32,
    item_id: u64,
    user: Option<&str>,
    steamcmd: Option<&Path>,
    out_dir: Option<&Path>,
    unpack: bool,
    naming: &DownloadNameOptions,
    title_override: Option<&str>,
    time_override: Option<i64>,
) -> Result<DownloadOutcome> {
    download_workshop_full_with_post_options(
        app_id,
        item_id,
        user,
        steamcmd,
        out_dir,
        unpack,
        naming,
        title_override,
        time_override,
        &DownloadPostOptions::default(),
    )
}

/// Same as download_workshop_full_with_options plus post-download
/// conversion (ProcessFileAfterDownload).
pub fn download_workshop_full_with_post_options(
    app_id: u32,
    item_id: u64,
    user: Option<&str>,
    steamcmd: Option<&Path>,
    out_dir: Option<&Path>,
    unpack: bool,
    naming: &DownloadNameOptions,
    title_override: Option<&str>,
    time_override: Option<i64>,
    post: &DownloadPostOptions,
) -> Result<DownloadOutcome> {
    let tool = steamcmd
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| find_tool("STEAMCMD_PATH", &["steamcmd", "/usr/games/steamcmd"]));
    let mut cmd = Command::new(&tool);
    cmd.args(download_plan(app_id, item_id, user));
    runstatus(&mut cmd, "steamcmd")?;
    let item_dir = find_workshop_content(app_id, item_id, &tool);
    let mut files: Vec<PathBuf> = Vec::new();
    if let Some(dir) = &item_dir {
        let mut stack = vec![dir.clone()];
        while let Some(d) = stack.pop() {
            if let Ok(rd) = std::fs::read_dir(&d) {
                for e in rd.flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        stack.push(p);
                    } else if p
                        .extension()
                        .map(|x| {
                            let x = x.to_string_lossy();
                            x.eq_ignore_ascii_case("gma")
                                || x.eq_ignore_ascii_case("vpk")
                                || (post.convert_expected
                                    && app_id == 4000
                                    && x.eq_ignore_ascii_case("lzma"))
                        })
                        .unwrap_or(false)
                    {
                        files.push(p);
                    }
                }
            }
        }
        files.sort();
    }
    if let Some(out) = out_dir {
        std::fs::create_dir_all(out)?;
        let mut copied: Vec<PathBuf> = Vec::new();
        for f in &files {
            let Some(fname) = f.file_name() else { continue };
            let original = fname.to_string_lossy().into_owned();
            let is_gma = f
                .extension()
                .map(|x| x.eq_ignore_ascii_case("gma"))
                .unwrap_or(false);
            let meta = if is_gma {
                crate::packages::gma_read_metadata(f).ok()
            } else {
                None
            };
            let title = title_override
                .map(|s| s.to_string())
                .or_else(|| meta.as_ref().map(|m| m.name.clone()))
                .unwrap_or_default();
            let time = time_override
                .or_else(|| meta.as_ref().map(|m| m.timestamp as i64))
                .unwrap_or(0);
            let is_lzma = f
                .extension()
                .map(|x| x.eq_ignore_ascii_case("lzma"))
                .unwrap_or(false);
            let dest_name = download_output_file_name(&title, item_id, &original, time, naming);
            let dest = out.join(dest_name);
            std::fs::copy(f, &dest)?;
            if is_lzma && post.convert_expected && app_id == 4000 {
                let converted =
                    process_file_after_download_gmod(&dest, post.lzma_exe.as_deref())?;
                copied.push(converted);
            } else {
                copied.push(dest);
            }
        }
        if unpack {
            for g in &copied {
                let stem = g
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "addon".to_string());
                let dest_dir = out.join(stem);
                if g.extension()
                    .map(|x| x.eq_ignore_ascii_case("gma"))
                    .unwrap_or(false)
                {
                    crate::packages::gma_unpack(g, &dest_dir)?;
                } else {
                    let _ = crate::packages::unpack_package(g, &dest_dir);
                }
            }
        }
    }
    Ok(DownloadOutcome {
        item_dir,
        gma_files: files,
    })
}

/// Crowbar++ Download mode (simple form, kept for compatibility).
pub fn download_workshop(app_id: u32, item_id: u64, steamcmd: Option<&Path>) -> Result<()> {
    download_workshop_full(app_id, item_id, None, steamcmd, None, false)?;
    Ok(())
}

/// gmpublish argument plan (legacy helper): addon folder first, then
/// forwarded args.
pub fn publish_plan(folder: &Path, extra: &[String]) -> Vec<String> {
    let mut v = vec![folder.to_string_lossy().into_owned()];
    v.extend(extra.iter().cloned());
    v
}

// ---------------- gmpublish parity (Garry's Mod create/update/list) ----------------

/// gmpublish create plan: `create -icon <jpg> -addon <gma>`.
pub fn gmpublish_create_plan(gma: &Path, icon: &Path) -> Vec<String> {
    vec![
        "create".to_string(),
        "-icon".to_string(),
        icon.to_string_lossy().into_owned(),
        "-addon".to_string(),
        gma.to_string_lossy().into_owned(),
    ]
}

/// gmpublish update plan: `update -id <id> [-addon <gma>] [-icon <jpg>]
/// [-changes <text>]` (at least addon or icon required).
pub fn gmpublish_update_plan(
    published_id: u64,
    gma: Option<&Path>,
    icon: Option<&Path>,
    changes: &str,
) -> Result<Vec<String>> {
    if published_id == 0 {
        bail!("gmpublish update requires a published item ID");
    }
    if gma.is_none() && icon.is_none() {
        bail!("gmpublish update requires -addon and/or -icon");
    }
    let mut v = vec![
        "update".to_string(),
        "-id".to_string(),
        published_id.to_string(),
    ];
    if let Some(g) = gma {
        v.push("-addon".to_string());
        v.push(g.to_string_lossy().into_owned());
    }
    if let Some(i) = icon {
        v.push("-icon".to_string());
        v.push(i.to_string_lossy().into_owned());
    }
    if !changes.trim().is_empty() {
        v.push("-changes".to_string());
        v.push(changes.to_string());
    }
    Ok(v)
}

/// gmpublish list plan.
pub fn gmpublish_list_plan() -> Vec<String> {
    vec!["list".to_string()]
}

/// GMod publish using the real gmpublish CLI:
/// - new item: folder packed to GMA (addon.json ensured) + `create -icon ... -addon ...`
/// - existing item: ID > 0 -> `update -id ... -addon ... [-icon ...] [-changes ...]`
/// Returns the tool's stdout summary.
pub fn publish_workshop_gmpublish(
    folder: &Path,
    published_id: u64,
    title: Option<&str>,
    tags: &[String],
    icon: Option<&Path>,
    changenote: &str,
    gmpublish: Option<&Path>,
) -> Result<String> {
    if !folder.is_dir() {
        bail!("addon folder does not exist: {}", folder.display());
    }
    if let Some(i) = icon {
        if !i.exists() {
            bail!("icon file not found: {}", i.display());
        }
    }
    if published_id == 0 && icon.is_none() {
        bail!("gmpublish create requires -icon (512x512 jpg)");
    }
    // Ensure addon.json exists (++ Publish writes it from the form).
    let json_path = if folder.join("addon.json").exists() {
        folder.join("addon.json")
    } else {
        let name = title
            .filter(|t| !t.trim().is_empty())
            .map(|t| t.to_string())
            .unwrap_or_else(|| {
                folder
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "addon".to_string())
            });
        create_addon_json(folder, &name, tags)?
    };
    let _ = json_path;
    // Pack folder to a temporary GMA (gmpublish needs a .gma, not folder).
    let temp_dir = std::env::temp_dir();
    let stem = folder
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "addon".to_string());
    let gma_path = temp_dir.join(format!(
        "crowbar_rs-publish-{}-{}.gma",
        stem,
        std::process::id()
    ));
    crate::packages::gma_pack(folder, &gma_path)?;
    let plan = if published_id == 0 {
        gmpublish_create_plan(&gma_path, icon.unwrap())
    } else {
        gmpublish_update_plan(published_id, Some(&gma_path), icon, changenote)?
    };
    let tool = gmpublish.map(|p| p.to_path_buf()).unwrap_or_else(|| {
        find_tool(
            "GMPUBLISH_PATH",
            &[
                "/home/gmod/servidor/bin/linux64/gmpublish",
                "gmpublish",
                "gmpublish.exe",
            ],
        )
    });
    let mut cmd = Command::new(&tool);
    cmd.args(&plan);
    let output = cmd
        .output()
        .map_err(|e| anyhow::anyhow!("could not run gmpublish: {}", e))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let _ = std::fs::remove_file(&gma_path);
    if !output.status.success() {
        bail!(
            "gmpublish exited with {}: {} {}",
            output.status,
            stdout.trim(),
            stderr.trim()
        );
    }
    Ok(if published_id == 0 {
        format!(
            "Published new Workshop item via gmpublish (create -icon -addon): {}",
            stdout.trim()
        )
    } else {
        format!(
            "Updated Workshop item {} via gmpublish (update -id): {}",
            published_id,
            stdout.trim()
        )
    })
}

/// Run `gmpublish list` and return its output.
pub fn list_workshop_gmpublish(gmpublish: Option<&Path>) -> Result<String> {
    let tool = gmpublish.map(|p| p.to_path_buf()).unwrap_or_else(|| {
        find_tool(
            "GMPUBLISH_PATH",
            &[
                "/home/gmod/servidor/bin/linux64/gmpublish",
                "gmpublish",
                "gmpublish.exe",
            ],
        )
    });
    let mut cmd = Command::new(&tool);
    cmd.args(gmpublish_list_plan());
    let output = cmd
        .output()
        .map_err(|e| anyhow::anyhow!("could not run gmpublish: {}", e))?;
    if !output.status.success() {
        bail!(
            "gmpublish list exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Delete/unpublish preflight mirroring DeleteItemForm confirmation and
/// PublishUserControl DeleteItem. Actual deletion requires Steamworks
/// ISteamUGC::DeleteItem (SDK + logged-in client), which neither
/// gmpublish nor SteamCMD exposes; the Rust port validates the request
/// and reports the external blocker explicitly.
pub fn delete_item_preflight(item_id: u64, confirm: bool) -> Result<()> {
    if item_id == 0 {
        bail!("workshop item ID is required");
    }
    if !confirm {
        bail!("delete requires explicit confirmation (DeleteItemForm: Delete / Cancel)");
    }
    Ok(())
}

/// Attempt to delete a published Workshop item. GMod's gmpublish has no
/// delete command and SteamCMD has no delete op; the ++ uses
/// ISteamUGC::DeleteItem via Steamworks. Returns the documented blocker
/// after passing the confirmation preflight.
pub fn delete_workshop_item(item_id: u64, confirm: bool) -> Result<String> {
    delete_item_preflight(item_id, confirm)?;
    bail!(
        "Steamworks UGC DeleteItem is required to delete Workshop item {}; \
         gmpublish/SteamCMD do not provide item deletion (needs Steamworks SDK and a logged-in Steam client)",
        item_id
    )
}

/// Parsed Garry's Mod addon.json (GarrysMod_AddonJson in the ++).
#[derive(Debug, Clone, PartialEq)]
pub struct AddonJsonInfo {
    pub title: String,
    pub type_name: String,
    pub tags: Vec<String>,
    pub ignore: Vec<String>,
    pub description: String,
    pub author: String,
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn json_unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('/') => out.push('/'),
            Some(other) => out.push(other),
            None => break,
        }
    }
    out
}

/// Minimal JSON reader for the flat addon.json object (title/type
/// strings, tags/ignore string arrays).
fn parse_addon_json(text: &str) -> Result<AddonJsonInfo> {
    let b: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    let skip_ws = |i: &mut usize| {
        while *i < b.len() && b[*i].is_whitespace() {
            *i += 1;
        }
    };
    let parse_string = |i: &mut usize| -> Result<String> {
        skip_ws(i);
        if *i >= b.len() || b[*i] != '"' {
            bail!("addon.json: expected string at {}", i);
        }
        *i += 1;
        let mut raw = String::new();
        while *i < b.len() && b[*i] != '"' {
            if b[*i] == '\\' && *i + 1 < b.len() {
                raw.push(b[*i]);
                raw.push(b[*i + 1]);
                *i += 2;
            } else {
                raw.push(b[*i]);
                *i += 1;
            }
        }
        if *i >= b.len() {
            bail!("addon.json: unterminated string");
        }
        *i += 1;
        Ok(json_unescape(&raw))
    };
    let mut info = AddonJsonInfo {
        title: String::new(),
        type_name: String::new(),
        tags: Vec::new(),
        ignore: Vec::new(),
        description: String::new(),
        author: String::new(),
    };
    skip_ws(&mut i);
    if i >= b.len() || b[i] != '{' {
        bail!("addon.json: expected '{{'");
    }
    i += 1;
    loop {
        skip_ws(&mut i);
        if i < b.len() && b[i] == '}' {
            break;
        }
        if i < b.len() && b[i] == ',' {
            i += 1;
            continue;
        }
        let key = parse_string(&mut i)?;
        skip_ws(&mut i);
        if i >= b.len() || b[i] != ':' {
            bail!("addon.json: expected ':' after key {}", key);
        }
        i += 1;
        skip_ws(&mut i);
        if i < b.len() && b[i] == '"' {
            let val = parse_string(&mut i)?;
            match key.as_str() {
                "title" => info.title = val,
                "type" => info.type_name = val,
                "description" => info.description = val,
                "author" => info.author = val,
                _ => {}
            }
        } else if i < b.len() && b[i] == '[' {
            i += 1;
            let mut vals: Vec<String> = Vec::new();
            loop {
                skip_ws(&mut i);
                if i < b.len() && b[i] == ']' {
                    i += 1;
                    break;
                }
                if i < b.len() && b[i] == ',' {
                    i += 1;
                    continue;
                }
                vals.push(parse_string(&mut i)?);
            }
            match key.as_str() {
                "tags" => info.tags = vals,
                "ignore" => info.ignore = vals,
                _ => {}
            }
        } else {
            // Skip unknown primitive value.
            while i < b.len() && b[i] != ',' && b[i] != '}' {
                i += 1;
            }
        }
    }
    Ok(info)
}

/// Capitalize tags the way GarrysModSteamAppInfo.ReadDataFromAddonJsonFile
/// does: leave ServerContent/Addon alone, else upper-case the first letter.
fn normalize_addon_tag(tag: &str) -> String {
    if tag == "ServerContent" || tag == "Addon" {
        return tag.to_string();
    }
    let mut chars = tag.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

/// Read addon.json from the addon folder (++ ReadDataFromAddonJsonFile),
/// normalizing capitalization of type/tags.
pub fn read_addon_json(path: &Path) -> Result<AddonJsonInfo> {
    let text = std::fs::read_to_string(path)?;
    let mut info = parse_addon_json(&text)?;
    info.type_name = normalize_addon_tag(&info.type_name);
    info.tags = info.tags.iter().map(|t| normalize_addon_tag(t)).collect();
    Ok(info)
}

/// GarrysMod type/tag names (GarrysModTypeTags enum, case-insensitive).
const GMOD_TAGS: &[&str] = &[
    "Effects",
    "Gamemode",
    "Game Mode",
    "Map",
    "Model",
    "NPC",
    "ServerContent",
    "Tool",
    "Vehicle",
    "Weapon",
];

/// GarrysModSteamAppInfo.ArrangeTagsForEasierUseInAddonJsonFile:
/// move the first type-like tag to the front, lowercase the rest
/// except ServerContent/Addon, default to ServerContent.
fn arrange_gmod_tags(tags: &[String]) -> Vec<String> {
    let mut list: Vec<String> = tags.to_vec();
    if let Some(pos) = list
        .iter()
        .position(|t| GMOD_TAGS.iter().any(|g| t.eq_ignore_ascii_case(g)))
    {
        let t = list.remove(pos);
        list.insert(0, t);
    }
    for t in list.iter_mut() {
        if t != "ServerContent" && t != "Addon" {
            *t = t.to_lowercase();
        }
    }
    if list.is_empty() {
        list.push("ServerContent".to_string());
    }
    list
}

/// GarrysModSteamAppInfo.CreateAddonJsonFile: writes addon.json in the
/// addon folder (replacing any existing file) with title, type and up
/// to two tags. The first type-like tag becomes "type".
pub fn create_addon_json(folder: &Path, title: &str, tags: &[String]) -> Result<PathBuf> {
    if !folder.is_dir() {
        bail!("addon folder does not exist: {}", folder.display());
    }
    let path = folder.join("addon.json");
    if path.exists() {
        std::fs::remove_file(&path)?;
    }
    let arranged = arrange_gmod_tags(tags);
    let mut json = String::new();
    json.push_str("{\n");
    json.push_str(&format!("\t\"title\": \"{}\",\n", json_escape(title)));
    if arranged.len() > 1 {
        json.push_str(&format!(
            "\t\"type\": \"{}\",\n",
            json_escape(&arranged[0])
        ));
        json.push_str("\t\"tags\": \n\t[\n");
        if arranged.len() > 2 {
            json.push_str(&format!(
                "\t\t\"{}\",\n\t\t\"{}\"\n",
                json_escape(&arranged[1]),
                json_escape(&arranged[2])
            ));
        } else {
            json.push_str(&format!("\t\t\"{}\"\n", json_escape(&arranged[1])));
        }
        json.push_str("\t]\n");
    } else {
        json.push_str(&format!(
            "\t\"type\": \"{}\"\n",
            json_escape(&arranged[0])
        ));
    }
    json.push_str("}\n");
    std::fs::write(&path, json)?;
    Ok(path)
}

/// Ensure addon.json exists in the addon folder (Crowbar++ Publish
/// writes it from its form; gmpublish requires it). Existing files
/// are left untouched.
pub fn ensure_addon_json(folder: &Path, title: Option<&str>) -> Result<PathBuf> {
    let path = folder.join("addon.json");
    if path.exists() {
        return Ok(path);
    }
    if !folder.is_dir() {
        bail!("addon folder does not exist: {}", folder.display());
    }
    let name = title
        .filter(|t| !t.trim().is_empty())
        .map(|t| t.to_string())
        .unwrap_or_else(|| {
            folder
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "addon".to_string())
        });
    create_addon_json(folder, &name, &[])
}

/// Crowbar++ Publish mode with preflight: folder must exist, an
/// explicitly passed -icon file must exist, addon.json is created
/// when missing.
pub fn publish_workshop_full(
    folder: &Path,
    gmpublish: Option<&Path>,
    extra: &[String],
    title: Option<&str>,
) -> Result<String> {
    publish_workshop_with_tags(folder, gmpublish, extra, title, &[])
}

/// Publish with Crowbar++'s title/tags form values: when addon.json is
/// missing it is generated by `create_addon_json` (title + tags).
pub fn publish_workshop_with_tags(
    folder: &Path,
    gmpublish: Option<&Path>,
    extra: &[String],
    title: Option<&str>,
    tags: &[String],
) -> Result<String> {
    if !folder.is_dir() {
        bail!("addon folder does not exist: {}", folder.display());
    }
    let mut i = 0;
    while i + 1 < extra.len() {
        if extra[i] == "-icon" && !Path::new(&extra[i + 1]).exists() {
            bail!("icon file not found: {}", extra[i + 1]);
        }
        i += 1;
    }
    let json_path = if folder.join("addon.json").exists() {
        folder.join("addon.json")
    } else {
        let name = title
            .filter(|t| !t.trim().is_empty())
            .map(|t| t.to_string())
            .unwrap_or_else(|| {
                folder
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "addon".to_string())
            });
        create_addon_json(folder, &name, tags)?
    };
    let tool = gmpublish.map(|p| p.to_path_buf()).unwrap_or_else(|| {
        find_tool(
            "GMPUBLISH_PATH",
            &[
                "/home/gmod/servidor/bin/linux64/gmpublish",
                "gmpublish",
                "gmpublish.exe",
            ],
        )
    });
    let mut cmd = Command::new(&tool);
    cmd.args(publish_plan(folder, extra));
    runstatus(&mut cmd, "gmpublish")?;
    Ok(format!(
        "Published {} (addon.json: {})",
        folder.display(),
        json_path.display()
    ))
}

/// Crowbar++ Publish mode (simple form, kept for compatibility).
pub fn publish_workshop(folder: &Path, gmpublish: Option<&Path>, extra: &[String]) -> Result<()> {
    publish_workshop_full(folder, gmpublish, extra, None)?;
    Ok(())
}

// ---------------- SteamCMD Workshop publish (VDF / workshop_build_item) ----------------
// Generic Steam Workshop publishing for apps that use VPK/loose content
// (Left 4 Dead 2 550, Contagion 238430, ...), the CLI/SteamCMD
// counterpart of the ++ native SteamUGC publish for non-GMod games.

fn vdf_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Render the SteamCMD `workshop_build_item` descriptor. New items use
/// published_file_id 0 (or omit it); existing items pass their id.
pub fn workshop_vdf(
    app_id: u32,
    published_file_id: u64,
    content_folder: &Path,
    preview_file: &str,
    visibility: u32,
    title: &str,
    description: &str,
    changenote: &str,
    tags: &[String],
) -> String {
    let mut v = String::new();
    v.push_str("\"workshopitem\"\n{\n");
    v.push_str(&format!("\t\"appid\"\t\t\"{}\"\n", app_id));
    v.push_str(&format!(
        "\t\"publishedfileid\"\t\t\"{}\"\n",
        published_file_id
    ));
    v.push_str(&format!(
        "\t\"contentfolder\"\t\t\"{}\"\n",
        vdf_escape(&content_folder.to_string_lossy())
    ));
    if !preview_file.is_empty() {
        v.push_str(&format!(
            "\t\"previewfile\"\t\t\"{}\"\n",
            vdf_escape(preview_file)
        ));
    }
    v.push_str(&format!("\t\"visibility\"\t\t\"{}\"\n", visibility));
    v.push_str(&format!("\t\"title\"\t\t\"{}\"\n", vdf_escape(title)));
    v.push_str(&format!(
        "\t\"description\"\t\t\"{}\"\n",
        vdf_escape(description)
    ));
    v.push_str(&format!(
        "\t\"changenote\"\t\t\"{}\"\n",
        vdf_escape(changenote)
    ));
    if !tags.is_empty() {
        v.push_str(&format!("\t\"tags\"\t\t\"{}\"\n", vdf_escape(&tags.join(","))));
    }
    v.push_str("}\n");
    v
}

/// Parse a string field from the generated/updated VDF.
pub fn vdf_field(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let pos = text.find(&needle)?;
    let rest = &text[pos + needle.len()..];
    let q1 = rest.find('"')?;
    let after = &rest[q1 + 1..];
    let mut out = String::new();
    let mut chars = after.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(n) = chars.next() {
                out.push(n);
            }
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

/// SteamCMD argument plan for workshop_build_item.
pub fn publish_vdf_plan(vdf: &Path, user: Option<&str>) -> Vec<String> {
    vec![
        "+@ShutdownOnFailedCommand".to_string(),
        "1".to_string(),
        "+login".to_string(),
        user.filter(|u| !u.trim().is_empty())
            .unwrap_or("anonymous")
            .to_string(),
        "+workshop_build_item".to_string(),
        vdf.to_string_lossy().into_owned(),
        "+quit".to_string(),
    ]
}

#[allow(clippy::too_many_arguments)]
pub fn publish_workshop_steamcmd(
    app_id: u32,
    published_file_id: u64,
    folder: &Path,
    preview_file: Option<&Path>,
    visibility: u32,
    title: &str,
    description: &str,
    changenote: &str,
    tags: &[String],
    steamcmd: Option<&Path>,
    user: Option<&str>,
) -> Result<String> {
    if !folder.is_dir() {
        bail!("addon folder does not exist: {}", folder.display());
    }
    if title.trim().is_empty() {
        bail!("title is required for Workshop publish");
    }
    let preview_str = match preview_file {
        Some(p) if !p.as_os_str().is_empty() => {
            if !p.exists() {
                bail!("preview file not found: {}", p.display());
            }
            p.to_string_lossy().into_owned()
        }
        _ => String::new(),
    };
    let vdf_text = workshop_vdf(
        app_id,
        published_file_id,
        folder,
        &preview_str,
        visibility,
        title,
        description,
        changenote,
        tags,
    );
    let tool = steamcmd
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| find_tool("STEAMCMD_PATH", &["steamcmd", "/usr/games/steamcmd"]));
    let dir = std::env::temp_dir();
    let vdf_path = dir.join(format!(
        "crowbar_rs-workshop-{}-{}.vdf",
        app_id,
        std::process::id()
    ));
    std::fs::write(&vdf_path, &vdf_text)?;
    let mut cmd = Command::new(&tool);
    cmd.args(publish_vdf_plan(&vdf_path, user));
    let output = cmd
        .output()
        .map_err(|e| anyhow::anyhow!("could not run steamcmd: {}", e))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let updated = std::fs::read_to_string(&vdf_path).unwrap_or_default();
    let item_id = vdf_field(&updated, "publishedfileid")
        .filter(|s| !s.is_empty() && s != "0")
        .or_else(|| {
            // SteamCMD may print the published id; look for a 6+ digit id.
            stdout
                .split_whitespace()
                .find(|w| {
                    let w = w.trim_matches(|c: char| !c.is_ascii_digit());
                    w.len() >= 6 && w.chars().all(|c| c.is_ascii_digit())
                })
                .map(|s| s.trim_matches(|c: char| !c.is_ascii_digit()).to_string())
        });
    if !output.status.success() {
        bail!(
            "steamcmd workshop_build_item exited with {}: {} {}",
            output.status,
            stdout.trim(),
            stderr.trim()
        );
    }
    Ok(match item_id {
        Some(id) => format!(
            "Published app {} folder {} to Workshop item {} (VDF: {})",
            app_id,
            folder.display(),
            id,
            vdf_path.display()
        ),
        None => format!(
            "Published app {} folder {} via steamcmd (VDF: {}): {}",
            app_id,
            folder.display(),
            vdf_path.display(),
            stdout.lines().last().unwrap_or("").trim()
        ),
    })
}
