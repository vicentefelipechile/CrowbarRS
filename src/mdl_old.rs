//! Old Source-engine MDL v27-37 parser, ported from the decompiled
//! Crowbar++ `SourceMdlFile31/32/36/37` readers and their data classes.
//! Covers header layouts (incl. v27 extras and the v27-30 hitbox pair),
//! 196-byte (v32+) / 148-byte (v27-31) bones, models (140/108/120
//! bytes), meshes (68/116 bytes), vertexes stored in the MDL (64-byte
//! records for v31+; position-only records + separate normal/texcoord/
//! boneweight arrays for v27-30), sequences (v37 188-byte records,
//! v36 fixed-stride records with inline anim[16][16], v32 records with
//! direct animDescIndex, v31/27-30 records with version-specific
//! padding and blendOffset index lists), animation descs + old
//! (valid,total) encoded animation values, and v32+ flex/ik/pose/
//! attachment/hitbox records.

use crate::mdl::{
    AnimDesc, Attachment, BodyPart, Bone, Eyeball, FlexController, FlexOp, FlexRule, Hitbox,
    HitboxSet, IkChain, IkLink, LegacyAnim, LegacyBoneAnim, Mdl, MeshFlex, Mouth, PoseParam,
    SeqInfo, SubModel, VertAnim,
};
use crate::reader::Reader;
use anyhow::{bail, Result};

fn decode_old_values(r: &Reader<'_>, at: usize, frame_count: i32) -> Vec<i16> {
    let mut out = Vec::new();
    if at >= r.data.len() || frame_count <= 0 {
        return out;
    }
    let mut pos = at;
    let mut remaining = frame_count;
    while remaining > 0 && pos + 2 <= r.data.len() {
        let raw = r.i16_at(pos);
        pos += 2;
        let u = raw as u16;
        let valid = (u & 0xff) as i32;
        let total = ((u >> 8) & 0xff) as i32;
        if total == 0 {
            out.push(raw);
            break;
        }
        out.push(raw);
        remaining -= total;
        for _ in 0..valid {
            if pos + 2 > r.data.len() {
                break;
            }
            out.push(r.i16_at(pos));
            pos += 2;
        }
    }
    out
}

pub fn parse_v37(data: &[u8], mdl: &mut Mdl) -> Result<()> {
    parse_legacy(data, mdl)
}

