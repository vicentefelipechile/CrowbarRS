//! GMod playermodel walk preview.
//!
//! Garry's Mod animates playermodels with the shared player animation
//! model (`models/m_anm.mdl` included through `$includemodel`). The base
//! gamemode asks for `ACT_MP_WALK`, translated to `ACT_HL2MP_WALK`; the
//! engine resolves that activity against the included model's sequence
//! list (for m_anm.mdl: `walk_all`, a 9-way movement blend whose forward
//! blend is `a_WalkN`).
//!
//! This module loads that animation from the game folder (loose files or
//! the game's VPK archives), decodes it into per-frame local bone
//! transforms and retargets it by bone name onto the playermodel
//! skeleton, reproducing the pose GMod applies at runtime.

use crate::mdl::Mdl;
use crate::viewer::AnimClip;
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct GmodAnim {
    pub clip: AnimClip,
    pub activity: String,
    pub sequence: String,
    pub animation: String,
    pub source: String,
    pub fps: f32,
    pub matched_bones: usize,
    pub target_bones: usize,
    pub jiggle_bones: usize,
}

/// Map a user-facing activity name to the GMod HL2MP activity used by
/// the base gamemode's `TranslateActivity` table.
pub fn resolve_activity(name: &str) -> Result<String> {
    let n = name.trim().to_lowercase();
    let known = match n.as_str() {
        "walk" => "ACT_HL2MP_WALK",
        "run" => "ACT_HL2MP_RUN",
        "run_fast" => "ACT_HL2MP_RUN_FAST",
        "idle" => "ACT_HL2MP_IDLE",
        "crouchwalk" | "crouch_walk" => "ACT_HL2MP_WALK_CROUCH",
        "crouchidle" | "crouch_idle" => "ACT_HL2MP_IDLE_CROUCH",
        "swim" => "ACT_HL2MP_SWIM",
        "swimidle" | "swim_idle" => "ACT_HL2MP_SWIM_IDLE",
        "jump" => "ACT_HL2MP_JUMP_SLAM",
        other => {
            if other.starts_with("act_") {
                return Ok(other.to_uppercase());
            }
            bail!(
                "unknown activity '{}' (use walk, run, idle, crouchwalk, swim, jump or an ACT_* name)",
                name
            )
        }
    };
    Ok(known.to_string())
}

fn dir_looks_like_garrysmod(p: &Path) -> bool {
    p.join("garrysmod_dir.vpk").is_file()
        || p.join("models/m_anm.mdl").is_file()
        || (p.join("gameinfo.txt").is_file() && p.join("materials").is_dir())
}

/// Find the GMod `garrysmod` folder from an explicit path, environment
/// variables, or the model location (walking up from the addon folder).
pub fn find_game_dir(model_path: &Path, explicit: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(e) = explicit {
        candidates.push(e.to_path_buf());
    }
    for var in ["CROWBARRS_GMOD_DIR", "CROWBARRS_GAME"] {
        if let Ok(v) = std::env::var(var) {
            if !v.trim().is_empty() {
                candidates.push(PathBuf::from(v));
            }
        }
    }
    let abs_model = if model_path.is_absolute() {
        model_path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|d| d.join(model_path))
            .unwrap_or_else(|_| model_path.to_path_buf())
    };
    for anc in abs_model.ancestors() {
        candidates.push(anc.to_path_buf());
        candidates.push(anc.join("garrysmod"));
    }
    for c in candidates {
        if dir_looks_like_garrysmod(&c) {
            return Some(c);
        }
        let sub = c.join("garrysmod");
        if dir_looks_like_garrysmod(&sub) {
            return Some(sub);
        }
        let parent = c.join("..");
        if parent.is_dir() && dir_looks_like_garrysmod(&parent) {
            return Some(parent.canonicalize().unwrap_or(parent));
        }
    }
    None
}

