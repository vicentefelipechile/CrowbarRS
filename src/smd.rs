use crate::mdl::Mdl;
use crate::vtx::MeshTris;
use crate::vvd::Vertex;
use std::fmt::Write as _;

pub(crate) fn quat_to_euler_degrees(q: [f32; 4]) -> [f32; 3] {
    let (x, y, z, w) = (q[0] as f64, q[1] as f64, q[2] as f64, q[3] as f64);
    let n = (x * x + y * y + z * z + w * w).sqrt();
    if n < f64::EPSILON {
        return [0.0; 3];
    }
    let (x, y, z, w) = (x / n, y / n, z / n, w / n);
    // rotation matrix (row-major)
    let m00 = 1.0 - 2.0 * (y * y + z * z);
    let m01 = 2.0 * (x * y - w * z);
    let m02 = 2.0 * (x * z + w * y);
    let m10 = 2.0 * (x * y + w * z);
    let m11 = 1.0 - 2.0 * (x * x + z * z);
    let m12 = 2.0 * (y * z - w * x);
    let m22 = 1.0 - 2.0 * (x * x + y * y);
    let m20 = 2.0 * (x * z - w * y);
    let m21 = 2.0 * (y * z + w * x);
    let _ = (m01, m02, m11, m12);
    // Inverse of the ZYX convention (R = Rz*Ry*Rx) used by MDL/SMD
    // bone rotations: x = atan2(R[2][1], R[2][2]),
    // y = asin(-R[2][0]), z = atan2(R[1][0], R[0][0]).
    let pitch = (m21).atan2(m22);
    let yaw = (-m20).clamp(-1.0, 1.0).asin();
    let roll = (m10).atan2(m00);
    [
        (pitch.to_degrees()) as f32,
        (yaw.to_degrees()) as f32,
        (roll.to_degrees()) as f32,
    ]
}

fn fmt_vertex(
    out: &mut String,
    idx: u32,
    v: &Vertex,
    swap_axis: bool,
    extra_uv: Option<[f32; 2]>,
) {
    let mut weights = String::new();
    let n = (v.bone_count as usize).clamp(1, 3);
    // SMD vertex line: parent, pos, normal, uv, weightCount, (bone,weight)*
    // Parent is the first weighted bone (WriteVertexLine in the ++).
    let _ = write!(weights, " {}", n);
    for i in 0..n {
        let _ = write!(weights, " {} {:.6}", v.bones[i], v.weights[i]);
    }
    // Axis swap (y,-x,z) for position and normal when the MDL flags
    // bit 0x10 is set, and V flipped (1-v), per WriteVertexLine.
    let pos = if swap_axis {
        [v.pos[1], -v.pos[0], v.pos[2]]
    } else {
        v.pos
    };
    let nor = if swap_axis {
        [v.normal[1], -v.normal[0], v.normal[2]]
    } else {
        v.normal
    };
    let (u, vv) = match extra_uv {
        Some(uv) => (uv[0], uv[1]),
        None => (v.uv[0], v.uv[1]),
    };
    let _ = writeln!(
        out,
        "{} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6}{}",
        v.bones[0], pos[0], pos[1], pos[2], nor[0], nor[1], nor[2], u,
        1.0 - vv, weights
    );
    let _ = idx;
}

/// Reference-mesh SMD: `version 1`, nodes, skeleton (bind pose from the
/// MDL bones) and triangles grouped per mesh/material.
pub fn write_reference_smd(
    mdl: &Mdl,
    vertices: &[Vertex],
    meshes: &[MeshTris],
    material_of_mesh: &[String],
) -> String {
    write_reference_smd_with_extra_uv(mdl, vertices, meshes, material_of_mesh, None)
}

/// Reference SMD with an optional extra UV channel (SourceModel49 /
/// SourceFileNamesModule `_uvN` files): when `extra_uv` is given, each
/// vertex's SMD UVs come from `extra_uv[vertex_index]` (V is still
/// flipped as 1 - y like WriteVertexLine).
pub fn write_reference_smd_with_extra_uv(
    mdl: &Mdl,
    vertices: &[Vertex],
    meshes: &[MeshTris],
    material_of_mesh: &[String],
    extra_uv: Option<&[[f32; 2]]>,
) -> String {
    let mut s = String::from("version 1\nnodes\n");
    if mdl.bones.is_empty() {
        let _ = writeln!(s, "0 \"root\" -1");
    } else {
        for (i, b) in mdl.bones.iter().enumerate() {
            let parent = if b.parent < 0 { -1 } else { b.parent };
            let name = b.name.replace('"', "'");
            let _ = writeln!(s, "{} \"{}\" {}", i, name, parent);
        }
    }
    s.push_str("end\nskeleton\ntime 0\n");
    if mdl.bones.is_empty() {
        s.push_str("0  0.000000 0.000000 0.000000  0.000000 0.000000 0.000000\n");
    } else {
        for (i, b) in mdl.bones.iter().enumerate() {
            // SMD skeleton rotations are radians for studiomdl (the
            // ++ writes bone.rotation raw). Root bones get the
            // AdjustPositionAndRotation axis adjustment: pos (y,-x,z),
            // rotation z -= pi/2.
            let e = b.rotation;
            if b.parent < 0 {
                // WriteSkeletonSection in the ++ writes the raw bone
                // transform (no root adjustment) for the reference pose.
                let _ = writeln!(
                    s,
                    "{}  {:.6} {:.6} {:.6}  {:.6} {:.6} {:.6}",
                    i, b.pos[0], b.pos[1], b.pos[2], e[0], e[1], e[2]
                );
            } else {
                let _ = writeln!(
                    s,
                    "{}  {:.6} {:.6} {:.6}  {:.6} {:.6} {:.6}",
                    i, b.pos[0], b.pos[1], b.pos[2], e[0], e[1], e[2]
                );
            }
        }
    }
    s.push_str("end\ntriangles\n");
    for (mi, mesh) in meshes.iter().enumerate() {
        let mat = material_of_mesh
            .get(mi)
            .cloned()
            .unwrap_or_else(|| "default".to_string());
        for tri in &mesh.tris {
            let _ = writeln!(s, "{}", mat);
            for &vi in tri {
                if let Some(v) = vertices.get(vi as usize) {
                    let uv = extra_uv.and_then(|e| e.get(vi as usize).copied());
                    fmt_vertex(&mut s, vi, v, mdl.flags & 0x10 != 0, uv);
                }
            }
        }
    }
    s.push_str("end\n");
    s
}
