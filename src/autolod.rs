//! Automatic LOD generation for Compile mode.
//!
//! When enabled, every model SMD referenced by `$model`, `$body` or
//! `$bodygroup { studio ... }` gets simplified copies (`<name>_lod1.smd`,
//! `<name>_lod2.smd`, ...) generated with vertex-clustering decimation.
//! A `$lod <switch distance>` block using `replacemodel` is appended to a
//! temporary copy of the QC while studiomdl runs; the original QC is
//! restored unchanged afterwards.

use anyhow::{bail, Result};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Default LOD switch distances in Hammer units (1 unit ~= 1 inch).
/// 100 units is roughly third-person camera distance, so LOD0 stays
/// visible at close range and LOD1/LOD2 take over as entities get far.
pub const DEFAULT_LOD_DISTANCES: [f32; 3] = [100.0, 250.0, 500.0];

pub fn default_lod_distances() -> Vec<f32> {
    DEFAULT_LOD_DISTANCES.to_vec()
}

/// Parse comma/space separated positive distances, e.g. "100,250,500".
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

fn grid_cell(v: f32, lo: f32, hi: f32, n: u32) -> i32 {
    let ext = hi - lo;
    if ext <= 1e-9 || n <= 1 {
        return 0;
    }
    let f = (v - lo) / ext * n as f32;
    (f.floor() as i32).clamp(0, (n - 1) as i32)
}

fn replace_vertex_position(line: &str, pos: [f32; 3]) -> String {
    let toks: Vec<&str> = line.split_whitespace().collect();
    let mut out = String::new();
    for (i, t) in toks.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        match i {
            1 => out.push_str(&format!("{:.6}", pos[0])),
            2 => out.push_str(&format!("{:.6}", pos[1])),
            3 => out.push_str(&format!("{:.6}", pos[2])),
            _ => out.push_str(t),
        }
    }
    out
}

fn simplify_with_grid(doc: &SmdDoc, n: u32, mn: [f32; 3], mx: [f32; 3]) -> SmdDoc {
    // Geometric vertex clustering that keeps the mesh connected:
    // every original vertex maps to one spatial cluster per material,
    // shared by all triangles. Positions are the cluster average, while
    // each triangle corner keeps its original UV, normal and weights so
    // UV seams remain aligned without artificial extra seams/cracks.
    let mut material_ids: HashMap<&str, u32> = HashMap::new();
    let mut acc: HashMap<(u32, i32, i32, i32), ([f32; 3], usize)> = HashMap::new();
    for tri in &doc.tris {
        let next_id = material_ids.len() as u32;
        let mat_id = *material_ids.entry(tri.material.as_str()).or_insert(next_id);
        for k in 0..3 {
            let p = tri.pos[k];
            let key = (
                mat_id,
                grid_cell(p[0], mn[0], mx[0], n),
                grid_cell(p[1], mn[1], mx[1], n),
                grid_cell(p[2], mn[2], mx[2], n),
            );
            let e = acc.entry(key).or_insert(([0.0; 3], 0));
            e.0[0] += p[0];
            e.0[1] += p[1];
            e.0[2] += p[2];
            e.1 += 1;
        }
    }
    let geo_pos: HashMap<(u32, i32, i32, i32), [f32; 3]> = acc
        .into_iter()
        .map(|(k, (s, c))| (k, [s[0] / c as f32, s[1] / c as f32, s[2] / c as f32]))
        .collect();
    let mut cluster_id: HashMap<(u32, i32, i32, i32), usize> = HashMap::new();
    let mut seen: HashSet<[usize; 3]> = HashSet::new();
    let mut out = Vec::new();
    for tri in &doc.tris {
        let mat_id = *material_ids.get(tri.material.as_str()).unwrap_or(&0);
        let mut keys = [(0u32, 0i32, 0i32, 0i32); 3];
        for k in 0..3 {
            let p = tri.pos[k];
            keys[k] = (
                mat_id,
                grid_cell(p[0], mn[0], mx[0], n),
                grid_cell(p[1], mn[1], mx[1], n),
                grid_cell(p[2], mn[2], mx[2], n),
            );
        }
        if keys[0] == keys[1] || keys[1] == keys[2] || keys[0] == keys[2] {
            continue;
        }
        let mut ids = [0usize; 3];
        for k in 0..3 {
            let next = cluster_id.len();
            ids[k] = *cluster_id.entry(keys[k]).or_insert(next);
        }
        let mut sorted = ids;
        sorted.sort_unstable();
        if !seen.insert(sorted) {
            continue;
        }
        let verts = [0, 1, 2].map(|k| {
            let avg = geo_pos.get(&keys[k]).copied().unwrap_or(tri.pos[k]);
            replace_vertex_position(&tri.verts[k], avg)
        });
        out.push(SmdTri {
            material: tri.material.clone(),
            verts,
            pos: tri.pos,
        });
    }
    SmdDoc {
        prefix: doc.prefix.clone(),
        tris: out,
    }
}

/// Simplify a triangle mesh to roughly `ratio` of its original triangle
/// count using vertex clustering. The SMD nodes/skeleton prefix is copied
/// verbatim so bone indices and weights stay valid for Source LODs.
fn simplify_doc(doc: &SmdDoc, ratio: f32) -> SmdDoc {
    let orig = doc.tris.len();
    if orig < 4 {
        return doc.clone();
    }
    let mut mn = [f32::INFINITY; 3];
    let mut mx = [f32::NEG_INFINITY; 3];
    for tri in &doc.tris {
        for p in &tri.pos {
            for c in 0..3 {
                mn[c] = mn[c].min(p[c]);
                mx[c] = mx[c].max(p[c]);
            }
        }
    }
    if !mn[0].is_finite() {
        return doc.clone();
    }
    let target = ((orig as f32) * ratio).round().max(1.0) as usize;
    let candidates = [
        1u32, 2, 3, 4, 5, 6, 8, 10, 12, 16, 20, 24, 32, 40, 48, 64, 80, 96, 128, 160, 192, 256,
    ];
    let mut results: Vec<(usize, SmdDoc)> = Vec::new();
    for n in candidates {
        let d = simplify_with_grid(doc, n, mn, mx);
        if d.tris.is_empty() {
            continue;
        }
        results.push((d.tris.len(), d));
    }
    let reduced: Vec<&(usize, SmdDoc)> = results.iter().filter(|(c, _)| *c < orig).collect();
    if reduced.is_empty() {
        return doc.clone();
    }
    // Prefer the densest result that does not exceed the target, else the
    // smallest non-empty result (still fewer triangles than the original).
    if let Some(best) = reduced
        .iter()
        .filter(|(c, _)| *c <= target)
        .max_by_key(|(c, _)| *c)
    {
        return best.1.clone();
    }
    reduced
        .iter()
        .min_by_key(|(c, _)| *c)
        .map(|(_, d)| d.clone())
        .unwrap_or_else(|| doc.clone())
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
    let ratios: [f32; 3] = [0.68, 0.42, 0.26];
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
        assert!(res.qc_text.contains("$lod 100"));
        assert!(res.qc_text.contains("$lod 250"));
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