fn find_vpk_dir_file(game_dir: &Path) -> Option<PathBuf> {
    let direct = game_dir.join("garrysmod_dir.vpk");
    if direct.is_file() {
        return Some(direct);
    }
    let mut found: Option<PathBuf> = None;
    if let Ok(entries) = std::fs::read_dir(game_dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.ends_with("_dir.vpk") && e.path().is_file() {
                if name == "garrysmod_dir.vpk" {
                    return Some(e.path());
                }
                if found.is_none() {
                    found = Some(e.path());
                }
            }
        }
    }
    found
}

struct GameAsset {
    bytes: Vec<u8>,
    ani: Option<Vec<u8>>,
    display: String,
}

fn read_game_asset(game_dir: &Path, rel: &str) -> Result<Option<GameAsset>> {
    let rel = rel.replace('\\', "/");
    let rel = rel.trim_start_matches('/');
    let fs_path = game_dir.join(rel);
    if fs_path.is_file() {
        let bytes = std::fs::read(&fs_path)
            .with_context(|| format!("reading {}", fs_path.display()))?;
        let ani_path = fs_path.with_extension("ani");
        let ani = std::fs::read(&ani_path).ok();
        return Ok(Some(GameAsset {
            bytes,
            ani,
            display: fs_path.display().to_string(),
        }));
    }
    if let Some(vpk) = find_vpk_dir_file(game_dir) {
        if let Some(bytes) = crate::packages::vpk_extract_entry(&vpk, rel)? {
            let ani_rel = rel
                .strip_suffix(".mdl")
                .map(|s| format!("{}.ani", s))
                .unwrap_or_default();
            let ani = if ani_rel.is_empty() {
                None
            } else {
                crate::packages::vpk_extract_entry(&vpk, &ani_rel).ok().flatten()
            };
            return Ok(Some(GameAsset {
                bytes,
                ani,
                display: format!("{}:{}", vpk.display(), rel),
            }));
        }
    }
    Ok(None)
}

struct SeqPick {
    sequence: String,
    animation: String,
    anim_index: usize,
}

fn pick_anim_index(mdl: &Mdl, seq: &crate::mdl::SeqInfo) -> Option<usize> {
    let idxs: Vec<i16> = seq.anim_indexes.iter().copied().filter(|i| *i >= 0).collect();
    if idxs.is_empty() {
        return None;
    }
    if idxs.len() == 1 {
        let a = idxs[0] as usize;
        return (a < mdl.animations.len()).then_some(a);
    }
    // Prefer an animation explicitly named like the forward direction
    // (a_WalkN, @walk_n, ...): N ends in 'n' while NW/NE/S/W/E/C do not.
    for &a in &idxs {
        let ai = a as usize;
        if let Some(d) = mdl.animations.get(ai) {
            let low = d.name.to_lowercase();
            if low.ends_with('n') && !low.ends_with("in") {
                return Some(ai);
            }
        }
    }
    if idxs.len() == 9 {
        // 9-way movement blend grid: SW S SE / W C E / NW N NE.
        // Forward walking is the N entry (index 7).
        let n = idxs[7] as usize;
        if n < mdl.animations.len() {
            return Some(n);
        }
    }
    let a = idxs[0] as usize;
    (a < mdl.animations.len()).then_some(a)
}

