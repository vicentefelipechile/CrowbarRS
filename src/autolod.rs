//! Automatic LOD generation for Compile mode.
//!
//! When enabled, every model SMD referenced by `$model`, `$body` or
//! `$bodygroup { studio ... }` gets simplified copies (`<name>_lod1.smd`,
//! `<name>_lod2.smd`, ...) generated with vertex-clustering decimation.
//! A `$lod <switch distance>` block using `replacemodel` is appended to a
//! temporary copy of the QC while studiomdl runs; the original QC is
//! restored unchanged afterwards.

use anyhow::{bail, Result};
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Default LOD switch distances in Hammer units (1 unit ~= 1 inch).
/// Defaults chosen for GMod/Source gameplay: LOD0 stays visible at
/// close range and LOD1/LOD2/LOD3 take over for mid/far distances.
pub const DEFAULT_LOD_DISTANCES: [f32; 3] = [300.0, 500.0, 800.0];

pub fn default_lod_distances() -> Vec<f32> {
    DEFAULT_LOD_DISTANCES.to_vec()
}

/// Parse comma/space separated positive distances, e.g. "300,500,800".
pub fn parse_lod_distances(text: &str) -> Result<Vec<f32>> {
    let mut out = Vec::new();
    for part in text.split(|c: char| c == ',' || c.is_whitespace()) {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        let v: f32 = p
            .parse()
            .map_err(|_| anyhow::anyhow!("invalid LOD distance: {}", p))?;
        if !v.is_finite() || v <= 0.0 {
            bail!("LOD distances must be positive numbers");
        }
        out.push(v);
    }
    if out.is_empty() {
        bail!("no LOD distances given");
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq)]
struct SmdTri {
    material: String,
    verts: [String; 3],
    pos: [[f32; 3]; 3],
}

#[derive(Clone, Debug, PartialEq)]
struct SmdDoc {
    prefix: String,
    tris: Vec<SmdTri>,
}

#[derive(Clone, Debug)]
pub struct AutoLodResult {
    /// QC text with the generated `$lod` blocks appended (or the
    /// original text when `skipped` is true).
    pub qc_text: String,
    /// Generated LOD SMD files (one per model per level).
    pub generated: Vec<PathBuf>,
    /// True when the QC already declares `$lod`/`$shadowlod` and was left
    /// untouched.
    pub skipped: bool,
    pub message: String,
}

#[derive(Clone, Debug)]
struct ModelRef {
    token: String,
    path: PathBuf,
}

fn parse_vertex_line(line: &str) -> Option<[f32; 3]> {
    let t: Vec<&str> = line.split_whitespace().collect();
    if t.len() < 9 {
        return None;
    }
    t[0].parse::<i32>().ok()?;
    let x = t[1].parse::<f32>().ok()?;
    let y = t[2].parse::<f32>().ok()?;
    let z = t[3].parse::<f32>().ok()?;
    Some([x, y, z])
}

fn parse_smd(path: &Path) -> Result<SmdDoc> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("cannot read SMD {}: {}", path.display(), e))?;
    let mut lines = text.lines();
    let mut prefix = String::new();
    let mut found_triangles = false;
    for line in lines.by_ref() {
        prefix.push_str(line);
        prefix.push('\n');
        if line.trim().eq_ignore_ascii_case("triangles") {
            found_triangles = true;
            break;
        }
    }
    if !found_triangles {
        bail!("SMD {} has no triangles section", path.display());
    }
    let mut tris = Vec::new();
    let mut material: Option<String> = None;
    let mut pending_verts: Vec<String> = Vec::new();
    let mut pending_pos: Vec<[f32; 3]> = Vec::new();
    for line in lines {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if t.eq_ignore_ascii_case("end") {
            break;
        }
        if let Some(pos) = parse_vertex_line(t) {
            if material.is_none() {
                continue;
            }
            pending_verts.push(t.to_string());
            pending_pos.push(pos);
            if pending_verts.len() == 3 {
                let mat = material.clone().unwrap_or_default();
                tris.push(SmdTri {
                    material: mat,
                    verts: [
                        std::mem::take(&mut pending_verts[0]),
                        std::mem::take(&mut pending_verts[1]),
                        std::mem::take(&mut pending_verts[2]),
                    ],
                    pos: [pending_pos[0], pending_pos[1], pending_pos[2]],
                });
                pending_verts.clear();
                pending_pos.clear();
            }
        } else {
            pending_verts.clear();
            pending_pos.clear();
            material = Some(t.to_string());
        }
    }
    Ok(SmdDoc { prefix, tris })
}

fn write_smd(doc: &SmdDoc) -> String {
    let mut out = doc.prefix.clone();
    for tri in &doc.tris {
        out.push_str(&tri.material);
        out.push('\n');
        for v in &tri.verts {
            out.push_str(v);
            out.push('\n');
        }
    }
    out.push_str("end\n");
    out
}

// ---------------------------------------------------------------------------
// Quadric error metric (QEM) edge-collapse decimation.
//
// The old grid clustering moved every vertex to a cell average and ignored
// topology: thin features (hair, faces, clothes) collapsed into spikes and
// vertices with different bone weights/UVs got mixed. QEM only collapses
// real mesh edges, keeps boundaries, rejects flips, and preserves per-corner
// attributes (UV/normal/bone weights) so each LOD stays a valid Source mesh.
// ---------------------------------------------------------------------------

const Q_LEN: usize = 10;

