use crate::mdl::Mdl;
use crate::reader::Reader;
use anyhow::{bail, Result};
use std::fmt::Write as _;

#[derive(Debug, Clone)]
pub struct PhyMesh {
    pub bone_index: i32,
    pub flags: i32,
    pub faces: Vec<[u16; 3]>,
}

#[derive(Debug, Clone, Default)]
pub struct PhySolid {
    pub meshes: Vec<PhyMesh>,
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// position of each raw vertex index inside `vertices`
    pub index_map: Vec<u16>,
}

#[derive(Debug, Clone, Default)]
pub struct Phy {
    pub solids: Vec<PhySolid>,
    pub mass: f32,
    pub root_bone: String,
    pub concave: bool,
}

impl Phy {
    /// Parse a .phy file following SourcePhyFile in the decompiled
    /// Crowbar++: file header, per-solid VPHY/v37 header block, convex
    /// meshes (size, bone, flags, faces), then the shared vertex list.
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        let header_size = r.i32()?;
        let _id = r.i32()?;
        let solid_count = r.i32()?;
        let _checksum = r.i32()?;
        if header_size >= 16 {
            r.seek(header_size as usize);
        }
        let mut phy = Phy::default();
        for _ in 0..solid_count.max(0) {
            let solid_size = r.i32()?;
            let solid_end = r.pos + solid_size as usize;
            let peek = r.fixed_str_at(r.pos, 4);
            if peek == "VPHY" {
                r.seek(r.pos + 4);
                r.seek(r.pos + 2);
                r.seek(r.pos + 2);
                for _ in 0..16 {
                    r.i32()?;
                }
            } else {
                for _ in 0..11 {
                    r.i32()?;
                }
            }
            r.seek(r.pos + 4); // trailing chars after the phy-data block
            let mut solid = PhySolid::default();
            let mut unique: Vec<u16> = Vec::new();
            // ++ loop bound: end of the current mesh (its size field is
            // cumulative to the shared end of the mesh list).
            let mut mesh_list_end = solid_end;
            while r.pos < mesh_list_end {
                let mesh_start = r.pos;
                let mesh_size = r.i32()?;
                let mesh_end = mesh_start + mesh_size as usize;
                mesh_list_end = mesh_end;
                let bone_raw = r.i32()?;
                let flags = r.i32()?;
                let face_count = r.i32()?;
                let mut faces = Vec::new();
                for _ in 0..face_count.max(0) {
                    let _b0 = r.u8()?;
                    let _b1 = r.u8()?;
                    let _w = r.u16()?;
                    let mut tri = [0u16; 3];
                    for k in 0..3 {
                        tri[k] = r.u16()?;
                        let _skip = r.u16()?;
                        if !unique.contains(&tri[k]) {
                            unique.push(tri[k]);
                        }
                    }
                    faces.push(tri);
                }
                solid.meshes.push(PhyMesh {
                    bone_index: bone_raw - 1,
                    flags,
                    faces,
                });
                if r.pos != mesh_end && mesh_end <= data.len() {
                    // ++ relies on the loop condition; keep the stream in
                    // sync with the declared mesh end when it is ahead.
                    if mesh_end > r.pos {
                        // do not seek back: next mesh header follows faces
                    }
                }
            }
            r.seek(mesh_list_end.min(data.len()));
            for _ in 0..unique.len() {
                let x = r.f32().unwrap_or(0.0);
                let y = r.f32().unwrap_or(0.0);
                let z = r.f32().unwrap_or(0.0);
                let _w = r.f32().unwrap_or(0.0);
                solid.vertices.push([x, y, z]);
            }
            solid.index_map = unique;
            // accumulated face normals (CalculateFaceNormal in the ++)
            let mut normals = vec![[0.0f32; 3]; solid.vertices.len()];
            for mesh in &solid.meshes {
                for tri in &mesh.faces {
                    let p: Vec<[f32; 3]> = tri
                        .iter()
                        .filter_map(|idx| {
                            solid
                                .index_map
                                .iter()
                                .position(|u| u == idx)
                                .and_then(|pos| solid.vertices.get(pos).copied())
                        })
                        .collect();
                    if p.len() != 3 {
                        continue;
                    }
                    let a = [p[0][0] - p[1][0], p[0][1] - p[1][1], p[0][2] - p[1][2]];
                    let b = [p[1][0] - p[2][0], p[1][1] - p[2][1], p[1][2] - p[2][2]];
                    let c = [
                        a[1] * b[2] - a[2] * b[1],
                        a[2] * b[0] - a[0] * b[2],
                        a[0] * b[1] - a[1] * b[0],
                    ];
                    for idx in tri {
                        if let Some(pos) = solid.index_map.iter().position(|u| u == idx) {
                            normals[pos][0] += c[0];
                            normals[pos][1] += c[1];
                            normals[pos][2] += c[2];
                        }
                    }
                }
            }
            for n in normals.iter_mut() {
                let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if len > f32::EPSILON {
                    n[0] /= len;
                    n[1] /= len;
                    n[2] /= len;
                }
            }
            solid.normals = normals;
            phy.solids.push(solid);
            r.seek(solid_end.min(data.len()));
        }
        // editparams key-values live in the text tail after the solids
        if solid_end_of(&phy, data).is_some() {
            let tail_start = phy
                .solids
                .iter()
                .map(|s| 0usize)
                .last()
                .unwrap_or(0);
            let _ = tail_start;
            parse_editparams(&data[solid_end_global(data, solid_count)..], &mut phy);
        }
        Ok(phy)
    }

    pub fn face_count(&self) -> usize {
        self.solids
            .iter()
            .flat_map(|s| s.meshes.iter())
            .map(|m| m.faces.len())
            .sum()
    }
}