fn select_sequence(mdl: &Mdl, activity: &str) -> Option<SeqPick> {
    let mut matches: Vec<usize> = mdl
        .seq_details
        .iter()
        .enumerate()
        .filter(|(_, s)| s.activity_name.eq_ignore_ascii_case(activity))
        .map(|(i, _)| i)
        .collect();
    if matches.is_empty() && activity.eq_ignore_ascii_case("ACT_HL2MP_WALK") {
        matches = mdl
            .seq_details
            .iter()
            .enumerate()
            .filter(|(_, s)| s.name.eq_ignore_ascii_case("walk_all"))
            .map(|(i, _)| i)
            .collect();
    }
    // Prefer the canonical walk_all sequence when several share the
    // activity (HL2 models list variants).
    matches.sort_by_key(|&i| {
        let s = &mdl.seq_details[i];
        let pref = if s.name.eq_ignore_ascii_case("walk_all") {
            0
        } else if s.flags & 0x400 != 0 {
            2
        } else {
            1
        };
        (pref, i)
    });
    for si in matches {
        let seq = &mdl.seq_details[si];
        if let Some(anim_index) = pick_anim_index(mdl, seq) {
            let desc = &mdl.animations[anim_index];
            if desc.frame_count > 0 {
                return Some(SeqPick {
                    sequence: seq.name.clone(),
                    animation: desc.name.clone(),
                    anim_index,
                });
            }
        }
    }
    None
}

struct SourceAsset {
    display: String,
    bytes: Vec<u8>,
    ani: Option<Vec<u8>>,
    mdl: Mdl,
}

fn load_activity_from(
    asset: SourceAsset,
    activity: &str,
    game_dir: Option<&Path>,
    depth: usize,
) -> Result<(SourceAsset, SeqPick)> {
    if let Some(pick) = select_sequence(&asset.mdl, activity) {
        return Ok((asset, pick));
    }
    if depth == 0 {
        bail!(
            "activity {} not found in included models (tried from {})",
            activity,
            asset.display
        );
    }
    let includes = asset.mdl.include_models.clone();
    for inc in includes {
        let mut rels = vec![inc.replace('\\', "/")];
        let r = rels[0].clone();
        if !r.to_lowercase().starts_with("models/") {
            rels.push(format!("models/{}", r.trim_start_matches('/')));
        }
        for rel in rels {
            let Some(gd) = game_dir else {
                bail!(
                    "model includes '{}' but no GMod game folder was found; pass --game <garrysmod dir>",
                    inc
                );
            };
            match read_game_asset(gd, &rel) {
                Ok(Some(ga)) => {
                    let mdl = Mdl::parse(&ga.bytes)
                        .with_context(|| format!("parsing included model {}", rel))?;
                    let asset = SourceAsset {
                        display: ga.display,
                        bytes: ga.bytes,
                        ani: ga.ani,
                        mdl,
                    };
                    if let Ok(found) = load_activity_from(asset, activity, game_dir, depth - 1) {
                        return Ok(found);
                    }
                }
                _ => continue,
            }
        }
    }
    bail!(
        "no sequence for activity {} in {} or its included models",
        activity,
        asset.display
    )
}

fn parse_named_animation_smd(
    text: &str,
) -> Result<Vec<HashMap<String, ([f32; 3], [f32; 3])>>> {
    let mut id_name: HashMap<i32, String> = HashMap::new();
    let mut frames: Vec<HashMap<String, ([f32; 3], [f32; 3])>> = Vec::new();
    let mut section = "";
    let mut current: Option<HashMap<String, ([f32; 3], [f32; 3])>> = None;
    for line in text.lines() {
        let t = line.trim();
        if t == "nodes" || t == "skeleton" || t == "triangles" {
            section = t;
            continue;
        }
        if t == "end" {
            if section == "skeleton" {
                if let Some(f) = current.take() {
                    frames.push(f);
                }
            }
            section = "";
            continue;
        }
        if section == "nodes" {
            let parts: Vec<&str> = t.splitn(3, char::is_whitespace).collect();
            if parts.len() >= 2 {
                if let Ok(id) = parts[0].parse::<i32>() {
                    let rest = t[parts[0].len()..].trim_start();
                    let name = if let Some(st) = rest.strip_prefix('"') {
                        st.find('"').map(|e| st[..e].to_string()).unwrap_or_default()
                    } else {
                        rest.split_whitespace().next().unwrap_or("").to_string()
                    };
                    id_name.insert(id, name);
                }
            }
        } else if section == "skeleton" {
            if t.starts_with("time") {
                if let Some(f) = current.take() {
                    frames.push(f);
                }
                current = Some(HashMap::new());
                continue;
            }
            if let Some(map) = current.as_mut() {
                let f: Vec<f32> = t
                    .split_whitespace()
                    .filter_map(|x| x.parse().ok())
                    .collect();
                if f.len() >= 7 {
                    let id = f[0] as i32;
                    let Some(name) = id_name.get(&id) else {
                        continue;
                    };
                    let d = 180.0 / std::f32::consts::PI;
                    map.insert(
                        name.clone(),
                        ([f[1], f[2], f[3]], [f[4] * d, f[5] * d, f[6] * d]),
                    );
                }
            }
        }
    }
    if let Some(f) = current.take() {
        frames.push(f);
    }
    if frames.is_empty() {
        bail!("animation produced no skeleton frames");
    }
    // write_animation_smd_with_ani already applies the same root-bone
    // axis adjustment the decompiler/reference SMD convention expects
    // (raw reference skeleton root: (0,-0.534,38.567), rot 90° about X).
    Ok(frames)
}