fn quadric_add(a: &mut [f64; Q_LEN], b: &[f64; Q_LEN]) {
    for i in 0..Q_LEN {
        a[i] += b[i];
    }
}

fn quadric_plane(n: [f64; 3], d: f64, weight: f64) -> [f64; Q_LEN] {
    let [a, b, c] = n;
    let w = weight;
    [
        w * a * a,
        w * a * b,
        w * a * c,
        w * a * d,
        w * b * b,
        w * b * c,
        w * b * d,
        w * c * c,
        w * c * d,
        w * d * d,
    ]
}

fn quadric_error(q: &[f64; Q_LEN], p: [f64; 3]) -> f64 {
    let (x, y, z) = (p[0], p[1], p[2]);
    q[0] * x * x
        + 2.0 * q[1] * x * y
        + 2.0 * q[2] * x * z
        + 2.0 * q[3] * x
        + q[4] * y * y
        + 2.0 * q[5] * y * z
        + 2.0 * q[6] * y
        + q[7] * z * z
        + 2.0 * q[8] * z
        + q[9]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}
fn normalize3(a: [f64; 3]) -> Option<[f64; 3]> {
    let n = norm3(a);
    if n <= 1e-12 {
        None
    } else {
        Some([a[0] / n, a[1] / n, a[2] / n])
    }
}

struct QVert {
    pos: [f64; 3],
    q: [f64; Q_LEN],
    faces: Vec<usize>,
    alive: bool,
    version: u32,
    /// Original SMD vertex line (position + normal/UV/bone weights) used
    /// when this vertex appears in an LOD face. Keeping the exact source
    /// line makes LOD vertices a subset of the base model vertex pool.
    line: String,
}

struct QFace {
    material: String,
}

struct QFaceState {
    face: QFace,
    v: [usize; 3],
    normal: [f64; 3],
    mat_id: usize,
    alive: bool,
}

#[derive(Clone, Copy)]
struct Candidate {
    cost: f64,
    a: usize,
    b: usize,
    va: u32,
    vb: u32,
    pos: [f64; 3],
    keep: usize,
    remove: usize,
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost && self.a == other.a && self.b == other.b
    }
}
impl Eq for Candidate {}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // reversed for BinaryHeap min-heap behavior
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(std::cmp::Ordering::Equal)
    }
}

fn face_normal(p0: [f64; 3], p1: [f64; 3], p2: [f64; 3]) -> Option<([f64; 3], f64)> {
    let e1 = sub3(p1, p0);
    let e2 = sub3(p2, p0);
    let c = cross3(e1, e2);
    let area2 = norm3(c);
    if area2 <= 1e-12 {
        return None;
    }
    let n = [c[0] / area2, c[1] / area2, c[2] / area2];
    Some((n, area2 * 0.5))
}

fn vertex_attr_key(line: &str) -> String {
    let t: Vec<&str> = line.split_whitespace().collect();
    if t.len() <= 4 {
        return line.to_string();
    }
    let mut key = String::with_capacity(line.len());
    key.push_str(t[0]);
    for tok in &t[4..] {
        key.push(' ');
        key.push_str(tok);
    }
    key
}