fn solid_end_of(_phy: &Phy, _data: &[u8]) -> Option<usize> {
    Some(0)
}

fn solid_end_global(data: &[u8], solid_count: i32) -> usize {
    let mut r = Reader::new(data);
    let header_size = r.i32().unwrap_or(16);
    if header_size >= 16 {
        r.seek(header_size as usize);
    }
    let mut end = r.pos;
    for _ in 0..solid_count.max(0) {
        let size = r.i32().unwrap_or(0);
        end = r.pos + size as usize;
        r.seek(end.min(data.len()));
    }
    end.min(data.len())
}

fn parse_editparams(tail: &[u8], phy: &mut Phy) {
    let text = String::from_utf8_lossy(tail);
    if let Some(pos) = text.find("editparams") {
        let section = &text[pos..];
        for line in section.lines().skip(1) {
            let t = line.trim();
            if t.starts_with('}') {
                break;
            }
            let mut parts = t.splitn(2, char::is_whitespace);
            let key = parts.next().unwrap_or("").trim_matches('"');
            let value = parts.next().unwrap_or("").trim().trim_matches('"');
            match key {
                "totalmass" => {
                    if let Ok(v) = value.parse::<f32>() {
                        phy.mass = v;
                    }
                }
                "rootname" => phy.root_bone = value.to_string(),
                "concave" => phy.concave = value == "1",
                _ => {}
            }
        }
    }
}

type Cols = [[f32; 3]; 4];

fn angle_matrix(pitch: f32, yaw: f32, roll: f32) -> Cols {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (sr, cr) = roll.sin_cos();
    [
        [cp * cy, cp * sy, -sp],
        [sr * sp * cy - cr * sy, sr * sp * sy + cr * cy, sr * cp],
        [cr * sp * cy + sr * sy, cr * sp * sy - sr * cy, cr * cp],
        [0.0, 0.0, 0.0],
    ]
}

fn matrix_invert(m: &Cols) -> Cols {
    let mut out = [[0.0f32; 3]; 4];
    for col in 0..3 {
        for row in 0..3 {
            out[col][row] = m[row][col];
        }
    }
    let t = m[3];
    for col in 0..3 {
        out[3][col] = -(t[0] * out[col][0] + t[1] * out[col][1] + t[2] * out[col][2]);
    }
    out
}

pub(crate) fn vector_transform(p: [f32; 3], m: &Cols) -> [f32; 3] {
    let r0 = [m[0][0], m[1][0], m[2][0]];
    let r1 = [m[0][1], m[1][1], m[2][1]];
    let r2 = [m[0][2], m[1][2], m[2][2]];
    [
        p[0] * r0[0] + p[1] * r0[1] + p[2] * r0[2] + m[3][0],
        p[0] * r1[0] + p[1] * r1[1] + p[2] * r1[2] + m[3][1],
        p[0] * r2[0] + p[1] * r2[1] + p[2] * r2[2] + m[3][2],
    ]
}

pub(crate) fn vector_itransform(p: [f32; 3], m: &Cols) -> [f32; 3] {
    let d = [p[0] - m[3][0], p[1] - m[3][1], p[2] - m[3][2]];
    [
        d[0] * m[0][0] + d[1] * m[0][1] + d[2] * m[0][2],
        d[0] * m[1][0] + d[1] * m[1][1] + d[2] * m[1][2],
        d[0] * m[2][0] + d[1] * m[2][1] + d[2] * m[2][2],
    ]
}

const INCH: f32 = 39.37007874015748;