/// Load a GMod playermodel activity (default walk) from the model's own
/// sequences or its `$includemodel` animation source and retarget it onto
/// the playermodel skeleton by bone name.
pub fn load_gmod_anim(
    model_path: &Path,
    game_dir: Option<&Path>,
    activity_name: &str,
    mesh: Option<&crate::viewer::SmdMesh>,
    simulate_jiggle: bool,
) -> Result<GmodAnim> {
    let activity = resolve_activity(activity_name)?;
    let target_bytes = std::fs::read(model_path)
        .with_context(|| format!("reading {}", model_path.display()))?;
    let target_mdl = Mdl::parse(&target_bytes)
        .with_context(|| format!("parsing {}", model_path.display()))?;
    let game_dir = find_game_dir(model_path, game_dir);
    let own_ani = model_path.with_extension("ani");
    let target_ani = std::fs::read(&own_ani).ok();
    let target_asset = SourceAsset {
        display: model_path.display().to_string(),
        bytes: target_bytes.clone(),
        ani: target_ani.clone(),
        mdl: target_mdl.clone(),
    };
    let (source, pick) = load_activity_from(target_asset, &activity, game_dir.as_deref(), 6)?;
    let desc = &source.mdl.animations[pick.anim_index];
    let smd_text = crate::anim::write_animation_smd_with_ani(
        &source.mdl,
        &source.bytes,
        source.ani.as_deref(),
        desc,
    )
    .with_context(|| {
        format!(
            "decoding animation '{}' (sequence '{}') from {}",
            pick.animation, pick.sequence, source.display
        )
    })?;
    if let Ok(p) = std::env::var("CROWBARRS_DEBUG_WALK_SMD") {
        let _ = std::fs::write(p, &smd_text);
    }
    let named_frames = parse_named_animation_smd(&smd_text)?;
    // Source animations are absolute local transforms: the included
    // m_anm animation forces its own (tall ValveBiped) bone positions.
    // Custom-proportion playermodels compensate with an autoplay delta
    // sequence (usually "proportions", flags autoplay|delta) that is
    // layered additively over the base animation (CalcBonePosition adds
    // the decoded delta to the animated bone). Reproduce that layering
    // here so chibi playermodels keep their own proportions exactly as
    // they do in game.
    let mut delta_layers: Vec<Vec<HashMap<String, ([f32; 3], [f32; 3])>>> = Vec::new();
    let root_names: Vec<String> = target_mdl
        .bones
        .iter()
        .filter(|b| b.parent < 0)
        .map(|b| b.name.clone())
        .collect();
    for seq in &target_mdl.seq_details {
        if seq.flags & 0x8 == 0 || seq.flags & 0x4 == 0 {
            continue;
        }
        let Some(&ai16) = seq.anim_indexes.first() else {
            continue;
        };
        if ai16 < 0 {
            continue;
        }
        let ai = ai16 as usize;
        let Some(desc) = target_mdl.animations.get(ai) else {
            continue;
        };
        let layer_text = match crate::anim::write_animation_smd_with_ani(
            &target_mdl,
            &target_bytes,
            target_ani.as_deref(),
            desc,
        ) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let mut frames = parse_named_animation_smd(&layer_text)?;
        // The SMD exporter always applies the root-bone yaw adjustment
        // (-90°); a delta animation has no root rest rotation, so undo
        // it on the root bone for additive layering.
        for frame in &mut frames {
            for root in &root_names {
                if let Some((_pos, rot)) = frame.get_mut(root) {
                    rot[2] += 90.0;
                }
            }
        }
        if !frames.is_empty() {
            delta_layers.push(frames);
        }
    }
    if let Ok(p) = std::env::var("CROWBARRS_DEBUG_WALK_DELTAS") {
        let mut lines = String::new();
        for (li, layer) in delta_layers.iter().enumerate() {
            lines.push_str(&format!("layer {}: {} frames\n", li, layer.len()));
            if let Some(f) = layer.first() {
                for (name, (pos, rot)) in f {
                    if pos.iter().any(|v| v.abs() > 1e-4)
                        || rot.iter().any(|v| v.abs() > 1e-4)
                    {
                        lines.push_str(&format!(
                            "  {} pos={:?} rot={:?}\n",
                            name, pos, rot
                        ));
                    }
                }
            }
        }
        let _ = std::fs::write(p, lines);
    }
    let mut matched_bones = 0usize;
    if let Some(sf) = named_frames.first() {
        for b in &target_mdl.bones {
            if sf.contains_key(&b.name) {
                matched_bones += 1;
            }
        }
    }
    if matched_bones == 0 {
        bail!(
            "animation source {} has no bones matching the playermodel skeleton",
            source.display
        );
    }
    let rad_to_deg = 180.0f32 / std::f32::consts::PI;
    let mut out_frames: Vec<HashMap<i32, ([f32; 3], [f32; 3])>> =
        Vec::with_capacity(named_frames.len());
    for (fi, sf) in named_frames.iter().enumerate() {
        let mut tf: HashMap<i32, ([f32; 3], [f32; 3])> = HashMap::new();
        for (i, tb) in target_mdl.bones.iter().enumerate() {
            let (mut pos, mut rot) = if let Some(&(p, r)) = sf.get(&tb.name) {
                (p, r)
            } else {
                (
                    tb.pos,
                    [
                        tb.rotation[0] * rad_to_deg,
                        tb.rotation[1] * rad_to_deg,
                        tb.rotation[2] * rad_to_deg,
                    ],
                )
            };
            for layer in &delta_layers {
                let df = &layer[fi % layer.len()];
                if let Some(&(dp, dr)) = df.get(&tb.name) {
                    for c in 0..3 {
                        pos[c] += dp[c];
                        let mut d = dr[c];
                        d = ((d + 180.0).rem_euclid(360.0)) - 180.0;
                        rot[c] += d;
                    }
                }
            }
            tf.insert(i as i32, (pos, rot));
        }
        out_frames.push(tf);
    }
    let fps = if desc.fps > 0.0 { desc.fps } else { 30.0 };
    let jiggle_bones = if simulate_jiggle {
        crate::jiggle::simulate_jigglebones(
            mesh,
            &target_mdl.bones,
            &mut out_frames,
            fps,
        )
    } else {
        0
    };
    Ok(GmodAnim {
        clip: AnimClip {
            frames: out_frames,
            fps,
        },
        activity,
        sequence: pick.sequence,
        animation: pick.animation,
        source: source.display,
        fps,
        matched_bones,
        target_bones: target_mdl.bones.len(),
        jiggle_bones,
    })
}
