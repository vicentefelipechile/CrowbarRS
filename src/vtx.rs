use crate::reader::Reader;
use anyhow::{bail, Result};

/// Triangles of one mesh, resolved to VVD vertex indices.
#[derive(Debug, Clone, Default)]
pub struct MeshTris {
    pub tris: Vec<[u32; 3]>,
}

#[derive(Debug, Clone, Default)]
pub struct VtxLod {
    pub switch_point: f32,
    pub meshes: Vec<MeshTris>,
}

#[derive(Debug, Clone, Default)]
pub struct VtxModel {
    pub lods: Vec<VtxLod>,
}

fn parse_mesh(r: &Reader<'_>, mesh_base: usize, extra_fields: bool) -> Result<MeshTris> {
    let sg_count = r.i32_at(mesh_base);
    let sg_off = r.i32_at(mesh_base + 4) as usize;
    let mut tris = Vec::new();
    if sg_count <= 0 || sg_off == 0 {
        return Ok(MeshTris { tris });
    }
    // SourceVtxFile07 strip group record: 6 ints + flags byte (25 bytes),
    // plus two extra ints (topologyIndexCount/Offset) in newer compilers.
    let sg_stride = if extra_fields { 33usize } else { 25usize };
    for s in 0..sg_count as usize {
        let sg = mesh_base + sg_off + s * sg_stride;
        if sg + sg_stride > r.data.len() {
            break;
        }
        let v_count = r.i32_at(sg);
        let v_off = r.i32_at(sg + 4) as usize;
        let i_count = r.i32_at(sg + 8);
        let i_off = r.i32_at(sg + 12) as usize;
        // Strip groups without a vertex list (e.g. some flexed/delta groups)
        // are skipped by Crowbar++ as well; their index buffer alone is not
        // a valid triangle mesh.
        if v_count <= 0 || v_off == 0 || i_count <= 0 || i_off == 0 {
            continue;
        }
        // strip-group vertices: 3 bone-weight idx bytes, boneCount byte,
        // originalMeshVertexIndex u16, 3 boneId bytes = 9 bytes (v7)
        let mut orig: Vec<u32> = Vec::new();
        let vbase = sg + v_off;
        for v in 0..v_count as usize {
            let at = vbase + v * 9;
            if at + 9 <= r.data.len() {
                orig.push(r.i16_at(at + 4) as u16 as u32);
            }
        }
        let ibase = sg + i_off;
        let mut indices: Vec<u16> = Vec::new();
        for i in 0..i_count as usize {
            let at = ibase + i * 2;
            if at + 2 <= r.data.len() {
                indices.push(r.i16_at(at) as u16);
            }
        }
        for chunk in indices.chunks(3) {
            if chunk.len() == 3 {
                // Crowbar++ writes VTX triangles as k, k+2, k+1.
                let resolved = [
                    orig.get(chunk[0] as usize).copied().unwrap_or(chunk[0] as u32),
                    orig.get(chunk[2] as usize).copied().unwrap_or(chunk[2] as u32),
                    orig.get(chunk[1] as usize).copied().unwrap_or(chunk[1] as u32),
                ];
                tris.push(resolved);
            }
        }
    }
    Ok(MeshTris { tris })
}

