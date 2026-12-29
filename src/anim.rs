use crate::mdl::{AnimDesc, Mdl};
use crate::reader::Reader;
use anyhow::Result;
use std::fmt::Write as _;

#[derive(Debug, Clone, Default)]
pub struct BoneAnim {
    pub bone_index: usize,
    pub flags: u8,
    pub raw_pos: Option<[f32; 3]>,
    pub raw_quat: Option<[f32; 4]>,
    pub rot_offsets: [i16; 3],
    pub pos_offsets: [i16; 3],
    pub rot_values: [Vec<i16>; 3],
    pub pos_values: [Vec<i16>; 3],
}

pub(crate) fn half_to_f32(h: u16) -> f32 {
    crate::source_math::float16_to_f32(h)
}

fn quat48(x_in: u16, y_in: u16, zw_in: u16) -> [f32; 4] {
    let q = crate::source_math::quat48bits(x_in, y_in, zw_in);
    [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32]
}

fn quat64(b: &[u8]) -> [f32; 4] {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[..8]);
    let q = crate::source_math::quat64bits(&a);
    [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32]
}

fn decode_values(r: &mut Reader<'_>, at: usize, frame_count: usize) -> Vec<i16> {
    let mut out = Vec::new();
    if at >= r.data.len() {
        return out;
    }
    r.seek(at);
    let mut remaining = frame_count as i32;
    while remaining > 0 {
        let raw = match r.i16() {
            Ok(v) => v,
            Err(_) => break,
        };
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
            match r.i16() {
                Ok(v) => out.push(v),
                Err(_) => break,
            }
        }
    }
    out
}

/// Replicates ExtractAnimValue from the decompiled Crowbar++
/// (SourceSmdFile49): walk (valid,total) runs in the flat value list.
pub fn extract(flat: &[i16], frame: usize, scale: f32) -> f32 {
    let mut num = frame as i32;
    let mut idx = 0usize;
    while idx < flat.len() {
        let u = flat[idx] as u16;
        let valid = (u & 0xff) as i32;
        let total = ((u >> 8) & 0xff) as i32;
        if total == 0 {
            return 0.0;
        }
        if total <= num {
            num -= total;
            idx += (valid + 1) as usize;
            if idx >= flat.len() {
                return 0.0;
            }
            continue;
        }
        let pick = if valid <= num {
            idx + valid as usize
        } else {
            idx + num as usize + 1
        };
        return flat.get(pick).copied().unwrap_or(0) as f32 * scale;
    }
    0.0
}