fn simplify_with_qem(doc: &SmdDoc, ratio: f32) -> SmdDoc {
    let orig_faces = doc.tris.len();
    if orig_faces < 8 || ratio >= 0.999 {
        return doc.clone();
    }
    let target = ((orig_faces as f32) * ratio)
        .round()
        .max(1.0)
        .min(orig_faces as f32) as usize;
    if target >= orig_faces {
        return doc.clone();
    }

    let mut verts: Vec<QVert> = Vec::new();
    // Weld per material AND full vertex attributes (normal/UV/bone weights).
    // Separate materials, UV seams, hard edges and bone-weight seams stay
    // disconnected so QEM can never merge unrelated corners or consume a
    // decal/accessory mesh that overlaps in space.
    let mut weld: HashMap<(usize, [i64; 3], String), usize> = HashMap::new();
    let mut material_ids: HashMap<String, usize> = HashMap::new();
    let mut faces: Vec<QFaceState> = Vec::with_capacity(orig_faces);

    let key_of = |p: [f32; 3]| -> [i64; 3] {
        [
            (p[0] as f64 * 10000.0).round() as i64,
            (p[1] as f64 * 10000.0).round() as i64,
            (p[2] as f64 * 10000.0).round() as i64,
        ]
    };

    for tri in &doc.tris {
        let next_mat = material_ids.len();
        let mat_id = *material_ids
            .entry(tri.material.clone())
            .or_insert(next_mat);
        let mut ids = [0usize; 3];
        let mut ok = true;
        for k in 0..3 {
            let attr = vertex_attr_key(&tri.verts[k]);
            let key = (mat_id, key_of(tri.pos[k]), attr);
            let id = match weld.get(&key) {
                Some(&id) => id,
                None => {
                    let id = verts.len();
                    weld.insert(key, id);
                    verts.push(QVert {
                        pos: [
                            tri.pos[k][0] as f64,
                            tri.pos[k][1] as f64,
                            tri.pos[k][2] as f64,
                        ],
                        q: [0.0; Q_LEN],
                        faces: Vec::new(),
                        alive: true,
                        version: 0,
                        line: tri.verts[k].clone(),
                    });
                    id
                }
            };
            ids[k] = id;
        }
        // Skip degenerate triangles created by repeated welded positions.
        if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
            ok = false;
        }
        let p = [
            verts[ids[0]].pos,
            verts[ids[1]].pos,
            verts[ids[2]].pos,
        ];
        let normal = match face_normal(p[0], p[1], p[2]) {
            Some((n, _)) => n,
            None => {
                ok = false;
                [0.0, 0.0, 1.0]
            }
        };
        if !ok {
            continue;
        }
        let fid = faces.len();
        faces.push(QFaceState {
            face: QFace {
                material: tri.material.clone(),
            },
            v: ids,
            normal,
            mat_id,
            alive: true,
        });
        for &id in &ids {
            verts[id].faces.push(fid);
        }
    }
    if faces.len() < 8 {
        return doc.clone();
    }
    let alive_start = faces.len();
    let mat_count = material_ids.len();
    let mut orig_mat_faces = vec![0usize; mat_count];
    let mut alive_mat_faces = vec![0usize; mat_count];
    for f in &faces {
        orig_mat_faces[f.mat_id] += 1;
        alive_mat_faces[f.mat_id] += 1;
    }

    // Face plane quadrics (area weighted) + boundary edge quadrics.
    let mut edge_faces: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
    for (fid, f) in faces.iter().enumerate() {
        let p = [verts[f.v[0]].pos, verts[f.v[1]].pos, verts[f.v[2]].pos];
        let Some((n, area)) = face_normal(p[0], p[1], p[2]) else {
            continue;
        };
        let d = -dot3(n, p[0]);
        let q = quadric_plane(n, d, area);
        for &id in &f.v {
            quadric_add(&mut verts[id].q, &q);
        }
        for e in 0..3 {
            let i0 = f.v[e];
            let i1 = f.v[(e + 1) % 3];
            let key = if i0 < i1 { (i0, i1) } else { (i1, i0) };
            edge_faces.entry(key).or_default().push((fid, e));
        }
    }
    for (key, inc) in &edge_faces {
        if inc.len() != 1 {
            continue;
        }
        let (fid, e) = inc[0];
        let f = &faces[fid];
        let p0 = verts[f.v[e]].pos;
        let p1 = verts[f.v[(e + 1) % 3]].pos;
        let edge = sub3(p1, p0);
        let elen = norm3(edge);
        if elen <= 1e-9 {
            continue;
        }
        if let Some(bn) = normalize3(cross3(edge, f.normal)) {
            let d = -dot3(bn, p0);
            // Strong boundary constraint; keeps open edges/hair cards intact.
            let q = quadric_plane(bn, d, elen * elen * 4.0);
            quadric_add(&mut verts[key.0].q, &q);
            quadric_add(&mut verts[key.1].q, &q);
        }
    }

    let edge_exists = |a: usize, b: usize, verts: &[QVert], faces: &[QFaceState]| -> bool {
        if !verts[a].alive || !verts[b].alive || a == b {
            return false;
        }
        for &fid in &verts[a].faces {
            let f = &faces[fid];
            if !f.alive {
                continue;
            }
            if f.v.contains(&b) {
                return true;
            }
        }
        false
    };

    let valid_collapse = |remove: usize,
                          keep: usize,
                          p: [f64; 3],
                          verts: &[QVert],
                          faces: &[QFaceState]|
     -> bool {
        let mut seen: Vec<usize> = Vec::new();
        for &fid in verts[remove].faces.iter().chain(verts[keep].faces.iter()) {
            if seen.contains(&fid) {
                continue;
            }
            let f = &faces[fid];
            if !f.alive {
                continue;
            }
            seen.push(fid);
            if !(f.v.contains(&remove) || f.v.contains(&keep)) {
                continue;
            }
            // Faces containing both endpoints degenerate and are removed by
            // the collapse; they do not need to stay non-degenerate.
            if f.v.contains(&remove) && f.v.contains(&keep) {
                continue;
            }
            let mut pts = [
                verts[f.v[0]].pos,
                verts[f.v[1]].pos,
                verts[f.v[2]].pos,
            ];
            for k in 0..3 {
                if f.v[k] == remove || f.v[k] == keep {
                    pts[k] = p;
                }
            }
            let (n, area2) = match face_normal(pts[0], pts[1], pts[2]) {
                Some(v) => v,
                None => return false,
            };
            if area2 < 1e-9 {
                return false;
            }
            if dot3(n, f.normal) < 0.25 {
                return false;
            }
        }
        true
    };

    let compute_candidate = |a: usize,
                             b: usize,
                             verts: &[QVert],
                             faces: &[QFaceState]|
     -> Option<Candidate> {
        if !edge_exists(a, b, verts, faces) {
            return None;
        }
        let mut q = [0.0f64; Q_LEN];
        for i in 0..Q_LEN {
            q[i] = verts[a].q[i] + verts[b].q[i];
        }
        // Subset LOD: the collapsed vertex must land on one of the existing
        // endpoints and keep that endpoint's exact vertex data. This keeps
        // every LOD vertex in the base vertex pool, so studiomdl's per-model
        // vertex total (base + LODs) stays at the base count and high-poly
        // models do not exceed MAXSTUDIOVERTS when LODs are added.
        let mut best: Option<(f64, usize, usize, [f64; 3])> = None;
        for (keep, remove) in [(a, b), (b, a)] {
            let p = verts[keep].pos;
            if !valid_collapse(remove, keep, p, verts, faces)
                || !valid_collapse(keep, remove, p, verts, faces)
            {
                continue;
            }
            let e = quadric_error(&q, p).max(0.0);
            let better = match best {
                None => true,
                Some((be, bkeep, _, _)) => {
                    e < be - 1e-12
                        || ((e - be).abs() <= 1e-12
                            && (verts[keep].faces.len(), keep)
                                > (verts[bkeep].faces.len(), bkeep))
                }
            };
            if better {
                best = Some((e, keep, remove, p));
            }
        }
        let (cost, keep, remove, pos) = best?;
        Some(Candidate {
            cost,
            a,
            b,
            va: verts[a].version,
            vb: verts[b].version,
            pos,
            keep,
            remove,
        })
    };

    // Initial heap with all edges from faces.
    let mut heap: BinaryHeap<Candidate> = BinaryHeap::new();
    let mut edges_seen: HashSet<(usize, usize)> = HashSet::new();
    for f in &faces {
        for e in 0..3 {
            let i0 = f.v[e];
            let i1 = f.v[(e + 1) % 3];
            let key = if i0 < i1 { (i0, i1) } else { (i1, i0) };
            if edges_seen.insert(key) {
                if let Some(c) = compute_candidate(i0, i1, &verts, &faces) {
                    heap.push(c);
                }
            }
        }
    }

    if std::env::var_os("CROWBARRS_QEM_DEBUG").is_some() {
        eprintln!("QEM: orig={} kept={} target={} heap={} verts={}", orig_faces, alive_start, target, heap.len(), verts.len());
    }
    let mut alive_faces = alive_start;
    let mut popped = 0usize;
    let mut skipped = 0usize;
    while alive_faces > target {
        let Some(c) = heap.pop() else { break };
        popped += 1;
        if !verts[c.a].alive || !verts[c.b].alive {
            continue;
        }
        if c.va != verts[c.a].version || c.vb != verts[c.b].version {
            skipped += 1;
            continue;
        }
        if !edge_exists(c.a, c.b, &verts, &faces) {
            continue;
        }
        // Recompute with the current positions/normals/quadrics; the queued
        // candidate may be from before a neighboring face changed.
        let Some(cur) = compute_candidate(c.a, c.b, &verts, &faces) else {
            skipped += 1;
            continue;
        };
        let keep = cur.keep;
        let remove = cur.remove;
        // Never collapse the last few triangles of a material (trim, decal,
        // eyes, accessories...). Keep at least 4 (or all if fewer exist).
        let mut killed_by_mat = vec![0usize; mat_count];
        for &fid in &verts[remove].faces {
            let f = &faces[fid];
            if f.alive && f.v.contains(&keep) {
                killed_by_mat[f.mat_id] += 1;
            }
        }
        let mut material_ok = true;
        for m in 0..mat_count {
            let min_faces = orig_mat_faces[m].min(4);
            if alive_mat_faces[m].saturating_sub(killed_by_mat[m]) < min_faces {
                material_ok = false;
                break;
            }
        }
        if !material_ok {
            continue;
        }

        verts[keep].pos = cur.pos;
        let removed_q = verts[remove].q;
        quadric_add(&mut verts[keep].q, &removed_q);
        verts[remove].alive = false;
        verts[keep].version = verts[keep].version.wrapping_add(1);
        verts[remove].version = verts[remove].version.wrapping_add(1);

        let removed_faces = std::mem::take(&mut verts[remove].faces);
        for fid in removed_faces {
            if !faces[fid].alive {
                continue;
            }
            // Replace the removed vertex in this face.
            let mut dup = false;
            for k in 0..3 {
                if faces[fid].v[k] == remove {
                    faces[fid].v[k] = keep;
                }
            }
            // If keep appears more than once the face is degenerate.
            for i in 0..3 {
                for j in (i + 1)..3 {
                    if faces[fid].v[i] == faces[fid].v[j] {
                        dup = true;
                    }
                }
            }
            if dup {
                faces[fid].alive = false;
                alive_faces = alive_faces.saturating_sub(1);
                alive_mat_faces[faces[fid].mat_id] =
                    alive_mat_faces[faces[fid].mat_id].saturating_sub(1);
            } else {
                faces[fid].alive = true;
                verts[keep].faces.push(fid);
            }
        }
        // Remove dead faces from keep's list occasionally; not required.
        // Recompute face normals? We keep original normal for flip checks;
        // update normals of modified faces for subsequent checks.
        for &fid in &verts[keep].faces {
            let f = &faces[fid];
            if f.alive {
                if let Some((n, _)) = face_normal(
                    verts[f.v[0]].pos,
                    verts[f.v[1]].pos,
                    verts[f.v[2]].pos,
                ) {
                    faces[fid].normal = n;
                }
            }
        }
        // Deduplicate keep's face list to keep iteration bounded.
        {
            let mut seen = HashSet::new();
            verts[keep].faces.retain(|&fid| seen.insert(fid));
        }
        // Bump keep/remove versions so stale queued entries for edges that
        // touched the moved vertex are skipped. Neighbors keep their version:
        // their edges remain in the heap and are recomputed fresh when popped.
        // Re-queue all edges of the modified faces around keep (not just
        // keep-neighbor edges) so opposite edges are not permanently lost.
        let mut edges_to_push: HashSet<(usize, usize)> = HashSet::new();
        for fid in verts[keep].faces.clone() {
            let f = &faces[fid];
            if !f.alive {
                continue;
            }
            for e in 0..3 {
                let i0 = f.v[e];
                let i1 = f.v[(e + 1) % 3];
                if !verts[i0].alive || !verts[i1].alive {
                    continue;
                }
                let key = if i0 < i1 { (i0, i1) } else { (i1, i0) };
                edges_to_push.insert(key);
            }
        }
        for (a, b) in edges_to_push {
            if let Some(nc) = compute_candidate(a, b, &verts, &faces) {
                heap.push(nc);
            }
        }
        let _ = &mut edges_seen;
    }

    if std::env::var_os("CROWBARRS_QEM_DEBUG").is_some() {
        eprintln!("QEM done: alive={} popped={} skipped={}", alive_faces, popped, skipped);
    }
    let mut out_tris = Vec::with_capacity(alive_faces.max(1));
    for f in &faces {
        if !f.alive {
            continue;
        }
        let p = [
            [
                verts[f.v[0]].pos[0] as f32,
                verts[f.v[0]].pos[1] as f32,
                verts[f.v[0]].pos[2] as f32,
            ],
            [
                verts[f.v[1]].pos[0] as f32,
                verts[f.v[1]].pos[1] as f32,
                verts[f.v[1]].pos[2] as f32,
            ],
            [
                verts[f.v[2]].pos[0] as f32,
                verts[f.v[2]].pos[1] as f32,
                verts[f.v[2]].pos[2] as f32,
            ],
        ];
        // Subset LOD: reuse the exact source vertex lines (position and
        // attributes) so studiomdl can deduplicate every LOD vertex against
        // the base mesh instead of adding new vertices per LOD.
        let verts_out = [
            verts[f.v[0]].line.clone(),
            verts[f.v[1]].line.clone(),
            verts[f.v[2]].line.clone(),
        ];
        out_tris.push(SmdTri {
            material: f.face.material.clone(),
            verts: verts_out,
            pos: p,
        });
    }
    if out_tris.is_empty() {
        return doc.clone();
    }
    SmdDoc {
        prefix: doc.prefix.clone(),
        tris: out_tris,
    }
}