/// Titanfall VTX (SourceVtxFile107 layout): compact 16-bit counts,
/// 8-byte mesh records, 20-byte strip groups, 12-byte vertices with
/// the original index at +10.
pub fn parse107(data: &[u8]) -> Result<Vec<Vec<VtxModel>>> {
    let r = Reader::new(data);
    if data.len() < 36 {
        bail!("VTX too small");
    }
    let bp_count = r.i32_at(28);
    let bp_off = r.i32_at(32) as usize;
    if bp_count <= 0 || bp_count > 1024 {
        bail!("implausible VTX body part count {}", bp_count);
    }
    let mut bodyparts = Vec::new();
    for bi in 0..bp_count as usize {
        let bp = bp_off + bi * 8;
        if bp + 8 > data.len() {
            break;
        }
        let model_count = r.i32_at(bp);
        let model_off = r.i32_at(bp + 4) as usize;
        let mut models = Vec::new();
        for mi in 0..model_count.max(0) as usize {
            let mb = bp + model_off + mi * 8;
            if mb + 8 > data.len() {
                break;
            }
            let lod_count = r.i32_at(mb);
            let lod_off = r.i32_at(mb + 4) as usize;
            let mut lods = Vec::new();
            for li in 0..lod_count.max(0) as usize {
                let lb = mb + lod_off + li * 12;
                if lb + 12 > data.len() {
                    break;
                }
                let mesh_count = r.i32_at(lb);
                let mesh_off = r.i32_at(lb + 4) as usize;
                let switch_point = r.f32_at(lb + 8);
                let mut meshes = Vec::new();
                for mei in 0..mesh_count.max(0) as usize {
                    let mesh_base = lb + mesh_off + mei * 8;
                    if mesh_base + 8 > data.len() {
                        break;
                    }
                    let sg_count = r.u32_at(mesh_base) as u16 as i16;
                    let sg_off = r.i32_at(mesh_base + 4) as usize;
                    let mut tris = Vec::new();
                    for s in 0..sg_count.max(0) as usize {
                        let sg = mesh_base + sg_off + s * 20;
                        if sg + 20 > data.len() {
                            break;
                        }
                        let v_count = r.u32_at(sg) as u16 as i16;
                        let i_count = r.u32_at(sg + 2) as u16 as i16;
                        let v_off = r.i32_at(sg + 8) as usize;
                        let i_off = r.i32_at(sg + 12) as usize;
                        let mut orig: Vec<u32> = Vec::new();
                        for v in 0..v_count.max(0) as usize {
                            let at = sg + v_off + v * 12;
                            if at + 12 <= data.len() {
                                orig.push(r.i16_at(at + 10) as u16 as u32);
                            }
                        }
                        let mut indices: Vec<u16> = Vec::new();
                        for i in 0..i_count.max(0) as usize {
                            let at = sg + i_off + i * 2;
                            if at + 2 <= data.len() {
                                indices.push(r.i16_at(at) as u16);
                            }
                        }
                        for chunk in indices.chunks(3) {
                            if chunk.len() == 3 {
                                // Crowbar++ writes VTX triangles as k, k+2, k+1.
                                tris.push([
                                    orig.get(chunk[0] as usize)
                                        .copied()
                                        .unwrap_or(chunk[0] as u32),
                                    orig.get(chunk[2] as usize)
                                        .copied()
                                        .unwrap_or(chunk[2] as u32),
                                    orig.get(chunk[1] as usize)
                                        .copied()
                                        .unwrap_or(chunk[1] as u32),
                                ]);
                            }
                        }
                    }
                    meshes.push(MeshTris { tris });
                }
                lods.push(VtxLod {
                    switch_point,
                    meshes,
                });
            }
            models.push(VtxModel { lods });
        }
        bodyparts.push(models);
    }
    Ok(bodyparts)
}

