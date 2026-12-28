use crate::reader::Reader;
use anyhow::Result;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct PatchOptions {
    pub internal_name: Option<String>,
    pub illum: Option<[f32; 3]>,
    pub ani_name: Option<String>,
    pub cdmaterial: Option<String>,
    pub bodygroup_name: Option<String>,
    pub ambient_boost: bool,
    pub opaque: bool,
    pub mostly_opaque: bool,
    /// (hitbox index in first set, group, min, max)
    pub hitbox: Option<(usize, i32, [f32; 3], [f32; 3])>,
}

fn put_i32(data: &mut [u8], at: usize, v: i32) {
    if at + 4 <= data.len() {
        data[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
}
fn put_f32(data: &mut [u8], at: usize, v: f32) {
    if at + 4 <= data.len() {
        data[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
}

/// Replace a NUL-terminated string in place when the new value fits
/// in the existing allocation. Returns true when applied.
fn patch_cstr(data: &mut [u8], at: usize, new: &str) -> bool {
    if at >= data.len() {
        return false;
    }
    let mut end = at;
    while end < data.len() && data[end] != 0 {
        end += 1;
    }
    if new.len() > end - at {
        return false;
    }
    data[at..at + new.len()].copy_from_slice(new.as_bytes());
    for i in at + new.len()..=end {
        data[i] = 0;
    }
    true
}

/// Binary MDL patcher (Crowbar++ Patch form subset): internal name,
/// illum position, flag toggles, ANI filename, first CD material
/// path and first bodygroup name. Writes a patched copy.
pub fn patch_mdl(input: &Path, output: &Path, opts: &PatchOptions) -> Result<Vec<String>> {
    let mut data = std::fs::read(input)?;
    let mut log: Vec<String> = Vec::new();
    if data.len() < 360 || &data[0..4] != b"IDST" {
        anyhow::bail!("not a Source MDL file");
    }
    let version = Reader::new(&data).i32_at(4);
    if let Some(name) = &opts.internal_name {
        if patch_cstr(&mut data, 8, name) {
            log.push(format!("internal name -> {}", name));
        } else {
            log.push("internal name: skipped (too long)".to_string());
        }
    }
    if let Some(illum) = &opts.illum {
        // illumPosition vec3 at header offset 92 (after eye at 80)
        put_f32(&mut data, 92, illum[0]);
        put_f32(&mut data, 96, illum[1]);
        put_f32(&mut data, 100, illum[2]);
        log.push("illum position patched".to_string());
    }
    let (mut flags, ani_off, cd_at, bg_at) = {
        let r = Reader::new(&data);
        let ani_off = r.u32_at(348) as usize;
        let tpoff = r.u32_at(216) as usize;
        let cd_at = if tpoff != 0 && tpoff + 4 <= data.len() {
            (tpoff as i32 + r.i32_at(tpoff)) as usize
        } else {
            0
        };
        let bpoff = r.u32_at(236) as usize;
        let bg_at = if bpoff != 0 && bpoff + 4 <= data.len() {
            (bpoff as i32 + r.i32_at(bpoff)) as usize
        } else {
            0
        };
        (r.i32_at(152), ani_off, cd_at, bg_at)
    };
    let mut flag_changed = false;
    if opts.ambient_boost {
        flags |= if version == 44 { 0x8000 } else { 0x10000 };
        flag_changed = true;
    }
    if opts.opaque {
        flags |= 4;
        flag_changed = true;
    }
    if opts.mostly_opaque {
        flags |= 8;
        flag_changed = true;
    }
    if flag_changed {
        put_i32(&mut data, 152, flags);
        log.push(format!("flags -> 0x{:08x}", flags));
    }
    // ANI filename string at animBlockNameOffset (header tail +36 after surf field at 308)
    if let Some(ani) = &opts.ani_name {
        let off = ani_off;
        if off != 0 && patch_cstr(&mut data, off, ani) {
            log.push(format!("ANI filename -> {}", ani));
        } else {
            log.push("ANI filename: skipped (too long or absent)".to_string());
        }
    }
    // First CD material path: texturePaths[0] entry at texpathoff (216)
    if let Some(cd) = &opts.cdmaterial {
        let at = cd_at;
        if at != 0 {
            if patch_cstr(&mut data, at, cd) {
                log.push(format!("CD material -> {}", cd));
            } else {
                log.push("CD material: skipped (too long)".to_string());
            }
        }
    }
    // First bodygroup name at bodyPartOffset (236) + nameOffset
    if let Some(bg) = &opts.bodygroup_name {
        let at = bg_at;
        if at != 0 {
            if patch_cstr(&mut data, at, bg) {
                log.push(format!("bodygroup name -> {}", bg));
            } else {
                log.push("bodygroup name: skipped (too long)".to_string());
            }
        }
    }
    if let Some((idx, group, min, max)) = opts.hitbox {
        {
            // v44-47 and TF52/53 records are also 68 bytes with
            // group/min/max at the same offsets (SourceMdlFile36/37
            // and SourceMdlFile52/53 layouts).
            let r = Reader::new(&data);
            let set_off = r.u32_at(176) as usize;
            let mut applied = false;
            if set_off != 0 && set_off + 12 <= data.len() {
                let count = r.i32_at(set_off + 4);
                let rel = r.i32_at(set_off + 8);
                let rec = (set_off as i32 + rel) as usize + idx * 68;
                if idx < count.max(0) as usize && rec + 32 <= data.len() {
                    put_i32(&mut data, rec + 4, group);
                    for c in 0..3 {
                        put_f32(&mut data, rec + 8 + c * 4, min[c]);
                        put_f32(&mut data, rec + 20 + c * 4, max[c]);
                    }
                    applied = true;
                }
            }
            log.push(if applied {
                format!("hitbox {} patched (group {})", idx, group)
            } else {
                "hitbox edit: skipped (index out of range)".to_string()
            });
        }
    }
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(output, &data)?;
    Ok(log)
}


/// Output path used by the Patch form: `<stem>_patched.mdl` in the same
/// folder as the input.
pub fn patched_output_path(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "model".to_string());
    input.with_file_name(format!("{}_patched.mdl", stem))
}

fn collect_mdl(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            if recursive {
                collect_mdl(&p, true, out)?;
            }
        } else if p
            .extension()
            .map(|e| e.eq_ignore_ascii_case("mdl"))
            .unwrap_or(false)
        {
            // Do not re-patch outputs of a previous Patch run.
            let stem = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if !stem.ends_with("_patched") {
                out.push(p);
            }
        }
    }
    Ok(())
}

/// Patch a single MDL or a folder (optionally recursively), mirroring
/// PatchMode InputOptions File / Folder / Folder and subfolders.
/// Returns (input, output, log) for each patched model.
pub fn patch_input(
    input: &Path,
    recursive: bool,
    opts: &PatchOptions,
) -> Result<Vec<(PathBuf, PathBuf, Vec<String>)>> {
    let mut results = Vec::new();
    if input.is_dir() {
        let mut files = Vec::new();
        collect_mdl(input, recursive, &mut files)?;
        if files.is_empty() {
            anyhow::bail!("no .mdl files found in {}", input.display());
        }
        for f in files {
            let out = patched_output_path(&f);
            let log = patch_mdl(&f, &out, opts)?;
            results.push((f, out, log));
        }
    } else {
        let out = patched_output_path(input);
        let log = patch_mdl(input, &out, opts)?;
        results.push((input.to_path_buf(), out, log));
    }
    Ok(results)
}
