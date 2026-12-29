//! Approximate Source jigglebone simulation for headless previews.
//!
//! Jigglebones are procedural bones (`proc_type == 5`) whose motion is
//! computed at runtime from parent movement, stiffness/damping and angle
//! constraints instead of being keyframed in the animation. The preview
//! otherwise leaves those bones at their bind transform, which makes
//! tails/hair/cloth look rigid. This module runs a damped spring on each
//! jigglebone's tip position across the animation loop and bakes the
//! resulting local transforms into the clip frames.

use crate::mdl::{Bone, JiggleBone};
use crate::viewer::SmdMesh;
use std::collections::HashMap;

type Vec3 = [f32; 3];
type Quat = [f32; 4]; // x, y, z, w

fn v_add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn v_sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn v_mul(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn v_dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn v_len(a: Vec3) -> f32 {
    v_dot(a, a).max(0.0).sqrt()
}
fn v_norm(a: Vec3) -> Vec3 {
    let l = v_len(a);
    if l > 1e-8 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0, 1.0, 0.0]
    }
}

fn q_identity() -> Quat {
    [0.0, 0.0, 0.0, 1.0]
}
fn q_norm(q: Quat) -> Quat {
    let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if l > 1e-8 {
        [q[0] / l, q[1] / l, q[2] / l, q[3] / l]
    } else {
        q_identity()
    }
}
fn q_mul(a: Quat, b: Quat) -> Quat {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
fn q_conj(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}
fn q_rot(q: Quat, v: Vec3) -> Vec3 {
    // v' = v + 2 * cross(q.xyz, cross(q.xyz, v) + q.w * v)
    let u = [q[0], q[1], q[2]];
    let t = v_mul(v_cross(u, v), 2.0);
    v_add(v, v_add(v_mul(t, q[3]), v_cross(u, t)))
}
fn q_from_axis_angle(axis: Vec3, angle: f32) -> Quat {
    let a = v_norm(axis);
    let (s, c) = (angle * 0.5).sin_cos();
    [a[0] * s, a[1] * s, a[2] * s, c]
}
/// ZYX Euler degrees, matching viewer::euler_to_matrix_deg.
fn q_from_euler_deg(e: [f32; 3]) -> Quat {
    let (sx, cx) = (e[0].to_radians() * 0.5).sin_cos();
    let (sy, cy) = (e[1].to_radians() * 0.5).sin_cos();
    let (sz, cz) = (e[2].to_radians() * 0.5).sin_cos();
    let qx = [sx, 0.0, 0.0, cx];
    let qy = [0.0, sy, 0.0, cy];
    let qz = [0.0, 0.0, sz, cz];
    q_norm(q_mul(qz, q_mul(qy, qx)))
}
fn q_to_euler_deg(q: Quat) -> [f32; 3] {
    let q = q_norm(q);
    let (x, y, z, w) = (q[0] as f64, q[1] as f64, q[2] as f64, q[3] as f64);
    let m00 = 1.0 - 2.0 * (y * y + z * z);
    let m10 = 2.0 * (x * y + w * z);
    let m20 = 2.0 * (x * z - w * y);
    let m21 = 2.0 * (y * z + w * x);
    let m22 = 1.0 - 2.0 * (x * x + y * y);
    let pitch = m21.atan2(m22);
    let yaw = (-m20).clamp(-1.0, 1.0).asin();
    let roll = m10.atan2(m00);
    [
        pitch.to_degrees() as f32,
        yaw.to_degrees() as f32,
        roll.to_degrees() as f32,
    ]
}
fn q_from_two_vectors(a: Vec3, b: Vec3) -> Quat {
    let a = v_norm(a);
    let b = v_norm(b);
    let d = v_dot(a, b).clamp(-1.0, 1.0);
    if d > 0.999999 {
        return q_identity();
    }
    if d < -0.999999 {
        let mut axis = v_cross(a, [1.0, 0.0, 0.0]);
        if v_len(axis) < 1e-4 {
            axis = v_cross(a, [0.0, 1.0, 0.0]);
        }
        return q_from_axis_angle(axis, std::f32::consts::PI);
    }
    let c = v_cross(a, b);
    q_norm([c[0], c[1], c[2], 1.0 + d])
}

struct JiggleInfo {
    bone: usize,
    tip_local: Vec3,
    stiffness: f32,
    damping: f32,
    inv_mass: f32,
    max_angle: f32,
    gravity: f32,
}

fn bone_tip_local(mesh: Option<&SmdMesh>, bones: &[Bone], idx: usize) -> Vec3 {
    let mut tip = [0.0f32; 3];
    if let Some(mesh) = mesh {
        let bid = idx as i32;
        if let Some(&(mat, trans)) = mesh.bind_world.get(&bid) {
            let mut sum = [0.0f32; 3];
            let mut total_w = 0.0f32;
            for (ti, tri) in mesh.tris.iter().enumerate() {
                let Some(ws) = mesh.weights.get(ti) else {
                    continue;
                };
                for ci in 0..3 {
                    let mut w_here = 0.0f32;
                    for &(b, w) in &ws[ci] {
                        if b == bid && w > 0.05 {
                            w_here += w;
                        }
                    }
                    if w_here <= 0.0 {
                        continue;
                    }
                    let p = tri[ci];
                    let rel = v_sub(p, trans);
                    // local = mat^T * rel (mat is row-major)
                    let local = [
                        mat[0][0] * rel[0] + mat[1][0] * rel[1] + mat[2][0] * rel[2],
                        mat[0][1] * rel[0] + mat[1][1] * rel[1] + mat[2][1] * rel[2],
                        mat[0][2] * rel[0] + mat[1][2] * rel[1] + mat[2][2] * rel[2],
                    ];
                    sum[0] += local[0] * w_here;
                    sum[1] += local[1] * w_here;
                    sum[2] += local[2] * w_here;
                    total_w += w_here;
                }
            }
            if total_w > 1e-4 {
                tip = v_mul(sum, 1.0 / total_w);
            }
        }
    }
    if v_len(tip) < 1e-3 {
        // Fallback: direction to the first child bone.
        for (ci, cb) in bones.iter().enumerate() {
            if ci == idx {
                continue;
            }
            if cb.parent == idx as i32 && v_len(cb.pos) > 1e-4 {
                tip = cb.pos;
                break;
            }
        }
    }
    if v_len(tip) < 1e-3 {
        tip = [0.0, 1.0, 0.0];
    }
    tip
}

fn jiggle_info(bones: &[Bone], jb: &JiggleBone, idx: usize, mesh: Option<&SmdMesh>) -> JiggleInfo {
    let mut tip_local = bone_tip_local(mesh, bones, idx);
    if v_len(tip_local) < 1e-3 {
        tip_local = [0.0, 1.0, 0.0];
    }
    let stiffness = ((jb.pitch_stiffness + jb.yaw_stiffness) * 0.5).max(1.0);
    let damping = ((jb.pitch_damping + jb.yaw_damping) * 0.5).max(0.0);
    let mass = 1.0 + jb.tip_mass.max(0.0) * 0.01;
    let mut max_angle = 35.0f32.to_radians();
    if jb.flags & 0x10 != 0 && jb.angle_limit > 1e-4 && jb.angle_limit < 3.2 {
        max_angle = jb.angle_limit;
    } else if jb.flags & 0x0c != 0 {
        let m = [jb.min_yaw, jb.max_yaw, jb.min_pitch, jb.max_pitch]
            .iter()
            .fold(0.0f32, |acc, v| acc.max(v.abs()));
        if m > 1e-4 && m < 3.2 {
            max_angle = m;
        }
    }
    JiggleInfo {
        bone: idx,
        tip_local,
        stiffness,
        damping,
        inv_mass: 1.0 / mass,
        max_angle,
        gravity: 25.0,
    }
}

struct State {
    tip: Vec3,
    vel: Vec3,
    init: bool,
}

/// Simulate the jigglebones of `bones` over `frames` (looping pre-roll
/// included) and bake the resulting local transforms into `frames`.
/// Returns the number of simulated jigglebones.
pub fn simulate_jigglebones(
    mesh: Option<&SmdMesh>,
    bones: &[Bone],
    frames: &mut Vec<HashMap<i32, ([f32; 3], [f32; 3])>>,
    fps: f32,
) -> usize {
    if bones.is_empty() || frames.len() <= 1 {
        return 0;
    }
    let mut infos: Vec<JiggleInfo> = Vec::new();
    for (i, b) in bones.iter().enumerate() {
        let Some(jb) = &b.jiggle else { continue };
        if jb.flags & 3 == 0 {
            continue; // neither is_flexible nor is_rigid
        }
        infos.push(jiggle_info(bones, jb, i, mesh));
    }
    if infos.is_empty() {
        return 0;
    }
    let mut info_by_bone: Vec<Option<usize>> = vec![None; bones.len()];
    for (ii, info) in infos.iter().enumerate() {
        info_by_bone[info.bone] = Some(ii);
    }
    // Topological order (parents before children).
    let mut depth = vec![0usize; bones.len()];
    for i in 0..bones.len() {
        let mut p = bones[i].parent;
        let mut d = 0usize;
        while p >= 0 && (p as usize) < bones.len() && d < 256 {
            d += 1;
            p = bones[p as usize].parent;
        }
        depth[i] = d;
    }
    let mut order: Vec<usize> = (0..bones.len()).collect();
    order.sort_by_key(|&i| (depth[i], i));

    let base_frames = frames.clone();
    let n = base_frames.len();
    let capture_len = n;
    let warmup_cycles = 2usize;
    let total_steps = warmup_cycles * n + capture_len;
    let capture_start = total_steps - capture_len;
    let dt = (1.0 / if fps > 0.0 { fps } else { 30.0 }).clamp(1.0 / 240.0, 1.0 / 10.0);
    let substeps = 3usize;
    let sub_dt = dt / substeps as f32;

    let mut states: Vec<State> = (0..infos.len())
        .map(|_| State {
            tip: [0.0; 3],
            vel: [0.0; 3],
            init: false,
        })
        .collect();
    let mut captured: Vec<HashMap<i32, ([f32; 3], [f32; 3])>> = Vec::with_capacity(capture_len);

    for step in 0..total_steps {
        let fi = step % n;
        let base = &base_frames[fi];
        let mut world_rot: Vec<Quat> = vec![q_identity(); bones.len()];
        let mut world_pos: Vec<Vec3> = vec![[0.0; 3]; bones.len()];
        let mut out_frame: Option<HashMap<i32, ([f32; 3], [f32; 3])>> = if step >= capture_start {
            Some(base.clone())
        } else {
            None
        };
        for &i in &order {
            let bone = &bones[i];
            let (local_pos, local_rot_deg) = if let Some(&(p, r)) = base.get(&(i as i32)) {
                (p, r)
            } else if let Some(&(p, r)) = mesh.and_then(|m| m.bind_local.get(&(i as i32))) {
                (p, r)
            } else {
                (
                    bone.pos,
                    [
                        bone.rotation[0] * 180.0 / std::f32::consts::PI,
                        bone.rotation[1] * 180.0 / std::f32::consts::PI,
                        bone.rotation[2] * 180.0 / std::f32::consts::PI,
                    ],
                )
            };
            let local_rot = q_from_euler_deg(local_rot_deg);
            let (parent_rot, parent_pos) = if bone.parent >= 0 && (bone.parent as usize) < bones.len()
            {
                (
                    world_rot[bone.parent as usize],
                    world_pos[bone.parent as usize],
                )
            } else {
                (q_identity(), [0.0; 3])
            };
            let base_world_rot = q_mul(parent_rot, local_rot);
            let base_world_pos = v_add(parent_pos, q_rot(parent_rot, local_pos));
            if let Some(ii) = info_by_bone[i] {
                let info = &infos[ii];
                let target_tip = v_add(base_world_pos, q_rot(base_world_rot, info.tip_local));
                let st = &mut states[ii];
                if !st.init {
                    st.tip = target_tip;
                    st.vel = [0.0; 3];
                    st.init = true;
                }
                for _ in 0..substeps {
                    let err = v_sub(target_tip, st.tip);
                    let mut acc = v_mul(
                        v_sub(v_mul(err, info.stiffness), v_mul(st.vel, info.damping)),
                        info.inv_mass,
                    );
                    acc[2] -= info.gravity;
                    // Clamp extreme accelerations to keep the offline
                    // spring stable on fast animations.
                    let al = v_len(acc);
                    if al > 5000.0 {
                        acc = v_mul(acc, 5000.0 / al);
                    }
                    st.vel = v_add(st.vel, v_mul(acc, sub_dt));
                    let vl = v_len(st.vel);
                    if vl > 400.0 {
                        st.vel = v_mul(st.vel, 400.0 / vl);
                    }
                    st.tip = v_add(st.tip, v_mul(st.vel, sub_dt));
                }
                let rest_vec = q_rot(base_world_rot, info.tip_local);
                let rest_len = v_len(rest_vec);
                let mut sim_world_rot = base_world_rot;
                if rest_len > 1e-4 {
                    let rest_dir = v_norm(rest_vec);
                    let raw = v_sub(st.tip, base_world_pos);
                    let dist = v_len(raw);
                    let mut cur_dir = if dist > 1e-5 {
                        v_mul(raw, 1.0 / dist)
                    } else {
                        rest_dir
                    };
                    let mut ang = v_dot(rest_dir, cur_dir).clamp(-1.0, 1.0).acos();
                    if ang > info.max_angle {
                        let axis = v_cross(rest_dir, cur_dir);
                        if v_len(axis) > 1e-5 {
                            cur_dir = q_rot(
                                q_from_axis_angle(axis, info.max_angle),
                                rest_dir,
                            );
                        } else {
                            cur_dir = rest_dir;
                        }
                        ang = info.max_angle;
                    }
                    let _ = ang;
                    // Keep the bone's rest length; express the spring
                    // deflection as a rotation around the bone origin.
                    st.tip = v_add(base_world_pos, v_mul(cur_dir, rest_len));
                    let delta = q_from_two_vectors(rest_dir, cur_dir);
                    sim_world_rot = q_norm(q_mul(delta, base_world_rot));
                }
                let local_rot_sim = q_norm(q_mul(q_conj(parent_rot), sim_world_rot));
                world_rot[i] = sim_world_rot;
                world_pos[i] = base_world_pos;
                if let Some(frame) = out_frame.as_mut() {
                    frame.insert(
                        i as i32,
                        (local_pos, q_to_euler_deg(local_rot_sim)),
                    );
                }
            } else {
                world_rot[i] = base_world_rot;
                world_pos[i] = base_world_pos;
            }
        }
        if let Some(f) = out_frame {
            captured.push(f);
        }
    }
    *frames = captured;
    infos.len()
}