/// Simplify a triangle mesh to roughly `ratio` of its original triangle
/// count using QEM edge collapse. The SMD nodes/skeleton prefix is copied
/// verbatim so bone indices and weights stay valid for Source LODs.
fn simplify_doc(doc: &SmdDoc, ratio: f32) -> SmdDoc {
    simplify_with_qem(doc, ratio)
}

fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_quotes = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            out.push(c);
            if c == '\\' {
                if let Some(&n) = chars.peek() {
                    out.push(n);
                    chars.next();
                }
            } else if c == '"' {
                in_quotes = false;
            }
            continue;
        }
        if c == '"' {
            in_quotes = true;
            out.push(c);
        } else if c == '/' && chars.peek() == Some(&'/') {
            while let Some(&n) = chars.peek() {
                if n == '\n' {
                    break;
                }
                chars.next();
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut prev = '\0';
            for n in chars.by_ref() {
                if prev == '*' && n == '/' {
                    break;
                }
                prev = n;
            }
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

fn tokenize_qc(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                out.push(std::mem::take(&mut cur));
                in_quotes = false;
            } else if c == '\\' {
                if let Some(&n) = chars.peek() {
                    if n == '"' || n == '\\' {
                        cur.push(n);
                        chars.next();
                    } else {
                        cur.push(c);
                    }
                } else {
                    cur.push(c);
                }
            } else {
                cur.push(c);
            }
            continue;
        }
        match c {
            '"' => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                in_quotes = true;
            }
            '{' | '}' => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                out.push(c.to_string());
            }
            c if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn has_smd_ext(s: &str) -> bool {
    Path::new(s)
        .extension()
        .map(|e| e.eq_ignore_ascii_case("smd"))
        .unwrap_or(false)
}

