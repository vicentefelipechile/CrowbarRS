use anyhow::{bail, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct SmdMesh {
    /// flattened triangles (3 model-space positions each, bind pose)
    pub tris: Vec<[[f32; 3]; 3]>,
    pub normals: Vec<[[f32; 3]; 3]>,
    pub uv: Vec<[[f32; 2]; 3]>,
    pub weights: Vec<[Vec<(i32, f32)>; 3]>,
    pub materials: Vec<String>,
    pub parents: std::collections::HashMap<i32, i32>,
    pub bind_local: std::collections::HashMap<i32, ([f32; 3], [f32; 3])>,
    pub bind_world: std::collections::HashMap<i32, (Mat3, [f32; 3])>,
    pub textures: std::collections::HashMap<String, crate::texture::TextureImage>,
    pub center: [f32; 3],
    pub radius: f32,
}

pub type Mat3 = [[f32; 3]; 3]; // row-major

#[derive(Debug, Clone, Default)]
pub struct AnimClip {
    /// per-frame bone local transforms (pos, euler degrees)
    pub frames: Vec<std::collections::HashMap<i32, ([f32; 3], [f32; 3])>>,
    /// playback rate in frames per second (0 = unspecified, default 30)
    pub fps: f32,
}

pub fn load_animation_smd(path: &Path) -> Result<AnimClip> {
    let text = std::fs::read_to_string(path)?;
    let mut frames: Vec<std::collections::HashMap<i32, ([f32; 3], [f32; 3])>> = Vec::new();
    let mut section = "";
    let mut current: Option<std::collections::HashMap<i32, ([f32; 3], [f32; 3])>> = None;
    for line in text.lines() {
        let t = line.trim();
        if t == "skeleton" || t == "nodes" || t == "triangles" {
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
        if section == "skeleton" {
            if t.starts_with("time") {
                if let Some(f) = current.take() {
                    frames.push(f);
                }
                current = Some(std::collections::HashMap::new());
                continue;
            }
            if let Some(map) = current.as_mut() {
                let f: Vec<f32> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                if f.len() >= 7 {
                    // SMD skeleton rotations are radians; convert to degrees
                    let d = 180.0 / std::f32::consts::PI;
                    map.insert(
                        f[0] as i32,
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
        bail!("no skeleton frames in animation SMD {}", path.display());
    }
    Ok(AnimClip { frames, fps: 30.0 })
}

/// Linear-blend skinning of the bind mesh by one animation frame.
pub fn skin_frame(mesh: &SmdMesh, clip: &AnimClip, frame_idx: usize) -> Vec<[[f32; 3]; 3]> {
    let frame = match clip.frames.get(frame_idx) {
        Some(f) => f,
        None => return mesh.tris.clone(),
    };
    let mut cache: HashMap<i32, (Mat3, [f32; 3])> = HashMap::new();
    fn frame_world(
        id: i32,
        mesh: &SmdMesh,
        frame: &HashMap<i32, ([f32; 3], [f32; 3])>,
        cache: &mut HashMap<i32, (Mat3, [f32; 3])>,
        depth: usize,
    ) -> (Mat3, [f32; 3]) {
        if let Some(w) = cache.get(&id) {
            return *w;
        }
        let (pos, eul) = frame
            .get(&id)
            .copied()
            .or_else(|| mesh.bind_local.get(&id).copied())
            .unwrap_or(([0.0; 3], [0.0; 3]));
        let rot = euler_to_matrix_deg(eul);
        let parent = mesh.parents.get(&id).copied().unwrap_or(-1);
        let world = if parent >= 0 && depth < 512 {
            let (pm, pt) = frame_world(parent, mesh, frame, cache, depth + 1);
            let m = mat_mul(&pm, &rot);
            let tp = mat_vec(&pm, pos);
            (m, [tp[0] + pt[0], tp[1] + pt[1], tp[2] + pt[2]])
        } else {
            (rot, pos)
        };
        cache.insert(id, world);
        world
    }
    let mut skin_cache: HashMap<i32, (Mat3, [f32; 3])> = HashMap::new();
    let mut out: Vec<[[f32; 3]; 3]> = Vec::with_capacity(mesh.tris.len());
    for (ti, tri) in mesh.tris.iter().enumerate() {
        let mut wt = [[0.0f32; 3]; 3];
        for ci in 0..3 {
            let p = tri[ci];
            let ws = &mesh.weights[ti][ci];
            let total: f32 = ws.iter().map(|w| w.1).sum();
            if ws.is_empty() || total <= 0.0 {
                wt[ci] = p;
                continue;
            }
            let mut acc = [0.0f32; 3];
            for (bone, w) in ws {
                let (sm, st) = *skin_cache.entry(*bone).or_insert_with(|| {
                    let (fm, ft) = frame_world(*bone, mesh, frame, &mut cache, 0);
                    let (bm, bt) = mesh
                        .bind_world
                        .get(bone)
                        .copied()
                        .unwrap_or(([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3]));
                    // S = Wframe * inv(Wbind); inv rot = transpose.
                    // S_trans = tf - Rf * Rb^T * tb
                    let mut rt = [[0.0f32; 3]; 3];
                    for r in 0..3 {
                        for c in 0..3 {
                            rt[r][c] = bm[c][r];
                        }
                    }
                    let sm = mat_mul(&fm, &rt);
                    let corr = mat_vec(&fm, mat_vec(&rt, bt));
                    (sm, [ft[0] - corr[0], ft[1] - corr[1], ft[2] - corr[2]])
                });
                let rp = mat_vec(&sm, p);
                let f = w / total;
                acc[0] += (rp[0] + st[0]) * f;
                acc[1] += (rp[1] + st[1]) * f;
                acc[2] += (rp[2] + st[2]) * f;
            }
            wt[ci] = acc;
        }
        out.push(wt);
    }
    out
}

fn euler_to_matrix_deg(e: [f32; 3]) -> Mat3 {
    // SMD/MDL bone rotations use the ZYX convention: R = Rz * Ry * Rx
    // (verified against MDL bone quaternions and poseToBone matrices).
    let (sx, cx) = e[0].to_radians().sin_cos();
    let (sy, cy) = e[1].to_radians().sin_cos();
    let (sz, cz) = e[2].to_radians().sin_cos();
    let rx = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
    let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let rz = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    mat_mul(&mat_mul(&rz, &ry), &rx)
}

fn mat_vec(m: &Mat3, v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut m = [[0.0f32; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            m[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    m
}

fn world_of(
    id: i32,
    parents: &HashMap<i32, i32>,
    local: &HashMap<i32, ([f32; 3], [f32; 3])>,
    cache: &mut HashMap<i32, (Mat3, [f32; 3])>,
    depth: usize,
) -> (Mat3, [f32; 3]) {
    if let Some(w) = cache.get(&id) {
        return *w;
    }
    let (pos, eul) = local.get(&id).copied().unwrap_or(([0.0; 3], [0.0; 3]));
    let rot = euler_to_matrix_deg(eul);
    let parent = parents.get(&id).copied().unwrap_or(-1);
    let world = if parent >= 0 && depth < 512 {
        let (pm, pt) = world_of(parent, parents, local, cache, depth + 1);
        let m = mat_mul(&pm, &rot);
        let tp = mat_vec(&pm, pos);
        (m, [tp[0] + pt[0], tp[1] + pt[1], tp[2] + pt[2]])
    } else {
        (rot, pos)
    };
    cache.insert(id, world);
    world
}

/// Set mesh bounds to the combined bounds of every frame in the clip so
/// exported PNG/GIF frames share a stable camera framing.
pub fn prepare_clip_bounds(mesh: &mut SmdMesh, clip: &AnimClip) {
    if let Some((center, radius)) = clip_bounds(mesh, clip) {
        mesh.center = center;
        mesh.radius = radius;
    }
}

/// Render one frame of an animation clip to a PNG using the software
/// renderer (same output as the CLI `preview` command).
pub fn export_clip_png(
    mesh: &mut SmdMesh,
    clip: &AnimClip,
    frame: usize,
    opts: crate::render::RenderOptions,
    path: &Path,
) -> Result<()> {
    if frame >= clip.frames.len() {
        bail!(
            "animation frame {} is out of range ({} frame(s))",
            frame,
            clip.frames.len()
        );
    }
    let w = opts.width.clamp(16, 8192);
    let h = opts.height.clamp(16, 8192);
    prepare_clip_bounds(mesh, clip);
    let tris = skin_frame(mesh, clip, frame);
    let ropts = crate::render::RenderOptions {
        width: w,
        height: h,
        ..opts
    };
    let image = crate::render::render_mesh(mesh, &tris, ropts);
    crate::render::save_png(path, w, h, &image)
}

/// Render the whole animation clip as a looping GIF.
pub fn export_clip_gif(
    mesh: &mut SmdMesh,
    clip: &AnimClip,
    opts: crate::render::RenderOptions,
    path: &Path,
) -> Result<(usize, u16)> {
    if clip.frames.is_empty() {
        bail!("animation clip has no frames");
    }
    let w = opts.width.clamp(16, 8192);
    let h = opts.height.clamp(16, 8192);
    prepare_clip_bounds(mesh, clip);
    let ropts = crate::render::RenderOptions {
        width: w,
        height: h,
        ..opts
    };
    let mut frames: Vec<Vec<u8>> = Vec::with_capacity(clip.frames.len());
    for fi in 0..clip.frames.len() {
        let tris = skin_frame(mesh, clip, fi);
        frames.push(crate::render::render_mesh(mesh, &tris, ropts));
    }
    let fps = if clip.fps > 0.0 { clip.fps } else { 30.0 };
    let delay_cs = ((100.0 / fps).round() as u16).max(1);
    crate::gif::save_gif(path, w, h, &frames, delay_cs)?;
    Ok((frames.len(), delay_cs))
}

/// Load a reference-mesh SMD (nodes + skeleton time 0 + triangles)
/// into world-space triangles for the 3D preview.
pub fn load_reference_smd(path: &Path) -> Result<SmdMesh> {
    let mut mesh = parse_reference_smd(path, false)?;
    attach_textures(&mut mesh, path);
    Ok(mesh)
}

fn parse_reference_smd(path: &Path, allow_empty: bool) -> Result<SmdMesh> {
    let text = std::fs::read_to_string(path)?;
    let mut parents: HashMap<i32, i32> = HashMap::new();
    let mut local: HashMap<i32, ([f32; 3], [f32; 3])> = HashMap::new();
    let mut raw_tris: Vec<[(i32, [f32; 3], [f32; 3], [f32; 2], Vec<(i32, f32)>); 3]> = Vec::new();
    let mut tri_normals: Vec<[[f32; 3]; 3]> = Vec::new();
    let mut tri_uv: Vec<[[f32; 2]; 3]> = Vec::new();
    let mut tri_weights: Vec<[Vec<(i32, f32)>; 3]> = Vec::new();
    let mut tri_materials: Vec<String> = Vec::new();
    let mut current_material = String::from("default");
    let mut section = "";
    let mut in_first_frame = false;
    let mut pending: Vec<(i32, [f32; 3], [f32; 3], [f32; 2], Vec<(i32, f32)>)> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t == "nodes" || t == "skeleton" || t == "triangles" {
            section = t;
            in_first_frame = false;
            continue;
        }
        if t == "end" {
            section = "";
            continue;
        }
        match section {
            "nodes" => {
                let parts: Vec<&str> = t.split_whitespace().collect();
                if parts.len() >= 3 {
                    if let (Ok(id), Ok(parent)) =
                        (parts[0].parse::<i32>(), parts[2].parse::<i32>())
                    {
                        parents.insert(id, parent);
                    }
                }
            }
            "skeleton" => {
                if t.starts_with("time") {
                    in_first_frame = local.is_empty();
                    continue;
                }
                if !in_first_frame {
                    continue;
                }
                let f: Vec<f32> = t
                    .split_whitespace()
                    .filter_map(|x| x.parse().ok())
                    .collect();
                if f.len() >= 7 {
                    let d = 180.0 / std::f32::consts::PI;
                    local.insert(
                        f[0] as i32,
                        (
                            [f[1], f[2], f[3]],
                            [f[4] * d, f[5] * d, f[6] * d],
                        ),
                    );
                }
            }
            "triangles" => {
                let parts: Vec<&str> = t.split_whitespace().collect();
                if parts.len() >= 4 && parts[0].parse::<i32>().is_ok() {
                    let bone: i32 = parts[0].parse().unwrap();
                    let p = [
                        parts[1].parse::<f32>().unwrap_or(0.0),
                        parts[2].parse::<f32>().unwrap_or(0.0),
                        parts[3].parse::<f32>().unwrap_or(0.0),
                    ];
                    let n = [
                        parts[4].parse::<f32>().unwrap_or(0.0),
                        parts[5].parse::<f32>().unwrap_or(0.0),
                        parts[6].parse::<f32>().unwrap_or(1.0),
                    ];
                    let uv = [
                        parts.get(7).and_then(|s| s.parse().ok()).unwrap_or(0.0),
                        parts.get(8).and_then(|s| s.parse().ok()).unwrap_or(0.0),
                    ];
                    let mut ws = Vec::new();
                    if let Some(cnt) = parts.get(9).and_then(|s| s.parse::<usize>().ok()) {
                        for k in 0..cnt {
                            if let (Some(b), Some(w)) = (
                                parts.get(10 + k * 2).and_then(|s| s.parse::<i32>().ok()),
                                parts.get(11 + k * 2).and_then(|s| s.parse::<f32>().ok()),
                            ) {
                                ws.push((b, w));
                            }
                        }
                    }
                    if ws.is_empty() {
                        ws.push((bone, 1.0));
                    }
                    pending.push((bone, p, n, uv, ws));
                    if pending.len() == 3 {
                        raw_tris.push([pending[0].clone(), pending[1].clone(), pending[2].clone()]);
                        tri_normals.push([pending[0].2, pending[1].2, pending[2].2]);
                        tri_uv.push([pending[0].3, pending[1].3, pending[2].3]);
                        tri_weights
                            .push([pending[0].4.clone(), pending[1].4.clone(), pending[2].4.clone()]);
                        tri_materials.push(current_material.clone());
                        pending.clear();
                    }
                } else if !t.is_empty() && !t.starts_with("//") {
                    current_material = t.trim_matches('"').to_string();
                }
            }
            _ => {}
        }
    }
    if raw_tris.is_empty() && !allow_empty {
        bail!("no triangles found in SMD {}", path.display());
    }
    // SMD triangle positions are already in model space (the bone
    // index on each vertex only carries skinning weights), so they
    // are used as-is for the preview.
    let tris: Vec<[[f32; 3]; 3]> = raw_tris.iter().map(|t| [t[0].1, t[1].1, t[2].1]).collect();
    let mut bw_cache: HashMap<i32, (Mat3, [f32; 3])> = HashMap::new();
    let all_ids: Vec<i32> = parents
        .keys()
        .chain(local.keys())
        .copied()
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    for id in &all_ids {
        world_of(*id, &parents, &local, &mut bw_cache, 0);
    }
    let mut mesh = SmdMesh {
        normals: tri_normals,
        uv: tri_uv,
        weights: tri_weights,
        materials: tri_materials,
        parents: parents.clone(),
        bind_local: local.clone(),
        bind_world: bw_cache,
        textures: std::collections::HashMap::new(),
        center: [0.0; 3],
        radius: 0.001,
        tris,
    };
    recompute_mesh_bounds(&mut mesh);
    Ok(mesh)
}

fn recompute_mesh_bounds(mesh: &mut SmdMesh) {
    if mesh.tris.is_empty() {
        mesh.center = [0.0; 3];
        mesh.radius = 0.001;
        return;
    }
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for tri in &mesh.tris {
        for p in tri {
            for c in 0..3 {
                min[c] = min[c].min(p[c]);
                max[c] = max[c].max(p[c]);
            }
        }
    }
    mesh.center = [
        (min[0] + max[0]) / 2.0,
        (min[1] + max[1]) / 2.0,
        (min[2] + max[2]) / 2.0,
    ];
    mesh.radius = [
        (max[0] - min[0]) / 2.0,
        (max[1] - min[1]) / 2.0,
        (max[2] - min[2]) / 2.0,
    ]
    .into_iter()
    .fold(0.0f32, f32::max)
    .max(0.001);
}

fn merge_mesh_part(dst: &mut Option<SmdMesh>, part: SmdMesh) {
    match dst {
        None => *dst = Some(part),
        Some(m) => {
            if m.parents.is_empty() {
                m.parents = part.parents;
            }
            if m.bind_local.is_empty() {
                m.bind_local = part.bind_local;
            }
            if m.bind_world.is_empty() {
                m.bind_world = part.bind_world;
            }
            m.tris.extend(part.tris);
            m.normals.extend(part.normals);
            m.uv.extend(part.uv);
            m.weights.extend(part.weights);
            m.materials.extend(part.materials);
        }
    }
}

/// Combined world-space bounds of a mesh posed by every frame of a clip.
/// Used to keep the camera framing stable across a walk cycle.
pub fn clip_bounds(mesh: &SmdMesh, clip: &AnimClip) -> Option<([f32; 3], f32)> {
    if clip.frames.is_empty() {
        return None;
    }
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    let mut any = false;
    for fi in 0..clip.frames.len() {
        let tris = skin_frame(mesh, clip, fi);
        for tri in &tris {
            for p in tri {
                any = true;
                for c in 0..3 {
                    min[c] = min[c].min(p[c]);
                    max[c] = max[c].max(p[c]);
                }
            }
        }
    }
    if !any {
        return None;
    }
    let center = [
        (min[0] + max[0]) / 2.0,
        (min[1] + max[1]) / 2.0,
        (min[2] + max[2]) / 2.0,
    ];
    let radius = [
        (max[0] - min[0]) / 2.0,
        (max[1] - min[1]) / 2.0,
        (max[2] - min[2]) / 2.0,
    ]
    .into_iter()
    .fold(0.0f32, f32::max)
    .max(0.001);
    Some((center, radius))
}

/// Resolve a relative path below `root` matching each component
/// case-insensitively (VMT `$basetexture` names are Windows-style and
/// Linux filesystems are case-sensitive).
fn resolve_case_insensitive(root: &Path, rel: &str) -> Option<PathBuf> {
    let mut cur = root.to_path_buf();
    for comp in rel.split(['/', '\\']).filter(|c| !c.is_empty()) {
        let exact = cur.join(comp);
        if exact.exists() {
            cur = exact;
            continue;
        }
        let mut found: Option<PathBuf> = None;
        if let Ok(entries) = std::fs::read_dir(&cur) {
            for e in entries.flatten() {
                if e.file_name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(comp)
                {
                    found = Some(e.path());
                    break;
                }
            }
        }
        cur = found?;
    }
    if cur.exists() {
        Some(cur)
    } else {
        None
    }
}

fn vmt_tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }
        if c == '/' && line[line.len() - chars.clone().count()..].starts_with("//") {
            break;
        }
        if c == '"' {
            chars.next();
            let mut cur = String::new();
            while let Some(&n) = chars.peek() {
                chars.next();
                if n == '"' {
                    break;
                }
                cur.push(n);
            }
            out.push(cur);
        } else {
            let mut cur = String::new();
            while let Some(&n) = chars.peek() {
                if n.is_whitespace() {
                    break;
                }
                cur.push(n);
                chars.next();
            }
            if !cur.is_empty() {
                out.push(cur);
            }
        }
    }
    out
}

fn vmt_material_texture(text: &str) -> Option<String> {
    // EyeRefract materials carry the visible iris in $Iris and the
    // sclera/fallback in $basetexture; prefer $Iris when present.
    let mut basetexture: Option<String> = None;
    for line in text.lines() {
        let toks = vmt_tokens(line.trim());
        if toks.len() < 2 {
            continue;
        }
        let key = toks[0].trim_matches('"').to_lowercase();
        let val = toks[1].trim_matches('"').to_string();
        if val.is_empty() {
            continue;
        }
        if key == "$iris" {
            return Some(val);
        }
        if key == "$basetexture" && basetexture.is_none() {
            basetexture = Some(val);
        }
    }
    basetexture
}

/// Score how well a candidate asset path fits the model location.
/// Shared names like `eyeball_l.vmt` exist in many packs, so prefer
/// paths sharing directory names with the model and bonus components
/// that appear in the model file stem (`millie_pm` -> `millie`).
fn asset_path_score(candidate: &Path, model_path: &Path) -> i32 {
    let model_components: std::collections::HashSet<String> = model_path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    let stem = model_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let stem_tokens: std::collections::HashSet<String> = stem
        .split(['_', '-', '.'])
        .filter(|t| t.len() >= 3)
        .map(|t| t.to_string())
        .collect();
    let mut score = 0i32;
    for comp in candidate.components() {
        let c = comp.as_os_str().to_string_lossy().to_lowercase();
        if c.len() < 3 {
            continue;
        }
        if model_components.contains(&c) {
            score += 10;
        }
        if stem_tokens.contains(&c) {
            score += 25;
        }
    }
    score
}

fn best_asset(candidates: &[std::path::PathBuf], model_path: &Path) -> Option<std::path::PathBuf> {
    let mut best: Option<(i32, std::path::PathBuf)> = None;
    for c in candidates {
        let score = asset_path_score(c, model_path);
        match &best {
            Some((s, _)) if *s >= score => {}
            _ => best = Some((score, c.clone())),
        }
    }
    best.map(|(_, p)| p)
}

/// Find and load VTF textures for the mesh materials by searching
/// `materials/` trees above the SMD/MDL (and $CROWBARRS_TEXTURES).
pub fn attach_textures(mesh: &mut SmdMesh, smd_path: &Path) {
    let mut roots: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("CROWBARRS_TEXTURES") {
        if !p.is_empty() {
            roots.push(PathBuf::from(p));
        }
    }
    let mut dir = smd_path.parent().map(|p| p.to_path_buf());
    for _ in 0..8 {
        match dir {
            Some(d) => {
                roots.push(d.clone());
                dir = d.parent().map(|p| p.to_path_buf());
            }
            None => break,
        }
    }
    let wanted: Vec<String> = mesh
        .materials
        .iter()
        .filter(|m| !m.is_empty())
        .cloned()
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let mut seen_roots: std::collections::HashSet<std::path::PathBuf> =
        std::collections::HashSet::new();
    // Walk each materials/ folder once and index by lowercase stem.
    let mut vtf_index: std::collections::HashMap<String, Vec<std::path::PathBuf>> =
        std::collections::HashMap::new();
    let mut vmt_index: std::collections::HashMap<String, Vec<std::path::PathBuf>> =
        std::collections::HashMap::new();
    for root in &roots {
        let mat_root = root.join("materials");
        if !mat_root.is_dir() {
            continue;
        }
        let canon = mat_root.canonicalize().unwrap_or_else(|_| mat_root.clone());
        if !seen_roots.insert(canon) {
            continue;
        }
        let mut stack = vec![mat_root];
        let mut visited = 0usize;
        while let Some(d) = stack.pop() {
            if let Ok(entries) = std::fs::read_dir(&d) {
                for e in entries.flatten() {
                    visited += 1;
                    if visited > 20000 {
                        break;
                    }
                    let p = e.path();
                    if p.is_dir() {
                        stack.push(p);
                    } else if let Some(ext) = p.extension() {
                        let fstem = p
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_lowercase())
                            .unwrap_or_default();
                        if ext.eq_ignore_ascii_case("vtf") {
                            vtf_index.entry(fstem).or_default().push(p);
                        } else if ext.eq_ignore_ascii_case("vmt") {
                            vmt_index.entry(fstem).or_default().push(p);
                        }
                    }
                }
            }
        }
    }
    for mat in wanted {
        let stem = mat
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&mat)
            .rsplit_once('.')
            .map(|(a, _)| a)
            .unwrap_or(&mat)
            .to_lowercase();
        let vtf_best = vtf_index
            .get(&stem)
            .and_then(|c| best_asset(c, smd_path))
            .map(|p| (asset_path_score(&p, smd_path), p));
        let vmt_best = vmt_index
            .get(&stem)
            .and_then(|c| best_asset(c, smd_path))
            .map(|p| (asset_path_score(&p, smd_path), p));
        let mut found: Option<PathBuf> = None;
        // A matching VMT next to the model is more reliable than a bare
        // VTF with the same name from an unrelated pack.
        let prefer_vmt = match (&vtf_best, &vmt_best) {
            (Some(_), Some((vs, _))) => vmt_best.as_ref().map(|(s, _)| s) >= Some(vs),
            (None, Some(_)) => true,
            _ => false,
        };
        if prefer_vmt {
            if let Some(vmts) = vmt_index.get(&stem) {
                let mut ordered = vmts.clone();
                ordered.sort_by_key(|c| std::cmp::Reverse(asset_path_score(c, smd_path)));
                for vmt in ordered {
                    let Ok(text) = std::fs::read_to_string(&vmt) else {
                        continue;
                    };
                    let Some(base) = vmt_material_texture(&text) else {
                        continue;
                    };
                    let rel = format!("{}.vtf", base.replace('\\', "/"));
                    for root in &roots {
                        if let Some(cand) =
                            resolve_case_insensitive(&root.join("materials"), &rel)
                        {
                            found = Some(cand);
                            break;
                        }
                    }
                    if found.is_some() {
                        break;
                    }
                }
            }
        }
        if found.is_none() {
            found = vtf_best.map(|(_, p)| p);
        }
        if let Some(p) = found {
            if let Ok(tex) = crate::texture::load_vtf(&p) {
                mesh.textures.insert(mat, tex);
            }
        }
    }
}

struct PreviewTempDir(std::path::PathBuf);

impl Drop for PreviewTempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Load a mesh for preview from either an SMD or a compiled MDL.
/// MDL files are decompiled into a temporary folder (reference mesh
/// only) and textures are searched from the original model location.
pub fn load_preview_mesh(input: &Path) -> Result<SmdMesh> {
    load_preview_mesh_with_bodygroups(input, None)
}

/// Like `load_preview_mesh`, optionally selecting one model index per
/// bodygroup (missing entries default to model 0).
pub fn load_preview_mesh_with_bodygroups(
    input: &Path,
    bodygroups: Option<&[usize]>,
) -> Result<SmdMesh> {
    load_preview_mesh_with_options(input, bodygroups, 0)
}

/// Like `load_preview_mesh`, selecting bodygroup model indices and LOD.
pub fn load_preview_mesh_with_options(
    input: &Path,
    bodygroups: Option<&[usize]>,
    lod: usize,
) -> Result<SmdMesh> {
    let ext = input
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "smd" => load_reference_smd(input),
        "mdl" => {
            let unique = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let tmp = std::env::temp_dir().join(format!(
                "crowbarrs-preview-{}-{}",
                std::process::id(),
                unique
            ));
            let _guard = PreviewTempDir(tmp.clone());
            let mut ds = crate::settings::Settings::default();
            ds.out_qc = false;
            ds.out_reference_smd = true;
            ds.out_lod_smd = lod > 0;
            ds.out_physics_smd = false;
            ds.out_vta = false;
            ds.out_bone_anim_smd = false;
            ds.out_texture_bmp = false;
            ds.out_log = false;
            ds.debug_info = false;
            ds.debug_info_files = false;
            ds.folder_for_each_model = false;
            ds.prefix_file_names_with_model_name = true;
            let res = crate::decompile::decompile_model_with_settings(input, &tmp, &ds)?;
            // Bodygroup and LOD selection: chosen model index per
            // bodypart (default model 0) and LOD level (default 0).
            let mut selected_paths: Vec<std::path::PathBuf> = Vec::new();
            if !res.lod_smd_paths.is_empty() {
                for (bi, models) in res.lod_smd_paths.iter().enumerate() {
                    if models.is_empty() {
                        continue;
                    }
                    let idx = bodygroups
                        .and_then(|b| b.get(bi))
                        .copied()
                        .unwrap_or(0);
                    if idx >= models.len() {
                        bail!(
                            "bodygroup {} has {} model(s), cannot select index {}",
                            bi,
                            models.len(),
                            idx
                        );
                    }
                    let lods = &models[idx];
                    let Some(p) = lods.get(lod).or_else(|| if lod == 0 { lods.first() } else { None }) else {
                        bail!(
                            "bodygroup {} model {} has {} LOD(s), cannot select LOD {}",
                            bi,
                            idx,
                            lods.len(),
                            lod
                        );
                    };
                    selected_paths.push(p.clone());
                }
            } else if !res.bodygroup_smd_paths.is_empty() {
                if lod > 0 {
                    bail!("model has no LOD {} (only LOD0 available)", lod);
                }
                for (bi, models) in res.bodygroup_smd_paths.iter().enumerate() {
                    if models.is_empty() {
                        continue;
                    }
                    let idx = bodygroups
                        .and_then(|b| b.get(bi))
                        .copied()
                        .unwrap_or(0);
                    if idx >= models.len() {
                        bail!(
                            "bodygroup {} has {} model(s), cannot select index {}",
                            bi,
                            models.len(),
                            idx
                        );
                    }
                    selected_paths.push(models[idx].clone());
                }
            } else {
                if lod > 0 {
                    bail!("model has no LOD {} (only LOD0 available)", lod);
                }
                selected_paths.extend(res.default_smd_paths.iter().cloned());
            }
            let mut combined: Option<SmdMesh> = None;
            for p in &selected_paths {
                if let Ok(part) = parse_reference_smd(p, true) {
                    merge_mesh_part(&mut combined, part);
                }
            }
            let mut mesh = match combined {
                Some(m) if !m.tris.is_empty() => m,
                _ => parse_reference_smd(&res.smd_path, false)?,
            };
            recompute_mesh_bounds(&mut mesh);
            attach_textures(&mut mesh, input);
            Ok(mesh)
        }
        _ => bail!(
            "preview expects an .mdl or .smd file, got {}",
            input.display()
        ),
    }
}