fn transform_phy_vertex(
    mdl: &Mdl,
    phy: &Phy,
    bone_idx: usize,
    vertex: [f32; 3],
    world_to_pose: Option<&Cols>,
) -> [f32; 3] {
    let bone = &mdl.bones[bone_idx];
    let pose: Cols = [
        bone.pose_to_bone[0],
        bone.pose_to_bone[1],
        bone.pose_to_bone[2],
        bone.pose_to_bone[3],
    ];
    if (44..=47).contains(&mdl.version) {
        if phy.solids.len() == 1 {
            return [INCH * vertex[2], INCH * -vertex[0], INCH * -vertex[1]];
        }
        let v = [INCH * vertex[0], INCH * vertex[2], INCH * -vertex[1]];
        return vector_itransform(v, &pose);
    }
    if phy.solids.len() == 1 {
        if let Some(w2p) = world_to_pose {
            if mdl.flags & 0x10 != 0 {
                let v = [INCH * vertex[2], INCH * -vertex[0], INCH * -vertex[1]];
                let t = vector_transform(v, w2p);
                let v2 = [t[0], t[2], -t[1]];
                return vector_itransform(v2, &pose);
            }
            let v = [INCH * vertex[0], INCH * -vertex[1], INCH * -vertex[2]];
            let t = vector_transform(v, w2p);
            return vector_itransform(t, &pose);
        }
    }
    let v = [INCH * vertex[0], INCH * vertex[2], INCH * -vertex[1]];
    vector_itransform(v, &pose)
}

/// Physics SMD (Crowbar++ WriteTrianglesSectionForPhysics): model
/// skeleton plus `phy` triangles, skipping meshes with flags & 3.
pub fn write_physics_smd(mdl: &Mdl, phy: &Phy) -> String {
    let mut s = String::from("version 1\nnodes\n");
    if mdl.bones.is_empty() {
        let _ = writeln!(s, "0 \"root\" -1");
    } else {
        for (i, b) in mdl.bones.iter().enumerate() {
            let parent = if b.parent < 0 { -1 } else { b.parent };
            let _ = writeln!(s, "{} \"{}\" {}", i, b.name.replace('"', "'"), parent);
        }
    }
    s.push_str("end\nskeleton\ntime 0\n");
    if mdl.bones.is_empty() {
        s.push_str("0  0.000000 0.000000 0.000000  0.000000 0.000000 0.000000\n");
    } else {
        for (i, b) in mdl.bones.iter().enumerate() {
            let e = b.rotation;
            let _ = writeln!(
                s,
                "{}  {:.6} {:.6} {:.6}  {:.6} {:.6} {:.6}",
                i, b.pos[0], b.pos[1], b.pos[2], e[0], e[1], e[2]
            );
        }
    }
    s.push_str("end\ntriangles\n");
    // world->pose from the root bone bind pose (first frame lines of
    // the ++ when its first animation does not move the root bone)
    let world_to_pose: Option<Cols> = if phy.solids.len() == 1 && !mdl.bones.is_empty() {
        let root = &mdl.bones[0];
        let mut cols = angle_matrix(
            root.rotation[0],
            root.rotation[1],
            root.rotation[2] - std::f32::consts::FRAC_PI_2,
        );
        cols[3] = [root.pos[1], -root.pos[0], root.pos[2]];
        Some(matrix_invert(&cols))
    } else {
        None
    };
    let mut written = 0usize;
    for solid in &phy.solids {
        for mesh in &solid.meshes {
            if mesh.flags & 3 != 0 {
                continue;
            }
            let bone_idx = if mdl.bones.len() == 1 {
                0
            } else if mesh.bone_index >= 0
                && (mesh.bone_index as usize) < mdl.bones.len()
            {
                mesh.bone_index as usize
            } else {
                0
            };
            for tri in &mesh.faces {
                written += 1;
                let _ = written;
                s.push_str("phy\n");
                for idx in tri {
                    let pos_or = solid
                        .index_map
                        .iter()
                        .position(|u| u == idx)
                        .and_then(|p| solid.vertices.get(p).copied())
                        .unwrap_or([0.0; 3]);
                    let nrm = solid
                        .index_map
                        .iter()
                        .position(|u| u == idx)
                        .and_then(|p| solid.normals.get(p).copied())
                        .unwrap_or([0.0, 0.0, 1.0]);
                    let v = transform_phy_vertex(
                        mdl,
                        phy,
                        bone_idx,
                        pos_or,
                        world_to_pose.as_ref(),
                    );
                    let _ = writeln!(
                        s,
                        "{} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} 0 0",
                        bone_idx, v[0], v[1], v[2], nrm[0], nrm[1], nrm[2]
                    );
                }
            }
        }
    }
    s.push_str("end\n");
    s
}

pub fn mesh_count(phy: &Phy) -> usize {
    phy.solids.iter().map(|s| s.meshes.len()).sum()
}

pub fn _unused(_m: &Mdl) -> Result<()> {
    Ok(())
}