/// Decode the per-bone animation records of one section, following
/// ReadMdlAnimation in the decompiled Crowbar++ (SourceMdlFile49).
pub fn decode_bone_anims(
    data: &[u8],
    start: usize,
    frame_count: i32,
    bone_count: usize,
) -> Vec<BoneAnim> {
    let mut r = Reader::new(data);
    let mut out = Vec::new();
    r.seek(start);
    loop {
        let rec_start = r.pos;
        let bone_index = match r.u8() {
            Ok(v) => v,
            Err(_) => break,
        };
        if bone_index == 0xff {
            let _ = r.u8();
            let _ = r.i16();
            break;
        }
        if bone_index as usize >= bone_count.max(1) {
            break;
        }
        let mut ba = BoneAnim {
            bone_index: bone_index as usize,
            ..Default::default()
        };
        ba.flags = r.u8().unwrap_or(0);
        let next_off = r.i16().unwrap_or(0);
        if ba.flags & 0x20 != 0 {
            if let Ok(bytes) = r.bytes(8) {
                ba.raw_quat = Some(quat64(bytes));
            }
        }
        if ba.flags & 0x02 != 0 {
            let x = r.u16().unwrap_or(0);
            let y = r.u16().unwrap_or(0);
            let zw = r.u16().unwrap_or(0);
            ba.raw_quat = Some(quat48(x, y, zw));
        }
        if ba.flags & 0x01 != 0 {
            let x = half_to_f32(r.u16().unwrap_or(0));
            let y = half_to_f32(r.u16().unwrap_or(0));
            let z = half_to_f32(r.u16().unwrap_or(0));
            ba.raw_pos = Some([x, y, z]);
        }
        let rot_marker = r.pos;
        if ba.flags & 0x08 != 0 {
            for slot in ba.rot_offsets.iter_mut() {
                *slot = r.i16().unwrap_or(0);
            }
        }
        let pos_marker = r.pos;
        if ba.flags & 0x04 != 0 {
            for slot in ba.pos_offsets.iter_mut() {
                *slot = r.i16().unwrap_or(0);
            }
        }
        if ba.flags & 0x08 != 0 {
            for c in 0..3 {
                if ba.rot_offsets[c] > 0 {
                    ba.rot_values[c] = decode_values(
                        &mut r,
                        rot_marker + ba.rot_offsets[c] as usize,
                        frame_count.max(0) as usize,
                    );
                }
            }
        }
        if ba.flags & 0x04 != 0 {
            for c in 0..3 {
                if ba.pos_offsets[c] > 0 {
                    ba.pos_values[c] = decode_values(
                        &mut r,
                        pos_marker + ba.pos_offsets[c] as usize,
                        frame_count.max(0) as usize,
                    );
                }
            }
        }
        if std::env::var_os("CROWBARRS_DEBUG_ANIM").is_some() {
            eprintln!(
                "anim bone {} flags=0x{:02x} rot_off={:?} pos_off={:?} rot0={:?} pos0={:?}",
                ba.bone_index, ba.flags, ba.rot_offsets, ba.pos_offsets,
                ba.rot_values[0], ba.pos_values[0]
            );
        }
        out.push(ba);
        if next_off == 0 {
            break;
        }
        let next = (rec_start as i32 + next_off as i32) as usize;
        // Match SourceMdlFile49.ReadMdlAnimation: a next offset pointing
        // exactly at the current position is still followed (only a
        // strictly backwards pointer aborts the chain).
        if next < r.pos || next >= data.len() {
            break;
        }
        r.seek(next);
    }
    out
}

#[derive(Clone, Default)]
struct BoneConst {
    raw_pos: Option<[f32; 3]>,
    raw_rot: Option<[f32; 4]>,
    pos2: Option<[f32; 3]>,
    rot2: Option<[f32; 4]>,
}

#[derive(Clone, Default)]
struct BoneFrameData {
    anim_pos: Option<[f32; 3]>,
    anim_rot: Option<[f32; 4]>,
    full_pos: Option<[f32; 3]>,
    anim_rot2: Option<[f32; 4]>,
}

#[derive(Clone, Default)]
struct FrameByBone {
    flags: Vec<u8>,
    constants: Vec<BoneConst>,
    frames: Vec<Vec<BoneFrameData>>,
}

