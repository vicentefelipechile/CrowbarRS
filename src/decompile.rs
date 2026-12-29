use crate::mdl::{FlexRule, Mdl};

/// Format like the ++ ("0.######"): up to 6 decimals, trimmed.
fn fmt_f(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let s = format!("{:.6}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_string() } else { s.to_string() }
}

fn fmt_round2(v: f32) -> String {
    fmt_f(((v as f64) * 100.0).round() / 100.0)
}

fn fmt_round3(v: f32) -> String {
    fmt_f(((v as f64) * 1000.0).round() / 1000.0)
}

/// Source QC flex names are identifiers in expressions. Models exported from
/// Blender/DMX often contain spaces or punctuation (":3", "Tongue out 1"),
/// which studiomdl++ rejects in localvar/%rule lines. Keep valid identifiers
/// untouched and sanitize only invalid ones, ensuring uniqueness per table.
fn sanitize_flex_ident(name: &str) -> String {
    let mut out = String::new();
    let mut last_us = false;
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
            last_us = false;
        } else if !last_us {
            out.push('_');
            last_us = true;
        }
    }
    while out.starts_with('_') {
        out.remove(0);
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() {
        out.push_str("flex");
    }
    if out.as_bytes()[0].is_ascii_digit() {
        out.insert_str(0, "f_");
    }
    out
}

fn unique_flex_names(names: &[String]) -> Vec<String> {
    let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut out = Vec::with_capacity(names.len());
    for n in names {
        let base = sanitize_flex_ident(n);
        let mut cand = base.clone();
        let mut i = 2usize;
        while !used.insert(cand.to_lowercase()) {
            cand = format!("{}_{}", base, i);
            i += 1;
        }
        out.push(cand);
    }
    out
}