/// Old-Source VTX v6 (SourceVtxFile06 / SourceVtxFileData06): same
/// 36-byte header shape and bodypart/model/LOD layout as v7, but mesh
/// records are 9 bytes (sgCount, sgOffset, flags), strip groups are
/// 25 bytes, vertices are 15 bytes (boneWeightIndex[4] bytes,
/// boneIndex[4] i16, originalMeshVertexIndex i16 at +12, boneCount
/// byte) and indexes are u16. Used by MDL v27-37 models.
pub fn parse06(data: &[u8]) -> Result<Vec<Vec<VtxModel>>> {
    let r = Reader::new(data);
    if data.len() < 36 {
        bail!("VTX06 too small");
    }
    let bp_count = r.i32_at(28);
    let bp_off = r.i32_at(32) as usize;
    if bp_count <= 0 || bp_count > 1024 {
        bail!("implausible VTX06 body part count {}", bp_count);
    }
    let mut bodyparts = Vec::new();
    for bi in 0..bp_count as usize {
        let bp = bp_off + bi * 8;
        if bp + 8 > data.len() {
            break;
        }
        let model_count = r.i32_at(bp);
        let model_off = r.i32_at(bp + 4) as usize;
        let mut models = Vec::new();
        for mi in 0..model_count.max(0) as usize {
            let mb = bp + model_off + mi * 8;
            if mb + 8 > data.len() {
                break;
            }
            let lod_count = r.i32_at(mb);
            let lod_off = r.i32_at(mb + 4) as usize;
            let mut lods = Vec::new();
            for li in 0..lod_count.max(0) as usize {
                let lb = mb + lod_off + li * 12;
                if lb + 12 > data.len() {
                    break;
                }
                let mesh_count = r.i32_at(lb);
                let mesh_off = r.i32_at(lb + 4) as usize;
                let switch_point = r.f32_at(lb + 8);
                let mut meshes = Vec::new();
                for mei in 0..mesh_count.max(0) as usize {
                    let mesh_base = lb + mesh_off + mei * 9;
                    if mesh_base + 9 > data.len() {
                        break;
                    }
                    let sg_count = r.i32_at(mesh_base);
                    let sg_off = r.i32_at(mesh_base + 4) as usize;
                    let mut tris = Vec::new();
                    for s in 0..sg_count.max(0) as usize {
                        let sg = mesh_base + sg_off + s * 25;
                        if sg + 25 > data.len() {
                            break;
                        }
                        let v_count = r.i32_at(sg);
                        let v_off = r.i32_at(sg + 4) as usize;
                        let i_count = r.i32_at(sg + 8);
                        let i_off = r.i32_at(sg + 12) as usize;
                        let mut orig: Vec<u32> = Vec::new();
                        for v in 0..v_count.max(0) as usize {
                            let at = sg + v_off + v * 15;
                            if at + 15 <= data.len() {
                                orig.push(r.i16_at(at + 12) as u16 as u32);
                            }
                        }
                        let mut indices: Vec<u16> = Vec::new();
                        for i in 0..i_count.max(0) as usize {
                            let at = sg + i_off + i * 2;
                            if at + 2 <= data.len() {
                                indices.push(r.i16_at(at) as u16);
                            }
                        }
                        for chunk in indices.chunks(3) {
                            if chunk.len() == 3 {
                                // Crowbar++ writes VTX triangles as k, k+2, k+1.
                                tris.push([
                                    orig.get(chunk[0] as usize).copied().unwrap_or(chunk[0] as u32),
                                    orig.get(chunk[2] as usize).copied().unwrap_or(chunk[2] as u32),
                                    orig.get(chunk[1] as usize).copied().unwrap_or(chunk[1] as u32),
                                ]);
                            }
                        }
                    }
                    meshes.push(MeshTris { tris });
                }
                lods.push(VtxLod {
                    switch_point,
                    meshes,
                });
            }
            models.push(VtxModel { lods });
        }
        bodyparts.push(models);
    }
    Ok(bodyparts)
}