/// Decode one frame-by-bone section (ReadAnimationFrameByBone in the
/// decompiled Crowbar++): 24-byte header, per-bone flag bytes,
/// conditional constant records, then per-frame bone records.
fn decode_framebybone(
    data: &[u8],
    start: usize,
    frame_count: usize,
    bone_count: usize,
) -> FrameByBone {
    let mut fb = FrameByBone::default();
    let mut r = Reader::new(data);
    r.seek(start);
    let constants_off = r.i32().unwrap_or(0);
    let frame_off = r.i32().unwrap_or(0);
    let frame_len = r.i32().unwrap_or(0);
    r.seek(r.pos + 12); // unused[3]
    for _ in 0..bone_count {
        fb.flags.push(r.u8().unwrap_or(0));
    }
    if constants_off != 0 {
        r.seek(start + constants_off as usize);
        for bi in 0..bone_count {
            let flags = fb.flags.get(bi).copied().unwrap_or(0);
            let mut c = BoneConst::default();
            if flags & 0x40 != 0 {
                let x = r.u16().unwrap_or(0);
                let y = r.u16().unwrap_or(0);
                let zw = r.u16().unwrap_or(0);
                c.rot2 = Some(quat48(x, y, zw));
            }
            if flags & 0x20 != 0 {
                c.pos2 = Some([r.f32().unwrap_or(0.0), r.f32().unwrap_or(0.0), r.f32().unwrap_or(0.0)]);
            }
            if flags & 0x02 != 0 {
                let x = r.u16().unwrap_or(0);
                let y = r.u16().unwrap_or(0);
                let zw = r.u16().unwrap_or(0);
                c.raw_rot = Some(quat48(x, y, zw));
            }
            if flags & 0x01 != 0 {
                c.raw_pos = Some([
                    half_to_f32(r.u16().unwrap_or(0)),
                    half_to_f32(r.u16().unwrap_or(0)),
                    half_to_f32(r.u16().unwrap_or(0)),
                ]);
            }
            fb.constants.push(c);
        }
    }
    if std::env::var_os("CROWBARRS_DEBUG_ANIM").is_some() {
        eprintln!(
            "framebybone start={} constoff={} frameoff={} framelen={} flags={:?}",
            start, constants_off, frame_off, frame_len, fb.flags
        );
    }
    if frame_len > 0 && frame_off != 0 {
        r.seek(start + frame_off as usize);
        for _f in 0..frame_count {
            let mut frame = Vec::new();
            for bi in 0..bone_count {
                let flags = fb.flags.get(bi).copied().unwrap_or(0);
                let mut fd = BoneFrameData::default();
                if flags & 0x80 != 0 {
                    let x = r.u16().unwrap_or(0);
                    let y = r.u16().unwrap_or(0);
                    let zw = r.u16().unwrap_or(0);
                    fd.anim_rot2 = Some(quat48(x, y, zw));
                }
                if flags & 0x08 != 0 {
                    let x = r.u16().unwrap_or(0);
                    let y = r.u16().unwrap_or(0);
                    let zw = r.u16().unwrap_or(0);
                    fd.anim_rot = Some(quat48(x, y, zw));
                }
                if flags & 0x04 != 0 {
                    fd.anim_pos = Some([
                        half_to_f32(r.u16().unwrap_or(0)),
                        half_to_f32(r.u16().unwrap_or(0)),
                        half_to_f32(r.u16().unwrap_or(0)),
                    ]);
                }
                if flags & 0x10 != 0 {
                    fd.full_pos = Some([
                        r.f32().unwrap_or(0.0),
                        r.f32().unwrap_or(0.0),
                        r.f32().unwrap_or(0.0),
                    ]);
                }
                frame.push(fd);
            }
            fb.frames.push(frame);
        }
    }
    fb
}

struct Section {
    start_frame: usize,
    frames: usize,
    bone_anims: Vec<BoneAnim>,
    framebybone: Option<FrameByBone>,
}