pub fn parse_legacy(data: &[u8], mdl: &mut Mdl) -> Result<()> {
    let ver = mdl.version;
    if data.len() < 300 {
        bail!("old Source MDL too small ({} bytes)", data.len());
    }
    let r = Reader::new(data);
    mdl.checksum = r.i32_at(8);
    mdl.name = r.fixed_str_at(12, 64);
    mdl.file_size = r.i32_at(76);

    // ---- header (sequential; v27 has extra fields around the hull) ----
    let mut c = 80usize;
    let v3 = |at: usize| [r.f32_at(at), r.f32_at(at + 4), r.f32_at(at + 8)];
    mdl.eye_pos = v3(c);
    c += 12;
    if ver == 27 {
        c += 4;
    }
    mdl.illum_pos = v3(c);
    c += 12;
    if ver == 27 {
        c += 4;
    }
    mdl.hull_min = v3(c);
    c += 12;
    if ver == 27 {
        c += 4;
    }
    mdl.hull_max = v3(c);
    c += 12;
    mdl.view_min = v3(c);
    c += 12;
    mdl.view_max = v3(c);
    c += 12;
    if ver == 27 {
        c += 12;
    }
    mdl.flags = r.i32_at(c);
    c += 4;
    let pair = |c: &mut usize| -> (i32, usize) {
        let v = (r.i32_at(*c), r.u32_at(*c + 4) as usize);
        *c += 8;
        v
    };
    let single = |c: &mut usize| -> i32 {
        let v = r.i32_at(*c);
        *c += 4;
        v
    };
    let (bone_count, bone_off) = pair(&mut c);
    let _bonectrl = pair(&mut c);
    let (hitbox_count, hitbox_off);
    if (27..=30).contains(&ver) {
        let _old_hitbox = pair(&mut c);
        hitbox_count = 0;
        hitbox_off = 0;
    } else {
        let p = pair(&mut c);
        hitbox_count = p.0;
        hitbox_off = p.1;
    }
    let (anim_count_i, anim_off) = pair(&mut c);
    if ver == 37 {
        let _animgroup = pair(&mut c);
        let _bonedesc = pair(&mut c);
    }
    let (seq_count_i, seq_off) = pair(&mut c);
    let _seq_indexed = single(&mut c);
    let _seq_group = pair(&mut c);
    let (tex_count_i, tex_off) = pair(&mut c);
    let (texpath_count_i, texpath_off) = pair(&mut c);
    let skin_ref_v = single(&mut c);
    let skin_fam_v = single(&mut c);
    let skin_off_v = single(&mut c) as usize;
    mdl.skin_reference_count = skin_ref_v;
    let (bp_count_i, bp_off) = pair(&mut c);
    let (attach_count_i, attach_off) = pair(&mut c);
    let _transition = pair(&mut c);
    let (flexdesc_count_i, flexdesc_off) = pair(&mut c);
    let (flexctrl_count_i, flexctrl_off) = pair(&mut c);
    let (flexrule_count_i, flexrule_off) = pair(&mut c);
    let (ikchain_count_i, ikchain_off) = pair(&mut c);
    let (mouth_count_i, mouth_off) = pair(&mut c);
    let (pose_count_i, pose_off) = pair(&mut c);
    let surf_off = r.u32_at(c) as usize;
    c += 4;
    if ver >= 32 {
        let kv_off = r.u32_at(c) as usize;
        let kv_size = r.i32_at(c + 4);
        c += 8;
        c += 8; // ik autoplay locks count/offset
        mdl.mass = r.f32_at(c);
        mdl.contents = r.i32_at(c + 4);
        if kv_off != 0 && kv_size > 1 && kv_off + (kv_size as usize) <= data.len() + 1 {
            let end = (kv_off + kv_size as usize - 1).min(data.len());
            if end > kv_off {
                mdl.keyvalues_text = String::from_utf8_lossy(&data[kv_off..end]).into_owned();
            }
        }
    }

    mdl.bone_count = bone_count;
    mdl.hitbox_set_count = hitbox_count;
    mdl.local_animation_count = anim_count_i;
    if surf_off != 0 && surf_off < data.len() {
        mdl.surface_prop = r.cstr_at(surf_off);
    }

    // ---- bones: 196 bytes v32+, 148 bytes v27-31 ----
    let bone_stride = if ver >= 32 { 196 } else { 148 };
    for i in 0..bone_count.max(0).min(4096) as usize {
        let base = bone_off + i * bone_stride;
        if base + bone_stride > data.len() {
            break;
        }
        let name_off = r.i32_at(base);
        let name = if name_off != 0 {
            r.cstr_at((base as i32 + name_off) as usize)
        } else {
            format!("bone{}", i)
        };
        let mut pose_to_bone = [[0.0f32; 3]; 4];
        for col in 0..4 {
            for row in 0..3 {
                pose_to_bone[col][row] = r.f32_at(base + 80 + (row * 4 + col) * 4);
            }
        }
        let pos = [r.f32_at(base + 32), r.f32_at(base + 36), r.f32_at(base + 40)];
        let rotation = [
            r.f32_at(base + 44),
            r.f32_at(base + 48),
            r.f32_at(base + 52),
        ];
        let (quat, contents, proc_type, proc_offset) = if ver >= 32 {
            (
                [
                    r.f32_at(base + 164),
                    r.f32_at(base + 168),
                    r.f32_at(base + 172),
                    r.f32_at(base + 176),
                ],
                r.i32_at(base + 180),
                r.i32_at(base + 148),
                r.i32_at(base + 152),
            )
        } else {
            ([0.0, 0.0, 0.0, 1.0], 0, r.i32_at(base + 132), r.i32_at(base + 136))
        };
        mdl.bones.push(Bone {
            name,
            parent: r.i32_at(base + 4),
            pos,
            quat,
            rotation,
            pos_scale: [
                r.f32_at(base + 56),
                r.f32_at(base + 60),
                r.f32_at(base + 64),
            ],
            rot_scale: [
                r.f32_at(base + 68),
                r.f32_at(base + 72),
                r.f32_at(base + 76),
            ],
            pose_to_bone,
            contents,
            proc_type,
            proc_offset,
            jiggle: None,
            quat_interp: None,
            aim_at: None,
        });
    }
    crate::mdl::parse_procedural_bones(data, bone_off, bone_stride, &mut mdl.bones);

    // ---- textures / texture paths ----
    for i in 0..tex_count_i.max(0).min(8192) as usize {
        let base = tex_off + i * 64;
        if base + 64 > data.len() {
            break;
        }
        let name_off = r.i32_at(base);
        let name = if name_off != 0 {
            r.cstr_at((base as i32 + name_off) as usize)
        } else {
            String::new()
        };
        mdl.textures.push(name);
    }
    for i in 0..texpath_count_i.max(0).min(8192) as usize {
        let at = texpath_off + i * 4;
        if at + 4 > data.len() {
            break;
        }
        let off = r.i32_at(at);
        if off != 0 {
            let s = r.cstr_at((at as i32 + off) as usize);
            if !s.is_empty() {
                mdl.texture_paths.push(s);
            }
        }
    }

    // Skin families (i16 grid at skinOffset).
    if skin_ref_v > 0
        && skin_fam_v > 0
        && skin_ref_v < 1024
        && skin_fam_v < 1024
        && skin_off_v != 0
    {
        for i in 0..skin_fam_v as usize {
            let mut fam = Vec::with_capacity(skin_ref_v as usize);
            for j in 0..skin_ref_v as usize {
                let at = skin_off_v + (i * skin_ref_v as usize + j) * 2;
                if at + 2 > data.len() {
                    break;
                }
                fam.push(r.i16_at(at) as i32);
            }
            mdl.skin_families.push(fam);
        }
    }

    // ---- bodyparts / models / meshes / vertexes ----
    let model_stride = if ver >= 32 {
        140
    } else if ver == 31 {
        108
    } else {
        120
    };
    let mesh_stride = if ver == 27 { 116 } else { 68 };
    for i in 0..bp_count_i.max(0).min(1024) as usize {
        let base = bp_off + i * 16;
        if base + 16 > data.len() {
            break;
        }
        let name_off = r.i32_at(base);
        let mcount = r.i32_at(base + 4);
        let moff = r.i32_at(base + 12);
        let bname = if name_off != 0 {
            r.cstr_at((base as i32 + name_off) as usize)
        } else {
            format!("bodygroup{}", i)
        };
        let mut models = Vec::new();
        if moff != 0 && mcount > 0 && mcount < 256 {
            let mbase = (base as i32 + moff) as usize;
            for j in 0..mcount as usize {
                let mb = mbase + j * model_stride;
                if mb + model_stride > data.len() {
                    break;
                }
                let mname = r.fixed_str_at(mb, 64);
                let mesh_count = r.i32_at(mb + 72);
                let mesh_off = r.i32_at(mb + 76);
                let vertex_count = r.i32_at(mb + 80);
                let vertex_off = r.i32_at(mb + 84);
                let (tangent_off, eye_count, eye_off, normal_off_m, tex_off_m, bw_off_m) =
                    if ver >= 32 {
                        (
                            r.i32_at(mb + 88),
                            r.i32_at(mb + 100),
                            r.i32_at(mb + 104),
                            0,
                            0,
                            0,
                        )
                    } else if ver == 31 {
                        (
                            r.i32_at(mb + 88),
                            r.i32_at(mb + 100),
                            r.i32_at(mb + 104),
                            0,
                            0,
                            0,
                        )
                    } else {
                        (
                            r.i32_at(mb + 92),
                            r.i32_at(mb + 112),
                            r.i32_at(mb + 116),
                            r.i32_at(mb + 88),
                            r.i32_at(mb + 96),
                            r.i32_at(mb + 100),
                        )
                    };
                let _ = tangent_off;
                let mut mats = Vec::new();
                let mut vstarts = Vec::new();
                let mut sub_flexes: Vec<MeshFlex> = Vec::new();
                if mesh_off != 0 && mesh_count > 0 && mesh_count < 4096 {
                    for k in 0..mesh_count as usize {
                        let mesh_base = (mb as i32 + mesh_off) as usize + k * mesh_stride;
                        if mesh_base + 48 > data.len() {
                            break;
                        }
                        mats.push(r.i32_at(mesh_base));
                        let vstart = r.i32_at(mesh_base + 12);
                        vstarts.push(vstart);
                        if ver >= 32 {
                            let flex_count = r.i32_at(mesh_base + 16);
                            let flex_off = r.i32_at(mesh_base + 20);
                            if flex_count > 0 && flex_count < 4096 && flex_off != 0 {
                                let fbase0 = (mesh_base as i32 + flex_off) as usize;
                                for fi in 0..flex_count as usize {
                                    let fb = fbase0 + fi * 28;
                                    if fb + 28 > data.len() {
                                        break;
                                    }
                                    let vcount = r.i32_at(fb + 20);
                                    let voff = r.i32_at(fb + 24);
                                    let mut vanims = Vec::new();
                                    if vcount > 0 && vcount < 100000 && voff != 0 {
                                        let vbase = (fb as i32 + voff) as usize;
                                        for vi in 0..vcount as usize {
                                            let vb = vbase + vi * 28;
                                            if vb + 28 > data.len() {
                                                break;
                                            }
                                            vanims.push(VertAnim {
                                                index: r.i32_at(vb) as u16,
                                                delta: [
                                                    r.f32_at(vb + 4),
                                                    r.f32_at(vb + 8),
                                                    r.f32_at(vb + 12),
                                                ],
                                                ndelta: [
                                                    r.f32_at(vb + 16),
                                                    r.f32_at(vb + 20),
                                                    r.f32_at(vb + 24),
                                                ],
                                            });
                                        }
                                    }
                                    sub_flexes.push(MeshFlex {
                                        mesh_start: vstart,
                                        flex_desc: r.i32_at(fb),
                                        targets: [
                                            r.f32_at(fb + 4),
                                            r.f32_at(fb + 8),
                                            r.f32_at(fb + 12),
                                            r.f32_at(fb + 16),
                                        ],
                                        partner: -1,
                                        vert_anims: vanims,
                                    });
                                }
                            }
                        }
                    }
                }
                let mut eyeballs = Vec::new();
                if ver >= 32 && eye_count > 0 && eye_count < 64 && eye_off != 0 {
                    let ebase = (mb as i32 + eye_off) as usize;
                    for e in 0..eye_count as usize {
                        let eb = ebase + e * 172;
                        if eb + 172 > data.len() {
                            break;
                        }
                        eyeballs.push(Eyeball {
                            bone: r.i32_at(eb + 4),
                            org: [
                                r.f32_at(eb + 8),
                                r.f32_at(eb + 12),
                                r.f32_at(eb + 16),
                            ],
                            z_offset: r.f32_at(eb + 20),
                            radius: r.f32_at(eb + 24),
                            texture: r.i32_at(eb + 52),
                            iris_scale: r.f32_at(eb + 60),
                            upper_flex_desc: [
                                r.i32_at(eb + 68),
                                r.i32_at(eb + 72),
                                r.i32_at(eb + 76),
                            ],
                            upper_target: [
                                r.f32_at(eb + 92),
                                r.f32_at(eb + 96),
                                r.f32_at(eb + 100),
                            ],
                            lower_target: [
                                r.f32_at(eb + 104),
                                r.f32_at(eb + 108),
                                r.f32_at(eb + 112),
                            ],
                            upper_lid_flex: r.i32_at(eb + 116),
                            lower_lid_flex: r.i32_at(eb + 120),
                        });
                    }
                }
                if vertex_off != 0 && vertex_count > 0 && vertex_count < 1_000_000 {
                    let vbase = (mb as i32 + vertex_off) as usize;
                    if ver >= 31 {
                        for v in 0..vertex_count as usize {
                            let vb = vbase + v * 64;
                            if vb + 64 > data.len() {
                                break;
                            }
                            mdl.legacy_vertices.push(crate::vvd::Vertex {
                                weights: [
                                    r.f32_at(vb),
                                    r.f32_at(vb + 4),
                                    r.f32_at(vb + 8),
                                ],
                                bones: [
                                    r.i16_at(vb + 16) as u8,
                                    r.i16_at(vb + 18) as u8,
                                    r.i16_at(vb + 20) as u8,
                                ],
                                bone_count: r.i16_at(vb + 24).clamp(0, 3) as u8,
                                pos: [
                                    r.f32_at(vb + 32),
                                    r.f32_at(vb + 36),
                                    r.f32_at(vb + 40),
                                ],
                                normal: [
                                    r.f32_at(vb + 44),
                                    r.f32_at(vb + 48),
                                    r.f32_at(vb + 52),
                                ],
                                uv: [r.f32_at(vb + 56), r.f32_at(vb + 60)],
                            });
                        }
                    } else {
                        // v27-30: position-only records; normals, uv and
                        // bone weights live in separate arrays.
                        let vstride = if ver == 27 { 16 } else { 12 };
                        let nstride = if ver == 27 { 16 } else { 12 };
                        let nbase = (mb as i32 + normal_off_m) as usize;
                        let tbase = (mb as i32 + tex_off_m) as usize;
                        let wbase = (mb as i32 + bw_off_m) as usize;
                        for v in 0..vertex_count as usize {
                            let vb = vbase + v * vstride;
                            if vb + vstride > data.len() {
                                break;
                            }
                            let pos = [r.f32_at(vb), r.f32_at(vb + 4), r.f32_at(vb + 8)];
                            let nb = nbase + v * nstride;
                            let normal = if normal_off_m != 0 && nb + 12 <= data.len() {
                                [r.f32_at(nb), r.f32_at(nb + 4), r.f32_at(nb + 8)]
                            } else {
                                [0.0; 3]
                            };
                            let tb = tbase + v * 8;
                            let uv = if tex_off_m != 0 && tb + 8 <= data.len() {
                                [r.f32_at(tb), r.f32_at(tb + 4)]
                            } else {
                                [0.0; 2]
                            };
                            let wb = wbase + v * 40;
                            let (weights, bones, bone_count) =
                                if bw_off_m != 0 && wb + 40 <= data.len() {
                                    (
                                        [
                                            r.f32_at(wb + 16),
                                            r.f32_at(wb + 20),
                                            r.f32_at(wb + 24),
                                        ],
                                        [
                                            r.i32_at(wb) as u8,
                                            r.i32_at(wb + 4) as u8,
                                            r.i32_at(wb + 8) as u8,
                                        ],
                                        r.i16_at(wb + 32).clamp(0, 3) as u8,
                                    )
                                } else {
                                    ([1.0, 0.0, 0.0], [0, 0, 0], 1)
                                };
                            mdl.legacy_vertices.push(crate::vvd::Vertex {
                                weights,
                                bones,
                                bone_count,
                                pos,
                                normal,
                                uv,
                            });
                        }
                    }
                }
                models.push(SubModel {
                    name: mname,
                    mesh_materials: mats,
                    mesh_vertex_starts: vstarts,
                    vertex_count,
                    eyeballs,
                    flexes: sub_flexes,
                });
            }
        }
        mdl.body_parts.push(BodyPart {
            name: bname,
            models,
        });
    }

    // ---- sequences (per-version record layout) ----
    for i in 0..seq_count_i.max(0).min(8192) as usize {
        let mut base = seq_off;
        if ver == 37 {
            base += i * 188;
        } else if ver >= 32 {
            // v32/v36: records are fixed-stride; find start by walking
            // the previous record's padding. For the first record base
            // is seq_off; we compute sequentially below instead.
            base = seq_off;
        }
        let _ = base;
        break;
    }
    // Sequential sequence walk (++ seeks each record with forward-only
    // padding, so a single walk reproduces the exact record starts).
    {
        let mut cur = seq_off;
        for i in 0..seq_count_i.max(0).min(8192) as usize {
            if cur + 40 > data.len() {
                break;
            }
            let base = cur;
            let name_off = r.i32_at(base);
            let aoff = r.i32_at(base + 4);
            let name = if name_off != 0 {
                r.cstr_at((base as i32 + name_off) as usize)
            } else {
                String::new()
            };
            let mut name = name;
            if name.is_empty() {
                name = if ver >= 32 && seq_count_i == 1 {
                    "idle".to_string()
                } else {
                    format!("sequence{}", i)
                };
            }
            let activity_name = if aoff != 0 {
                r.cstr_at((base as i32 + aoff) as usize)
            } else {
                String::new()
            };
            let flags = r.i32_at(base + 8);
            let activity = r.i32_at(base + 12);
            let mut anim_indexes: Vec<i16> = Vec::new();
            let mut anim_index_abs = 0usize;
            let mut direct_anim_index: i32 = -1;
            let mut kv = String::new();
            let mut next = base + 188;
            if ver == 37 {
                let gs0 = r.i32_at(base + 64);
                let gs1 = r.i32_at(base + 68);
                let blend_count = gs0.max(0) * gs1.max(0);
                let blend_off = r.i32_at(base + 56);
                if blend_count > 0 && blend_count <= 64 && blend_off != 0 {
                    let at = (base as i32 + blend_off) as usize;
                    if at + (blend_count as usize) * 2 <= data.len() {
                        anim_index_abs = at;
                        for k in 0..blend_count as usize {
                            anim_indexes.push(r.i16_at(at + k * 2));
                        }
                    }
                }
                let kv_off = r.i32_at(base + 168);
                let kv_size = r.i32_at(base + 172);
                if kv_off != 0 && kv_size > 0 && kv_size < 65536 {
                    let at = (base as i32 + kv_off) as usize;
                    if at < data.len() {
                        kv = r.cstr_at(at);
                    }
                }
                next = base + 188;
            } else if ver == 32 {
                let mut q = base + 28; // after 7 ints
                q += 24; // bbMin/bbMax
                let _frame_count = r.i32_at(q);
                let anim_desc_index = r.i32_at(q + 4);
                q += 8;
                let _unknown = r.i32_at(q);
                q += 4;
                let _seq_group = r.i32_at(q);
                q += 4;
                let gs0 = r.i32_at(q);
                let gs1 = r.i32_at(q + 4);
                q += 8;
                // paramIndex[2], paramStart[2], paramEnd[2]
                q += 8 + 8 + 8;
                q += 4; // paramParent
                q += 4 + 4; // fade in/out
                q += 12; // entry, exit, nodeFlags
                q += 12; // entryPhase, exitPhase, lastFrame
                q += 4 + 4; // nextSeq, pose
                q += 4; // ikRuleCount
                q += 16; // autoLayerCount, Offset, weightOffset, poseKeyOffset
                q += 4 + 4; // ikLockCount, Offset
                let kv_off = r.i32_at(q);
                let kv_size = r.i32_at(q + 4);
                q += 8;
                q += 8; // unused[2]
                let _ = (gs0, gs1);
                if anim_desc_index >= 0 {
                    direct_anim_index = anim_desc_index;
                    anim_indexes.push(anim_desc_index as i16);
                }
                if kv_off != 0 && kv_size > 0 && kv_size < 65536 {
                    let at = (base as i32 + kv_off) as usize;
                    if at < data.len() {
                        kv = r.cstr_at(at);
                    }
                }
                next = q + 4096;
            } else if ver == 36 {
                let mut q = base + 28;
                q += 24; // bbMin/bbMax
                let blend_count = r.i32_at(q);
                q += 4;
                let anim_base = q;
                // inline anim[16][16] i16
                q += 512;
                let _movement_index = r.i32_at(q);
                q += 4;
                let gs0 = r.i32_at(q);
                let gs1 = r.i32_at(q + 4);
                q += 8;
                q += 8 + 8 + 8; // paramIndex/start/end
                q += 4; // paramParent
                q += 4; // sequenceGroup
                q += 8; // fade in/out
                q += 12;
                q += 12;
                q += 8; // nextSeq, pose
                q += 4; // ikRuleCount
                q += 16; // autoLayer*, weightOffset, poseKeyOffset
                q += 8; // ikLock count/off
                let kv_off = r.i32_at(q);
                let kv_size = r.i32_at(q + 4);
                q += 8;
                q += 12; // unused[3]
                let _ = (gs0, gs1);
                if blend_count > 0 {
                    // Sequence blend grid; first entry indexes the animdesc.
                    let first = r.i16_at(anim_base);
                    anim_index_abs = anim_base;
                    anim_indexes.push(first);
                    if first >= 0 {
                        direct_anim_index = first as i32;
                    }
                }
                if kv_off != 0 && kv_size > 0 && kv_size < 65536 {
                    let at = (base as i32 + kv_off) as usize;
                    if at < data.len() {
                        kv = r.cstr_at(at);
                    }
                }
                next = q + 3584;
            } else {
                // v27-31
                let mut q = base + 28;
                if ver == 27 {
                    q += 4;
                }
                let bb_min = q;
                let _ = bb_min;
                q += 12;
                if ver == 27 {
                    q += 4;
                }
                q += 12;
                if ver == 27 {
                    q += 4;
                }
                let _frame_count = r.i32_at(q);
                let blend_count = r.i32_at(q + 4);
                let blend_off = r.i32_at(q + 8);
                q += 12;
                let _seq_group = r.i32_at(q);
                q += 4;
                let gs0 = r.i32_at(q);
                let gs1 = r.i32_at(q + 4);
                q += 8;
                q += 8 + 8 + 8;
                q += 4;
                q += 8; // fade in/out
                q += 12;
                q += 12;
                q += 8; // next, pose
                q += 4; // ikRuleCount
                q += 16; // autoLayerCount/Offset/weight/poseKey
                q += 8; // ikLockCount/Offset
                let kv_off = r.i32_at(q);
                let kv_size = r.i32_at(q + 4);
                q += 8;
                q += 12; // unused[3]
                let _ = blend_count;
                let n = gs0.max(0) * gs1.max(0);
                if n > 0 && n <= 64 && blend_off != 0 {
                    let at = (base as i32 + blend_off) as usize;
                    if at + (n as usize) * 2 <= data.len() {
                        anim_index_abs = at;
                        for k in 0..n as usize {
                            anim_indexes.push(r.i16_at(at + k * 2));
                        }
                    }
                }
                if kv_off != 0 && kv_size > 0 && kv_size < 65536 {
                    let at = (base as i32 + kv_off) as usize;
                    if at < data.len() {
                        kv = r.cstr_at(at);
                    }
                }
                let pad = match ver {
                    27 => 4052,
                    28 => 4044,
                    29 | 30 => 4056,
                    _ => 4060,
                };
                next = q + pad;
            }
            mdl.sequences.push(name.clone());
            mdl.seq_details.push(SeqInfo {
                name,
                activity_name,
                activity,
                anim_index_offset: anim_index_abs,
                record_offset: base,
                keyvalues: kv,
                flags,
                anim_indexes,
                direct_anim_index,
            });
            if next <= base {
                break;
            }
            cur = next;
        }
    }

    // ---- animation descs + old animation records ----
    if ver >= 32 {
        for i in 0..anim_count_i.max(0).min(8192) as usize {
            let base = anim_off + i * 92;
            if base + 92 > data.len() {
                break;
            }
            let name_off = r.i32_at(base);
            let mut name = if name_off != 0 {
                r.cstr_at((base as i32 + name_off) as usize)
            } else {
                String::new()
            };
            if let Some(stripped) = name.strip_prefix('@') {
                name = stripped.to_string();
            }
            if name.is_empty() {
                name = if anim_count_i == 1 && ver < 37 {
                    "a_idle".to_string()
                } else {
                    format!("animation{}", i)
                };
            }
            let fps = r.f32_at(base + 4);
            let flags = r.i32_at(base + 8);
            let frame_count = r.i32_at(base + 12);
            let anim_offset = r.i32_at(base + 48);
            let mut legacy_bones: Vec<LegacyBoneAnim> = Vec::new();
            if anim_offset > 0 {
                let mut pos = (base as i32 + anim_offset) as usize;
                for _b in 0..mdl.bones.len() {
                    if pos + 4 > data.len() {
                        break;
                    }
                    let rec = pos;
                    let bflags = r.i32_at(rec);
                    let mut ba = LegacyBoneAnim {
                        flags: bflags,
                        ..Default::default()
                    };
                    let mut cur = rec + 4;
                    if bflags & 1 != 0 {
                        for cc in 0..3 {
                            ba.offsets[cc] = r.i32_at(cur + cc * 4);
                        }
                        ba.position = [
                            r.f32_at(cur + 12),
                            r.f32_at(cur + 16),
                            r.f32_at(cur + 20),
                        ];
                        cur += 24;
                    }
                    if bflags & 2 != 0 {
                        for cc in 0..3 {
                            ba.offsets[3 + cc] = r.i32_at(cur + cc * 4);
                        }
                        ba.rotation_quat = [
                            r.f32_at(cur + 16),
                            r.f32_at(cur + 20),
                            r.f32_at(cur + 24),
                            r.f32_at(cur + 28),
                        ];
                        cur += 32;
                    }
                    for cc in 0..6 {
                        if ba.offsets[cc] > 0 {
                            let at = (rec as i32 + ba.offsets[cc]) as usize;
                            ba.values[cc] = decode_old_values(&r, at, frame_count);
                        }
                    }
                    legacy_bones.push(ba);
                    pos = cur;
                }
            }
            mdl.animations.push(AnimDesc {
                name,
                fps,
                flags,
                frame_count,
                anim_block: 0,
                anim_offset,
                section_offset: 0,
                section_frame_count: 0,
                record_offset: base,
                ik_rules: Vec::new(),
                legacy: Some(LegacyAnim { bones: legacy_bones }),
            });
        }
    } else {
        // v27-31 animation descs: 60 bytes for v31, 52 for v28-30, 76
        // for v27; records are 28 bytes per bone (unknown f32 +
        // offsets[6]) with the same (valid,total) value encoding.
        let desc_stride = match ver {
            27 => 76,
            31 => 60,
            _ => 52,
        };
        let anim_off_field = if ver == 27 { 60 } else { 48 };
        for i in 0..anim_count_i.max(0).min(8192) as usize {
            let base = anim_off + i * desc_stride;
            if base + desc_stride > data.len() {
                break;
            }
            let name_off = r.i32_at(base);
            let mut name = if name_off != 0 {
                r.cstr_at((base as i32 + name_off) as usize)
            } else {
                String::new()
            };
            if let Some(stripped) = name.strip_prefix('@') {
                name = stripped.to_string();
            }
            if name.is_empty() {
                name = if anim_count_i == 1 {
                    "a_idle".to_string()
                } else {
                    format!("animation{}", i)
                };
            }
            let fps = r.f32_at(base + 4);
            let flags = r.i32_at(base + 8);
            let frame_count = r.i32_at(base + 12);
            let anim_offset = r.i32_at(base + anim_off_field);
            let mut legacy_bones: Vec<LegacyBoneAnim> = Vec::new();
            if anim_offset > 0 {
                let mut pos = (base as i32 + anim_offset) as usize;
                for _b in 0..mdl.bones.len() {
                    if pos + 28 > data.len() {
                        break;
                    }
                    let rec = pos;
                    let mut ba = LegacyBoneAnim {
                        flags: 3,
                        ..Default::default()
                    };
                    for cc in 0..6 {
                        ba.offsets[cc] = r.i32_at(rec + 4 + cc * 4);
                        if ba.offsets[cc] > 0 {
                            let at = (rec as i32 + ba.offsets[cc]) as usize;
                            ba.values[cc] = decode_old_values(&r, at, frame_count);
                        }
                    }
                    legacy_bones.push(ba);
                    pos = rec + 28;
                }
            }
            mdl.animations.push(AnimDesc {
                name,
                fps,
                flags,
                frame_count,
                anim_block: 0,
                anim_offset,
                section_offset: 0,
                section_frame_count: 0,
                record_offset: base,
                ik_rules: Vec::new(),
                legacy: Some(LegacyAnim { bones: legacy_bones }),
            });
        }
    }

    {
        let len = data.len();
        let mut add = |start: usize, size: usize, desc: &str| {
            if size > 0 && start < len {
                mdl.debug_sections
                    .push((start, (start + size).min(len), desc.to_string()));
            }
        };
        add(0, 156usize.min(len), "MDL header");
        add(bone_off, bone_count.max(0) as usize * bone_stride, "bones");
        add(tex_off, tex_count_i.max(0) as usize * 64, "textures");
        add(bp_off, bp_count_i.max(0) as usize * 16, "bodyparts");
        add(seq_off, seq_count_i.max(0) as usize * 188, "sequences");
        add(
            anim_off,
            anim_count_i.max(0) as usize * if ver >= 32 { 92 } else { 60 },
            "animation descs",
        );
    }
    if ver < 32 {
        return Ok(());
    }

    // ---- flex descs / controllers / rules ----
    for i in 0..flexdesc_count_i.max(0).min(8192) as usize {
        let at = flexdesc_off + i * 4;
        if at + 4 > data.len() {
            break;
        }
        let off = r.i32_at(at);
        mdl.flex_descs.push(if off != 0 {
            r.cstr_at((at as i32 + off) as usize)
        } else {
            String::new()
        });
    }
    for i in 0..flexctrl_count_i.max(0).min(8192) as usize {
        let at = flexctrl_off + i * 20;
        if at + 20 > data.len() {
            break;
        }
        let toff = r.i32_at(at);
        let noff = r.i32_at(at + 4);
        mdl.flex_controllers.push(FlexController {
            type_name: if toff != 0 {
                r.cstr_at((at as i32 + toff) as usize)
            } else {
                String::new()
            },
            name: if noff != 0 {
                r.cstr_at((at as i32 + noff) as usize)
            } else {
                String::new()
            },
            min: r.f32_at(at + 12),
            max: r.f32_at(at + 16),
        });
    }
    for i in 0..flexrule_count_i.max(0).min(8192) as usize {
        let at = flexrule_off + i * 12;
        if at + 12 > data.len() {
            break;
        }
        let flex_index = r.i32_at(at);
        let op_count = r.i32_at(at + 4);
        let op_off = r.i32_at(at + 8);
        let mut ops = Vec::new();
        if op_count > 0 && op_count < 4096 && op_off != 0 {
            let mut opos = (at as i32 + op_off) as usize;
            for _ in 0..op_count as usize {
                if opos + 4 > data.len() {
                    break;
                }
                let op = r.i32_at(opos);
                opos += 4;
                if op == 1 {
                    let value = r.f32_at(opos);
                    opos += 4;
                    ops.push(FlexOp {
                        op,
                        index: 0,
                        value,
                    });
                } else {
                    let index = r.i32_at(opos);
                    opos += 4;
                    ops.push(FlexOp {
                        op,
                        index,
                        value: 0.0,
                    });
                }
            }
        }
        mdl.flex_rules.push(FlexRule { flex_index, ops });
    }

    // ---- ik chains ----
    for i in 0..ikchain_count_i.max(0).min(256) as usize {
        let at = ikchain_off + i * 16;
        if at + 16 > data.len() {
            break;
        }
        let noff = r.i32_at(at);
        let link_count = r.i32_at(at + 4);
        let link_off = r.i32_at(at + 8);
        let name = if noff != 0 {
            r.cstr_at((at as i32 + noff) as usize)
        } else {
            String::new()
        };
        let mut links = Vec::new();
        if link_count > 0 && link_count < 64 && link_off != 0 {
            let lbase = (at as i32 + link_off) as usize;
            for l in 0..link_count as usize {
                let lb = lbase + l * 28;
                if lb + 28 > data.len() {
                    break;
                }
                links.push(IkLink {
                    bone: r.i32_at(lb),
                    bend: [r.f32_at(lb + 16), r.f32_at(lb + 20), r.f32_at(lb + 24)],
                });
            }
        }
        mdl.ik_chains.push(IkChain { name, links });
    }

    // ---- attachments ----
    for i in 0..attach_count_i.max(0).min(1024) as usize {
        let at = attach_off + i * 96;
        if at + 96 > data.len() {
            break;
        }
        let noff = r.i32_at(at);
        let name = if noff != 0 {
            r.cstr_at((at as i32 + noff) as usize)
        } else {
            String::new()
        };
        let mut matrix = [0.0f32; 12];
        for (k, slot) in matrix.iter_mut().enumerate() {
            *slot = r.f32_at(at + 12 + k * 4);
        }
        mdl.attachments.push(Attachment {
            name,
            bone: r.i32_at(at + 8),
            matrix,
        });
    }

    // ---- pose params ----
    for i in 0..pose_count_i.max(0).min(1024) as usize {
        let at = pose_off + i * 20;
        if at + 20 > data.len() {
            break;
        }
        let noff = r.i32_at(at);
        mdl.pose_params.push(PoseParam {
            name: if noff != 0 {
                r.cstr_at((at as i32 + noff) as usize)
            } else {
                String::new()
            },
            flags: r.i32_at(at + 4),
            start: r.f32_at(at + 8),
            end: r.f32_at(at + 12),
            looping: r.f32_at(at + 16),
        });
    }

    // ---- mouths ----
    for i in 0..mouth_count_i.max(0).min(256) as usize {
        let at = mouth_off + i * 20;
        if at + 20 > data.len() {
            break;
        }
        mdl.mouths.push(Mouth {
            bone: r.i32_at(at),
            forward: [r.f32_at(at + 4), r.f32_at(at + 8), r.f32_at(at + 12)],
            flex_desc: r.i32_at(at + 16),
        });
    }

    // ---- hitbox sets ----
    for i in 0..hitbox_count.max(0).min(64) as usize {
        let at = hitbox_off + i * 12;
        if at + 12 > data.len() {
            break;
        }
        let noff = r.i32_at(at);
        let hb_count = r.i32_at(at + 4);
        let hb_off = r.i32_at(at + 8);
        let mut hitboxes = Vec::new();
        if hb_count > 0 && hb_count < 1024 && hb_off != 0 {
            let hbase = (at as i32 + hb_off) as usize;
            for h in 0..hb_count as usize {
                let hb = hbase + h * 68;
                if hb + 68 > data.len() {
                    break;
                }
                let name_off = r.i32_at(hb + 32);
                hitboxes.push(Hitbox {
                    bone: r.i32_at(hb),
                    group: r.i32_at(hb + 4),
                    min: [r.f32_at(hb + 8), r.f32_at(hb + 12), r.f32_at(hb + 16)],
                    max: [r.f32_at(hb + 20), r.f32_at(hb + 24), r.f32_at(hb + 28)],
                    pitch_yaw_roll: [0.0; 3],
                    unknown: 0.0,
                    name: if name_off != 0 {
                        r.cstr_at(name_off as usize)
                    } else {
                        String::new()
                    },
                });
            }
        }
        mdl.hitbox_sets.push(HitboxSet {
            name: if noff != 0 {
                r.cstr_at((at as i32 + noff) as usize)
            } else {
                String::new()
            },
            hitboxes,
        });
    }

    {
        let len = data.len();
        let mut add = |start: usize, size: usize, desc: &str| {
            if size > 0 && start < len {
                mdl.debug_sections
                    .push((start, (start + size).min(len), desc.to_string()));
            }
        };
        add(flexdesc_off, flexdesc_count_i.max(0) as usize * 4, "flex descs");
        add(
            flexctrl_off,
            flexctrl_count_i.max(0) as usize * 20,
            "flex controllers",
        );
        add(
            flexrule_off,
            flexrule_count_i.max(0) as usize * 12,
            "flex rules",
        );
        add(ikchain_off, ikchain_count_i.max(0) as usize * 16, "ik chains");
        add(attach_off, attach_count_i.max(0) as usize * 96, "attachments");
        add(pose_off, pose_count_i.max(0) as usize * 20, "pose params");
        add(mouth_off, mouth_count_i.max(0) as usize * 20, "mouths");
        add(hitbox_off, hitbox_count.max(0) as usize * 12, "hitbox sets");
    }
    Ok(())
}