struct QcScan<'a> {
    main_dir: &'a Path,
    visited: HashSet<PathBuf>,
    existing_lod: bool,
    refs: Vec<ModelRef>,
    seen: HashSet<PathBuf>,
}

impl<'a> QcScan<'a> {
    fn resolve_smd(&self, token: &str, base_dir: &Path) -> Option<PathBuf> {
        if token.is_empty() {
            return None;
        }
        let p = PathBuf::from(token);
        let raw = if p.is_absolute() {
            p
        } else {
            base_dir.join(&p)
        };
        if raw.is_file() {
            return Some(raw);
        }
        if base_dir != self.main_dir {
            let alt = self.main_dir.join(token);
            if alt.is_file() {
                return Some(alt);
            }
        }
        // Keep the unresolved path so the caller can report it clearly.
        Some(raw)
    }

    fn add_ref(&mut self, token: String, base_dir: &Path) {
        if !has_smd_ext(&token) {
            return;
        }
        let Some(path) = self.resolve_smd(&token, base_dir) else {
            return;
        };
        let key = path
            .canonicalize()
            .unwrap_or_else(|_| path.clone());
        if self.seen.insert(key) {
            self.refs.push(ModelRef { token, path });
        }
    }

    fn scan_tokens(&mut self, tokens: &[String], base_dir: &Path, depth: usize) {
        if depth > 16 {
            return;
        }
        let mut i = 0usize;
        while i < tokens.len() {
            let low = tokens[i].to_ascii_lowercase();
            if low == "$lod" || low == "$shadowlod" {
                self.existing_lod = true;
                i += 1;
                continue;
            }
            if low == "$include" {
                if i + 1 < tokens.len() {
                    let inc = &tokens[i + 1];
                    let p = PathBuf::from(inc);
                    let path = if p.is_absolute() {
                        p
                    } else {
                        base_dir.join(&p)
                    };
                    let key = path.canonicalize().unwrap_or_else(|_| path.clone());
                    if self.visited.insert(key) {
                        if let Ok(text) = std::fs::read_to_string(&path) {
                            let clean = strip_comments(&text);
                            let toks = tokenize_qc(&clean);
                            let inc_dir = path
                                .parent()
                                .map(|d| d.to_path_buf())
                                .unwrap_or_else(|| base_dir.to_path_buf());
                            self.scan_tokens(&toks, &inc_dir, depth + 1);
                        }
                    }
                }
                i += 2;
                continue;
            }
            if low == "$model" || low == "$body" {
                let mut j = i + 1;
                let mut args: Vec<String> = Vec::new();
                while j < tokens.len() {
                    let t = &tokens[j];
                    if t == "{" || t == "}" || t.starts_with('$') {
                        break;
                    }
                    args.push(t.clone());
                    j += 1;
                }
                if let Some(smd) = args.iter().rev().find(|a| has_smd_ext(a)) {
                    self.add_ref(smd.clone(), base_dir);
                }
                i = j;
                continue;
            }
            if low == "$bodygroup" {
                let mut j = i + 1;
                // skip bodygroup name token
                if j < tokens.len() && tokens[j] != "{" && !tokens[j].starts_with('$') {
                    j += 1;
                }
                let mut depth_b = 0usize;
                let mut started = false;
                while j < tokens.len() {
                    let t = tokens[j].as_str();
                    if t == "{" {
                        depth_b += 1;
                        started = true;
                        j += 1;
                        continue;
                    }
                    if t == "}" {
                        if depth_b > 0 {
                            depth_b -= 1;
                        }
                        j += 1;
                        if started && depth_b == 0 {
                            break;
                        }
                        continue;
                    }
                    if t.eq_ignore_ascii_case("studio") && j + 1 < tokens.len() {
                        let cand = &tokens[j + 1];
                        if has_smd_ext(cand) {
                            self.add_ref(cand.clone(), base_dir);
                            j += 2;
                            continue;
                        }
                    }
                    j += 1;
                }
                i = j;
                continue;
            }
            i += 1;
        }
    }
}