/// Parse every body part / model / LOD of a VTX v7 (sequential layout of
/// SourceVtxFile07 in the decompiled Crowbar++), offsets relative to
/// each record start. Titanfall models (MDL 52+) use the VTX107 layout.
pub fn parse_all(data: &[u8], titanfall: bool) -> Result<Vec<Vec<VtxModel>>> {
    if titanfall {
        return parse107(data);
    }
    let r = Reader::new(data);
    if data.len() < 36 {
        bail!("VTX too small");
    }
    let lod_count = r.i32_at(20);
    let _ = lod_count;
    let bp_count = r.i32_at(28);
    let bp_off = r.i32_at(32) as usize;
    if bp_count <= 0 || bp_count > 1024 {
        bail!("implausible VTX body part count {}", bp_count);
    }
    // First pass: locate all mesh records and detect whether strip groups
    // carry the extra topologyIndexCount/Offset fields (33-byte records).
    #[derive(Clone)]
    struct RawMesh {
        pos: usize,
        sg_count: usize,
        sg_off: usize,
    }
    let mut raw: Vec<Vec<Vec<(f32, Vec<RawMesh>)>>> = Vec::new();
    let mut first_mesh: Option<RawMesh> = None;
    let mut second_mesh_pos: Option<usize> = None;
    for bi in 0..bp_count as usize {
        let bp = bp_off + bi * 8;
        if bp + 8 > data.len() {
            break;
        }
        let model_count = r.i32_at(bp);
        let model_off = r.i32_at(bp + 4) as usize;
        let mut models = Vec::new();
        for mi in 0..model_count.max(0) as usize {
            let mb = bp + model_off + mi * 8;
            if mb + 8 > data.len() {
                break;
            }
            let model_lod_count = r.i32_at(mb);
            let lod_off = r.i32_at(mb + 4) as usize;
            let mut lods = Vec::new();
            for li in 0..model_lod_count.max(0) as usize {
                let lb = mb + lod_off + li * 12;
                if lb + 12 > data.len() {
                    break;
                }
                let mesh_count = r.i32_at(lb);
                let mesh_off = r.i32_at(lb + 4) as usize;
                let switch_point = r.f32_at(lb + 8);
                let mut meshes = Vec::new();
                for mei in 0..mesh_count.max(0) as usize {
                    let mesh_base = lb + mesh_off + mei * 9;
                    if mesh_base + 9 <= data.len() {
                        let sg_count = r.i32_at(mesh_base).max(0) as usize;
                        let sg_off = r.i32_at(mesh_base + 4) as usize;
                        if sg_count > 0 && sg_off != 0 {
                            let rm = RawMesh {
                                pos: mesh_base,
                                sg_count,
                                sg_off,
                            };
                            if first_mesh.is_none() {
                                first_mesh = Some(rm.clone());
                            } else if second_mesh_pos.is_none() {
                                second_mesh_pos = Some(mesh_base + sg_off);
                            }
                            meshes.push(rm);
                        }
                    }
                }
                lods.push((switch_point, meshes));
            }
            models.push(lods);
        }
        raw.push(models);
    }
    let mut extra_fields = false;
    if let Some(first) = &first_mesh {
        let expected = first.pos + first.sg_off + first.sg_count * 25;
        if let Some(second_pos) = second_mesh_pos {
            if second_pos != expected {
                extra_fields = true;
            }
        } else {
            // Only one mesh with strip groups: compare the expected end of
            // the strip-group header list with the first strip data offset.
            let sg0 = first.pos + first.sg_off;
            if sg0 + 25 <= data.len() {
                let strip_count = r.i32_at(sg0 + 16);
                let strip_off = r.i32_at(sg0 + 20) as usize;
                if strip_count > 0 && strip_off != 0 {
                    let actual_strip_start = sg0 + strip_off;
                    if actual_strip_start != expected {
                        extra_fields = true;
                    }
                }
            }
        }
    }
    let mut bodyparts = Vec::new();
    for models in raw {
        let mut out_models = Vec::new();
        for lods in models {
            let mut out_lods = Vec::new();
            for (switch_point, meshes) in lods {
                let mut out_meshes = Vec::new();
                for rm in meshes {
                    out_meshes.push(parse_mesh(&r, rm.pos, extra_fields)?);
                }
                out_lods.push(VtxLod {
                    switch_point,
                    meshes: out_meshes,
                });
            }
            out_models.push(VtxModel { lods: out_lods });
        }
        bodyparts.push(out_models);
    }
    Ok(bodyparts)
}

/// Backwards-compatible helper: LOD0 meshes of the first model of every
/// body part, in file order.
pub fn parse_lod0_meshes(data: &[u8]) -> Result<Vec<MeshTris>> {
    let all = parse_all(data, false)?;
    Ok(all
        .iter()
        .filter_map(|models| models.first())
        .filter_map(|m| m.lods.first())
        .flat_map(|lod| lod.meshes.iter().cloned())
        .collect())
}