fn build_sections_with_ani(
    data: &[u8],
    ani: Option<&[u8]>,
    mdl: &Mdl,
    desc: &AnimDesc,
) -> Vec<Section> {
    let bone_count = mdl.bones.len();
    let use_framebybone = desc.flags & 0x40 != 0 || mdl.version >= 52;
    let total = desc.frame_count.max(0) as usize;
    let decode = |src: &[u8], start: usize, frames: usize| -> Section {
        Section {
            start_frame: 0,
            frames,
            bone_anims: if use_framebybone {
                Vec::new()
            } else {
                decode_bone_anims(src, start, frames as i32, bone_count)
            },
            framebybone: if use_framebybone {
                Some(decode_framebybone(src, start, frames, bone_count))
            } else {
                None
            },
        }
    };
    // External .ani animations (or animations with sections that may mix
    // MDL and ANI blocks, as SourceAniFile49/52).
    let has_ani = desc.anim_block > 0
        || (desc.section_offset != 0
            && desc.section_frame_count > 0
            && (0..(total / desc.section_frame_count.max(1) as usize + 2)).any(|i| {
                let at = desc.record_offset + desc.section_offset as usize + i * 8;
                at + 8 <= data.len()
                    && i32::from_le_bytes(data[at..at + 4].try_into().unwrap()) != 0
            }));
    if has_ani {
        if let Some(ani_data) = ani {
            if desc.section_offset != 0 && desc.section_frame_count > 0 {
                let per = desc.section_frame_count as usize;
                let count = total / per.max(1) + 2;
                let sec_base = desc.record_offset + desc.section_offset as usize;
                let mut secs = Vec::new();
                let mut first_off: Option<i32> = None;
                for i in 0..count {
                    let at = sec_base + i * 8;
                    if at + 8 > data.len() {
                        break;
                    }
                    let s_block =
                        i32::from_le_bytes(data[at..at + 4].try_into().unwrap());
                    let s_off = i32::from_le_bytes(data[at + 4..at + 8].try_into().unwrap());
                    if first_off.is_none() {
                        first_off = Some(s_off);
                    }
                    let frames = if i >= count - 2 {
                        total.saturating_sub((count - 2) * per)
                    } else {
                        per
                    };
                    let mut sec = if s_block > 0 {
                        match mdl.anim_blocks.get(s_block as usize) {
                            Some(b) if b.0 >= 0 && s_off >= 0 => {
                                decode(ani_data, b.0 as usize + s_off as usize, frames)
                            }
                            _ => decode(ani_data, 0, 0),
                        }
                    } else if s_off >= 0 {
                        let start = (desc.record_offset as i32
                            + s_off
                            + (desc.anim_offset - first_off.unwrap_or(0)))
                            .max(0) as usize;
                        decode(data, start, frames)
                    } else {
                        decode(data, 0, 0)
                    };
                    sec.start_frame = i * per;
                    sec.frames = frames;
                    secs.push(sec);
                }
                if !secs.is_empty() {
                    return secs;
                }
            } else if desc.anim_block > 0 && desc.anim_offset >= 0 {
                if let Some(b) = mdl.anim_blocks.get(desc.anim_block as usize) {
                    if b.0 >= 0 {
                        let mut sec =
                            decode(ani_data, b.0 as usize + desc.anim_offset as usize, total);
                        sec.start_frame = 0;
                        sec.frames = total;
                        return vec![sec];
                    }
                }
            }
        }
        // Missing .ani or invalid block: fall back to a single reference
        // pose section so decompiling still produces a valid SMD.
        if desc.anim_block > 0 {
            return vec![Section {
                start_frame: 0,
                frames: total,
                bone_anims: Vec::new(),
                framebybone: None,
            }];
        }
    }
    if desc.section_offset != 0 && desc.section_frame_count > 0 {
        let sec_base = desc.record_offset + desc.section_offset as usize;
        let total = desc.frame_count.max(0) as usize;
        let per = desc.section_frame_count as usize;
        let count = total.div_ceil(per.max(1));
        let mut secs = Vec::new();
        let mut first_off: Option<i32> = None;
        for i in 0..count {
            let at = sec_base + i * 8;
            if at + 8 > data.len() {
                break;
            }
            let r = Reader::new(data);
            // section records are (animBlock, animOffset) pairs
            let s_off = r.i32_at(at + 4);
            if first_off.is_none() {
                first_off = Some(s_off);
            }
            let frames = per.min(total - i * per);
            let start = (desc.record_offset as i32 + s_off
                + (desc.anim_offset - first_off.unwrap_or(0)))
                as usize;
            secs.push(Section {
                start_frame: i * per,
                frames,
                bone_anims: if use_framebybone {
                    Vec::new()
                } else {
                    decode_bone_anims(data, start, frames as i32, bone_count)
                },
                framebybone: if use_framebybone {
                    Some(decode_framebybone(data, start, frames, bone_count))
                } else {
                    None
                },
            });
        }
        return secs;
    }
    let start = (desc.record_offset as i32 + desc.anim_offset) as usize;
    vec![Section {
        start_frame: 0,
        frames: desc.frame_count.max(0) as usize,
        bone_anims: if use_framebybone {
            Vec::new()
        } else {
            decode_bone_anims(data, start, desc.frame_count, bone_count)
        },
        framebybone: if use_framebybone {
            Some(decode_framebybone(
                data,
                start,
                desc.frame_count.max(0) as usize,
                bone_count,
            ))
        } else {
            None
        },
    }]
}

fn quat_to_euler_degrees(q: [f32; 4]) -> [f32; 3] {
    // SMD skeleton rotations are radians for studiomdl.
    crate::smd::quat_to_euler_degrees(q).map(|v| v * (std::f32::consts::PI / 180.0))
}