fn escape_qc(s: &str) -> String {
    s.replace('"', "'")
}

fn lod_ref_token(token: &str, level: u32) -> String {
    if let Some(ext_pos) = token.rfind('.') {
        if token[ext_pos..].eq_ignore_ascii_case(".smd") {
            return format!("{}_lod{}{}", &token[..ext_pos], level, &token[ext_pos..]);
        }
    }
    format!("{}_lod{}.smd", token, level)
}

/// Build auto LODs for a QC. Returns `Ok` with `skipped = true` when the
/// QC already contains `$lod`/`$shadowlod`.
pub fn generate_auto_lod_for_qc(
    qc: &Path,
    qc_text: &str,
    levels: u32,
) -> Result<AutoLodResult> {
    generate_auto_lod_for_qc_with_distances(qc, qc_text, levels, &default_lod_distances())
}

/// studiomdl++ packs VTX index stream offsets in signed 24-bit fields; a
/// model whose base + LOD geometry exceeds roughly 699k triangles aborts
/// with "int24 conversion out of range". Keep a safety margin by scaling the
/// default LOD ratios down for very large QCs while leaving normal models at
/// the configured 0.68/0.42/0.26 defaults.
const MAX_LOD_TOTAL_TRIS: usize = 650_000;
const DEFAULT_LOD_RATIOS: [f32; 3] = [0.68, 0.42, 0.26];

fn lod_ratios_for_budget(base_tris: usize, levels: u32) -> [f32; 3] {
    let mut ratios = DEFAULT_LOD_RATIOS;
    let n = levels.clamp(1, 3) as usize;
    let sum: f32 = ratios[..n].iter().sum();
    if base_tris == 0 || sum <= 0.0 {
        return ratios;
    }
    let budget = MAX_LOD_TOTAL_TRIS.saturating_sub(base_tris) as f64;
    let desired = base_tris as f64 * sum as f64;
    if desired > budget && desired > 0.0 {
        let factor = (budget / desired).clamp(0.02, 1.0) as f32;
        for r in ratios.iter_mut().take(n) {
            *r *= factor;
        }
    }
    ratios
}