/// Corrective animation SMDs in the ++ keep only root-bone lines
/// (onlyWriteCorrectiveAnimationRootBones). studiomdl++ segfaults on
/// that form, so non-root bones are written as identity instead —
/// semantically identical for subtract purposes (absent = identity).
fn filter_root_bones(smd: &str, mdl: &Mdl) -> String {
    let roots: std::collections::HashSet<usize> = mdl
        .bones
        .iter()
        .enumerate()
        .filter(|(_, b)| b.parent < 0)
        .map(|(i, _)| i)
        .collect();
    let mut out = String::new();
    let mut in_skeleton = false;
    for line in smd.lines() {
        let t = line.trim();
        if t == "skeleton" {
            in_skeleton = true;
        } else if t == "end" && in_skeleton {
            in_skeleton = false;
            out.push_str(line);
            out.push('\n');
            continue;
        }
        if in_skeleton && !t.starts_with("time") {
            let parts: Vec<&str> = t.split_whitespace().collect();
            let first = parts.first().copied().unwrap_or("");
            match first.parse::<usize>() {
                Ok(idx) if roots.contains(&idx) => {
                    // Crowbar++ corrective root-bone SMDs keep the root
                    // rotation but force the root position to zero (the
                    // subtract step would otherwise cancel the root motion
                    // of delta sequences like player "proportions").
                    let rot = if parts.len() >= 7 {
                        format!("{} {} {}", parts[4], parts[5], parts[6])
                    } else {
                        "0.000000 0.000000 0.000000".to_string()
                    };
                    out.push_str(&format!(
                        "{}  0.000000 0.000000 0.000000  {}\n",
                        idx, rot
                    ));
                    continue;
                }
                Ok(_) => {
                    // Only root bones belong in the corrective SMD.
                    continue;
                }
                _ => {}
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn fmt_n0(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// AccessedBytesDebugFile format from the ++: file size followed by
/// tab-indented "start - end description" ranges.
pub fn write_accessed_bytes_debug(
    path: &Path,
    file_size: usize,
    ranges: &[(usize, usize, String)],
) -> Result<()> {
    let mut s = String::from(
        "// Created by CrowbarRS accessed-bytes debug file\n====== File Size ======\n",
    );
    s.push_str(&fmt_n0(file_size));
    s.push_str("\n====== File Seek Log ======\n");
    for (start, end, desc) in ranges {
        s.push_str(&format!(
            "\t{} - {} {}\n",
            fmt_n0(*start),
            fmt_n0(*end),
            desc
        ));
    }
    s.push_str("========================\n");
    std::fs::write(path, s)?;
    Ok(())
}

/// DecompileStricterFormat option: non-strict SMDs indent `time` lines.
fn apply_time_format(text: String, stricter: bool) -> String {
    if stricter {
        text
    } else {
        text.replace("\ntime ", "\n  time ")
    }
}

/// DecompileQcUseMixedCaseForKeywords option (keyword casing in QC).
fn apply_mixed_case(qc: &str) -> String {
    let pairs: [(&str, &str); 38] = [
        ("modelname", "ModelName"),
        ("shadowlod", "ShadowLOD"),
        ("collisionmodel", "CollisionModel"),
        ("collisionjoints", "CollisionJoints"),
        ("jointcontents", "JointContents"),
        ("surfaceprop", "SurfaceProp"),
        ("cdmaterials", "CDMaterials"),
        ("poseparameter", "PoseParameter"),
        ("ikautoplaylock", "IKAutoPlayLock"),
        ("ikchain", "IKChain"),
        ("weightlist", "WeightList"),
        ("includemodel", "IncludeModel"),
        ("illumposition", "IllumPosition"),
        ("skipboneinbbox", "SkipBoneInBBox"),
        ("bodygroup", "BodyGroup"),
        ("animation", "Animation"),
        ("attachment", "Attachment"),
        ("contents", "Contents"),
        ("keyvalues", "KeyValues"),
        ("hboxset", "HBoxSet"),
        ("staticprop", "StaticProp"),
        ("bbox", "BBox"),
        ("cbox", "CBox"),
        ("lod", "LOD"),
        ("opaque", "Opaque"),
        ("mostlyopaque", "MostlyOpaque"),
        ("obsolete", "Obsolete"),
        ("casttextureshadows", "CastTextureShadows"),
        ("donotcastshadows", "DoNotCastShadows"),
        ("ambientboost", "AmbientBoost"),
        ("noforcedfade", "NoForcedFade"),
        ("forcephonemecrossfade", "ForcePhonemeCrossFade"),
        ("eyeposition", "EyePosition"),
        ("texturegroup", "TextureGroup"),
        ("definebone", "DefineBone"),
        ("proceduralbones", "ProceduralBones"),
        ("include", "Include"),
        ("declaresequence", "DeclareSequence"),
    ];
    let mut out = qc.to_string();
    for (lower, mixed) in pairs {
        out = out.replace(&format!("\n${}", lower), &format!("\n${}", mixed));
    }
    out
}

/// Depth of the subtree below a bone (for main-child selection).
fn subtree_depth(
    bones: &[crate::mdl::Bone],
    idx: usize,
    memo: &mut std::collections::HashMap<usize, usize>,
) -> usize {
    if let Some(d) = memo.get(&idx) {
        return *d;
    }
    memo.insert(idx, 0);
    let mut best = 0usize;
    for (i, b) in bones.iter().enumerate() {
        if b.parent == idx as i32 {
            best = best.max(1 + subtree_depth(bones, i, memo));
        }
    }
    memo.insert(idx, best);
    best
}

/// Trailing `ikrule ...` options for an $animation line, following
/// WriteCmdListOptions in the decompiled Crowbar++.
fn ikrule_suffix(mdl: &Mdl, rule: &crate::mdl::IkRule, frame_count: i32) -> String {
    let chain_name = match mdl.ik_chains.get(rule.chain as usize) {
        Some(c) => c.name.clone(),
        None => return String::new(),
    };
    let mut s = format!(" ikrule \"{}\"", chain_name.replace('"', "'"));
    match rule.rule_type {
        1 => {
            let bname = if rule.bone >= 0 {
                mdl.bones
                    .get(rule.bone as usize)
                    .map(|b| b.name.clone())
                    .unwrap_or_default()
            } else {
                String::new()
            };
            s.push_str(&format!(" touch \"{}\"", bname.replace('"', "'")));
        }
        3 => s.push_str(" footstep"),
        4 => s.push_str(" release"),
        5 => s.push_str(&format!(
            " attachment \"{}\"",
            rule.attachment_name.replace('"', "'")
        )),
        6 => s.push_str(" unlatch"),
        _ => {}
    }
    let n = (frame_count - 1).max(0) as i64;
    let wrap = |v: f32| -> i64 {
        if n <= 0 {
            return 0;
        }
        let mut x = (v * n as f32).round() as i64;
        while x > n {
            x -= n;
        }
        x
    };
    let e = crate::smd::quat_to_euler_degrees(rule.quat);
    s.push_str(&format!(
        " contact {} fakeorigin {} {} {} fakerotate {} {} {} floor {} height {} radius {} range {} {} {} {} target {}",
        wrap(rule.contact),
        fmt_round2(rule.pos[0]),
        fmt_round2(rule.pos[1]),
        fmt_round2(rule.pos[2]),
        fmt_round2(e[0]),
        fmt_round2(e[1]),
        fmt_round2(e[2]),
        fmt_round2(rule.floor),
        fmt_round2(rule.height),
        fmt_round2(rule.radius),
        wrap(rule.influence[0]),
        wrap(rule.influence[1]),
        wrap(rule.influence[2]),
        wrap(rule.influence[3]),
        rule.slot
    ));
    s
}

/// Jigglebone constraint lines (WriteJiggleBoneConstraints in the ++).
fn jiggle_constraints(qc: &mut String, j: &crate::mdl::JiggleBone) {
    let deg = |v: f32| fmt_f((v as f64) * 180.0 / std::f64::consts::PI);
    if j.flags & 8 != 0 {
        qc.push_str(&format!(
            "\t\tpitch_constraint {} {}\n",
            deg(j.min_pitch),
            deg(j.max_pitch)
        ));
        qc.push_str(&format!("\t\tpitch_friction {}\n", fmt_f(j.pitch_friction as f64)));
        qc.push_str(&format!("\t\tpitch_bounce {}\n", fmt_f(j.pitch_bounce as f64)));
    }
    if j.flags & 4 != 0 {
        qc.push_str(&format!(
            "\t\tyaw_constraint {} {}\n",
            deg(j.min_yaw),
            deg(j.max_yaw)
        ));
        qc.push_str(&format!("\t\tyaw_friction {}\n", fmt_f(j.yaw_friction as f64)));
        qc.push_str(&format!("\t\tyaw_bounce {}\n", fmt_f(j.yaw_bounce as f64)));
    }
    if j.flags & 0x10 != 0 {
        qc.push_str(&format!("\t\tangle_constraint {}\n", deg(j.angle_limit)));
    }
}

/// GetContentsFlags from the decompiled Crowbar++.
fn contents_flags(flags: i32) -> String {
    let mut s = String::new();
    if flags & 8 != 0 {
        s.push_str(" \"grate\"");
    }
    if flags & 0x2000000 != 0 {
        s.push_str(" \"monster\"");
    }
    if flags & 0x20000000 != 0 {
        s.push_str(" \"ladder\"");
    }
    if flags & 1 != 0 {
        s.push_str(" \"solid\"");
    }
    if s.is_empty() {
        s.push_str(" \"notsolid\"");
    }
    s
}

/// Re-indent a keyvalues block by brace depth (WriteKeyValues in the ++).
fn format_keyvalues(text: &str) -> String {
    let mut t = text.trim_start().to_string();
    if let Some(rest) = t.strip_prefix("mdlkeyvalue\n") {
        t = rest.to_string();
    } else if let Some(rest) = t.strip_prefix("\"mdlkeyvalue\"") {
        t = rest.to_string();
    }
    let t = t.trim_start();
    if t.is_empty() {
        return String::new();
    }
    let body = if t.starts_with('{') {
        t.to_string()
    } else {
        format!("{{\n{}\n}}", t.trim_end())
    };
    let mut out = String::new();
    let mut depth = 0i32;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('}') {
            depth -= 1;
        }
        for _ in 0..depth.max(0) {
            out.push('\t');
        }
        out.push_str(trimmed);
        out.push('\n');
        let rest = if let Some(r) = trimmed.strip_prefix('}') {
            r
        } else {
            trimmed
        };
        for ch in rest.chars() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
            }
        }
    }
    out
}

/// ConvertRotationMatrixToDegrees from the decompiled Crowbar++.
fn convert_rotation_matrix_to_degrees(
    m0: f64,
    m1: f64,
    m2: f64,
    m3: f64,
    m4: f64,
    m5: f64,
    m8: f64,
) -> (f64, f64, f64) {
    let m2 = m2.clamp(-1.0, 1.0);
    let angle_y_rad = -m2.round6().asin();
    let cos_y = angle_y_rad.cos();
    let angle_y = angle_y_rad * 180.0 / std::f64::consts::PI;
    if cos_y.abs() > 0.005 {
        let angle_x =
            (-m5.round6()).atan2(m8.round6()) * 180.0 / std::f64::consts::PI;
        let angle_z =
            (-m1.round6()).atan2(m0.round6()) * 180.0 / std::f64::consts::PI;
        (angle_x, angle_y, angle_z)
    } else {
        let angle_z = m3.round6().atan2(m4.round6()) * 180.0 / std::f64::consts::PI;
        (0.0, angle_y, angle_z)
    }
}

trait Round6 {
    fn round6(self) -> f64;
}
impl Round6 for f64 {
    fn round6(self) -> f64 {
        (self * 1e6).round() / 1e6
    }
}
impl Round6 for &f64 {
    fn round6(self) -> f64 {
        ((*self) * 1e6).round() / 1e6
    }
}

/// Flex rule expression evaluation following Common.GetFlexRule in the
/// decompiled Crowbar++ (ops 1-8, 13-16). Returns None for unsupported
/// ops (17+ are DMX approximations in the ++).
#[allow(dead_code)]
fn flex_rule_expression(mdl: &Mdl, rule: &FlexRule) -> Option<String> {
    #[derive(Clone)]
    struct E(String, i32);
    let mut stack: Vec<E> = Vec::new();
    let ctrl_name = |idx: i32| -> Option<String> {
        mdl.flex_controllers.get(idx as usize).map(|c| c.name.clone())
    };
    let desc_name = |idx: i32| -> Option<String> {
        mdl.flex_descs.get(idx as usize).cloned()
    };
    fn paren(e: &E, min_prec: i32) -> String {
        if e.1 >= min_prec {
            e.0.clone()
        } else {
            format!("({})", e.0)
        }
    }
    for op in &rule.ops {
        match op.op {
            1 => stack.push(E(fmt_f(op.value as f64), 10)),
            2 => stack.push(E(ctrl_name(op.index)?, 10)),
            3 => stack.push(E(format!("%{}", desc_name(op.index)?), 10)),
            4 => {
                let r = stack.pop()?;
                let l = stack.pop()?;
                stack.push(E(format!("{} + {}", l.0, r.0), 1));
            }
            5 => {
                if stack.len() >= 2 {
                    let r = stack.pop().unwrap();
                    let l = stack.pop().unwrap();
                    stack.push(E(format!("{} - {}", l.0, r.0), 1));
                } else {
                    let a = stack.pop()?;
                    stack.push(E(format!("-({})", a.0), 10));
                }
            }
            6 => {
                let r = stack.pop()?;
                let l = stack.pop()?;
                stack.push(E(format!("{} * {}", paren(&l, 2), paren(&r, 2)), 2));
            }
            7 => {
                let r = stack.pop()?;
                let l = stack.pop()?;
                stack.push(E(format!("{} / {}", paren(&l, 2), paren(&r, 2)), 2));
            }
            8 => {
                let a = stack.pop()?;
                stack.push(E(format!("-({})", a.0), 10));
            }
            13 => {
                let r = stack.pop()?;
                let l = stack.pop()?;
                stack.push(E(format!("max({}, {})", paren(&l, 5), paren(&r, 5)), 5));
            }
            14 => {
                let r = stack.pop()?;
                let l = stack.pop()?;
                stack.push(E(format!("min({}, {})", paren(&l, 5), paren(&r, 5)), 5));
            }
            15 => {
                let n = ctrl_name(op.index)?;
                stack.push(E(format!("(1 - (min(max({} + 1, 0), 1)))", n), 5));
            }
            16 => {
                let n = ctrl_name(op.index)?;
                stack.push(E(format!("(min(max({}, 0), 1))", n), 5));
            }
            _ => return None,
        }
    }
    if stack.len() == 1 {
        Some(stack.pop().unwrap().0)
    } else {
        None
    }
}
use crate::reader::Reader;
use crate::smd;
use crate::vtx;
use crate::vvd::Vvd;
use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

pub struct DecompileResult {
    pub qc_path: PathBuf,
    pub smd_path: PathBuf,
    /// Reference SMDs of the default bodygroup selection (model 0 of
    /// every bodypart), in bodypart order.
    pub default_smd_paths: Vec<PathBuf>,
    /// LOD0 reference SMDs for every bodygroup model:
    /// `bodygroup_smd_paths[bodypart][model]`.
    pub bodygroup_smd_paths: Vec<Vec<PathBuf>>,
    /// Reference SMDs for every bodygroup model and LOD:
    /// `lod_smd_paths[bodypart][model][lod]`.
    pub lod_smd_paths: Vec<Vec<Vec<PathBuf>>>,
    pub triangle_count: usize,
    pub vertex_count: usize,
    pub physics_faces: usize,
}

fn model_relative_name(mdl_path: &Path) -> String {
    let comps: Vec<String> = mdl_path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    if let Some(pos) = comps
        .iter()
        .position(|c| c.eq_ignore_ascii_case("models"))
    {
        if pos + 1 < comps.len() {
            return comps[pos + 1..].join("/");
        }
    }
    mdl_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "model.mdl".to_string())
}

fn material_names_for(
    mdl: &Mdl,
    flat: &[i32],
    mesh_count: usize,
    remove_path: bool,
) -> Vec<String> {
    (0..mesh_count)
        .map(|i| {
            let idx = flat.get(i).copied().unwrap_or(0);
            let tex = mdl
                .textures
                .get(idx as usize)
                .cloned()
                .unwrap_or_default();
            if !remove_path {
                let full = tex
                    .replace('/', "\\")
                    .rsplit_once('.')
                    .map(|(a, _)| a.to_string())
                    .unwrap_or_else(|| tex.replace('/', "\\"));
                if !full.is_empty() {
                    return full;
                }
            }
            let stem = tex
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("")
                .rsplit('.')
                .last()
                .unwrap_or("");
            // texture name field in MDL is the .vtf name without directory;
            // use its basename without extension
            let base = tex.rsplit(['/', '\\']).next().unwrap_or("");
            let base = base.rsplit_once('.').map(|(a, _)| a).unwrap_or(base);
            let chosen = if base.is_empty() { stem } else { base };
            if chosen.is_empty() {
                "default".to_string()
            } else {
                chosen.to_string()
            }
        })
        .collect()
}

/// Keep only the material columns that differ between skin families
/// (Crowbar++ GetSkinFamiliesOfChangedMaterials). Used by
/// DecompileQcOnlyChangedMaterialsInTextureGroupLinesIsChecked.
pub fn changed_skin_families(families: &[Vec<String>]) -> Vec<Vec<String>> {
    if families.len() <= 1 {
        return families.to_vec();
    }
    let cols = families[0].len();
    let changed: Vec<usize> = (0..cols)
        .filter(|&j| families[1..].iter().any(|r| r.get(j) != families[0].get(j)))
        .collect();
    families
        .iter()
        .map(|r| changed.iter().filter_map(|&j| r.get(j).cloned()).collect())
        .collect()
}

fn dotless(name: &str) -> String {
    name.split_once('.')
        .map(|(_, rest)| rest.to_string())
        .unwrap_or_else(|| name.to_string())
}

/// VRD procedural bones file (SourceVrdFile49): <helper>/<trigger>
/// for quat-interp bones (type 2) and <aimconstraint>/<aimvector>/
/// <upvector>/<basepos> for aim-at bones (types 3-4).
pub fn write_vrd_text(mdl: &Mdl) -> String {
    let mut out = String::from("// Created by CrowbarRS\n");
    let bone_name = |idx: i32| -> String {
        if idx >= 0 {
            mdl.bones
                .get(idx as usize)
                .map(|b| dotless(&b.name))
                .unwrap_or_default()
        } else {
            String::new()
        }
    };
    for b in &mdl.bones {
        if b.proc_offset == 0 {
            continue;
        }
        if b.proc_type == 2 {
            if let Some(q) = &b.quat_interp {
                let parent = bone_name(b.parent);
                let control = bone_name(q.control_bone);
                let control_parent = if q.control_bone >= 0 {
                    mdl.bones
                        .get(q.control_bone as usize)
                        .map(|cb| bone_name(cb.parent))
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                out.push_str(&format!(
                    "\n<helper> {} {} {} {}\n<basepos> 0 0 0\n",
                    dotless(&b.name),
                    parent,
                    control_parent,
                    control
                ));
                for t in &q.triggers {
                    let inv = if t.inverse_tolerance_angle.abs() > 1e-12 {
                        (1.0f32 / t.inverse_tolerance_angle).to_degrees()
                    } else {
                        0.0
                    };
                    let et = crate::smd::quat_to_euler_degrees(t.trigger);
                    let eq = crate::smd::quat_to_euler_degrees(t.quat);
                    out.push_str(&format!(
                        "<trigger> {} {} {} {} {} {} {} {} {} {}\n",
                        fmt_f(inv as f64),
                        fmt_f(et[0] as f64),
                        fmt_f(et[1] as f64),
                        fmt_f(et[2] as f64),
                        fmt_f(eq[0] as f64),
                        fmt_f(eq[1] as f64),
                        fmt_f(eq[2] as f64),
                        fmt_f(t.pos[0] as f64),
                        fmt_f(t.pos[1] as f64),
                        fmt_f(t.pos[2] as f64),
                    ));
                }
            }
        } else if b.proc_type == 3 || b.proc_type == 4 {
            if let Some(a) = &b.aim_at {
                let target = if b.proc_type == 3 {
                    bone_name(a.aim_bone_or_attachment_index)
                } else {
                    mdl.attachments
                        .get(a.aim_bone_or_attachment_index as usize)
                        .map(|at| dotless(&at.name))
                        .unwrap_or_default()
                };
                out.push_str(&format!(
                    "\n<aimconstraint> {} {} {}\n<aimvector> {} {} {}\n<upvector> {} {} {}\n<basepos> {} {} {}\n",
                    dotless(&b.name),
                    bone_name(a.parent_bone),
                    target,
                    fmt_f(a.aim[0] as f64),
                    fmt_f(a.aim[1] as f64),
                    fmt_f(a.aim[2] as f64),
                    fmt_f(a.up[0] as f64),
                    fmt_f(a.up[1] as f64),
                    fmt_f(a.up[2] as f64),
                    fmt_f(a.base_pos[0] as f64),
                    fmt_f(a.base_pos[1] as f64),
                    fmt_f(a.base_pos[2] as f64),
                ));
            }
        }
    }
    out
}

/// DeclareSequence QCI (WriteQciDeclareSequenceLines):
/// `$declaresequence "<name>"` for each sequence.
pub fn declare_sequence_qci_text(mdl: &Mdl, mixed_case: bool) -> String {
    let mut out = String::from("// Created by CrowbarRS\n\n");
    for s in &mdl.sequences {
        out.push_str(&format!("$declaresequence \"{}\"\n", s.replace('"', "'")));
    }
    if mixed_case {
        apply_mixed_case(&out)
    } else {
        out
    }
}

fn brace_delta(line: &str) -> i32 {
    let mut d = 0i32;
    for c in line.chars() {
        if c == '{' {
            d += 1;
        } else if c == '}' {
            d -= 1;
        }
    }
    d
}

/// DecompileGroupIntoQciFiles: move QC groups (flex/lod/box/bone/
/// animation/collision) into `<stem>_<group>.qci` files and leave
/// `$include "<file>"` lines in the main QC.
pub fn split_qc_into_qci_files(
    qc: &str,
    out_dir: &Path,
    stem: &str,
    mixed_case: bool,
) -> Result<String> {
    let lines: Vec<&str> = qc.lines().collect();
    let mut main: Vec<String> = Vec::new();
    let mut started: Vec<&'static str> = Vec::new();
    let mut groups: Vec<(&'static str, Vec<String>)> = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim_start();
        let group: Option<&'static str> = if t.starts_with("$collisionmodel")
            || t.starts_with("$collisionjoints")
        {
            Some("collision")
        } else if t.starts_with("$flexfile")
            || t.starts_with("$flexcontroller")
            || t.starts_with("$flexrule")
            || t.starts_with("$weightlist")
        {
            Some("flex")
        } else if t.starts_with("$sequence")
            || t.starts_with("$animation")
            || t.starts_with("$includemodel")
        {
            Some("animation")
        } else if t.starts_with("$definebone") {
            Some("bone")
        } else if t.starts_with("$bbox") || t.starts_with("$cbox") {
            Some("box")
        } else if t.starts_with("$lod") || t.starts_with("$shadowlod") {
            Some("lod")
        } else {
            None
        };
        if let Some(g) = group {
            let mut block: Vec<String> = vec![line.to_string()];
            let mut depth = brace_delta(line);
            i += 1;
            // Multi-line block either opens on this line or on the next.
            if depth == 0 && i < lines.len() && lines[i].trim_start().starts_with('{') {
                depth = 0;
            }
            while (depth > 0 || (block.len() == 1 && i < lines.len() && lines[i].trim_start().starts_with('{')))
                && i < lines.len()
            {
                let l = lines[i];
                block.push(l.to_string());
                depth += brace_delta(l);
                i += 1;
                if depth <= 0 && block.last().map(|x| x.trim() == "}").unwrap_or(false) {
                    break;
                }
            }
            if !started.contains(&g) {
                started.push(g);
                groups.push((g, Vec::new()));
                let include = match g {
                    "box" => format!("// $include \"{}_{}.qci\"", stem, g),
                    "flex" => format!("\t$include \"{}_{}.qci\"", stem, g),
                    _ => format!("$include \"{}_{}.qci\"", stem, g),
                };
                main.push(include);
            }
            if let Some((_, v)) = groups.iter_mut().find(|(gg, _)| *gg == g) {
                v.extend(block);
            }
            continue;
        }
        main.push(line.to_string());
        i += 1;
    }
    let mut main_out = main.join("\n");
    main_out.push('\n');
    for (g, glines) in groups {
        let mut txt = glines.join("\n");
        txt.push('\n');
        if mixed_case {
            txt = apply_mixed_case(&txt);
        }
        std::fs::write(out_dir.join(format!("{}_{}.qci", stem, g)), txt)?;
    }
    Ok(main_out)
}

fn companion_vtx(dir: &Path, stem: &str) -> Result<PathBuf> {
    for cand in [
        format!("{}.dx90.vtx", stem),
        format!("{}.dx80.vtx", stem),
        format!("{}.sw.vtx", stem),
        format!("{}.vtx", stem),
    ] {
        let p = dir.join(&cand);
        if p.exists() {
            return Ok(p);
        }
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            if name.to_lowercase().starts_with(&stem.to_lowercase())
                && name.to_lowercase().ends_with(".vtx")
            {
                return Ok(p);
            }
        }
    }
    bail!("no VTX companion found next to the MDL")
}

/// Decompile one MDL (with its VTX/VVD companions) to a QC + reference
/// SMD in `out_dir`. This is the Crowbar++ Decompile mode core port.
pub fn decompile_model(mdl_path: &Path, out_dir: &Path) -> Result<DecompileResult> {
    let settings = crate::settings::load_settings();
    decompile_model_with_settings(mdl_path, out_dir, &settings)
}

/// Decompile with explicit settings (used by CLI overrides and tests to
/// exercise the Crowbar++ output toggles).
pub fn decompile_model_with_settings(
    mdl_path: &Path,
    out_dir: &Path,
    settings: &crate::settings::Settings,
) -> Result<DecompileResult> {
    let mdl_data = std::fs::read(mdl_path)?;
    let override_v = if settings.decompile_override_version > 0 {
        Some(settings.decompile_override_version)
    } else {
        None
    };
    let mdl = Mdl::parse_with_override(&mdl_data, override_v)?;
    let stem = mdl_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "model".to_string());
    // DecompileFolderForEachModel: each model gets its own subfolder.
    let effective_out = if settings.folder_for_each_model {
        out_dir.join(&stem)
    } else {
        out_dir.to_path_buf()
    };
    let out_dir = effective_out.as_path();
    std::fs::create_dir_all(out_dir)?;
    if mdl.version == 10 {
        return crate::goldsrc::decompile_with_settings(mdl_path, out_dir, &mdl, settings);
    }
    // DecompilePrefixFileNamesWithModelName: prefix mesh file names
    // with the model name when on (default keeps the ;; current naming).
    let file_prefix = if settings.prefix_file_names_with_model_name {
        format!("{}_", stem)
    } else {
        String::new()
    };
    let dir = mdl_path.parent().unwrap_or(Path::new("."));
    // External .ani animation blocks (SourceAniFile49/52).
    let ani_data = if !mdl.anim_blocks.is_empty() {
        std::fs::read(dir.join(format!("{}.ani", stem))).ok()
    } else {
        None
    };
    let vtx_path = companion_vtx(dir, &stem)?;
    let legacy_source = (27..=37).contains(&mdl.version);
    let vtx_data = std::fs::read(&vtx_path)?;
    let (vvd, all_models) = if legacy_source {
        // Old Source (v27-37): vertexes live in the MDL and the VTX
        // companion is the v6 layout; there is no VVD file.
        let mut lod_counts = [0i32; 8];
        lod_counts[0] = mdl.legacy_vertices.len() as i32;
        let vvd = Vvd {
            extra_datas: Vec::new(),
            lod_count: 1,
            lod_vertex_counts: lod_counts,
            vertices: mdl.legacy_vertices.clone(),
            fixups: Vec::new(),
        };
        let models = vtx::parse06(&vtx_data).unwrap_or_default();
        (vvd, models)
    } else {
        let vvd_path = dir.join(format!("{}.vvd", stem));
        let vvd_data = std::fs::read(&vvd_path)?;
        let vvd = Vvd::parse(&vvd_data, mdl.version)?;
        let models =
            vtx::parse_all(&vtx_data, (52..=59).contains(&mdl.version)).unwrap_or_default();
        (vvd, models)
    };
    let bp_slots: usize = (0..mdl.body_parts.len().max(all_models.len()))
        .map(|i| {
            let a = mdl.body_parts.get(i).map(|b| b.models.len()).unwrap_or(0);
            let b = all_models.get(i).map(|m| m.len()).unwrap_or(0);
            a.max(b)
        })
        .sum();
    let max_lods = all_models
        .iter()
        .flatten()
        .map(|m| m.lods.len())
        .max()
        .unwrap_or(1);
    let _ = (bp_slots, max_lods);
    // SourceFileNamesModule registry (Main.TheApp.SmdFileNames): unique
    // SMD names for the whole decompile run.
    let mut smd_names = crate::filenames::SmdNameRegistry::new();
    let mut tri_count = 0usize;
    let mut ref_files_by_bp: Vec<Vec<String>> = Vec::new();
    let mut lod_files_by_bp: Vec<Vec<Vec<String>>> = Vec::new();
    let mut lod_groups: Vec<(f32, Vec<(String, String)>)> = Vec::new();
    let mut shadow_pairs: Vec<(String, String)> = Vec::new();
    let mut smd_path = out_dir.join(format!("{}reference.smd", file_prefix));
    let bp_total = mdl.body_parts.len().max(all_models.len());
    // Crowbar++ SourceModel49 accumulates vertex counts across ALL bodyparts
    // and models (not per bodypart). VVD vertices are ordered globally.
    let mut global_model_vertex_start: i32 = 0;
    for bi in 0..bp_total {
        let mdl_bp = mdl.body_parts.get(bi);
        let slots = mdl_bp.map(|b| b.models.len()).unwrap_or(0).max(
            all_models
                .get(bi)
                .map(|m| m.len())
                .unwrap_or(0),
        );
        let mut refs = Vec::new();
        let mut model_lods: Vec<Vec<String>> = Vec::new();
        for mi in 0..slots.max(1) {
            let vtx_model = all_models.get(bi).and_then(|m| m.get(mi));
            let lod_count = vtx_model.map(|m| m.lods.len()).unwrap_or(1).max(1);
            let body_model_name = mdl_bp
                .and_then(|b| b.models.get(mi))
                .map(|m| m.name.clone())
                .unwrap_or_default();
            let mut ref_name = String::new();
            let mut lod_names: Vec<String> = Vec::new();
            let flat: Vec<i32> = mdl_bp
                .and_then(|b| b.models.get(mi))
                .map(|m| m.mesh_materials.clone())
                .unwrap_or_default();
            for lod_idx in 0..lod_count {
                let lod = vtx_model.and_then(|m| m.lods.get(lod_idx));
                // VTX original indexes are per-mesh: add the MDL mesh
                // vertexIndexStart and the bodypart vertex start.
                let mesh_starts: Vec<i32> = mdl_bp
                    .and_then(|b| b.models.get(mi))
                    .map(|m| m.mesh_vertex_starts.clone())
                    .unwrap_or_default();
                let meshes: Vec<crate::vtx::MeshTris> = lod
                    .map(|l| {
                        l.meshes
                            .iter()
                            .enumerate()
                            .map(|(mei, mesh)| {
                                let off = global_model_vertex_start
                                    + mesh_starts.get(mei).copied().unwrap_or(0);
                                crate::vtx::MeshTris {
                                    tris: mesh
                                        .tris
                                        .iter()
                                        .map(|t| {
                                            [
                                                (t[0] as i32 + off).max(0) as u32,
                                                (t[1] as i32 + off).max(0) as u32,
                                                (t[2] as i32 + off).max(0) as u32,
                                            ]
                                        })
                                        .collect(),
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                // Crowbar++ reference always resolves VTX LOD vertex indexes
                // against the LOD0 fixed vertex list (SetupFixedVertexes(0));
                // using fixed_by_lod(lod_idx) here mixes LOD0/LOD1 vertex
                // pools and corrupts LOD1+ SMD geometry.
                let verts = vvd.fixed_by_lod(0);
                let mats = material_names_for(
                    &mdl,
                    &flat,
                    meshes.len(),
                    settings.remove_path_from_smd_materials,
                );
                let text = apply_time_format(
                    smd::write_reference_smd(&mdl, &verts, &meshes, &mats),
                    settings.stricter_format,
                );
                let fname = crate::filenames::create_body_group_smd_file_name(
                    &mut smd_names,
                    "",
                    bi,
                    mi,
                    lod_idx,
                    &stem,
                    &body_model_name,
                    -1,
                    settings.prefix_file_names_with_model_name,
                );
                lod_names.push(fname.clone());
                if lod_idx == 0 {
                    ref_name = fname.clone();
                    tri_count += meshes.iter().map(|m| m.tris.len()).sum::<usize>();
                    if bi == 0 && mi == 0 {
                        smd_path = out_dir.join(&fname);
                    }
                }
                let write_this = if lod_idx == 0 {
                    settings.out_reference_smd
                } else {
                    settings.out_lod_smd
                };
                if write_this {
                    std::fs::write(out_dir.join(&fname), text)?;
                }
                // Extra UV channels (v44-49): one extra LOD0 SMD per
                // channel named <base>_uv<channel>.smd.
                if lod_idx == 0
                    && settings.out_reference_smd
                    && (44..=49).contains(&mdl.version)
                    && !vvd.extra_datas.is_empty()
                {
                    for (ci, extra) in vvd.extra_datas.iter().enumerate() {
                        let uv_text = apply_time_format(
                            smd::write_reference_smd_with_extra_uv(
                                &mdl,
                                &verts,
                                &meshes,
                                &mats,
                                Some(&extra.uvs),
                            ),
                            settings.stricter_format,
                        );
                        let uv_name = crate::filenames::create_body_group_smd_file_name(
                            &mut smd_names,
                            "",
                            bi,
                            mi,
                            0,
                            &stem,
                            &body_model_name,
                            ci as i32,
                            settings.prefix_file_names_with_model_name,
                        );
                        std::fs::write(out_dir.join(&uv_name), uv_text)?;
                    }
                }
                if lod_idx > 0 {
                    let switch = lod.map(|l| l.switch_point).unwrap_or(0.0);
                    if switch == -1.0 {
                        shadow_pairs.push((ref_name.clone(), fname));
                    } else if let Some(g) =
                        lod_groups.iter_mut().find(|(sw, _)| *sw == switch)
                    {
                        g.1.push((ref_name.clone(), fname));
                    } else {
                        lod_groups.push((switch, vec![(ref_name.clone(), fname)]));
                    }
                }
            }
            refs.push(ref_name);
            model_lods.push(lod_names);
            if let Some(m) = mdl_bp.and_then(|b| b.models.get(mi)) {
                global_model_vertex_start += m.vertex_count;
            }
        }
        ref_files_by_bp.push(refs);
        lod_files_by_bp.push(model_lods);
    }
    if mdl.body_parts.is_empty() && all_models.is_empty() {
        let meshes = vtx::parse_lod0_meshes(&vtx_data)?;
        let mats = material_names_for(
            &mdl,
            &[],
            meshes.len(),
            settings.remove_path_from_smd_materials,
        );
        let text = apply_time_format(
            smd::write_reference_smd(&mdl, &vvd.vertices, &meshes, &mats),
            settings.stricter_format,
        );
        let fname = format!("{}reference.smd", file_prefix);
        if settings.out_reference_smd {
            std::fs::write(out_dir.join(&fname), text)?;
        }
        ref_files_by_bp.push(vec![fname]);
    }

    // Flex shapes (VTA) per body part, following CreateFlexFrameList
    // and SourceVtaFile49 in the decompiled Crowbar++.
    struct FlexFrameData {
        desc_idx: i32,
        name: String,
        description: String,
        partner_name: Option<String>,
        first_targets: [f32; 4],
        entries: Vec<(i32, crate::mdl::MeshFlex)>,
    }
    // Body parts written with `$model` support flexfile/eyeball/mouth
    // blocks; multi-model bodygroups cannot carry per-option flexfiles with
    // the SMD/QC format, so only mark flexes from emitted $model parts as
    // directly defined by a flexfile (others become localvars in rules).
    let bp_use_model: Vec<bool> = (0..mdl.body_parts.len())
        .map(|bi| {
            let bp = &mdl.body_parts[bi];
            let refs_len = ref_files_by_bp
                .get(bi)
                .map(|v| v.len())
                .unwrap_or(0);
            let bp_has_eyeballs = bp
                .models
                .first()
                .map(|m| !m.eyeballs.is_empty())
                .unwrap_or(false);
            let bp_has_flexes = bp.models.iter().any(|m| !m.flexes.is_empty());
            refs_len <= 1
                && (bp_has_eyeballs
                    || bp_has_flexes
                    || (bi == 0
                        && (!mdl.flex_controllers.is_empty()
                            || !mdl.flex_rules.is_empty()
                            || !mdl.mouths.is_empty())))
        })
        .collect();
    let mut vta_by_bp: Vec<Option<(String, Vec<FlexFrameData>)>> = Vec::new();
    let mut used_by_flex: Vec<bool> = vec![false; mdl.flex_descs.len()];
    {
        let fixed0 = vvd.fixed_by_lod(0);
        let mut global_model_start: i32 = 0;
        for (bi, bp) in mdl.body_parts.iter().enumerate() {
            let bp_vertex_start = global_model_start;
            if !bp_use_model.get(bi).copied().unwrap_or(false) {
                for model in &bp.models {
                    global_model_start += model.vertex_count;
                }
                vta_by_bp.push(None);
                continue;
            }
            let mut frames: Vec<FlexFrameData> = Vec::new();
            let mut frame_index: std::collections::HashMap<(i32, [u32; 4]), usize> =
                std::collections::HashMap::new();
            for model in &bp.models {
                for flex in &model.flexes {
                    let key = (
                        flex.flex_desc,
                        flex.targets.map(|t| t.to_bits()),
                    );
                    let fidx = *frame_index.entry(key).or_insert_with(|| {
                        let name = mdl
                            .flex_descs
                            .get(flex.flex_desc as usize)
                            .cloned()
                            .unwrap_or_default();
                        let (description, partner_name) = if flex.partner > 0 {
                            let pn = mdl
                                .flex_descs
                                .get(flex.partner as usize)
                                .cloned()
                                .unwrap_or_default();
                            (format!("{}+{}", name, pn), Some(pn))
                        } else {
                            (name.clone(), None)
                        };
                        frames.push(FlexFrameData {
                            desc_idx: flex.flex_desc,
                            name,
                            description,
                            partner_name,
                            first_targets: flex.targets,
                            entries: Vec::new(),
                        });
                        frames.len() - 1
                    });
                    let frame = &mut frames[fidx];
                    if flex.partner > 0 {
                        if let Ok(p) = usize::try_from(flex.partner) {
                            if p < used_by_flex.len() {
                                used_by_flex[p] = true;
                            }
                        }
                    }
                    if flex.flex_desc >= 0 {
                        if let Ok(p) = usize::try_from(flex.flex_desc) {
                            if p < used_by_flex.len() {
                                used_by_flex[p] = true;
                            }
                        }
                    }
                    frame
                        .entries
                        .push((global_model_start + flex.mesh_start, flex.clone()));
                }
                global_model_start += model.vertex_count;
            }
            if frames.is_empty() {
                vta_by_bp.push(None);
                continue;
            }
            frames.sort_by_key(|fr| fr.desc_idx);
            let fname = crate::filenames::get_vta_file_name(&stem, bi);
            let mut s = String::from("version 1\nnodes\n");
            if mdl.bones.is_empty() {
                s.push_str("0 \"root\" -1\n");
            } else {
                for (i, b) in mdl.bones.iter().enumerate() {
                    let parent = if b.parent < 0 { -1 } else { b.parent };
                    s.push_str(&format!(
                        "{} \"{}\" {}\n",
                        i,
                        b.name.replace('"', "'"),
                        parent
                    ));
                }
            }
            s.push_str("end\nskeleton\ntime 0 # basis shape key\n");
            for (fi, fr) in frames.iter().enumerate() {
                s.push_str(&format!("time {} # {}\n", fi + 1, fr.description));
            }
            s.push_str("end\nvertexanimation\ntime 0 # basis shape key\n");
            // VTA basis vertices belong only to this body part's vertex
            // range (like Crowbar++ SourceVtaFile49), using global VVD
            // indices. Writing all model vertices into every bodypart VTA
            // misaligns flex data and inflates flexed vertex counts.
            let bp_vertex_end = global_model_start.max(bp_vertex_start);
            let start = bp_vertex_start.max(0) as usize;
            let end = (bp_vertex_end as usize).min(fixed0.len());
            for vi in start..end {
                let v = &fixed0[vi];
                s.push_str(&format!(
                    "{} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
                    vi, v.pos[0], v.pos[1], v.pos[2], v.normal[0], v.normal[1],
                    v.normal[2]
                ));
            }
            for (fi, fr) in frames.iter().enumerate() {
                s.push_str(&format!("time {} # {}\n", fi + 1, fr.description));
                for (start, flex) in &fr.entries {
                    for va in &flex.vert_anims {
                        let idx = (va.index as i32 + *start) as usize;
                        if let Some(v) = fixed0.get(idx) {
                            s.push_str(&format!(
                                "{} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}\n",
                                idx,
                                v.pos[0] + va.delta[0],
                                v.pos[1] + va.delta[1],
                                v.pos[2] + va.delta[2],
                                v.normal[0] + va.ndelta[0],
                                v.normal[1] + va.ndelta[1],
                                v.normal[2] + va.ndelta[2]
                            ));
                        }
                    }
                }
            }
            s.push_str("end\n");
            if settings.out_vta {
                std::fs::write(
                    out_dir.join(&fname),
                    apply_time_format(s, settings.stricter_format),
                )?;
            }
            vta_by_bp.push(Some((fname, frames)));
        }
        // Eyelid target floats (upper_right_raiser, lower_left_neutral, ...)
        // are referenced only by flex rules; when they have no VTA frame they
        // must be declared as localvar from the rule list. Do not mark them
        // used-by-flex here or studiomdl++ reports "Rule for unknown flex".
    }

    // Corrective animations (SetUpCorrectiveSubtractAnimationBlocks):
    // delta sequences (flags&4) mark their animdescs corrective.
    let mut seq_corrective: Vec<Option<String>> = vec![None; mdl.seq_details.len()];
    let mut desc_corrective: Vec<Option<String>> = vec![None; mdl.animations.len()];
    let mut corrective_descs: Vec<usize> = Vec::new();
    for (si, seq) in mdl.seq_details.iter().enumerate() {
        if seq.flags & 4 == 0 {
            continue;
        }
        for &ai16 in &seq.anim_indexes {
            if ai16 < 0 {
                continue;
            }
            let ai = ai16 as usize;
            let Some(desc) = mdl.animations.get(ai) else {
                continue;
            };
            let cname = crate::filenames::create_corrective_animation_name(&desc.name);
            if desc.name.is_empty() || desc.name.starts_with('@') {
                seq_corrective[si] = Some(cname);
            } else {
                desc_corrective[ai] = Some(cname);
            }
            if !corrective_descs.contains(&ai) {
                corrective_descs.push(ai);
            }
        }
    }
    let in_anim_subfolder = settings.bone_anim_subfolder;

    // Animation SMDs, one per animation description (SourceFileNamesModule
    // CreateAnimationSmdRelativePathFileName with the per-decompile
    // uniqueness registry).
    let anims_dir_name = crate::filenames::get_animation_smd_relative_path(&stem, in_anim_subfolder);
    let mut anim_file_of: Vec<Option<String>> = Vec::new();
    if !mdl.animations.is_empty() {
        if !anims_dir_name.is_empty() {
            std::fs::create_dir_all(out_dir.join(&anims_dir_name))?;
        }
        for desc in mdl.animations.iter() {
            let rel = crate::filenames::create_animation_smd_relative_path_file_name(
                &mut smd_names,
                "",
                &stem,
                &desc.name,
                -2,
                in_anim_subfolder,
            );
            let text = crate::anim::write_animation_smd_with_ani(
                &mdl,
                &mdl_data,
                ani_data.as_deref(),
                desc,
            )?;
            if settings.out_bone_anim_smd {
                let full = out_dir.join(&rel);
                if let Some(p) = full.parent() {
                    std::fs::create_dir_all(p)?;
                }
                std::fs::write(full, apply_time_format(text, settings.stricter_format))?;
            }
            anim_file_of.push(Some(rel));
        }
        // Corrective animation SMDs (root bones only).
        for &ai in &corrective_descs {
            let desc = &mdl.animations[ai];
            let text = crate::anim::write_animation_smd_with_ani(
                &mdl,
                &mdl_data,
                ani_data.as_deref(),
                desc,
            )?;
            let filtered = filter_root_bones(&text, &mdl);
            let rel = crate::filenames::create_corrective_animation_smd_relative_path_file_name(
                &desc.name,
                &stem,
                in_anim_subfolder,
            );
            if settings.out_bone_anim_smd {
                let full = out_dir.join(&rel);
                if let Some(p) = full.parent() {
                    std::fs::create_dir_all(p)?;
                }
                std::fs::write(full, apply_time_format(filtered, settings.stricter_format))?;
            }
        }
    }

    // Physics: parse the sibling .phy and export its SMD.
    let phy_path = dir.join(format!("{}.phy", stem));
    let mut phy_faces = 0usize;
    let mut phy_qc: Option<(String, crate::phy::Phy)> = None;
    if phy_path.exists() {
        if let Ok(phy_data) = std::fs::read(&phy_path) {
            if let Ok(phy) = crate::phy::Phy::parse(&phy_data) {
                if !phy.solids.is_empty() {
                    phy_faces = phy.face_count();
                    let fname = crate::filenames::create_physics_smd_file_name(
                        &mut smd_names,
                        "",
                        &stem,
                    );
                    let text = apply_time_format(
                        crate::phy::write_physics_smd(&mdl, &phy),
                        settings.stricter_format,
                    );
                    if settings.out_physics_smd {
                        std::fs::write(out_dir.join(&fname), text)?;
                    }
                    phy_qc = Some((fname, phy));
                }
            }
        }
    }

    let rel = model_relative_name(mdl_path);
    let rel_qc = rel.replace('/', "\\");
    let qc_flex_descs = unique_flex_names(&mdl.flex_descs);
    let raw_ctrl_names: Vec<String> = mdl.flex_controllers.iter().map(|c| c.name.clone()).collect();
    let unique_ctrl_names = unique_flex_names(&raw_ctrl_names);
    let qc_flex_ctrls: Vec<crate::mdl::FlexController> = mdl
        .flex_controllers
        .iter()
        .zip(unique_ctrl_names.into_iter())
        .map(|(c, name)| {
            let mut copy = c.clone();
            copy.name = name;
            copy.type_name = sanitize_flex_ident(&c.type_name);
            copy
        })
        .collect();
    let mut qc = String::new();
    qc.push_str("// Created by CrowbarRS\n\n");
    qc.push_str(&format!("$modelname \"{}\"\n\n", rel_qc));
    if mdl.body_parts.is_empty() {
        let f = ref_files_by_bp
            .first()
            .and_then(|v| v.first())
            .cloned()
            .unwrap_or_else(|| format!("{}_reference.smd", stem));
        qc.push_str(&format!("$bodygroup \"default\"\n{{\n\tstudio \"{}\"\n}}\n", f));
    } else {
        let mut flex_global_done = false;
        for (bi, bp) in mdl.body_parts.iter().enumerate() {
            let refs_here: Vec<String> = ref_files_by_bp
                .get(bi)
                .cloned()
                .unwrap_or_default();
            let use_model = bp_use_model.get(bi).copied().unwrap_or(false);
            if use_model {
                let first_ref = refs_here
                    .first()
                    .cloned()
                    .unwrap_or_else(|| format!("{}reference.smd", file_prefix));
                qc.push_str(&format!(
                    "$model \"{}\" \"{}\" {{\n",
                    bp.name.replace('"', "'"),
                    first_ref
                ));
            } else {
                qc.push_str(&format!("$bodygroup \"{}\"\n{{\n", bp.name.replace('"', "'")));
                for r in &refs_here {
                    qc.push_str(&format!("\tstudio \"{}\"\n", r));
                }
            }
            if use_model {
                // Eyeballs of the first model (WriteEyeballLines in the ++)
                let mut eyeball_names: Vec<String> = Vec::new();
                if let Some(first_model) = bp.models.first() {
                    for (ei, e) in first_model.eyeballs.iter().enumerate() {
                        let bone = mdl.bones.get(e.bone as usize);
                        if let Some(bone) = bone {
                            let org = crate::phy::vector_itransform(e.org, &bone.pose_to_bone);
                            let zdeg = (e.z_offset as f64).atan() * 180.0
                                / std::f64::consts::PI;
                            let ename = if ei == 0 && zdeg > 0.0 {
                                "eye_right".to_string()
                            } else if ei == 1 && zdeg < 0.0 {
                                "eye_left".to_string()
                            } else {
                                format!("eye_{}", ei)
                            };
                            let mut tex_name = "[unknown_texture]".to_string();
                            let pick = |tidx: i32| -> Option<String> {
                                mdl.textures.get(tidx as usize).map(|t| {
                                    let b = t.rsplit(['/', '\\']).next().unwrap_or(t);
                                    b.rsplit_once('.')
                                        .map(|(a, _)| a.to_string())
                                        .unwrap_or_else(|| b.to_string())
                                })
                            };
                            if e.texture >= 0 {
                                if let Some(t) = pick(e.texture) {
                                    tex_name = t;
                                }
                            }
                            if tex_name == "[unknown_texture]" {
                                for other in &first_model.eyeballs {
                                    if other.texture >= 0 {
                                        if let Some(t) = pick(other.texture) {
                                            tex_name = t;
                                            break;
                                        }
                                    }
                                }
                            }
                            eyeball_names.push(ename.clone());
                            let iris = if e.iris_scale != 0.0 {
                                1.0 / e.iris_scale as f64
                            } else {
                                0.0
                            };
                            qc.push_str(&format!(
                                "\teyeball \"{}\" \"{}\" {} {} {} \"{}\" {} {} \"iris_unused\" {}\n",
                                ename,
                                bone.name.replace('"', "'"),
                                fmt_f(org[0] as f64),
                                fmt_f(org[1] as f64),
                                fmt_f(org[2] as f64),
                                tex_name.replace('"', "'"),
                                fmt_f((e.radius * 2.0) as f64),
                                fmt_f(zdeg.round6()),
                                fmt_f(iris.round6())
                            ));
                        }
                    }
                }
                // Eyelid lines (WriteEyelidLines in the ++), using the
                // flex frames already generated for this body part.
                if let Some(first_model) = bp.models.first() {
                    if let Some(Some((vta_name, frames))) = vta_by_bp.get(bi) {
                        let find_frame = |lname: &str,
                                          target_idx: usize,
                                          target_val: f32|
                         -> usize {
                            frames
                                .iter()
                                .position(|fr| {
                                    (fr.name == lname
                                        || fr.partner_name.as_deref() == Some(lname))
                                        && fr.first_targets[target_idx] == target_val
                                })
                                .map(|p| p + 1)
                                .unwrap_or(0)
                        };
                        let split = |n: &str| -> &'static str {
                            if n.contains("right") {
                                "1"
                            } else if n.contains("left") {
                                "-1"
                            } else {
                                "0"
                            }
                        };
                        for (ei, e) in first_model.eyeballs.iter().enumerate() {
                            if e.upper_lid_flex == e.upper_flex_desc[0]
                                || e.upper_lid_flex < 0
                                || e.lower_lid_flex < 0
                            {
                                continue;
                            }
                            let ename = eyeball_names
                                .get(ei)
                                .cloned()
                                .unwrap_or_else(|| format!("eye_{}", ei));
                            let uname_orig = mdl
                                .flex_descs
                                .get(e.upper_lid_flex as usize)
                                .cloned()
                                .unwrap_or_default();
                            let uname = qc_flex_descs
                                .get(e.upper_lid_flex as usize)
                                .cloned()
                                .unwrap_or_else(|| sanitize_flex_ident(&uname_orig));
                            let lo = find_frame(&uname_orig, 0, -11.0);
                            let hi = find_frame(&uname_orig, 3, 11.0);
                            qc.push_str(&format!(
                                "\teyelid {} \"{}\" lowerer {} {} neutral 0 {} raiser {} {} split {} eyeball \"{}\"\n",
                                uname,
                                vta_name,
                                lo,
                                fmt_round2(e.upper_target[0]),
                                fmt_round2(e.upper_target[1]),
                                hi,
                                fmt_round2(e.upper_target[2]),
                                split(&uname),
                                ename
                            ));
                            let lname_orig = mdl
                                .flex_descs
                                .get(e.lower_lid_flex as usize)
                                .cloned()
                                .unwrap_or_default();
                            let lname = qc_flex_descs
                                .get(e.lower_lid_flex as usize)
                                .cloned()
                                .unwrap_or_else(|| sanitize_flex_ident(&lname_orig));
                            let lo = find_frame(&lname_orig, 0, -11.0);
                            let hi = find_frame(&lname_orig, 3, 11.0);
                            qc.push_str(&format!(
                                "\teyelid {} \"{}\" lowerer {} {} neutral 0 {} raiser {} {} split {} eyeball \"{}\"\n",
                                lname,
                                vta_name,
                                lo,
                                fmt_round2(e.lower_target[0]),
                                fmt_round2(e.lower_target[1]),
                                hi,
                                fmt_round2(e.lower_target[2]),
                                split(&lname),
                                ename
                            ));
                        }
                    }
                }
                // Mouth lines (WriteMouthLines, first body part only)
                if bi == 0 {
                    let f3 = |v: f32| fmt_f(((v as f64) * 1000.0).round() / 1000.0);
                    for (mi, m) in mdl.mouths.iter().enumerate() {
                        let fname = qc_flex_descs
                            .get(m.flex_desc as usize)
                            .cloned()
                            .unwrap_or_else(|| {
                                sanitize_flex_ident(
                                    mdl.flex_descs
                                        .get(m.flex_desc as usize)
                                        .map(|s| s.as_str())
                                        .unwrap_or(""),
                                )
                            });
                        let bname = mdl
                            .bones
                            .get(m.bone as usize)
                            .map(|b| b.name.clone())
                            .unwrap_or_default();
                        qc.push_str(&format!(
                            "\tmouth {} \"{}\" \"{}\" {} {} {}\n",
                            mi,
                            fname.replace('"', "'"),
                            bname.replace('"', "'"),
                            f3(m.forward[0]),
                            f3(m.forward[1]),
                            f3(m.forward[2])
                        ));
                    }
                }
                // $flexfile block for this body part (WriteFlexLines)
                if let Some(Some((vta_name, frames))) = vta_by_bp.get(bi) {
                    qc.push_str(&format!("\n\tflexfile \"{}\" \n\t{{\n", vta_name));
                    qc.push_str("\t\tdefaultflex frame 0\n");
                    let eyelid_descs: Vec<i32> = bp
                        .models
                        .first()
                        .map(|m| {
                            m.eyeballs
                                .iter()
                                .filter(|e| {
                                    e.upper_lid_flex != e.upper_flex_desc[0]
                                        && e.upper_lid_flex >= 0
                                        && e.lower_lid_flex >= 0
                                })
                                .flat_map(|e| [e.upper_lid_flex, e.lower_lid_flex])
                                .collect()
                        })
                        .unwrap_or_default();
                    for (fi, fr) in frames.iter().enumerate() {
                        let prefix = if eyelid_descs.contains(&fr.desc_idx) {
                            "// Already in eyelid lines: "
                        } else {
                            ""
                        };
                        if let Some(_partner) = &fr.partner_name {
                            let pair_base = sanitize_flex_ident(
                                &fr.name[..fr.name.len().saturating_sub(1)],
                            );
                            qc.push_str(&format!(
                                "\t\t{}flexpair \"{}\" 1 frame {}\n",
                                prefix,
                                pair_base,
                                fi + 1
                            ));
                        } else {
                            let fname = qc_flex_descs
                                .get(fr.desc_idx as usize)
                                .cloned()
                                .unwrap_or_else(|| sanitize_flex_ident(&fr.name));
                            qc.push_str(&format!(
                                "\t\t{}flex \"{}\" frame {}\n",
                                prefix, fname, fi + 1
                            ));
                        }
                    }
                    qc.push_str("\t}\n");
                }
                if !flex_global_done {
                    flex_global_done = true;
                // Flex controllers (WriteFlexControllerLines)
                let mut seen_ctrl: Vec<String> = Vec::new();
                for c in &qc_flex_ctrls {
                    let dup = seen_ctrl.contains(&c.name);
                    if dup {
                        qc.push_str("\t// Although in the original model, the line below is a duplicate of a line above and is commented-out to avoid problems in Source Filmmaker (and possibly other tools).\n");
                    } else {
                        seen_ctrl.push(c.name.clone());
                    }
                    // Emit every flexcontroller, including "eyes" type
                    // controllers without eyelid/eyeball options: flex rules
                    // can still reference them (e.g. eyeshine) and studiomdl
                    // rejects the QC with "unknown controller" otherwise.
                    let prefix = if dup { "//" } else { "" };
                    qc.push_str(&format!(
                        "\t{}flexcontroller {} range {} {} \"{}\"\n",
                        prefix,
                        c.type_name.replace('"', "'"),
                        fmt_f(c.min as f64),
                        fmt_f(c.max as f64),
                        c.name.replace('"', "'")
                    ));
                }
                // Flex rules (WriteFlexRuleLines): localvars + expressions
                if !mdl.flex_rules.is_empty() {
                    let mut used: Vec<usize> = Vec::new();
                    for rule in &mdl.flex_rules {
                        if rule.flex_index >= 0
                            && (rule.flex_index as usize) < mdl.flex_descs.len()
                            && !used.contains(&(rule.flex_index as usize))
                        {
                            used.push(rule.flex_index as usize);
                        }
                        for op in &rule.ops {
                            if op.op == 3
                                && op.index >= 0
                                && (op.index as usize) < mdl.flex_descs.len()
                                && !used.contains(&(op.index as usize))
                            {
                                used.push(op.index as usize);
                            }
                        }
                    }
                    used.sort();
                    for u in used {
                        if !used_by_flex.get(u).copied().unwrap_or(false) {
                            qc.push_str(&format!(
                                "\tlocalvar {}\n",
                                qc_flex_descs.get(u).cloned().unwrap_or_default()
                            ));
                        }
                    }
                    for rule in &mdl.flex_rules {
                        let line = crate::flexrule::get_flex_rule(
                            &qc_flex_descs,
                            &qc_flex_ctrls,
                            rule,
                        );
                        qc.push_str(&line);
                        qc.push('\n');
                    }
                }
                } // flex_global_done
            }
            qc.push_str("}\n\n");
        }
    }
    lod_groups.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    for (switch, pairs) in &lod_groups {
        qc.push_str(&format!("$lod {}\n{{\n", switch));
        for (reference, lod) in pairs {
            qc.push_str(&format!(
                "\treplacemodel \"{}\" \"{}\"\n",
                reference, lod
            ));
        }
        qc.push_str("\tnofacial\n}\n\n");
    }
    if !shadow_pairs.is_empty() {
        qc.push_str("$shadowlod\n{\n");
        for (reference, lod) in &shadow_pairs {
            qc.push_str(&format!(
                "\treplacemodel \"{}\" \"{}\"\n",
                reference, lod
            ));
        }
        qc.push_str("\tnofacial\n}\n\n");
    }
    if !mdl.surface_prop.is_empty() {
        qc.push_str(&format!("$surfaceprop \"{}\"\n", mdl.surface_prop));
    }
    if mdl.contents > 0 {
        qc.push_str(&format!("$contents{}\n", contents_flags(mdl.contents)));
        let mut joint_started = false;
        for b in &mdl.bones {
            if b.contents != mdl.contents {
                if !joint_started {
                    qc.push('\n');
                    joint_started = true;
                }
                qc.push_str(&format!(
                    "$jointcontents \"{}\"{}",
                    b.name.replace('"', "'"),
                    contents_flags(b.contents)
                ));
                qc.push('\n');
            }
        }
    }
    let cd_dir = Path::new(&rel)
        .parent()
        .map(|p| p.to_string_lossy().replace('/', "\\"))
        .unwrap_or_default();
    // $cdmaterials: texture paths plus directories moved out of SMD
    // material names when RemovePathFromSmdMaterialFileNames is on
    // (SourceFileNamesModule.MovePathsFromTextureFileNamesToTexturePaths).
    let mut cd_paths: Vec<String> = mdl.texture_paths.clone();
    if settings.remove_path_from_smd_materials {
        let mut seen: Vec<String> = cd_paths
            .iter()
            .map(|p| {
                let t = p.replace('/', "\\").to_lowercase();
                t.trim_end_matches('\\').to_string()
            })
            .collect();
        for tex in &mdl.textures {
            let norm = tex.replace('/', "\\");
            if let Some((dir, _)) = norm.rsplit_once('\\') {
                let dir = dir.trim_end_matches('\\').to_string();
                if !dir.is_empty() {
                    let key = dir.to_lowercase();
                    if !seen.contains(&key) {
                        cd_paths.insert(0, format!("{}\\", dir));
                        seen.insert(0, key);
                    }
                }
            }
        }
    }
    if !cd_paths.is_empty() {
        for tp in &cd_paths {
            let t = tp.replace('/', "\\");
            let t = if t.ends_with('\\') { t } else { format!("{}\\", t) };
            qc.push_str(&format!("$cdmaterials \"{}\"\n", t));
        }
    } else if !cd_dir.is_empty() {
        qc.push_str(&format!("$cdmaterials \"models\\{}\\\"\n", cd_dir));
    }
    // $eyeposition (WriteEyePositionCommand: (y, -x, z), omitted at 0).
    {
        let ex = mdl.eye_pos[0];
        let ey = mdl.eye_pos[1];
        let ez = mdl.eye_pos[2];
        let (a, b, c) = (ey, -ex, ez);
        if a.abs() > 1e-7 || b.abs() > 1e-7 || c.abs() > 1e-7 {
            qc.push_str(&format!(
                "\n$eyeposition {} {} {}\n",
                fmt_f(a as f64),
                fmt_f(b as f64),
                fmt_f(c as f64)
            ));
        }
    }
    // Model flag commands (WriteOpaqueCommand / WriteObsoleteCommand /
    // WriteCastTextureShadowsCommand / WriteDoNotCastShadowsCommand /
    // WriteAmbientBoostCommand / WriteNoForcedFadeCommand /
    // WriteForcePhonemeCrossfadeCommand in the ++).
    if mdl.flags & 4 != 0 {
        qc.push_str("\n$opaque\n");
    } else if mdl.flags & 8 != 0 {
        qc.push_str("\n$mostlyopaque\n");
    }
    if mdl.flags & 0x200 != 0 {
        qc.push_str("\n$obsolete\n");
    }
    if mdl.flags & 0x40000 != 0 {
        qc.push_str("\n$casttextureshadows\n");
    }
    if mdl.flags & 0x20000 != 0 {
        qc.push_str("\n$donotcastshadows\n");
    }
    if (mdl.version == 44 && mdl.flags & 0x8000 != 0)
        || (mdl.version >= 45 && mdl.flags & 0x10000 != 0)
    {
        qc.push_str("\n$ambientboost\n");
    }
    if mdl.flags & 0x800 != 0 {
        qc.push_str("\n$noforcedfade\n");
    }
    if mdl.flags & 0x1000 != 0 {
        qc.push_str("\n$forcephonemecrossfade\n");
    }
    // $texturegroup "skinfamilies" (WriteTextureGroupCommand).
    if !mdl.skin_families.is_empty()
        && mdl.skin_reference_count > 0
        && !mdl.textures.is_empty()
    {
        let mut resolved: Vec<Vec<String>> = Vec::new();
        for fam in &mdl.skin_families {
            let mut row = Vec::with_capacity(fam.len());
            let mut ok = !fam.is_empty();
            for &idx in fam {
                if idx < 0 || idx as usize >= mdl.textures.len() {
                    ok = false;
                    break;
                }
                row.push(mdl.textures[idx as usize].clone());
            }
            if ok && !row.is_empty() {
                resolved.push(row);
            }
        }
        if !resolved.is_empty() {
            // Always emit the full $texturegroup. Dropping unchanged columns
            // or single-family tables loses material slots/textures on
            // recompile (eyeballs, alternate skins, bodygroup materials) and
            // breaks skin family indices.
            let emit = true;
            let rows = resolved;
            if emit {
                qc.push_str("\n$texturegroup \"skinfamilies\"\n{\n");
                if settings.skin_family_single_line {
                    let cols = rows.first().map(|r| r.len()).unwrap_or(0);
                    let mut widths = vec![0usize; cols];
                    for row in &rows {
                        for (j, name) in row.iter().enumerate().take(cols) {
                            widths[j] = widths[j].max(name.len());
                        }
                    }
                    for row in &rows {
                        let mut line = String::from("\t{ ");
                        for (j, name) in row.iter().enumerate().take(cols) {
                            let quoted = format!("\"{}\"", name);
                            line.push_str(&format!("{:width$}", quoted, width = widths[j] + 3));
                        }
                        line.push_str("}\n");
                        qc.push_str(&line);
                    }
                } else {
                    for row in &rows {
                        qc.push_str("\t{\n");
                        for name in row {
                            qc.push_str(&format!("\t\t\"{}\"\n", name));
                        }
                        qc.push_str("\t}\n");
                    }
                }
                qc.push_str("}\n");
            }
        }
    }
    // Debug info files option: VMT file name comments (WriteTextureFileNameComments).
    if settings.debug_info_files && !mdl.textures.is_empty() {
        qc.push_str("\n// This list shows the VMT file names used in the SMD files.\n");
        for t in &mdl.textures {
            let base = t.rsplit(['/', '\\']).next().unwrap_or(t);
            let base = base.rsplit_once('.').map(|(a, _)| a).unwrap_or(base);
            qc.push_str(&format!("// \"{}.vmt\"\n", base));
        }
    }
    // Pose parameters (WritePoseParameterCommand in the ++)
    if !mdl.pose_params.is_empty() {
        qc.push('\n');
        for p in &mdl.pose_params {
            qc.push_str(&format!(
                "$poseparameter \"{}\" {} {} loop {}\n",
                p.name.replace('"', "'"),
                fmt_f(p.start as f64),
                fmt_f(p.end as f64),
                fmt_f(p.looping as f64)
            ));
        }
    }
    // $definebone lines (WriteDefineBoneCommand): parent name, position,
    // rotation Y/Z/X in degrees, then six zero scale fields.
    if settings.qc_include_define_bone_lines && !mdl.bones.is_empty() {
        qc.push('\n');
        let deg = 180.0f32 / std::f32::consts::PI;
        for b in &mdl.bones {
            let parent = if b.parent >= 0 {
                mdl.bones
                    .get(b.parent as usize)
                    .map(|p| p.name.clone())
                    .unwrap_or_default()
            } else {
                String::new()
            };
            qc.push_str(&format!(
                "$definebone \"{}\" \"{}\" {} {} {} {} {} {} 0 0 0 0 0 0\n",
                b.name.replace('"', "'"),
                parent.replace('"', "'"),
                fmt_f(b.pos[0] as f64),
                fmt_f(b.pos[1] as f64),
                fmt_f(b.pos[2] as f64),
                fmt_f((b.rotation[1] * deg) as f64),
                fmt_f((b.rotation[2] * deg) as f64),
                fmt_f((b.rotation[0] * deg) as f64),
            ));
        }
    }
    // $proceduralbones (WriteProceduralBonesCommand) whenever quat-interp
    // or aim-at procedural bones exist.
    let has_proc_bones = mdl
        .bones
        .iter()
        .any(|b| b.quat_interp.is_some() || b.aim_at.is_some());
    if has_proc_bones {
        qc.push_str(&format!(
            "\n$proceduralbones \"{}\"\n",
            crate::filenames::get_vrd_file_name(&stem)
        ));
    }
    // IK chains + autoplay locks (WriteIkChainCommand in the ++)
    let mut emitted_chains: Vec<String> = Vec::new();
    for chain in &mdl.ik_chains {
        if let Some(first) = chain.links.first() {
            // The $ikchain bone is the end effector: the last link
            // when stored, otherwise walk down the main-child path
            // (deepest subtree) from the first link for linkCount-1
            // steps. studiomdl++ rejects the top-of-chain bone the
            // ++ writer emits ("too close to root" / realign errors),
            // but accepts the end effector (verified on millie_pm).
            let mut end_bone = chain
                .links
                .iter()
                .rev()
                .find(|l| l.bone != 0)
                .map(|l| l.bone)
                .unwrap_or(first.bone);
            if end_bone == first.bone && chain.links.len() > 1 {
                let mut memo: std::collections::HashMap<usize, usize> =
                    std::collections::HashMap::new();
                let mut cur = first.bone as usize;
                for _ in 1..chain.links.len() {
                    let children: Vec<usize> = mdl
                        .bones
                        .iter()
                        .enumerate()
                        .filter(|(_, b)| b.parent == cur as i32)
                        .map(|(i, _)| i)
                        .collect();
                    if children.is_empty() {
                        break;
                    }
                    cur = *children
                        .iter()
                        .max_by_key(|&&ci| subtree_depth(&mdl.bones, ci, &mut memo))
                        .unwrap();
                }
                end_bone = cur as i32;
            }
            let Some(end_bone_obj) = mdl.bones.get(end_bone as usize) else {
                continue;
            };
            let bone_name = end_bone_obj.name.clone();
            emitted_chains.push(chain.name.clone());
            qc.push_str(&format!(
                "$ikchain \"{}\" \"{}\" knee {} {} {}\n",
                chain.name.replace('"', "'"),
                bone_name.replace('"', "'"),
                fmt_round3(first.bend[0]),
                fmt_round3(first.bend[1]),
                fmt_round3(first.bend[2])
            ));
        }
    }
    for lock in &mdl.ik_locks {
        let cname = mdl
            .ik_chains
            .get(lock.chain as usize)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        if !emitted_chains.contains(&cname) {
            continue;
        }
        qc.push_str(&format!(
            "$ikautoplaylock \"{}\" {} {}\n",
            cname.replace('"', "'"),
            fmt_f(lock.pos_weight as f64),
            fmt_f(lock.localq_weight as f64)
        ));
    }
    // Weight lists (FillInWeightLists + WriteWeightListCommand):
    // deduplicate identical per-sequence bone weight arrays.
    let mut weightlists: Vec<(String, Vec<f32>)> = Vec::new();
    let mut seq_weightlist: Vec<Option<String>> = Vec::new();
    for (si, ws) in mdl.seq_weights.iter().enumerate() {
        if ws.is_empty() {
            seq_weightlist.push(None);
            continue;
        }
        if let Some((name, _)) = weightlists.iter().find(|(_, w)| w == ws) {
            seq_weightlist.push(Some(name.clone()));
        } else {
            let seq_name = mdl
                .seq_details
                .get(si)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| format!("{}", si));
            let name = format!("weights_{}", seq_name);
            weightlists.push((name.clone(), ws.clone()));
            seq_weightlist.push(Some(name));
        }
    }
    for (name, ws) in &weightlists {
        qc.push_str(&format!("\n$weightlist \"{}\" {{\n", name.replace('"', "'")));
        for (bi, w) in ws.iter().enumerate() {
            let bname = mdl
                .bones
                .get(bi)
                .map(|b| b.name.clone())
                .unwrap_or_default();
            qc.push_str(&format!(
                "\t\"{}\" {}\n",
                bname.replace('"', "'"),
                fmt_f(*w as f64)
            ));
        }
        qc.push_str("}\n");
    }
    // Corrective animations ($animation lines, WriteCorrectiveAnimationBlock)
    if std::env::var_os("CROWBARRS_DEBUG_ANIM").is_some() {
        eprintln!("corrective_descs={:?}", corrective_descs);
    }
    for &ai in &corrective_descs {
        let desc = &mdl.animations[ai];
        let rel = crate::filenames::create_corrective_animation_smd_relative_path_file_name(
            &desc.name,
            &stem,
            in_anim_subfolder,
        );
        let corr_name = std::path::Path::new(&rel)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| rel.clone());
        qc.push_str(&format!(
            "\n$animation \"{}\" \"{}\" {{\n}}\n",
            corr_name,
            rel.replace('\\', "/")
        ));
    }
    // Sequences linked to their animation descriptions.
    for (si, seq) in mdl.seq_details.iter().enumerate() {
        let mut anim_idx: Option<usize> = None;
        if seq.direct_anim_index >= 0 && (seq.direct_anim_index as usize) < anim_file_of.len() {
            anim_idx = Some(seq.direct_anim_index as usize);
        }
        if anim_idx.is_none() && seq.anim_index_offset != 0 && seq.anim_index_offset + 2 <= mdl_data.len() {
            let v = i16::from_le_bytes([
                mdl_data[seq.anim_index_offset],
                mdl_data[seq.anim_index_offset + 1],
            ]);
            if v >= 0 && (v as usize) < anim_file_of.len() {
                anim_idx = Some(v as usize);
            }
        }
        if anim_idx.is_none() && si < anim_file_of.len() {
            anim_idx = Some(si);
        }
        if let Some(ai) = anim_idx {
            let file_opt = anim_file_of.get(ai).cloned().flatten();
            if let Some(file) = file_opt {
                let has_kv = !seq.keyvalues.trim().is_empty();
                // Verified with studiomdl++ (Dec 23 2026): `$sequence
                // "name" "file" [options] keyvalues` followed by the
                // keyvalues `{ ... }` block is accepted and preserves
                // sequence keyvalues in the compiled MDL (unlike the
                // `$sequence { "file" }` block form, which fails with
                // "no animations found").
                let has_delta = seq.flags & 4 != 0;
                // studiomdl++ line-form $sequence accepts all sequence
                // options (fps, hidden, autoplay, delta, subtract, ikrule).
                // $animation does not accept several of them.
                let mut aline = format!(
                    "\n$sequence \"{}\" \"{}\"",
                    seq.name.replace('"', "'"),
                    file.replace('\\', "/")
                );
                if let Some(desc) = mdl.animations.get(ai) {
                    if desc.fps > 0.0 {
                        aline.push_str(&format!(" fps {}", fmt_f(desc.fps as f64)));
                    }
                }
                if seq.flags & 1 != 0 {
                    aline.push_str(" loop");
                }
                if seq.flags & 2 != 0 {
                    aline.push_str(" snap");
                }
                if seq.flags & 8 != 0 {
                    aline.push_str(" autoplay");
                }
                if seq.flags & 0x400 != 0 {
                    aline.push_str(" hidden");
                }
                if seq.flags & 0x4000 != 0 {
                    aline.push_str(" worldspace");
                }
                if seq.flags & 0x20000 != 0 {
                    aline.push_str(" worldrelative");
                }
                // WriteSequenceDeltaInfo: a delta sequence needs the
                // delta/predelta keyword as well as the subtract option.
                // Without it studiomdl compiles the zeroed delta skeleton as
                // an absolute pose and the model collapses when animated.
                if has_delta {
                    if seq.flags & 0x10 != 0 {
                        aline.push_str(" delta");
                    } else {
                        aline.push_str(" predelta");
                    }
                }
                let subtract_name = desc_corrective
                    .get(ai)
                    .cloned()
                    .flatten()
                    .or_else(|| seq_corrective.get(si).cloned().flatten());
                if let Some(cname) = subtract_name {
                    qc.push_str("// subtract option prevents jigglebone/poseparameter problems with delta sequences\n");
                    aline.push_str(&format!(" subtract \"{}\" 0", cname));
                }
                if let Some(desc) = mdl.animations.get(ai) {
                    for rule in &desc.ik_rules {
                        let cname = mdl
                            .ik_chains
                            .get(rule.chain as usize)
                            .map(|c| c.name.clone())
                            .unwrap_or_default();
                        if !emitted_chains.contains(&cname) {
                            continue;
                        }
                        aline.push_str(&ikrule_suffix(&mdl, rule, desc.frame_count));
                    }
                }
                if has_kv {
                    aline.push_str(" keyvalues\n");
                    qc.push_str(&aline);
                    let block = format_keyvalues(&seq.keyvalues);
                    for line in block.lines() {
                        qc.push_str(line);
                        qc.push('\n');
                    }
                } else {
                    aline.push('\n');
                    qc.push_str(&aline);
                }
            }
        }
    }
    if let Some((fname, phy)) = &phy_qc {
        let keyword = if phy.solids.len() == 1 {
            "$collisionmodel"
        } else {
            "$collisionjoints"
        };
        qc.push_str(&format!("\n{} \"{}\"\n{{\n", keyword, fname));
        if phy.mass > 0.0 {
            qc.push_str(&format!("\t$mass {}\n", phy.mass));
        }
        if !phy.root_bone.is_empty() {
            qc.push_str(&format!(
                "\t$rootbone \"{}\"\n",
                phy.root_bone.replace('"', "'")
            ));
        }
        if phy.concave {
            qc.push_str("\t$concave\n");
        }
        qc.push_str("}\n");
    }
    // Included models (WriteIncludeModelCommands in the ++)
    for inc in &mdl.include_models {
        let shown = inc.strip_prefix("models/").unwrap_or(inc);
        qc.push_str(&format!("\n$includemodel \"{}\"\n", shown.replace('"', "'")));
    }
    // Model keyvalues (WriteKeyValues in the ++)
    if !mdl.keyvalues_text.trim().is_empty() {
        let block = format_keyvalues(&mdl.keyvalues_text);
        if !block.is_empty() {
            qc.push_str("\n$keyvalues\n");
            qc.push_str(&block);
        }
    }
    // $illumposition (WriteIllumPositionCommand in the ++)
    {
        qc.push('\n');
        let n = mdl.illum_attach_number;
        if n > 0 {
            if let Some(a) = mdl.attachments.get((n - 1) as usize) {
                let bname = mdl
                    .bones
                    .get(a.bone as usize)
                    .map(|b| b.name.clone())
                    .unwrap_or_default();
                qc.push_str(&format!(
                    "$illumposition {} {} {} \"{}\"\n",
                    fmt_round2(a.matrix[3]),
                    fmt_round2(a.matrix[7]),
                    fmt_round2(a.matrix[11]),
                    bname.replace('"', "'")
                ));
            }
        } else {
            qc.push_str(&format!(
                "$illumposition {} {} {}\n",
                fmt_round3(mdl.illum_pos[1]),
                fmt_round3(-mdl.illum_pos[0]),
                fmt_round3(mdl.illum_pos[2])
            ));
        }
    }
    // Attachments (WriteAttachmentCommand in the ++)
    if !mdl.attachments.is_empty() {
        qc.push('\n');
        for (ai, a) in mdl.attachments.iter().enumerate() {
            if a.name.eq_ignore_ascii_case("illumposition") {
                continue;
            }
            let bone_name = mdl
                .bones
                .get(a.bone as usize)
                .map(|b| b.name.clone())
                .unwrap_or_default();
            let (ax, ay, az) = convert_rotation_matrix_to_degrees(
                a.matrix[0] as f64,
                a.matrix[4] as f64,
                a.matrix[8] as f64,
                a.matrix[1] as f64,
                a.matrix[5] as f64,
                a.matrix[9] as f64,
                a.matrix[10] as f64,
            );
            let (rx, ry, rz) = (ax.round6(), ay.round6(), az.round6());
            let (tx, ty, tz) = (a.matrix[3], a.matrix[7], a.matrix[11]);
            let name_part = if a.name.is_empty() {
                format!("{}", ai)
            } else {
                format!("\"{}\"", a.name.replace('"', "'"))
            };
            qc.push_str(&format!(
                "$attachment {} \"{}\" {} {} {} rotate {} {} {}\n",
                name_part,
                bone_name.replace('"', "'"),
                fmt_round2(tx),
                fmt_round2(ty),
                fmt_round2(tz),
                fmt_f(ry),
                fmt_f(-rz),
                fmt_f(-rx)
            ));
        }
    }
    // $cbox / $bbox (WriteGroupBox in the ++)
    {
        qc.push('\n');
        qc.push_str(&format!(
            "$cbox {} {} {} {} {} {}\n",
            fmt_round3(mdl.view_min[0]),
            fmt_round3(mdl.view_min[1]),
            fmt_round3(mdl.view_min[2]),
            fmt_round3(mdl.view_max[0]),
            fmt_round3(mdl.view_max[1]),
            fmt_round3(mdl.view_max[2])
        ));
        qc.push('\n');
        qc.push_str(&format!(
            "$bbox {} {} {} {} {} {}\n",
            fmt_round3(mdl.hull_min[0]),
            fmt_round3(mdl.hull_min[1]),
            fmt_round3(mdl.hull_min[2]),
            fmt_round3(mdl.hull_max[0]),
            fmt_round3(mdl.hull_max[1]),
            fmt_round3(mdl.hull_max[2])
        ));
    }
    // Hitboxes ($hboxset / $hbox / $skipboneinbbox; skipped by the ++
    // for models with the auto-generated hitbox flag bit, as in the ++)
    if mdl.flags & 1 == 0 && !mdl.hitbox_sets.is_empty() {
        let mut skip_bone_in_bbox = false;
        qc.push('\n');
        for set in &mdl.hitbox_sets {
            qc.push_str(&format!("$hboxset \"{}\"\n", set.name.replace('"', "'")));
            for hb in &set.hitboxes {
                let bone_name = mdl
                    .bones
                    .get(hb.bone as usize)
                    .map(|b| b.name.clone())
                    .unwrap_or_default();
                let mut line = format!(
                    "$hbox {} \"{}\" {} {} {} {} {} {}",
                    hb.group,
                    bone_name.replace('"', "'"),
                    fmt_f(hb.min[0] as f64),
                    fmt_f(hb.min[1] as f64),
                    fmt_f(hb.min[2] as f64),
                    fmt_f(hb.max[0] as f64),
                    fmt_f(hb.max[1] as f64),
                    fmt_f(hb.max[2] as f64)
                );
                if mdl.version >= 49 && hb.unknown > 0.0 {
                    line.push_str(&format!(
                        " {} {} {} {}",
                        fmt_f(hb.pitch_yaw_roll[2] as f64),
                        fmt_f(hb.pitch_yaw_roll[0] as f64),
                        fmt_f(hb.pitch_yaw_roll[1] as f64),
                        fmt_f(hb.unknown as f64)
                    ));
                }
                if !hb.name.is_empty() {
                    line.push_str(&format!(" \"{}\"", hb.name.replace('"', "'")));
                }
                qc.push_str(&line);
                qc.push('\n');
                if hb.min.iter().any(|v| *v > 0.0) || hb.max.iter().any(|v| *v < 0.0) {
                    skip_bone_in_bbox = true;
                }
            }
        }
        if skip_bone_in_bbox {
            qc.push_str("$skipboneinbbox\n");
        }
    }
    // Jigglebones (WriteJiggleBoneCommand in the ++)
    for bone in &mdl.bones {
        let Some(j) = &bone.jiggle else { continue };
        qc.push_str(&format!(
            "\n$jigglebone \"{}\"\n{{\n",
            bone.name.replace('"', "'")
        ));
        if j.flags & 1 != 0 {
            qc.push_str("\tis_flexible\n\t{\n");
            qc.push_str(&format!("\t\tlength {}\n", fmt_f(j.length as f64)));
            qc.push_str(&format!("\t\ttip_mass {}\n", fmt_f(j.tip_mass as f64)));
            qc.push_str(&format!(
                "\t\tpitch_stiffness {}\n",
                fmt_f(j.pitch_stiffness as f64)
            ));
            qc.push_str(&format!(
                "\t\tpitch_damping {}\n",
                fmt_f(j.pitch_damping as f64)
            ));
            qc.push_str(&format!(
                "\t\tyaw_stiffness {}\n",
                fmt_f(j.yaw_stiffness as f64)
            ));
            qc.push_str(&format!(
                "\t\tyaw_damping {}\n",
                fmt_f(j.yaw_damping as f64)
            ));
            if j.flags & 0x20 == 0 {
                qc.push_str("\t\tallow_length_flex\n");
            }
            qc.push_str(&format!(
                "\t\talong_stiffness {}\n",
                fmt_f(j.along_stiffness as f64)
            ));
            qc.push_str(&format!(
                "\t\talong_damping {}\n",
                fmt_f(j.along_damping as f64)
            ));
            jiggle_constraints(&mut qc, j);
            qc.push_str("\t}\n");
        }
        if j.flags & 2 != 0 {
            qc.push_str("\tis_rigid\n\t{\n");
            qc.push_str(&format!("\t\tlength {}\n", fmt_f(j.length as f64)));
            qc.push_str(&format!("\t\ttip_mass {}\n", fmt_f(j.tip_mass as f64)));
            jiggle_constraints(&mut qc, j);
            qc.push_str("\t}\n");
        }
        if j.flags & 0x40 != 0 {
            qc.push_str("\thas_base_spring\n\t{\n");
            qc.push_str(&format!("\t\tbase_mass {}\n", fmt_f(j.base_mass as f64)));
            qc.push_str(&format!(
                "\t\tstiffness {}\n",
                fmt_f(j.base_stiffness as f64)
            ));
            qc.push_str(&format!(
                "\t\tdamping {}\n",
                fmt_f(j.base_damping as f64)
            ));
            qc.push_str(&format!(
                "\t\tleft_constraint {} {}\n",
                fmt_f(j.base_min_left as f64),
                fmt_f(j.base_max_left as f64)
            ));
            qc.push_str(&format!(
                "\t\tleft_friction {}\n",
                fmt_f(j.base_left_friction as f64)
            ));
            qc.push_str(&format!(
                "\t\tup_constraint {} {}\n",
                fmt_f(j.base_min_up as f64),
                fmt_f(j.base_max_up as f64)
            ));
            qc.push_str(&format!(
                "\t\tup_friction {}\n",
                fmt_f(j.base_up_friction as f64)
            ));
            qc.push_str(&format!(
                "\t\tforward_constraint {} {}\n",
                fmt_f(j.base_min_forward as f64),
                fmt_f(j.base_max_forward as f64)
            ));
            qc.push_str(&format!(
                "\t\tforward_friction {}\n",
                fmt_f(j.base_forward_friction as f64)
            ));
            qc.push_str("\t}\n");
        }
        if j.flags & 0x80 != 0 {
            if let Some(b) = &j.boing {
                let impact_angle =
                    (b[1] as f64).clamp(-1.0, 1.0).acos() * 180.0 / std::f64::consts::PI;
                qc.push_str("\tis_boing\n\t{\n");
                qc.push_str(&format!(
                    "\t\timpact_speed {}\n",
                    fmt_f(b[0] as f64)
                ));
                qc.push_str(&format!(
                    "\t\timpact_angle {}\n",
                    fmt_f(impact_angle)
                ));
                qc.push_str(&format!(
                    "\t\tdamping_rate {}\n",
                    fmt_f(b[2] as f64)
                ));
                qc.push_str(&format!("\t\tfrequency {}\n", fmt_f(b[3] as f64)));
                qc.push_str(&format!("\t\tamplitude {}\n", fmt_f(b[4] as f64)));
                qc.push_str("\t}\n");
            }
        }
        qc.push_str("}\n");
    }
    // Procedural bones VRD file (DecompileProceduralBonesVrdFile).
    if settings.procedural_bones_vrd && has_proc_bones {
        std::fs::write(
            out_dir.join(crate::filenames::get_vrd_file_name(&stem)),
            write_vrd_text(&mdl),
        )?;
    }
    // DeclareSequence QCI file (DecompileDeclareSequenceQciFile).
    if settings.declare_sequence_qci && !mdl.animations.is_empty() {
        std::fs::write(
            out_dir.join(crate::filenames::get_declare_sequence_qci_file_name(&stem)),
            declare_sequence_qci_text(&mdl, settings.mixed_case),
        )?;
    }
    // GroupIntoQciFiles: split QC groups into *_<group>.qci + $include.
    let qc = if settings.group_into_qci {
        split_qc_into_qci_files(&qc, out_dir, &stem, settings.mixed_case)?
    } else {
        qc
    };
    let qc_path = out_dir.join(format!("{}.qc", stem));
    let qc = if settings.mixed_case {
        apply_mixed_case(&qc)
    } else {
        qc
    };
    if settings.out_qc {
        std::fs::write(&qc_path, &qc)?;
    }
    // Debug info files (DecompileDebugInfoFilesIsChecked): detailed
    // accessed-bytes logs for MDL/ANI/VTX/VVD/PHY using the ++
    // AccessedBytesDebugFile format (File Size + File Seek Log ranges).
    if settings.debug_info_files {
        let mut mdl_ranges = mdl.debug_sections.clone();
        if mdl_ranges.is_empty() {
            mdl_ranges.push((0, mdl_data.len(), "MDL file".to_string()));
        }
        let _ = write_accessed_bytes_debug(
            &out_dir.join(format!("{} decompile-MDL.txt", stem)),
            mdl_data.len(),
            &mdl_ranges,
        );
        // ANI external animation blocks.
        if let Some(ani) = &ani_data {
            let mut ranges: Vec<(usize, usize, String)> = Vec::new();
            if !ani.is_empty() {
                ranges.push((0, 16.min(ani.len()), "ANI header".to_string()));
            }
            for (i, (start, end)) in mdl.anim_blocks.iter().enumerate() {
                if *start >= 0 && *end > *start {
                    let s = *start as usize;
                    let e = (*end as usize).min(ani.len());
                    if s < e {
                        ranges.push((s, e, format!("anim block {}", i)));
                    }
                }
            }
            if ranges.is_empty() {
                ranges.push((0, ani.len(), "ANI file".to_string()));
            }
            let _ = write_accessed_bytes_debug(
                &out_dir.join(format!("{} decompile-ANI.txt", stem)),
                ani.len(),
                &ranges,
            );
        }
        // VTX header + bodyparts table.
        {
            let r = Reader::new(&vtx_data);
            let mut ranges: Vec<(usize, usize, String)> = Vec::new();
            ranges.push((0, 36.min(vtx_data.len()), "VTX header".to_string()));
            let bp_count = r.i32_at(28).max(0) as usize;
            let bp_off = r.u32_at(32) as usize;
            if bp_count > 0 && bp_off < vtx_data.len() {
                ranges.push((
                    bp_off,
                    (bp_off + bp_count * 8).min(vtx_data.len()),
                    "VTX bodyparts".to_string(),
                ));
            }
            if vtx_data.len() > 36 {
                ranges.push((36, vtx_data.len(), "VTX bodyparts and meshes".to_string()));
            }
            let _ = write_accessed_bytes_debug(
                &out_dir.join(format!("{} decompile-VTX.txt", stem)),
                vtx_data.len(),
                &ranges,
            );
        }
        // VVD header, LOD0 vertices and fixups.
        let vvd_path = dir.join(format!("{}.vvd", stem));
        if let Ok(vvd_data) = std::fs::read(&vvd_path) {
            let r = Reader::new(&vvd_data);
            let mut ranges: Vec<(usize, usize, String)> = Vec::new();
            ranges.push((0, 64.min(vvd_data.len()), "VVD header".to_string()));
            let vcount = r.i32_at(16).max(0) as usize;
            let fixup_count = r.i32_at(48).max(0) as usize;
            let fixup_off = r.u32_at(52) as usize;
            let vertex_off = r.u32_at(56) as usize;
            let stride = if (54..=59).contains(&mdl.version) {
                64
            } else {
                48
            };
            if vcount > 0 && vertex_off < vvd_data.len() {
                ranges.push((
                    vertex_off,
                    (vertex_off + vcount * stride).min(vvd_data.len()),
                    "VVD LOD0 vertices".to_string(),
                ));
            }
            if fixup_count > 0 && fixup_off < vvd_data.len() {
                ranges.push((
                    fixup_off,
                    (fixup_off + fixup_count * 12).min(vvd_data.len()),
                    "VVD fixups".to_string(),
                ));
            }
            let _ = write_accessed_bytes_debug(
                &out_dir.join(format!("{} decompile-VVD.txt", stem)),
                vvd_data.len(),
                &ranges,
            );
        }
        // PHY header + solids/data.
        if let Ok(phy_data) = std::fs::read(&phy_path) {
            let mut ranges: Vec<(usize, usize, String)> = Vec::new();
            if !phy_data.is_empty() {
                ranges.push((0, 16.min(phy_data.len()), "PHY header".to_string()));
            }
            if phy_data.len() > 16 {
                ranges.push((16, phy_data.len(), "PHY solids and data".to_string()));
            }
            let _ = write_accessed_bytes_debug(
                &out_dir.join(format!("{} decompile-PHY.txt", stem)),
                phy_data.len(),
                &ranges,
            );
        }
    }
    if settings.out_log || settings.debug_info {
        let log = format!(
            "CrowbarRS decompile log\nmodel: {}\nversion: {}\nbones: {}\nbodygroups: {}\nsequences: {}\nanimations: {}\nflexdescs: {}\nreference triangles: {}\nphysics faces: {}\n",
            mdl_path.display(),
            mdl.version,
            mdl.bones.len(),
            mdl.body_parts.len(),
            mdl.sequences.len(),
            mdl.animations.len(),
            mdl.flex_descs.len(),
            tri_count,
            phy_faces
        );
        let _ = std::fs::write(out_dir.join(format!("{}_DEC_LOG.txt", stem)), log);
    }

    let _ = Reader::new(&[]); // keep reader linked for future binary passes
    let mut default_smd_paths: Vec<PathBuf> = ref_files_by_bp
        .iter()
        .filter_map(|refs| refs.first())
        .filter(|n| !n.is_empty())
        .map(|n| out_dir.join(n))
        .collect();
    if default_smd_paths.is_empty() {
        default_smd_paths.push(smd_path.clone());
    }
    let mut bodygroup_smd_paths: Vec<Vec<PathBuf>> = ref_files_by_bp
        .iter()
        .map(|refs| {
            refs.iter()
                .filter(|n| !n.is_empty())
                .map(|n| out_dir.join(n))
                .collect()
        })
        .collect();
    if bodygroup_smd_paths.is_empty() {
        bodygroup_smd_paths.push(vec![smd_path.clone()]);
    }
    let mut lod_smd_paths: Vec<Vec<Vec<PathBuf>>> = lod_files_by_bp
        .iter()
        .map(|models| {
            models
                .iter()
                .map(|lods| lods.iter().map(|n| out_dir.join(n)).collect())
                .collect()
        })
        .collect();
    if lod_smd_paths.is_empty() {
        lod_smd_paths.push(vec![vec![smd_path.clone()]]);
    }
    Ok(DecompileResult {
        qc_path,
        smd_path,
        default_smd_paths,
        bodygroup_smd_paths,
        lod_smd_paths,
        triangle_count: tri_count,
        vertex_count: vvd.vertices.len(),
        physics_faces: phy_faces,
    })
}

/// Information summary used by `info` (Crowbar++ View mode, text form).
pub fn model_info(mdl_path: &Path) -> Result<String> {
    model_info_with_override(mdl_path, None)
}

/// ViewOverrideMdlVersion: same Data Viewer info with an overridden version.
pub fn model_info_with_override(mdl_path: &Path, override_version: Option<i32>) -> Result<String> {
    let data = std::fs::read(mdl_path)?;
    let mdl = Mdl::parse_with_override(&data, override_version)?;
    let mut s = String::new();
    s.push_str(&format!("file: {}\n", mdl_path.display()));
    s.push_str(&format!("id: {}  version: {}\n", mdl.id, mdl.version));
    s.push_str(&format!("name: {}\n", mdl.name));
    s.push_str(&format!("checksum: {}\n", mdl.checksum));
    s.push_str(&format!("flags: 0x{:08x}\n", mdl.flags));
    s.push_str(&format!("surfaceprop: {}\n", mdl.surface_prop));
    s.push_str(&format!("bones: {} (header {})\n", mdl.bones.len(), mdl.bone_count));
    for (i, b) in mdl.bones.iter().enumerate() {
        s.push_str(&format!(
            "  bone {}: \"{}\" parent={} pos=({:.3},{:.3},{:.3}) quat=({:.3},{:.3},{:.3},{:.3}) proc_type={} jiggle={} {} {}\n",
            i,
            b.name,
            b.parent,
            b.pos[0],
            b.pos[1],
            b.pos[2],
            b.quat[0],
            b.quat[1],
            b.quat[2],
            b.quat[3],
            b.proc_type,
            b.jiggle.is_some(),
            if b.quat_interp.is_some() { "quatinterp" } else { "" },
            if b.aim_at.is_some() { "aimat" } else { "" },
        ));
    }
    if !mdl.skin_families.is_empty() {
        s.push_str(&format!("skin families: {}\n", mdl.skin_families.len()));
        for (i, fam) in mdl.skin_families.iter().enumerate() {
            s.push_str(&format!("  skinfamily {}: {:?}\n", i, fam));
        }
    }
    s.push_str(&format!("textures: {}\n", mdl.textures.len()));
    for t in &mdl.textures {
        s.push_str(&format!("  texture: {}\n", t));
    }
    for tp in &mdl.texture_paths {
        s.push_str(&format!("  texturepath: {}\n", tp));
    }
    s.push_str(&format!("bodygroups: {}\n", mdl.body_parts.len()));
    for bp in &mdl.body_parts {
        s.push_str(&format!("  bodygroup: {} ({} models)\n", bp.name, bp.models.len()));
        for m in &bp.models {
            s.push_str(&format!(
                "    model: {} ({} vertices, {} meshes, materials {:?}, {} flexes, {} eyeballs)\n",
                m.name,
                m.vertex_count,
                m.mesh_materials.len(),
                m.mesh_materials,
                m.flexes.len(),
                m.eyeballs.len()
            ));
            for (li, lod) in m.mesh_vertex_starts.iter().enumerate() {
                s.push_str(&format!(
                    "      mesh {}: material {:?} vertexStart {}\n",
                    li,
                    m.mesh_materials.get(li),
                    lod
                ));
            }
        }
    }
    s.push_str(&format!("sequences: {}\n", mdl.sequences.len()));
    for q in &mdl.sequences {
        s.push_str(&format!("  sequence: {}\n", q));
    }
    s.push_str(&format!("animations(header): {}\n", mdl.local_animation_count));
    for a in &mdl.animations {
        s.push_str(&format!(
            "  animation: {} ({} frames, fps {}, flags 0x{:x}, block {})\n",
            a.name, a.frame_count, a.fps, a.flags, a.anim_block
        ));
    }
    s.push_str(&format!("hitbox sets: {}\n", mdl.hitbox_set_count));
    s.push_str(&format!(
        "flex: {} descs, {} controllers, {} rules\n",
        mdl.flex_descs.len(),
        mdl.flex_controllers.len(),
        mdl.flex_rules.len()
    ));
    for (i, d) in mdl.flex_descs.iter().enumerate() {
        s.push_str(&format!("  flexdesc {}: {}\n", i, d));
    }
    for c in &mdl.flex_controllers {
        s.push_str(&format!(
            "  flexcontroller: {} {} ({}..{})\n",
            c.type_name, c.name, c.min, c.max
        ));
    }
    for r in &mdl.flex_rules {
        let ops: Vec<String> = r
            .ops
            .iter()
            .map(|o| {
                if o.op == 1 {
                    format!("const {} (op {})", o.value, o.op)
                } else {
                    format!("index {} (op {})", o.index, o.op)
                }
            })
            .collect();
        s.push_str(&format!(
            "  flexrule: flex {} ({} ops: {})\n",
            r.flex_index,
            r.ops.len(),
            ops.join(", ")
        ));
    }
    s.push_str(&format!("attachments: {}\n", mdl.attachments.len()));
    for a in &mdl.attachments {
        s.push_str(&format!(
            "  attachment: {} bone={} matrix={:?}\n",
            a.name, a.bone, a.matrix
        ));
    }
    s.push_str(&format!("mouths: {}\n", mdl.mouths.len()));
    for m in &mdl.mouths {
        s.push_str(&format!(
            "  mouth: bone={} forward=({:.3},{:.3},{:.3}) flexdesc={}\n",
            m.bone, m.forward[0], m.forward[1], m.forward[2], m.flex_desc
        ));
    }
    let seq_kv_count = mdl.seq_details.iter().filter(|s| !s.keyvalues.is_empty()).count();
    s.push_str(&format!("sequence keyvalues: {}\n", seq_kv_count));
    s.push_str(&format!(
        "mass: {} contents: {} ikchains: {} iklocks: {} includes: {} keyvalues: {} bytes\n",
        mdl.mass,
        mdl.contents,
        mdl.ik_chains.len(),
        mdl.ik_locks.len(),
        mdl.include_models.len(),
        mdl.keyvalues_text.len()
    ));
    for c in &mdl.ik_chains {
        s.push_str(&format!(
            "  ikchain: {} ({} links)\n",
            c.name,
            c.links.len()
        ));
        for l in &c.links {
            s.push_str(&format!(
                "    link: bone={} bend=({:.3},{:.3},{:.3})\n",
                l.bone, l.bend[0], l.bend[1], l.bend[2]
            ));
        }
    }
    for i in &mdl.include_models {
        s.push_str(&format!("  includemodel: {}\n", i));
    }
    if !mdl.keyvalues_text.trim().is_empty() {
        s.push_str("  keyvalues:\n");
        for line in mdl.keyvalues_text.lines() {
            s.push_str(&format!("    {}\n", line));
        }
    }
    let jiggle_count = mdl.bones.iter().filter(|b| b.jiggle.is_some()).count();
    let ikrule_count: usize = mdl.animations.iter().map(|a| a.ik_rules.len()).sum();
    s.push_str(&format!(
        "jigglebones: {} ikrules: {}\n",
        jiggle_count, ikrule_count
    ));
    let wl_count = mdl.seq_weights.iter().filter(|w| !w.is_empty()).count();
    s.push_str(&format!("sequences with bone weights: {}\n", wl_count));
    s.push_str(&format!(
        "poseparams: {} (illum attach #{}, illum {:?})\n",
        mdl.pose_params.len(),
        mdl.illum_attach_number,
        mdl.illum_pos
    ));
    for p in &mdl.pose_params {
        s.push_str(&format!(
            "  poseparameter: {} {} {} loop {}\n",
            p.name, p.start, p.end, p.looping
        ));
    }
    for set in &mdl.hitbox_sets {
        s.push_str(&format!(
            "  hitboxset: {} ({} hitboxes)\n",
            set.name,
            set.hitboxes.len()
        ));
        for hb in &set.hitboxes {
            s.push_str(&format!(
                "    hitbox: bone={} group={} min=({:.3},{:.3},{:.3}) max=({:.3},{:.3},{:.3}) name=\"{}\"\n",
                hb.bone,
                hb.group,
                hb.min[0],
                hb.min[1],
                hb.min[2],
                hb.max[0],
                hb.max[1],
                hb.max[2],
                hb.name
            ));
        }
    }
    for bp in &mdl.body_parts {
        if let Some(m) = bp.models.first() {
            if !m.eyeballs.is_empty() {
                s.push_str(&format!(
                    "eyeballs in {}: {}\n",
                    bp.name,
                    m.eyeballs.len()
                ));
            }
        }
    }
    if let Some(dir) = mdl_path.parent() {
        if let Some(stem) = mdl_path.file_stem() {
            let phy_path = dir.join(format!("{}.phy", stem.to_string_lossy()));
            if phy_path.exists() {
                if let Ok(data) = std::fs::read(&phy_path) {
                    if let Ok(phy) = crate::phy::Phy::parse(&data) {
                        s.push_str(&format!(
                            "physics: {} solids, {} convex meshes, {} faces, mass {}, concave {}\n",
                            phy.solids.len(),
                            crate::phy::mesh_count(&phy),
                            phy.face_count(),
                            phy.mass,
                            phy.concave
                        ));
                    }
                }
            }
        }
    }
    Ok(s)
}