/// Write one animation desc as an SMD (nodes + skeleton frames),
/// following CalcBonePosition/CalcBoneRotation/ExtractAnimValue and the
/// root-bone axis adjustment of the decompiled Crowbar++.
/// Old-Source (v37) animation SMD writer, following SourceSmdFile37:
/// constant position/quaternion when a channel is not flagged, else
/// bone.base + encoded_value * scale per axis (ExtractAnimValue), with
/// the same root-bone axis adjustment as the modern writer.
fn write_legacy_animation_smd(
    mdl: &Mdl,
    desc: &AnimDesc,
    legacy: &crate::mdl::LegacyAnim,
) -> String {
    let mut s = String::from("version 1\nnodes\n");
    if mdl.bones.is_empty() {
        let _ = writeln!(s, "0 \"root\" -1");
    } else {
        for (i, b) in mdl.bones.iter().enumerate() {
            let parent = if b.parent < 0 { -1 } else { b.parent };
            let _ = writeln!(s, "{} \"{}\" {}", i, b.name.replace('"', "'"), parent);
        }
    }
    s.push_str("end\nskeleton\n");
    let frame_total = desc.frame_count.max(1) as usize;
    for f in 0..frame_total {
        let _ = writeln!(s, "time {}", f);
        for (bi, bone) in mdl.bones.iter().enumerate() {
            let mut pos = bone.pos;
            let mut rot = bone.rotation;
            if let Some(a) = legacy.bones.get(bi) {
                if a.flags & 1 != 0 {
                    for c in 0..3 {
                        if a.offsets[c] > 0 {
                            pos[c] = bone.pos[c]
                                + extract(&a.values[c], f, 1.0) * bone.pos_scale[c];
                        } else {
                            pos[c] = bone.pos[c];
                        }
                    }
                } else {
                    pos = a.position;
                }
                if a.flags & 2 != 0 {
                    for c in 0..3 {
                        if a.offsets[3 + c] > 0 {
                            rot[c] = bone.rotation[c]
                                + extract(&a.values[3 + c], f, 1.0) * bone.rot_scale[c];
                        } else {
                            rot[c] = bone.rotation[c];
                        }
                    }
                } else {
                    rot = quat_to_euler_degrees(a.rotation_quat);
                }
            }
            if bone.parent < 0 {
                pos = [pos[1], -pos[0], pos[2]];
                rot = [
                    rot[0],
                    rot[1],
                    rot[2] - std::f32::consts::FRAC_PI_2,
                ];
            }
            let _ = writeln!(
                s,
                "{}  {:.6} {:.6} {:.6}  {:.6} {:.6} {:.6}",
                bi, pos[0], pos[1], pos[2], rot[0], rot[1], rot[2]
            );
        }
        if mdl.bones.is_empty() {
            s.push_str("0  0.000000 0.000000 0.000000  0.000000 0.000000 0.000000\n");
        }
    }
    s.push_str("end\n");
    s
}

pub fn write_animation_smd(mdl: &Mdl, data: &[u8], desc: &AnimDesc) -> Result<String> {
    write_animation_smd_with_ani(mdl, data, None, desc)
}