pub fn generate_auto_lod_for_qc_with_distances(
    qc: &Path,
    qc_text: &str,
    levels: u32,
    distances: &[f32],
) -> Result<AutoLodResult> {
    if qc_text.trim().is_empty() {
        bail!("Auto-LOD: QC {} is empty", qc.display());
    }
    let main_dir = qc.parent().unwrap_or_else(|| Path::new("."));
    let clean = strip_comments(qc_text);
    let tokens = tokenize_qc(&clean);
    let mut scan = QcScan {
        main_dir,
        visited: HashSet::new(),
        existing_lod: false,
        refs: Vec::new(),
        seen: HashSet::new(),
    };
    if let Ok(cp) = qc.canonicalize() {
        scan.visited.insert(cp);
    }
    scan.scan_tokens(&tokens, main_dir, 0);
    if scan.existing_lod {
        return Ok(AutoLodResult {
            qc_text: qc_text.to_string(),
            generated: Vec::new(),
            skipped: true,
            message: "Auto-LOD skipped: QC already contains $lod/$shadowlod".to_string(),
        });
    }
    if scan.refs.is_empty() {
        bail!(
            "Auto-LOD: no $model/$body/$bodygroup studio SMD references found in {}",
            qc.display()
        );
    }
    let levels = levels.clamp(1, 3);
    let mut base_tris = 0usize;
    for mref in &scan.refs {
        if let Ok(doc) = parse_smd(&mref.path) {
            base_tris += doc.tris.len();
        }
    }
    let ratios = lod_ratios_for_budget(base_tris, levels);
    let mut lod_distances: [f32; 3] = DEFAULT_LOD_DISTANCES;
    for (i, slot) in lod_distances.iter_mut().enumerate() {
        if let Some(v) = distances.get(i) {
            if v.is_finite() && *v > 0.0 {
                *slot = *v;
            }
        }
    }

    struct ModelLods {
        token: String,
        lod_tokens: Vec<String>,
    }
    let mut models: Vec<ModelLods> = Vec::new();
    let mut generated: Vec<PathBuf> = Vec::new();
    for mref in &scan.refs {
        if !mref.path.is_file() {
            bail!(
                "Auto-LOD: model SMD not found: {} (from \"{}\")",
                mref.path.display(),
                mref.token
            );
        }
        let doc = parse_smd(&mref.path)?;
        if doc.tris.is_empty() {
            // Blank bodygroup model: nothing to simplify/replace.
            continue;
        }
        let parent = mref.path.parent().unwrap_or(main_dir);
        let file_name = mref
            .path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "model.smd".to_string());
        let ext_pos = file_name.rfind('.').unwrap_or(file_name.len());
        let stem = &file_name[..ext_pos];
        let ext = &file_name[ext_pos..];
        let mut lod_tokens = Vec::new();
        for li in 0..levels as usize {
            let simplified = simplify_doc(&doc, ratios[li]);
            let lod_name = format!("{}_lod{}{}", stem, li + 1, ext);
            let lod_path = parent.join(&lod_name);
            std::fs::write(&lod_path, write_smd(&simplified)).map_err(|e| {
                anyhow::anyhow!("Auto-LOD: cannot write {}: {}", lod_path.display(), e)
            })?;
            generated.push(lod_path);
            lod_tokens.push(lod_ref_token(&mref.token, (li + 1) as u32));
        }
        models.push(ModelLods {
            token: mref.token.clone(),
            lod_tokens,
        });
    }
    if models.is_empty() {
        return Ok(AutoLodResult {
            qc_text: qc_text.to_string(),
            generated,
            skipped: true,
            message: "Auto-LOD skipped: referenced SMDs contain no triangles".to_string(),
        });
    }
    let mut qc_out = qc_text.to_string();
    if !qc_out.ends_with('\n') {
        qc_out.push('\n');
    }
    qc_out.push_str("\n// CrowbarRS auto-generated LOD models\n");
    for li in 0..levels as usize {
        qc_out.push_str(&format!("$lod {}\n{{\n", lod_distances[li]));
        for m in &models {
            qc_out.push_str(&format!(
                "\treplacemodel \"{}\" \"{}\"\n",
                escape_qc(&m.token),
                escape_qc(&m.lod_tokens[li])
            ));
        }
        qc_out.push_str("\tnofacial\n}\n");
    }
    Ok(AutoLodResult {
        qc_text: qc_out,
        generated,
        skipped: false,
        message: format!(
            "Auto-LOD: generated {} LOD file(s) at {} level(s)",
            scan.refs.len(),
            levels
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_smd() -> String {
        let mut s = String::from(
            "version 1\nnodes\n0 \"root\" -1\nend\nskeleton\ntime 0\n0 0.000000 0.000000 0.000000 0.000000 0.000000 0.000000\nend\ntriangles\nmat\n",
        );
        // A flat 4x4 grid of quads (32 triangles) in the XY plane.
        let v = |x: f32, y: f32| {
            format!(
                "0 {:.6} {:.6} 0.000000 0.000000 0.000000 1.000000 {:.6} {:.6} 1 0 1.000000\n",
                x, y, x / 4.0, y / 4.0
            )
        };
        for gy in 0..4 {
            for gx in 0..4 {
                let x = gx as f32;
                let y = gy as f32;
                s.push_str("mat\n");
                s.push_str(&v(x, y));
                s.push_str(&v(x + 1.0, y));
                s.push_str(&v(x + 1.0, y + 1.0));
                s.push_str("mat\n");
                s.push_str(&v(x, y));
                s.push_str(&v(x + 1.0, y + 1.0));
                s.push_str(&v(x, y + 1.0));
            }
        }
        s.push_str("end\n");
        s
    }

    #[test]
    fn simplify_reduces_triangles_and_keeps_skeleton() {
        let dir = std::env::temp_dir().join(format!("crowbarrs-autolod-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let smd = dir.join("cube.smd");
        std::fs::write(&smd, sample_smd()).unwrap();
        let doc = parse_smd(&smd).unwrap();
        assert_eq!(doc.tris.len(), 32);
        let lod = simplify_doc(&doc, 0.5);
        assert!(!lod.tris.is_empty());
        assert!(lod.tris.len() < doc.tris.len(), "expected fewer triangles");
        assert!(lod.prefix.contains("nodes") && lod.prefix.contains("skeleton"));
        // Keep valid SMD output that can be parsed back.
        let lod_path = dir.join("cube_lod1.smd");
        std::fs::write(&lod_path, write_smd(&lod)).unwrap();
        let reparsed = parse_smd(&lod_path).unwrap();
        assert_eq!(reparsed.tris.len(), lod.tris.len());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn simplify_reaches_target_and_preserves_small_materials() {
        let dir = std::env::temp_dir().join(format!("crowbarrs-autolod-mat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let smd = sample_smd();
        let decal = "decal\n\
0 0.0 0.0 0.0 0.0 0.0 1.0 0.0 0.0 1 0 1.0\n\
0 1.0 0.0 0.0 0.0 0.0 1.0 0.1 0.0 1 0 1.0\n\
0 0.0 1.0 0.0 0.0 0.0 1.0 0.0 0.1 1 0 1.0\n";
        let mut smd2 = smd;
        let end_pos = smd2.rfind("end\n").unwrap();
        smd2.insert_str(end_pos, decal);
        let smd_path = dir.join("multi.smd");
        std::fs::write(&smd_path, smd2).unwrap();
        let doc = parse_smd(&smd_path).unwrap();
        assert_eq!(doc.tris.len(), 33);
        let lod = simplify_doc(&doc, 0.42);
        let decal_count = lod.tris.iter().filter(|t| t.material == "decal").count();
        let body_count = lod.tris.iter().filter(|t| t.material == "mat").count();
        assert_eq!(decal_count, 1, "single-triangle material must survive");
        assert!(body_count > 0);
        assert!(
            lod.tris.len() <= 18,
            "expected QEM to reach near target, got {} of 33",
            lod.tris.len()
        );
        // Subset LOD: every output vertex must be an unmodified source vertex.
        let src_lines: std::collections::HashSet<&str> = doc
            .tris
            .iter()
            .flat_map(|t| t.verts.iter().map(|s| s.as_str()))
            .collect();
        for t in &lod.tris {
            for v in &t.verts {
                assert!(src_lines.contains(v.as_str()), "new LOD vertex: {v}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn huge_model_lod_ratios_stay_under_vtx_index_budget() {
        let ratios = lod_ratios_for_budget(384_329, 2);
        let lod_tris = (384_329.0 * (ratios[0] + ratios[1]) as f64) as usize;
        assert!(384_329 + lod_tris <= 650_000);
        let small = lod_ratios_for_budget(5_000, 2);
        assert_eq!(small, DEFAULT_LOD_RATIOS);
    }

    #[test]
    fn injects_lod_blocks_and_skips_existing_lod() {
        let dir = std::env::temp_dir().join(format!("crowbarrs-autolod-qc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("cube.smd"), sample_smd()).unwrap();
        let qc_path = dir.join("test.qc");
        let qc = "$modelname \"test/test.mdl\"\n$bodygroup \"body\"\n{\n\tstudio \"cube.smd\"\n}\n$sequence \"idle\" \"idle.smd\"\n";
        let res = generate_auto_lod_for_qc(&qc_path, qc, 2).unwrap();
        assert!(!res.skipped);
        assert_eq!(res.generated.len(), 2);
        assert!(res.qc_text.contains("$lod 300"));
        assert!(res.qc_text.contains("$lod 500"));
        assert!(res
            .qc_text
            .contains("replacemodel \"cube.smd\" \"cube_lod1.smd\""));
        assert!(res
            .qc_text
            .contains("replacemodel \"cube.smd\" \"cube_lod2.smd\""));
        assert!(dir.join("cube_lod1.smd").is_file());
        assert!(dir.join("cube_lod2.smd").is_file());

        // An existing $lod block leaves the QC untouched.
        let qc2 = format!("{}\n$lod 10\n{{\n\treplacemodel \"cube.smd\" \"other.smd\"\n}}\n", qc);
        let res2 = generate_auto_lod_for_qc(&qc_path, &qc2, 2).unwrap();
        assert!(res2.skipped);
        assert_eq!(res2.qc_text, qc2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn custom_lod_distances_are_used() {
        let dir = std::env::temp_dir().join(format!("crowbarrs-autolod-dist-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("cube.smd"), sample_smd()).unwrap();
        let qc_path = dir.join("test.qc");
        let qc = "$modelname \"test/test.mdl\"\n$bodygroup \"body\"\n{\n\tstudio \"cube.smd\"\n}\n";
        let ds = parse_lod_distances("75, 180, 450").unwrap();
        let res = generate_auto_lod_for_qc_with_distances(&qc_path, qc, 2, &ds).unwrap();
        assert!(res.qc_text.contains("$lod 75"));
        assert!(res.qc_text.contains("$lod 180"));
        assert!(!res.qc_text.contains("$lod 14"));
        assert!(parse_lod_distances("0,100").is_err());
        assert!(parse_lod_distances("abc").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn include_qci_is_scanned_for_models() {
        let dir = std::env::temp_dir().join(format!("crowbarrs-autolod-inc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("cube.smd"), sample_smd()).unwrap();
        std::fs::write(
            dir.join("model.qci"),
            "$model \"Body\" \"cube.smd\"\n",
        )
        .unwrap();
        let qc_path = dir.join("main.qc");
        let qc = "$modelname \"test/test.mdl\"\n$include \"model.qci\"\n";
        let res = generate_auto_lod_for_qc(&qc_path, qc, 1).unwrap();
        assert!(!res.skipped);
        assert!(res.qc_text.contains("replacemodel \"cube.smd\" \"cube_lod1.smd\""));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
