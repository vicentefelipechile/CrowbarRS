use crate::decompile::DecompileResult;
use crate::mdl::{Bone, GoldModel, GoldTexture, GoldTri, Mdl};
use crate::reader::Reader;
use anyhow::{bail, Result};
use std::fmt::Write as _;
use std::path::Path;

fn fixed_name(data: &[u8], at: usize, len: usize) -> String {
    if at >= data.len() {
        return String::new();
    }
    let end = (at + len).min(data.len());
    let raw = &data[at..end];
    let stop = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..stop]).trim().to_string()
}

/// GoldSrc (MDL version 10) parser, following SourceMdlFile10 in the
/// decompiled Crowbar++: absolute offsets everywhere, vertices and
/// normals stored in the MDL itself, triangle strips/fans.
pub fn parse_goldsrc(data: &[u8]) -> Result<Mdl> {
    let mut r = Reader::new(data);
    let mut mdl = Mdl::default();
    mdl.id = String::from_utf8_lossy(r.bytes(4)?).into_owned();
    mdl.version = r.i32()?;
    if mdl.version != 10 {
        bail!("expected GoldSrc version 10, got {}", mdl.version);
    }
    mdl.name = r.fixed_str_at(r.pos, 64);
    r.seek(r.pos + 64);
    mdl.file_size = r.i32()?;
    for _ in 0..15 {
        r.f32()?;
    }
    mdl.flags = r.i32()?;
    fn pair(r: &mut Reader<'_>) -> Result<(i32, usize)> {
        let c = r.i32()?;
        let o = r.u32()? as usize;
        Ok((c, o))
    }
    let (bone_count, bone_off) = pair(&mut r)?;
    mdl.bone_count = bone_count;
    let _ = pair(&mut r)?; // bone controllers
    let (hitbox_count, hitbox_off) = pair(&mut r)?;
    let (seq_count, seq_off) = pair(&mut r)?;
    let _ = pair(&mut r)?; // sequence groups
    let (tex_count, tex_off) = pair(&mut r)?;
    let _tex_data_off = r.u32()? as usize;
    let _skin_refs = r.i32()?;
    let _skin_families = r.i32()?;
    let _skin_off = r.u32()? as usize;
    let (bp_count, bp_off) = pair(&mut r)?;
    let (attach_count, attach_off) = pair(&mut r)?;
    let _ = r.i32()?; // sound table
    let _ = r.i32()?; // sound offset
    let _ = r.i32()?; // sound groups
    let _ = r.i32()?; // sound group offset
    let _ = r.i32()?; // transition count
    let _ = r.i32()?; // transition offset

    // Bones: 112-byte records.
    if bone_count > 0 && bone_count < 4096 {
        for i in 0..bone_count as usize {
            let b = bone_off + i * 112;
            if b + 112 > data.len() {
                break;
            }
            let name = fixed_name(data, b, 32);
            let parent = r.i32_at(b + 32);
            let pos = [r.f32_at(b + 64), r.f32_at(b + 68), r.f32_at(b + 72)];
            let rot = [r.f32_at(b + 76), r.f32_at(b + 80), r.f32_at(b + 84)];
            mdl.bones.push(Bone {
                name: if name.is_empty() {
                    format!("bone{}", i)
                } else {
                    name
                },
                parent,
                pos,
                quat: [0.0, 0.0, 0.0, 1.0],
                rotation: rot,
                pos_scale: [
                    r.f32_at(b + 88),
                    r.f32_at(b + 92),
                    r.f32_at(b + 96),
                ],
                rot_scale: [
                    r.f32_at(b + 100),
                    r.f32_at(b + 104),
                    r.f32_at(b + 108),
                ],
                pose_to_bone: [[0.0; 3]; 4],
                contents: 0,
                proc_type: 0,
                proc_offset: 0,
                jiggle: None,
                quat_interp: None,
                aim_at: None,
            });
        }
    }

    // Sequences: 176-byte records.
    if seq_count > 0 && seq_count < 8192 {
        for i in 0..seq_count as usize {
            let b = seq_off + i * 176;
            if b + 176 > data.len() {
                break;
            }
            let nm = fixed_name(data, b, 32);
            let name = if nm.is_empty() {
                format!("sequence{}", i)
            } else {
                nm
            };
            mdl.sequences.push(name.clone());
            mdl.seq_details.push(crate::mdl::SeqInfo {
                name: name.clone(),
                activity_name: String::new(),
                activity: r.i32_at(b + 40),
                anim_index_offset: 0,
                record_offset: b,
                keyvalues: String::new(),
                flags: r.i32_at(b + 36),
                anim_indexes: Vec::new(),
                direct_anim_index: -1,
            });
            mdl.animations.push(crate::mdl::AnimDesc {
                name,
                fps: r.f32_at(b + 32),
                flags: r.i32_at(b + 36),
                frame_count: r.i32_at(b + 56),
                anim_block: 0,
                anim_offset: 0,
                section_offset: 0,
                section_frame_count: 0,
                record_offset: b,
                ik_rules: Vec::new(),
                legacy: None,
            });
        }
    }

    // Animation values per sequence/blend/bone (ReadAnimations in the
    // ++): 6 u16 channel offsets per bone relative to the record,
    // values encoded as (valid,total) i16 runs.
    if seq_count > 0 && bone_count > 0 && bone_count < 4096 {
        for si in 0..seq_count as usize {
            let srec = seq_off + si * 176;
            let mut blends: Vec<Vec<crate::mdl::GoldAnimBone>> = Vec::new();
            if srec + 176 <= data.len() {
                let blend_count = r.i32_at(srec + 120).max(0) as usize;
                let anim_off = r.u32_at(srec + 124) as usize;
                let group = r.i32_at(srec + 156);
                let frame_count = r.i32_at(srec + 56).max(0) as usize;
                if group == 0 && anim_off != 0 && blend_count > 0 && blend_count < 16 {
                    let mut cur = anim_off;
                    for _blend in 0..blend_count {
                        let mut bones_anim = Vec::new();
                        for _bone in 0..bone_count as usize {
                            let rec = cur;
                            if rec + 12 > data.len() {
                                bones_anim.push(crate::mdl::GoldAnimBone::default());
                                cur = rec + 12;
                                continue;
                            }
                            let mut offsets = [0u16; 6];
                            for c in 0..6 {
                                offsets[c] = r.u32_at(rec + c * 2) as u16;
                            }
                            let mut values: [Vec<i16>; 6] = Default::default();
                            for c in 0..6 {
                                if offsets[c] > 0 {
                                    let start = rec + offsets[c] as usize;
                                    let mut rr = Reader::new(data);
                                    rr.seek(start);
                                    let mut remaining = frame_count as i32;
                                    let mut flat: Vec<i16> = Vec::new();
                                    while remaining > 0 {
                                        let raw = match rr.i16() {
                                            Ok(v) => v,
                                            Err(_) => break,
                                        };
                                        let u = raw as u16;
                                        let valid = (u & 0xff) as i32;
                                        let total = ((u >> 8) & 0xff) as i32;
                                        if total == 0 {
                                            flat.push(raw);
                                            break;
                                        }
                                        flat.push(raw);
                                        remaining -= total;
                                        for _ in 0..valid {
                                            match rr.i16() {
                                                Ok(v) => flat.push(v),
                                                Err(_) => break,
                                            }
                                        }
                                    }
                                    values[c] = flat;
                                }
                            }
                            bones_anim.push(crate::mdl::GoldAnimBone { offsets, values });
                            cur = rec + 12;
                        }
                        blends.push(bones_anim);
                    }
                }
            }
            mdl.goldsrc_anims.push(blends);
        }
    }

    // Attachments: 88-byte records.
    if attach_count > 0 && attach_count < 1024 {
        for i in 0..attach_count as usize {
            let b = attach_off + i * 88;
            if b + 88 > data.len() {
                break;
            }
            let name = fixed_name(data, b, 32);
            let point = [r.f32_at(b + 40), r.f32_at(b + 44), r.f32_at(b + 48)];
            let mut matrix = [0.0f32; 12];
            for v in 0..3 {
                for c in 0..3 {
                    matrix[v * 4 + c] = r.f32_at(b + 52 + (v * 3 + c) * 4);
                }
            }
            matrix[3] = point[0];
            matrix[7] = point[1];
            matrix[11] = point[2];
            mdl.attachments.push(crate::mdl::Attachment {
                name,
                bone: r.i32_at(b + 36),
                matrix,
            });
        }
    }

    // Hitboxes: 32-byte records, one unnamed set.
    if hitbox_count > 0 && hitbox_count < 8192 {
        let mut hbs = Vec::new();
        for i in 0..hitbox_count as usize {
            let b = hitbox_off + i * 32;
            if b + 32 > data.len() {
                break;
            }
            hbs.push(crate::mdl::Hitbox {
                bone: r.i32_at(b),
                group: r.i32_at(b + 4),
                min: [r.f32_at(b + 8), r.f32_at(b + 12), r.f32_at(b + 16)],
                max: [r.f32_at(b + 20), r.f32_at(b + 24), r.f32_at(b + 28)],
                pitch_yaw_roll: [0.0; 3],
                unknown: 0.0,
                name: String::new(),
            });
        }
        mdl.hitbox_set_count = 1;
        mdl.hitbox_sets.push(crate::mdl::HitboxSet {
            name: String::new(),
            hitboxes: hbs,
        });
    }

    // Textures: 80-byte records + indexed data (w*h + 768 palette).
    if tex_count > 0 && tex_count < 8192 {
        for i in 0..tex_count as usize {
            let b = tex_off + i * 80;
            if b + 80 > data.len() {
                break;
            }
            let name = fixed_name(data, b, 64);
            let flags = r.i32_at(b + 64);
            let width = r.u32_at(b + 68);
            let height = r.u32_at(b + 72);
            let doff = r.u32_at(b + 76) as usize;
            let need = (width as usize) * (height as usize) + 768;
            let tex_data = if doff < data.len() {
                data[doff..(doff + need).min(data.len())].to_vec()
            } else {
                Vec::new()
            };
            mdl.textures.push(name.clone());
            mdl.goldsrc_textures.push(GoldTexture {
                name,
                flags,
                width,
                height,
                data: tex_data,
            });
        }
    }

    // Body parts / models / meshes / strips.
    if bp_count > 0 && bp_count < 1024 {
        for bi in 0..bp_count as usize {
            let bp = bp_off + bi * 76;
            if bp + 76 > data.len() {
                break;
            }
            let bname = fixed_name(data, bp, 64);
            let mcount = r.i32_at(bp + 64);
            let moff = r.u32_at(bp + 72) as usize;
            let mut models_meta = Vec::new();
            let mut gold_models = Vec::new();
            for mi in 0..mcount.max(0) as usize {
                let mb = moff + mi * 112;
                if mb + 112 > data.len() {
                    break;
                }
                let mname = fixed_name(data, mb, 64);
                let mesh_count = r.i32_at(mb + 72);
                let mesh_off = r.u32_at(mb + 76) as usize;
                let vcount = r.i32_at(mb + 80).max(0) as usize;
                let vb_off = r.u32_at(mb + 84) as usize;
                let vert_off = r.u32_at(mb + 88) as usize;
                let ncount = r.i32_at(mb + 92).max(0) as usize;
                let nb_off = r.u32_at(mb + 96) as usize;
                let norm_off = r.u32_at(mb + 100) as usize;
                let mut verts: Vec<[f32; 3]> = Vec::new();
                for vi in 0..vcount {
                    let at = vert_off + vi * 12;
                    if at + 12 <= data.len() {
                        verts.push([
                            r.f32_at(at),
                            r.f32_at(at + 4),
                            r.f32_at(at + 8),
                        ]);
                    }
                }
                let mut norms: Vec<[f32; 3]> = Vec::new();
                for ni in 0..ncount {
                    let at = norm_off + ni * 12;
                    if at + 12 <= data.len() {
                        norms.push([
                            r.f32_at(at),
                            r.f32_at(at + 4),
                            r.f32_at(at + 8),
                        ]);
                    }
                }
                let vbones: Vec<u8> = (0..vcount)
                    .map(|vi| {
                        data.get(vb_off + vi).copied().unwrap_or(0)
                    })
                    .collect();
                let _ = nb_off;
                let mut tris: Vec<GoldTri> = Vec::new();
                let mut mats = Vec::new();
                let mut vstarts = Vec::new();
                for mei in 0..mesh_count.max(0) as usize {
                    let mesh_base = mesh_off + mei * 20;
                    if mesh_base + 20 > data.len() {
                        break;
                    }
                    let face_count = r.i32_at(mesh_base);
                    let face_off = r.u32_at(mesh_base + 4) as usize;
                    let skinref = r.i32_at(mesh_base + 8);
                    mats.push(skinref);
                    vstarts.push(0);
                    let tex = mdl.goldsrc_textures.get(skinref as usize);
                    let (tw, th) = tex
                        .map(|t| (t.width.max(1) as f32, t.height.max(1) as f32))
                        .unwrap_or((1.0, 1.0));
                    let mat_name = tex
                        .map(|t| t.name.clone())
                        .unwrap_or_else(|| "default".to_string());
                    let _ = face_count;
                    let mut fr = Reader::new(data);
                    fr.seek(face_off);
                    loop {
                        let cnt = match fr.i16() {
                            Ok(v) => v,
                            Err(_) => break,
                        };
                        if cnt == 0 {
                            break;
                        }
                        let is_strip = cnt > 0;
                        let n = cnt.unsigned_abs() as usize;
                        let mut infos: Vec<(u16, u16, i16, i16)> = Vec::new();
                        for _ in 0..n {
                            let vi = fr.u16().unwrap_or(0);
                            let ni = fr.u16().unwrap_or(0);
                            let s = fr.i16().unwrap_or(0);
                            let t = fr.i16().unwrap_or(0);
                            infos.push((vi, ni, s, t));
                        }
                        let mk = |info: &(u16, u16, i16, i16)| -> ([f32; 3], [f32; 3], [f32; 2], u8) {
                            (
                                verts.get(info.0 as usize).copied().unwrap_or([0.0; 3]),
                                norms.get(info.1 as usize).copied().unwrap_or([0.0, 0.0, 1.0]),
                                [
                                    info.2 as f32 / (tw - 1.0).max(1.0),
                                    info.3 as f32 / (th - 1.0).max(1.0),
                                ],
                                vbones.get(info.0 as usize).copied().unwrap_or(0),
                            )
                        };
                        let push_tri = |a_info: &(u16, u16, i16, i16),
                                        b_info: &(u16, u16, i16, i16),
                                        c_info: &(u16, u16, i16, i16),
                                        tris: &mut Vec<GoldTri>| {
                            let (pa, na, ua, ba) = mk(a_info);
                            let (pb, nb, ub, bb) = mk(b_info);
                            let (pc, nc, uc, bc) = mk(c_info);
                            tris.push(GoldTri {
                                material: mat_name.clone(),
                                pos: [pa, pb, pc],
                                nor: [na, nb, nc],
                                uv: [ua, ub, uc],
                                bones: [ba, bb, bc],
                            });
                        };
                        if is_strip {
                            for k in 0..n.saturating_sub(2) {
                                if k % 2 == 0 {
                                    push_tri(&infos[k], &infos[k + 2], &infos[k + 1], &mut tris);
                                } else {
                                    push_tri(&infos[k], &infos[k + 1], &infos[k + 2], &mut tris);
                                }
                            }
                        } else {
                            for l in 1..n.saturating_sub(1) {
                                push_tri(&infos[0], &infos[l + 1], &infos[l], &mut tris);
                            }
                        }
                    }
                }
                models_meta.push(crate::mdl::SubModel {
                    name: mname,
                    mesh_materials: mats,
                    mesh_vertex_starts: vstarts,
                    vertex_count: vcount as i32,
                    eyeballs: Vec::new(),
                    flexes: Vec::new(),
                });
                gold_models.push(GoldModel { tris });
            }
            mdl.body_parts.push(crate::mdl::BodyPart {
                name: if bname.is_empty() {
                    format!("bodygroup{}", bi)
                } else {
                    bname
                },
                models: models_meta,
            });
            mdl.goldsrc_models.push(gold_models);
        }
    }

    Ok(mdl)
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

fn xform_point(p: [f32; 3], m: &Cols) -> [f32; 3] {
    crate::phy::vector_transform(p, m)
}
fn xform_vec(v: [f32; 3], m: &Cols) -> [f32; 3] {
    [
        v[0] * m[0][0] + v[1] * m[1][0] + v[2] * m[2][0],
        v[0] * m[0][1] + v[1] * m[1][1] + v[2] * m[2][1],
        v[0] * m[0][2] + v[1] * m[1][2] + v[2] * m[2][2],
    ]
}

fn bone_world_matrices(mdl: &Mdl) -> Vec<Cols> {
    let mut out: Vec<Cols> = Vec::new();
    for (i, b) in mdl.bones.iter().enumerate() {
        let local = angle_matrix(b.rotation[0], b.rotation[1], b.rotation[2]);
        let world: Cols = if b.parent >= 0 && (b.parent as usize) < out.len() {
            let parent = out[b.parent as usize];
            let mut cols = [[0.0f32; 3]; 4];
            for c in 0..3 {
                cols[c] = xform_vec(local[c], &parent);
            }
            cols[3] = xform_point(b.pos, &parent);
            cols
        } else {
            let mut cols = local;
            cols[3] = b.pos;
            cols
        };
        let _ = i;
        out.push(world);
    }
    out
}

fn write_bmp(tex: &GoldTexture) -> Vec<u8> {
    let w = tex.width as usize;
    let h = tex.height as usize;
    let npix = w * h;
    let pixels = &tex.data[..npix.min(tex.data.len())];
    let palette = &tex.data[npix.min(tex.data.len())..];
    let row_size = (w + 3) & !3;
    let img_size = row_size * h;
    let mut out = Vec::new();
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + 1024 + img_size) as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 4]);
    out.extend_from_slice(&1078u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(img_size as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    for i in 0..256 {
        let r = palette.get(i * 3).copied().unwrap_or(0);
        let g = palette.get(i * 3 + 1).copied().unwrap_or(0);
        let b = palette.get(i * 3 + 2).copied().unwrap_or(0);
        out.extend_from_slice(&[b, g, r, 0]);
    }
    for row in (0..h).rev() {
        let start = row * w;
        let mut line = vec![0u8; row_size];
        for x in 0..w {
            line[x] = pixels.get(start + x).copied().unwrap_or(0);
        }
        out.extend_from_slice(&line);
    }
    out
}

/// GoldSrc decompile: per-model SMDs, bind-pose animation SMDs,
/// exported BMP textures and a QC.
pub fn decompile(mdl_path: &Path, out_dir: &Path, mdl: &Mdl) -> Result<DecompileResult> {
    let settings = crate::settings::load_settings();
    decompile_with_settings(mdl_path, out_dir, mdl, &settings)
}

pub fn decompile_with_settings(
    mdl_path: &Path,
    out_dir: &Path,
    mdl: &Mdl,
    settings: &crate::settings::Settings,
) -> Result<DecompileResult> {
    std::fs::create_dir_all(out_dir)?;
    let stem = mdl_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "model".to_string());
    if settings.out_texture_bmp {
        for tex in &mdl.goldsrc_textures {
            let name = tex.name.replace(['/', '\\'], "_");
            if !name.is_empty() {
                std::fs::write(out_dir.join(format!("{}.bmp", name)), write_bmp(tex))?;
            }
        }
    }
    let worlds = bone_world_matrices(mdl);
    let deg = 180.0 / std::f32::consts::PI;
    let mut tri_total = 0usize;
    let mut files_by_bp: Vec<Vec<String>> = Vec::new();
    for (bi, bp) in mdl.body_parts.iter().enumerate() {
        let mut files = Vec::new();
        for (mi, _model) in bp.models.iter().enumerate() {
            let gold = mdl
                .goldsrc_models
                .get(bi)
                .and_then(|v| v.get(mi))
                .cloned()
                .unwrap_or_default();
            tri_total += gold.tris.len();
            let fname = if mdl.body_parts.len() == 1 && bp.models.len() == 1 {
                format!("{}_reference.smd", stem)
            } else {
                format!("{}_{}_{}.smd", stem, bp.name.replace(' ', "_"), mi)
            };
            let mut s = String::from("version 1\nnodes\n");
            if mdl.bones.is_empty() {
                s.push_str("0 \"root\" -1\n");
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
                    let _ = writeln!(
                        s,
                        "{}  {:.6} {:.6} {:.6}  {:.6} {:.6} {:.6}",
                        i,
                        b.pos[0],
                        b.pos[1],
                        b.pos[2],
                        b.rotation[0] * deg,
                        b.rotation[1] * deg,
                        b.rotation[2] * deg
                    );
                }
            }
            s.push_str("end\ntriangles\n");
            for tri in &gold.tris {
                s.push_str(&format!("{}\n", tri.material));
                for c in 0..3 {
                    let bone_idx = tri.bones[c] as usize;
                    let world = worlds.get(bone_idx);
                    let (pos, nor) = match world {
                        Some(w) => {
                            let p = crate::phy::vector_itransform(tri.pos[c], w);
                            let n0 = xform_vec(tri.nor[c], w);
                            // rotate normal by inverse rotation (transpose)
                            let n = [
                                n0[0] * w[0][0] + n0[1] * w[0][1] + n0[2] * w[0][2],
                                n0[0] * w[1][0] + n0[1] * w[1][1] + n0[2] * w[1][2],
                                n0[0] * w[2][0] + n0[1] * w[2][1] + n0[2] * w[2][2],
                            ];
                            // the two steps above compose to R^T * n via
                            // world basis; normalise below
                            let _ = n0;
                            (p, n)
                        }
                        None => (tri.pos[c], tri.nor[c]),
                    };
                    let len = (nor[0] * nor[0] + nor[1] * nor[1] + nor[2] * nor[2]).sqrt();
                    let nor = if len > f32::EPSILON {
                        [nor[0] / len, nor[1] / len, nor[2] / len]
                    } else {
                        nor
                    };
                    let _ = writeln!(
                        s,
                        "{} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} {:.6} 1 {} 1.000000",
                        tri.bones[c],
                        pos[0],
                        pos[1],
                        pos[2],
                        nor[0],
                        nor[1],
                        nor[2],
                        tri.uv[c][0],
                        1.0 - tri.uv[c][1],
                        tri.bones[c]
                    );
                }
            }
            s.push_str("end\n");
            if settings.out_reference_smd {
                std::fs::write(out_dir.join(&fname), s)?;
            }
            files.push(fname);
        }
        files_by_bp.push(files);
    }

    // Animation SMDs per sequence/blend with decoded GoldSrc values
    // (CalcBonePosition/CalcBoneRotation in the ++): channel result =
    // bone base + extracted value * bone scale; absent channel = base.
    let anims_dir_name = format!("{}_anims", stem);
    let mut anim_files: Vec<Vec<String>> = Vec::new();
    if !mdl.animations.is_empty() {
        std::fs::create_dir_all(out_dir.join(&anims_dir_name))?;
        for (ai, a) in mdl.animations.iter().enumerate() {
            let blends = mdl.goldsrc_anims.get(ai);
            let blend_count = blends.map(|b| b.len()).filter(|n| *n > 0).unwrap_or(1);
            let mut seq_files = Vec::new();
            for blend in 0..blend_count {
                let safe: String = a
                    .name
                    .chars()
                    .map(|c| {
                        if ['/', '\\', ':', '*', '?', '"'].contains(&c) {
                            '_'
                        } else {
                            c
                        }
                    })
                    .collect();
                let base = if safe.is_empty() {
                    format!("anim{}", ai)
                } else if blend_count > 1 {
                    format!("{}_blend{:02}", safe, blend + 1)
                } else {
                    safe
                };
                let fname = format!("{}.smd", base);
                let mut s = String::from("version 1\nnodes\n");
                if mdl.bones.is_empty() {
                    s.push_str("0 \"root\" -1\n");
                } else {
                    for (i, b) in mdl.bones.iter().enumerate() {
                        let parent = if b.parent < 0 { -1 } else { b.parent };
                        let _ = writeln!(s, "{} \"{}\" {}", i, b.name.replace('"', "'"), parent);
                    }
                }
                s.push_str("end\nskeleton\n");
                let frames = a.frame_count.max(1) as usize;
                for f in 0..frames {
                    let _ = writeln!(s, "time {}", f);
                    if mdl.bones.is_empty() {
                        s.push_str("0  0.000000 0.000000 0.000000  0.000000 0.000000 0.000000\n");
                    } else {
                        for (i, b) in mdl.bones.iter().enumerate() {
                            let ga = blends
                                .and_then(|bl| bl.get(blend))
                                .and_then(|bones| bones.get(i));
                            let mut pos = b.pos;
                            let mut rot = b.rotation;
                            if let Some(ga) = ga {
                                for c in 0..3 {
                                    if ga.offsets[c] > 0 {
                                        pos[c] = crate::anim::extract(
                                            &ga.values[c],
                                            f,
                                            b.pos_scale[c],
                                        ) + b.pos[c];
                                    }
                                    if ga.offsets[c + 3] > 0 {
                                        rot[c] = crate::anim::extract(
                                            &ga.values[c + 3],
                                            f,
                                            b.rot_scale[c],
                                        ) + b.rotation[c];
                                    }
                                }
                            }
                            let _ = writeln!(
                                s,
                                "{}  {:.6} {:.6} {:.6}  {:.6} {:.6} {:.6}",
                                i,
                                pos[0],
                                pos[1],
                                pos[2],
                                rot[0] * deg,
                                rot[1] * deg,
                                rot[2] * deg
                            );
                        }
                    }
                }
                s.push_str("end\n");
                if settings.out_bone_anim_smd {
                    std::fs::write(out_dir.join(&anims_dir_name).join(&fname), s)?;
                }
                seq_files.push(format!("{}/{}", anims_dir_name, fname));
            }
            anim_files.push(seq_files);
        }
    }

    let model_name = if mdl.name.is_empty() || mdl.name.ends_with(".mdl") {
        if mdl.name.is_empty() {
            format!("{}.mdl", stem)
        } else {
            mdl.name.clone()
        }
    } else {
        format!("{}.mdl", mdl.name)
    };
    let mut qc = String::from("// Created by CrowbarRS (GoldSrc)\n\n");
    qc.push_str(&format!("$modelname \"{}\"\n\n", model_name.replace('/', "\\")));
    for (bi, bp) in mdl.body_parts.iter().enumerate() {
        qc.push_str(&format!("$bodygroup \"{}\"\n{{\n", bp.name.replace('"', "'")));
        if let Some(files) = files_by_bp.get(bi) {
            for f in files {
                qc.push_str(&format!("\tstudio \"{}\"\n", f));
            }
        }
        qc.push_str("}\n\n");
    }
    for (si, seq) in mdl.seq_details.iter().enumerate() {
        if let Some(files) = anim_files.get(si) {
            qc.push_str(&format!(
                "$sequence \"{}\"\n{{\n",
                seq.name.replace('"', "'")
            ));
            for f in files {
                let no_ext = f.rsplit_once('.').map(|(a, _)| a).unwrap_or(f);
                qc.push_str(&format!("\t\"{}\"\n", no_ext));
            }
            if seq.activity > 0 {
                qc.push_str(&format!("\tactivity {} 1\n", seq.activity));
            }
            qc.push_str("}\n\n");
        }
    }
    for (ai, a) in mdl.attachments.iter().enumerate() {
        let bname = mdl
            .bones
            .get(a.bone as usize)
            .map(|b| b.name.clone())
            .unwrap_or_default();
        qc.push_str(&format!(
            "$attachment {} \"{}\" {} {} {}\n",
            ai,
            bname.replace('"', "'"),
            a.matrix[3],
            a.matrix[7],
            a.matrix[11]
        ));
    }
    if let Some(set) = mdl.hitbox_sets.first() {
        for hb in &set.hitboxes {
            let bname = mdl
                .bones
                .get(hb.bone as usize)
                .map(|b| b.name.clone())
                .unwrap_or_default();
            qc.push_str(&format!(
                "$hbox {} \"{}\" {} {} {} {} {} {}\n",
                hb.group,
                bname.replace('"', "'"),
                hb.min[0], hb.min[1], hb.min[2], hb.max[0], hb.max[1], hb.max[2]
            ));
        }
    }
    let qc_path = out_dir.join(format!("{}.qc", stem));
    if settings.out_qc {
        std::fs::write(&qc_path, qc)?;
    }
    if settings.out_log {
        let _ = std::fs::write(
            out_dir.join(format!("{}_DEC_LOG.txt", stem)),
            format!(
                "CrowbarRS decompile log\nmodel: {}\nversion: {}\nbones: {}\nanimations: {}\n",
                mdl_path.display(),
                mdl.version,
                mdl.bones.len(),
                mdl.animations.len()
            ),
        );
    }
    let smd_path = files_by_bp
        .first()
        .and_then(|v| v.first())
        .map(|f| out_dir.join(f))
        .unwrap_or_else(|| out_dir.join(format!("{}_reference.smd", stem)));
    let default_smd_paths = vec![smd_path.clone()];
    let bodygroup_smd_paths = vec![vec![smd_path.clone()]];
    let lod_smd_paths = vec![vec![vec![smd_path.clone()]]];
    Ok(DecompileResult {
        qc_path,
        smd_path,
        default_smd_paths,
        bodygroup_smd_paths,
        lod_smd_paths,
        triangle_count: tri_total,
        vertex_count: mdl
            .goldsrc_models
            .iter()
            .flatten()
            .map(|m| m.tris.len() * 3)
            .sum(),
        physics_faces: 0,
    })
}