pub fn write_animation_smd_with_ani(
    mdl: &Mdl,
    data: &[u8],
    ani: Option<&[u8]>,
    desc: &AnimDesc,
) -> Result<String> {
    if let Some(legacy) = &desc.legacy {
        return Ok(write_legacy_animation_smd(mdl, desc, legacy));
    }
    let sections = build_sections_with_ani(data, ani, mdl, desc);
    let mut s = String::from("version 1\nnodes\n");
    if mdl.bones.is_empty() {
        let _ = writeln!(s, "0 \"root\" -1");
    } else {
        for (i, b) in mdl.bones.iter().enumerate() {
            let parent = if b.parent < 0 { -1 } else { b.parent };
            let _ = writeln!(s, "{} \"{}\" {}", i, b.name.replace('"', "'"), parent);
        }
    }
    s.push_str("end\nskeleton\n");
    let frame_total = desc.frame_count.max(1) as usize;
    for f in 0..frame_total {
        let _ = writeln!(s, "time {}", f);
        let section = sections
            .iter()
            .find(|sec| f >= sec.start_frame && f < sec.start_frame + sec.frames.max(1));
        let local = section.map(|sec| f - sec.start_frame).unwrap_or(f);
        for (bi, bone) in mdl.bones.iter().enumerate() {
            let ba = section.and_then(|sec| {
                sec.bone_anims
                    .iter()
                    .find(|b| b.bone_index == bi)
            });
            let mut pos = bone.pos;
            let mut rot_deg = bone.rotation;
            let fb = section.and_then(|sec| sec.framebybone.as_ref());
            let mut fb_applied = false;
            if let Some(fb) = fb {
                fb_applied = true;
                if desc.flags & 4 != 0 {
                    pos = [0.0; 3];
                    rot_deg = [0.0; 3];
                }
                if let Some(c) = fb.constants.get(bi) {
                    if let Some(q) = c.raw_rot {
                        rot_deg = quat_to_euler_degrees(q);
                    }
                    if let Some(p) = c.raw_pos {
                        pos = p;
                    }
                    if let Some(p) = c.pos2 {
                        pos = p;
                    }
                    if let Some(q) = c.rot2 {
                        rot_deg = quat_to_euler_degrees(q);
                    }
                }
                if let Some(fd) = fb.frames.get(local).and_then(|fr| fr.get(bi)) {
                    if let Some(q) = fd.anim_rot {
                        rot_deg = quat_to_euler_degrees(q);
                    }
                    if let Some(p) = fd.anim_pos {
                        pos = p;
                    }
                    if let Some(p) = fd.full_pos {
                        pos = p;
                    }
                    if let Some(q) = fd.anim_rot2 {
                        rot_deg = quat_to_euler_degrees(q);
                    }
                }
            }
            if !fb_applied && ba.is_none() && desc.flags & 4 != 0 {
                // delta animdesc: bones without entries are zeroed
                pos = [0.0; 3];
                rot_deg = [0.0; 3];
            }
            if !fb_applied {
                if let Some(ba) = ba {
                let delta = ba.flags & 0x10 != 0;
                // position
                if let Some(rp) = ba.raw_pos {
                    pos = rp;
                } else if ba.flags & 0x04 != 0 {
                    let mut p = [0.0f32; 3];
                    for c in 0..3 {
                        if ba.pos_offsets[c] > 0 {
                            p[c] = extract(&ba.pos_values[c], local, bone.pos_scale[c]);
                        }
                    }
                    if !delta {
                        for c in 0..3 {
                            p[c] += bone.pos[c];
                        }
                    }
                    pos = p;
                } else if delta {
                    pos = [0.0; 3];
                }
                // rotation (euler in degrees)
                if let Some(q) = ba.raw_quat {
                    rot_deg = quat_to_euler_degrees(q);
                } else if ba.flags & 0x08 != 0 {
                    let mut e = [0.0f32; 3];
                    for c in 0..3 {
                        if ba.rot_offsets[c] > 0 {
                            e[c] = extract(&ba.rot_values[c], local, bone.rot_scale[c]);
                        }
                    }
                    if !delta {
                        for c in 0..3 {
                            e[c] += bone.rotation[c];
                        }
                    }
                    rot_deg = e;
                } else if delta {
                    rot_deg = [0.0; 3];
                }
                }
            }
            // root-bone axis adjustment (AdjustPositionAndRotation)
            if bone.parent < 0 {
                pos = [pos[1], -pos[0], pos[2]];
                rot_deg = [rot_deg[0], rot_deg[1], rot_deg[2] - std::f32::consts::FRAC_PI_2];
            }
            let _ = writeln!(
                s,
                "{}  {:.6} {:.6} {:.6}  {:.6} {:.6} {:.6}",
                bi, pos[0], pos[1], pos[2], rot_deg[0], rot_deg[1], rot_deg[2]
            );
        }
        if mdl.bones.is_empty() {
            s.push_str("0  0.000000 0.000000 0.000000  0.000000 0.000000 0.000000\n");
        }
    }
    s.push_str("end\n");
    Ok(s)
}
