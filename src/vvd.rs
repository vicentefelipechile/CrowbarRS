use crate::reader::Reader;
use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct Vertex {
    pub weights: [f32; 3],
    pub bones: [u8; 3],
    pub bone_count: u8,
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

#[derive(Debug, Clone, Default)]
pub struct Fixup {
    pub lod_index: i32,
    pub vertex_index: i32,
    pub vertex_count: i32,
}

#[derive(Debug, Clone, Default)]
pub struct ExtraData {
    pub attr_type: i32,
    pub offset: i32,
    pub bytes_per_vertex: i32,
    /// Per-LOD0-vertex texture coordinates from the extra channel.
    pub uvs: Vec<[f32; 2]>,
}

#[derive(Debug, Clone, Default)]
pub struct Vvd {
    pub lod_count: i32,
    pub lod_vertex_counts: [i32; 8],
    pub vertices: Vec<Vertex>,
    pub fixups: Vec<Fixup>,
    pub extra_datas: Vec<ExtraData>,
}

impl Vvd {
    /// Fixed vertex list for a LOD, following SetupFixedVertexes in the
    /// decompiled Crowbar++: concatenates base vertices for every fixup
    /// whose lodIndex >= the requested LOD.
    pub fn fixed_by_lod(&self, lod: usize) -> Vec<Vertex> {
        if self.fixups.is_empty() {
            return self.vertices.clone();
        }
        let mut out = Vec::new();
        for f in &self.fixups {
            if f.lod_index >= lod as i32 {
                for j in 0..f.vertex_count.max(0) {
                    let idx = (f.vertex_index + j) as usize;
                    if let Some(v) = self.vertices.get(idx) {
                        out.push(v.clone());
                    }
                }
            }
        }
        if out.is_empty() {
            self.vertices.clone()
        } else {
            out
        }
    }
}

impl Vvd {
    /// Layout per decompiled Crowbar++ SourceVvdFile04: header, then
    /// LOD0 vertices (3 weights, 3 bone bytes, count, pos, normal, uv;
    /// +16 bytes in MDL versions 54..59).
    pub fn parse(data: &[u8], mdl_version: i32) -> Result<Self> {
        let mut r = Reader::new(data);
        let id = String::from_utf8_lossy(r.bytes(4)?).into_owned();
        if id != "IDSV" {
            bail!("not a VVD file (magic {:?})", id);
        }
        let _version = r.i32()?;
        let _checksum = r.i32()?;
        let mut vvd = Vvd::default();
        vvd.lod_count = r.i32()?;
        for slot in vvd.lod_vertex_counts.iter_mut() {
            *slot = r.i32()?;
        }
        let fixup_count = r.i32()?;
        let fixup_off = r.u32()? as usize;
        let vertex_off = r.u32()? as usize;
        let tangent_off = r.u32()? as usize;

        let count = vvd.lod_vertex_counts.first().copied().unwrap_or(0);
        if count < 0 || count > 10_000_000 {
            bail!("implausible VVD vertex count {}", count);
        }
        r.seek(vertex_off);
        for _ in 0..count {
            let weights = [r.f32()?, r.f32()?, r.f32()?];
            let bones = [r.u8()?, r.u8()?, r.u8()?];
            let bone_count = r.u8()?;
            let pos = r.vec3()?;
            let normal = r.vec3()?;
            let uv = [r.f32()?, r.f32()?];
            if (54..=59).contains(&mdl_version) {
                r.seek(r.pos + 16);
            }
            vvd.vertices.push(Vertex {
                weights,
                bones,
                bone_count,
                pos,
                normal,
                uv,
            });
        }
        if fixup_count > 0 && fixup_count < 1_000_000 && fixup_off + 12 <= data.len() {
            let saved = r.pos;
            r.seek(fixup_off);
            for _ in 0..fixup_count {
                let f = Fixup {
                    lod_index: r.i32()?,
                    vertex_index: r.i32()?,
                    vertex_count: r.i32()?,
                };
                vvd.fixups.push(f);
            }
            r.seek(saved);
        }
        // SourceVvdFile04.ReadExtraData: after LOD0 tangents there may be
        // extra vertex attributes (second UV channels) for v44-49 style
        // VVDs: extraDataCount, extraDataByteCount, then per channel
        // type/offset/bytesPerVertex followed by lod0Count (X,Y) pairs.
        if count > 0 && (44..=49).contains(&mdl_version) && tangent_off > 0 {
            let extra_pos = tangent_off.saturating_add((count as usize).saturating_mul(16));
            if extra_pos + 8 <= data.len() {
                let saved = r.pos;
                r.seek(extra_pos);
                if let (Ok(ed_count), Ok(_ed_bytes)) = (r.i32(), r.i32()) {
                    if ed_count > 0 && ed_count <= 8 {
                        let mut extras = Vec::new();
                        let mut ok = true;
                        for _ in 0..ed_count {
                            let (Ok(attr_type), Ok(offset), Ok(bytes_per_vertex)) =
                                (r.i32(), r.i32(), r.i32())
                            else {
                                ok = false;
                                break;
                            };
                            let needed = (count as usize).saturating_mul(8);
                            if r.pos + needed > data.len() {
                                ok = false;
                                break;
                            }
                            let mut uvs = Vec::with_capacity(count as usize);
                            for _ in 0..count {
                                match (r.f32(), r.f32()) {
                                    (Ok(x), Ok(y)) => uvs.push([x, y]),
                                    _ => {
                                        ok = false;
                                        break;
                                    }
                                }
                            }
                            if !ok {
                                break;
                            }
                            extras.push(ExtraData {
                                attr_type,
                                offset,
                                bytes_per_vertex,
                                uvs,
                            });
                        }
                        if ok {
                            vvd.extra_datas = extras;
                        }
                    }
                }
                r.seek(saved);
            }
        }
        Ok(vvd)
    }
}
