use crate::reader::Reader;
use anyhow::{bail, Result};

#[derive(Debug, Clone)]
pub struct JiggleBone {
    pub flags: i32,
    pub length: f32,
    pub tip_mass: f32,
    pub yaw_stiffness: f32,
    pub yaw_damping: f32,
    pub pitch_stiffness: f32,
    pub pitch_damping: f32,
    pub along_stiffness: f32,
    pub along_damping: f32,
    pub angle_limit: f32,
    pub min_yaw: f32,
    pub max_yaw: f32,
    pub yaw_friction: f32,
    pub yaw_bounce: f32,
    pub min_pitch: f32,
    pub max_pitch: f32,
    pub pitch_friction: f32,
    pub pitch_bounce: f32,
    pub base_mass: f32,
    pub base_stiffness: f32,
    pub base_damping: f32,
    pub base_min_left: f32,
    pub base_max_left: f32,
    pub base_left_friction: f32,
    pub base_min_up: f32,
    pub base_max_up: f32,
    pub base_up_friction: f32,
    pub base_min_forward: f32,
    pub base_max_forward: f32,
    pub base_forward_friction: f32,
    /// impact_speed, impact_angle(cos), damping_rate, frequency, amplitude
    pub boing: Option<[f32; 5]>,
}

#[derive(Debug, Clone)]
pub struct IkRule {
    pub rule_type: i32,
    pub chain: i32,
    pub bone: i32,
    pub slot: i32,
    pub height: f32,
    pub radius: f32,
    pub floor: f32,
    pub pos: [f32; 3],
    pub quat: [f32; 4],
    pub influence: [f32; 4],
    pub contact: f32,
    pub attachment_name: String,
}

#[derive(Debug, Clone)]
pub struct QuatTrigger {
    pub inverse_tolerance_angle: f32,
    pub trigger: [f32; 4],
    pub pos: [f32; 3],
    pub quat: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct QuatInterpBone {
    pub control_bone: i32,
    pub triggers: Vec<QuatTrigger>,
}

#[derive(Debug, Clone)]
pub struct AimAtBone {
    pub parent_bone: i32,
    pub aim_bone_or_attachment_index: i32,
    pub aim: [f32; 3],
    pub up: [f32; 3],
    pub base_pos: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct Bone {
    pub name: String,
    pub parent: i32,
    pub pos: [f32; 3],
    pub quat: [f32; 4],
    pub rotation: [f32; 3],
    pub pos_scale: [f32; 3],
    pub rot_scale: [f32; 3],
    /// pose-to-bone matrix columns (4 vec3) from the bone record
    pub pose_to_bone: [[f32; 3]; 4],
    pub contents: i32,
    pub proc_type: i32,
    pub proc_offset: i32,
    pub jiggle: Option<JiggleBone>,
    pub quat_interp: Option<QuatInterpBone>,
    pub aim_at: Option<AimAtBone>,
}

/// Parse procedural bone payloads (QuatInterp type 2 / AimAt type 3-4)
/// referenced by bone.proceduralRuleOffset relative to each bone record.
pub fn parse_procedural_bones(data: &[u8], bone_off: usize, stride: usize, bones: &mut [Bone]) {
    let r = Reader::new(data);
    for i in 0..bones.len() {
        let pt = bones[i].proc_type;
        let po = bones[i].proc_offset;
        if po == 0 || !(2..=4).contains(&pt) {
            continue;
        }
        let at = bone_off + i * stride + po as usize;
        if pt == 2 {
            if at + 12 > data.len() {
                continue;
            }
            let control_bone = r.i32_at(at);
            let count = r.i32_at(at + 4);
            let off = r.i32_at(at + 8);
            let mut triggers = Vec::new();
            if count > 0 && count < 1024 && off != 0 {
                let base = (at as i32 + off) as usize;
                for k in 0..count as usize {
                    let tb = base + k * 48;
                    if tb + 48 > data.len() {
                        break;
                    }
                    triggers.push(QuatTrigger {
                        inverse_tolerance_angle: r.f32_at(tb),
                        trigger: [
                            r.f32_at(tb + 4),
                            r.f32_at(tb + 8),
                            r.f32_at(tb + 12),
                            r.f32_at(tb + 16),
                        ],
                        pos: [
                            r.f32_at(tb + 20),
                            r.f32_at(tb + 24),
                            r.f32_at(tb + 28),
                        ],
                        quat: [
                            r.f32_at(tb + 32),
                            r.f32_at(tb + 36),
                            r.f32_at(tb + 40),
                            r.f32_at(tb + 44),
                        ],
                    });
                }
            }
            bones[i].quat_interp = Some(QuatInterpBone {
                control_bone,
                triggers,
            });
        } else if at + 44 <= data.len() {
            bones[i].aim_at = Some(AimAtBone {
                parent_bone: r.i32_at(at),
                aim_bone_or_attachment_index: r.i32_at(at + 4),
                aim: [r.f32_at(at + 8), r.f32_at(at + 12), r.f32_at(at + 16)],
                up: [r.f32_at(at + 20), r.f32_at(at + 24), r.f32_at(at + 28)],
                base_pos: [r.f32_at(at + 32), r.f32_at(at + 36), r.f32_at(at + 40)],
            });
        }
    }
}

#[derive(Debug, Clone)]
pub struct IkLink {
    pub bone: i32,
    pub bend: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct IkChain {
    pub name: String,
    pub links: Vec<IkLink>,
}

#[derive(Debug, Clone)]
pub struct IkLock {
    pub chain: i32,
    pub pos_weight: f32,
    pub localq_weight: f32,
}

/// One bone record of an old-Source (v37) animation: constant
/// position/quaternion when a channel is not flagged, else per-axis
/// encoded value lists (SourceMdlAnimation37).
#[derive(Debug, Clone, Default)]
pub struct LegacyBoneAnim {
    pub flags: i32,
    pub offsets: [i32; 6],
    pub position: [f32; 3],
    pub rotation_quat: [f32; 4],
    pub values: [Vec<i16>; 6],
}

#[derive(Debug, Clone, Default)]
pub struct LegacyAnim {
    pub bones: Vec<LegacyBoneAnim>,
}

#[derive(Debug, Clone)]
pub struct AnimDesc {
    pub name: String,
    pub fps: f32,
    pub flags: i32,
    pub frame_count: i32,
    pub anim_block: i32,
    pub anim_offset: i32,
    pub section_offset: i32,
    pub section_frame_count: i32,
    pub record_offset: usize,
    pub ik_rules: Vec<IkRule>,
    pub legacy: Option<LegacyAnim>,
}

#[derive(Debug, Clone)]
pub struct SeqInfo {
    pub name: String,
    pub activity_name: String,
    pub activity: i32,
    pub anim_index_offset: usize,
    pub record_offset: usize,
    pub keyvalues: String,
    pub flags: i32,
    pub anim_indexes: Vec<i16>,
    /// Direct animation-desc index (old Source v32 sequence.animDescIndex);
    /// when >= 0 it overrides anim_index_offset.
    pub direct_anim_index: i32,
}

#[derive(Debug, Clone)]
pub struct SubModel {
    pub name: String,
    pub mesh_materials: Vec<i32>,
    pub mesh_vertex_starts: Vec<i32>,
    pub vertex_count: i32,
    pub eyeballs: Vec<Eyeball>,
    pub flexes: Vec<MeshFlex>,
}

#[derive(Debug, Clone)]
pub struct VertAnim {
    pub index: u16,
    pub delta: [f32; 3],
    pub ndelta: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct MeshFlex {
    pub flex_desc: i32,
    pub targets: [f32; 4],
    pub partner: i32,
    pub mesh_start: i32,
    pub vert_anims: Vec<VertAnim>,
}

#[derive(Debug, Clone)]
pub struct Eyeball {
    pub bone: i32,
    pub org: [f32; 3],
    pub z_offset: f32,
    pub radius: f32,
    pub texture: i32,
    pub iris_scale: f32,
    pub upper_lid_flex: i32,
    pub lower_lid_flex: i32,
    pub upper_flex_desc: [i32; 3],
    pub upper_target: [f32; 3],
    pub lower_target: [f32; 3],
}

#[derive(Debug, Clone, Default)]
pub struct FlexController {
    pub type_name: String,
    pub name: String,
    pub min: f32,
    pub max: f32,
}

#[derive(Debug, Clone)]
pub struct FlexOp {
    pub op: i32,
    pub index: i32,
    pub value: f32,
}

#[derive(Debug, Clone)]
pub struct FlexRule {
    pub flex_index: i32,
    pub ops: Vec<FlexOp>,
}

#[derive(Debug, Clone)]
pub struct Attachment {
    pub name: String,
    pub bone: i32,
    /// local matrix m11..m34 in file order
    pub matrix: [f32; 12],
}

#[derive(Debug, Clone)]
pub struct Hitbox {
    pub bone: i32,
    pub group: i32,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// pitch/yaw/roll as stored fields (z,x,y order in file)
    pub pitch_yaw_roll: [f32; 3],
    pub unknown: f32,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct GoldTri {
    pub material: String,
    pub pos: [[f32; 3]; 3],
    pub nor: [[f32; 3]; 3],
    pub uv: [[f32; 2]; 3],
    pub bones: [u8; 3],
}

#[derive(Debug, Clone, Default)]
pub struct GoldModel {
    pub tris: Vec<GoldTri>,
}

#[derive(Debug, Clone)]
pub struct GoldTexture {
    pub name: String,
    pub flags: i32,
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct GoldAnimBone {
    pub offsets: [u16; 6],
    pub values: [Vec<i16>; 6],
}

#[derive(Debug, Clone)]
pub struct PoseParam {
    pub name: String,
    pub flags: i32,
    pub start: f32,
    pub end: f32,
    pub looping: f32,
}

#[derive(Debug, Clone)]
pub struct Mouth {
    pub bone: i32,
    pub forward: [f32; 3],
    pub flex_desc: i32,
}

#[derive(Debug, Clone)]
pub struct HitboxSet {
    pub name: String,
    pub hitboxes: Vec<Hitbox>,
}

#[derive(Debug, Clone)]
pub struct BodyPart {
    pub name: String,
    pub models: Vec<SubModel>,
}

#[derive(Debug, Clone, Default)]
pub struct Mdl {
    pub id: String,
    pub version: i32,
    pub checksum: i32,
    pub name: String,
    pub file_size: i32,
    pub flags: i32,
    pub surface_prop: String,
    pub bones: Vec<Bone>,
    pub bone_count: i32,
    pub textures: Vec<String>,
    pub texture_paths: Vec<String>,
    pub body_parts: Vec<BodyPart>,
    pub sequences: Vec<String>,
    pub seq_details: Vec<SeqInfo>,
    pub animations: Vec<AnimDesc>,
    pub flex_descs: Vec<String>,
    pub flex_controllers: Vec<FlexController>,
    pub flex_rules: Vec<FlexRule>,
    pub attachments: Vec<Attachment>,
    pub hitbox_sets: Vec<HitboxSet>,
    pub mouths: Vec<Mouth>,
    pub goldsrc_models: Vec<Vec<GoldModel>>,
    pub goldsrc_textures: Vec<GoldTexture>,
    pub eye_pos: [f32; 3],
    pub skin_reference_count: i32,
    pub skin_families: Vec<Vec<i32>>,
    pub illum_pos: [f32; 3],
    pub hull_min: [f32; 3],
    pub hull_max: [f32; 3],
    pub view_min: [f32; 3],
    pub view_max: [f32; 3],
    pub illum_attach_number: i32,
    pub pose_params: Vec<PoseParam>,
    pub mass: f32,
    pub contents: i32,
    pub keyvalues_text: String,
    pub include_models: Vec<String>,
    pub ik_chains: Vec<IkChain>,
    pub ik_locks: Vec<IkLock>,
    /// per-sequence bone weights (empty if the sequence has none)
    pub seq_weights: Vec<Vec<f32>>,
    /// per sequence, per blend, per bone animation values (GoldSrc)
    pub goldsrc_anims: Vec<Vec<Vec<GoldAnimBone>>>,
    pub local_animation_count: i32,
    pub hitbox_set_count: i32,
    /// External .ani animation blocks: (dataStart, dataEnd).
    pub anim_blocks: Vec<(i32, i32)>,
    pub anim_block_relative_path: String,
    /// Old-Source (v27-37) vertexes from the MDL bodypart models,
    /// flattened in bodypart/model order (no VVD in those versions).
    pub legacy_vertices: Vec<crate::vvd::Vertex>,
    /// Accessed byte ranges for the decompile-MDL.txt debug file:
    /// (start, end, description).
    pub debug_sections: Vec<(usize, usize, String)>,
}

fn sane_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 128
        && s.chars().all(|c| !c.is_control() && c != '\u{fffd}')
}

/// Crowbar++ SourceModel.Create version routing: version 35 uses the
/// v36 layout and 54/55/56/58/59 use the v49 layout.
pub fn effective_mdl_version(v: i32) -> i32 {
    match v {
        35 => 36,
        54 | 55 | 56 | 58 | 59 => 49,
        other => other,
    }
}

impl Mdl {
    pub fn parse(data: &[u8]) -> Result<Self> {
        Self::parse_with_override(data, None)
    }

    pub fn parse_with_override(data: &[u8], override_version: Option<i32>) -> Result<Self> {
        let mut r = Reader::new(data);
        let mut mdl = Mdl::default();
        mdl.id = String::from_utf8_lossy(r.bytes(4)?).into_owned();
        if mdl.id != "IDST" && mdl.id != "IDSQ" {
            bail!("not an MDL file (magic {:?})", mdl.id);
        }
        let actual_version = r.i32()?;
        mdl.version = effective_mdl_version(override_version.unwrap_or(actual_version));
        if mdl.version == 10 {
            return crate::goldsrc::parse_goldsrc(data);
        }
        if (27..=37).contains(&mdl.version) {
            crate::mdl_old::parse_legacy(data, &mut mdl)?;
            return Ok(mdl);
        }
        mdl.checksum = r.i32()?;
        mdl.name = r.fixed_str_at(r.pos, 64);
        r.seek(r.pos + 64);
        mdl.file_size = r.i32()?;
        let mut hdr_vecs: Vec<[f32; 3]> = Vec::new();
        for _ in 0..6 {
            hdr_vecs.push(r.vec3()?);
        }
        // eye, illum, hullMin, hullMax, viewMin, viewMax
        if hdr_vecs.len() == 6 {
            mdl.eye_pos = hdr_vecs[0];
            mdl.illum_pos = hdr_vecs[1];
            mdl.hull_min = hdr_vecs[2];
            mdl.hull_max = hdr_vecs[3];
            mdl.view_min = hdr_vecs[4];
            mdl.view_max = hdr_vecs[5];
        }
        mdl.flags = r.i32()?;
        fn pair(r: &mut Reader<'_>) -> Result<(i32, usize)> {
            let c = r.i32()?;
            let o = r.u32()? as usize;
            Ok((c, o))
        }
        let (bone_count, bone_off) = pair(&mut r)?;
        mdl.bone_count = bone_count;
        let _ = pair(&mut r)?;
        let (hitbox_count, hitbox_off) = pair(&mut r)?;
        mdl.hitbox_set_count = hitbox_count;
        let (anim_count, anim_off) = pair(&mut r)?;
        mdl.local_animation_count = anim_count;
        let (seq_count, seq_off) = pair(&mut r)?;
        let _ = r.i32()?;
        let _ = r.i32()?;
        let (tex_count, tex_off) = pair(&mut r)?;
        let (texpath_count, texpath_off) = pair(&mut r)?;
        let skin_ref_count = r.i32()?;
        let skin_family_count = r.i32()?;
        let skin_off = r.u32()? as usize;
        mdl.skin_reference_count = skin_ref_count;
        let (bp_count, bp_off) = pair(&mut r)?;
        let (attach_count, attach_off) = pair(&mut r)?;
        let _ = pair(&mut r)?; // nodes
        let _ = r.i32()?; // local node name offset
        let (flexdesc_count, flexdesc_off) = pair(&mut r)?;
        let (flexctrl_count, flexctrl_off) = pair(&mut r)?;
        let (flexrule_count, flexrule_off) = pair(&mut r)?;
        let (ikchain_count, ikchain_off) = pair(&mut r)?;
        let (mouth_count, mouth_off) = pair(&mut r)?;
        let (pose_count, pose_off) = pair(&mut r)?;
        let surf_off = r.u32()? as usize;
        // Header01 tail fields (from surfacePropOffset on):
        // keyValueOff, keyValueSize, ikAutoPlayLockCount/Offset, mass,
        // contents, includeModelCount/Offset, ... studioHeader2Offset.
        let tail_p = r.pos;
        let (kv_off, kv_size, iklock_count, iklock_off, include_count, include_off) = (
            r.u32_at(tail_p) as usize,
            r.i32_at(tail_p + 4),
            r.i32_at(tail_p + 8),
            r.u32_at(tail_p + 12) as usize,
            r.i32_at(tail_p + 24),
            r.u32_at(tail_p + 28) as usize,
        );
        mdl.mass = r.f32_at(tail_p + 16);
        mdl.contents = r.i32_at(tail_p + 20);
        // animBlockNameOffset (+36), animBlockCount (+40), animBlockOffset (+44)
        let anim_block_name_off = r.u32_at(tail_p + 36) as usize;
        let anim_block_count = r.i32_at(tail_p + 40);
        let anim_block_off = r.u32_at(tail_p + 44) as usize;
        if anim_block_name_off != 0 && anim_block_name_off < data.len() {
            mdl.anim_block_relative_path = r.cstr_at(anim_block_name_off);
        }
        if anim_block_count > 0 && anim_block_count < 4096 && anim_block_off != 0 {
            for i in 0..anim_block_count as usize {
                let at = anim_block_off + i * 8;
                if at + 8 > data.len() {
                    break;
                }
                mdl.anim_blocks
                    .push((r.i32_at(at), r.i32_at(at + 4)));
            }
        }
        if kv_off != 0 && kv_size > 1 && kv_off + (kv_size as usize) <= data.len() + 1 {
            let end = (kv_off + (kv_size as usize) - 1).min(data.len());
            if end > kv_off {
                mdl.keyvalues_text =
                    String::from_utf8_lossy(&data[kv_off..end]).into_owned();
            }
        }
        // Header01 tail → studioHeader2Offset → header02 illum number.
        {
            let tail_at = r.pos + 88;
            if tail_at + 4 <= data.len() {
                let hdr2 = r.u32_at(tail_at) as usize;
                if hdr2 + 12 <= data.len() {
                    mdl.illum_attach_number = r.i32_at(hdr2 + 8);
                }
            }
        }
        if surf_off != 0 && surf_off < data.len() {
            mdl.surface_prop = r.cstr_at(surf_off);
        }

        if bone_count > 0 && bone_count < 4096 {
            for i in 0..bone_count as usize {
                let base = bone_off + i * 216;
                if base + 216 > data.len() {
                    break;
                }
                let name_off = r.i32_at(base);
                let parent = r.i32_at(base + 4);
                let pos = [
                    r.f32_at(base + 32),
                    r.f32_at(base + 36),
                    r.f32_at(base + 40),
                ];
                let quat = [
                    r.f32_at(base + 44),
                    r.f32_at(base + 48),
                    r.f32_at(base + 52),
                    r.f32_at(base + 56),
                ];
                let rotation = [
                    r.f32_at(base + 60),
                    r.f32_at(base + 64),
                    r.f32_at(base + 68),
                ];
                let pos_scale = [
                    r.f32_at(base + 72),
                    r.f32_at(base + 76),
                    r.f32_at(base + 80),
                ];
                let rot_scale = [
                    r.f32_at(base + 84),
                    r.f32_at(base + 88),
                    r.f32_at(base + 92),
                ];
                let name = if name_off != 0 {
                    r.cstr_at(((base as i32) + name_off) as usize)
                } else {
                    format!("bone{}", i)
                };
                // poseToBone: 12 floats grouped by component (x of all
                // four columns, then y, then z)
                let mut pose_to_bone = [[0.0f32; 3]; 4];
                for col in 0..4 {
                    for row in 0..3 {
                        pose_to_bone[col][row] = r.f32_at(base + 96 + (row * 4 + col) * 4);
                    }
                }
                mdl.bones.push(Bone {
                    name,
                    parent,
                    pos,
                    quat,
                    rotation,
                    pos_scale,
                    rot_scale,
                    pose_to_bone,
                    contents: r.i32_at(base + 180),
                    proc_type: r.i32_at(base + 164),
                    proc_offset: r.i32_at(base + 168),
                    jiggle: None,
                    quat_interp: None,
                    aim_at: None,
                });
            }
        }
        parse_procedural_bones(data, bone_off, 216, &mut mdl.bones);

        // Jigglebones: procedural rule type 5 records at bone+procOffset.
        for i in 0..mdl.bones.len() {
            let (pt, po) = (mdl.bones[i].proc_type, mdl.bones[i].proc_offset);
            if pt == 5 && po != 0 {
                let at = bone_off + i * 216 + po as usize;
                if at + 4 + 29 * 4 <= data.len() {
                    let fl = |k: usize| r.f32_at(at + 4 + k * 4);
                    let flags = r.i32_at(at);
                    let boing = if flags & 0x80 != 0
                        && (mdl.version == 48 || mdl.version == 49)
                        && at + 4 + 34 * 4 <= data.len()
                    {
                        Some([
                            fl(29),
                            fl(30),
                            fl(31),
                            fl(32),
                            fl(33),
                        ])
                    } else {
                        None
                    };
                    mdl.bones[i].jiggle = Some(JiggleBone {
                        flags,
                        length: fl(0),
                        tip_mass: fl(1),
                        yaw_stiffness: fl(2),
                        yaw_damping: fl(3),
                        pitch_stiffness: fl(4),
                        pitch_damping: fl(5),
                        along_stiffness: fl(6),
                        along_damping: fl(7),
                        angle_limit: fl(8),
                        min_yaw: fl(9),
                        max_yaw: fl(10),
                        yaw_friction: fl(11),
                        yaw_bounce: fl(12),
                        min_pitch: fl(13),
                        max_pitch: fl(14),
                        pitch_friction: fl(15),
                        pitch_bounce: fl(16),
                        base_mass: fl(17),
                        base_stiffness: fl(18),
                        base_damping: fl(19),
                        base_min_left: fl(20),
                        base_max_left: fl(21),
                        base_left_friction: fl(22),
                        base_min_up: fl(23),
                        base_max_up: fl(24),
                        base_up_friction: fl(25),
                        base_min_forward: fl(26),
                        base_max_forward: fl(27),
                        base_forward_friction: fl(28),
                        boing,
                    });
                }
            }
        }

        if tex_count > 0 && tex_count < 8192 {
            for i in 0..tex_count as usize {
                let base = tex_off + i * 64;
                if base + 64 > data.len() {
                    break;
                }
                let name_off = r.i32_at(base);
                let name = if name_off != 0 {
                    r.cstr_at(((base as i32) + name_off) as usize)
                } else {
                    String::new()
                };
                mdl.textures.push(name);
            }
        }
        if texpath_count > 0 && texpath_count < 8192 {
            for i in 0..texpath_count as usize {
                let at = texpath_off + i * 4;
                if at + 4 > data.len() {
                    break;
                }
                let off = r.i32_at(at);
                if off != 0 {
                    // MDL texture-path index entries are ABSOLUTE file offsets
                    // (Crowbar++ ReadTexturePaths seeks to num2 directly).
                    let p = r.cstr_at(off as usize);
                    if !p.is_empty() {
                        mdl.texture_paths.push(p);
                    }
                }
            }
        }
        // Skin families: skinFamilyCount rows of skinReferenceCount i16
        // material indices at skinOffset (ReadSkinFamilies in the ++).
        if skin_ref_count > 0
            && skin_family_count > 0
            && skin_ref_count < 1024
            && skin_family_count < 1024
            && skin_off != 0
        {
            for i in 0..skin_family_count as usize {
                let mut fam = Vec::with_capacity(skin_ref_count as usize);
                for j in 0..skin_ref_count as usize {
                    let at = skin_off + (i * skin_ref_count as usize + j) * 2;
                    if at + 2 > data.len() {
                        break;
                    }
                    fam.push(r.i16_at(at) as i32);
                }
                mdl.skin_families.push(fam);
            }
        }

        if bp_count > 0 && bp_count < 1024 {
            for i in 0..bp_count as usize {
                let base = bp_off + i * 16;
                if base + 16 > data.len() {
                    break;
                }
                let name_off = r.i32_at(base);
                let mcount = r.i32_at(base + 4);
                let moff = r.i32_at(base + 12);
                let bname = if name_off != 0 {
                    r.cstr_at(((base as i32) + name_off) as usize)
                } else {
                    format!("bodygroup{}", i)
                };
                let mut models = Vec::new();
                if moff != 0 && mcount > 0 && mcount < 256 {
                    let mbase = (base as i32 + moff) as usize;
                    for j in 0..mcount as usize {
                        // mstudiomodel_t is 148 bytes in Source v44-v59:
                        // name[64], type, boundingRadius, meshCount,
                        // meshOffset, vertexCount, vertexOffset, ...,
                        // vertexDataP, tangentDataP, unused[8].
                        let mb = mbase + j * 148;
                        if mb + 80 > data.len() {
                            break;
                        }
                        let mname = r.fixed_str_at(mb, 64);
                        let mesh_count = r.i32_at(mb + 72);
                        let mesh_off = r.i32_at(mb + 76);
                        let mut mats = Vec::new();
                        let mut vstarts = Vec::new();
                        let mut mesh_eyeball_tex: Vec<(i32, i32, i32)> = Vec::new();
                        let mut sub_flexes: Vec<MeshFlex> = Vec::new();
                        if mesh_off != 0 && mesh_count > 0 && mesh_count < 4096 {
                            // v44+ mesh record is 116 bytes in the ++
                            // reader (incl. vertexData block + unused[8]).
                            for k in 0..mesh_count as usize {
                                let mesh_base = mb + (mesh_off as usize) + k * 116;
                                if mesh_base + 24 <= data.len() {
                                    let mat_idx = r.i32_at(mesh_base);
                                    mats.push(mat_idx);
                                    vstarts.push(r.i32_at(mesh_base + 12));
                                    // Eyeball meshes have materialType == 1 and
                                    // materialParam == eyeball index; their
                                    // materialIndex is the real eyeball texture.
                                    mesh_eyeball_tex.push((
                                        r.i32_at(mesh_base + 24),
                                        r.i32_at(mesh_base + 28),
                                        mat_idx,
                                    ));
                                }
                                // Flexes of this mesh: 60-byte records at
                                // mesh+flexOffset, vertanims at flex+vertOffset.
                                let flex_count = r.i32_at(mesh_base + 16);
                                let flex_off = r.i32_at(mesh_base + 20);
                                if flex_count > 0 && flex_count < 4096 && flex_off != 0 {
                                    let fbase0 = (mesh_base as i32 + flex_off) as usize;
                                    for fi in 0..flex_count as usize {
                                        let fb = fbase0 + fi * 60;
                                        if fb + 60 > data.len() {
                                            break;
                                        }
                                        let vcount = r.i32_at(fb + 20);
                                        let voff = r.i32_at(fb + 24);
                                        let vtype = data[fb + 32];
                                        let mut vanims = Vec::new();
                                        if vcount > 0 && vcount < 100000 && voff != 0 {
                                            let vbase = (fb as i32 + voff) as usize;
                                            let stride = if vtype == 1 { 18 } else { 16 };
                                            for vi in 0..vcount as usize {
                                                let vb = vbase + vi * stride;
                                                if vb + 16 > data.len() {
                                                    break;
                                                }
                                                let mut delta = [0.0f32; 3];
                                                let mut ndelta = [0.0f32; 3];
                                                for c in 0..3 {
                                                    delta[c] = crate::anim::half_to_f32(
                                                        r.u32_at(vb + 4 + c * 2) as u16,
                                                    );
                                                    ndelta[c] = crate::anim::half_to_f32(
                                                        r.u32_at(vb + 10 + c * 2) as u16,
                                                    );
                                                }
                                                vanims.push(VertAnim {
                                                    index: r.u32_at(vb) as u16,
                                                    delta,
                                                    ndelta,
                                                });
                                            }
                                        }
                                        sub_flexes.push(MeshFlex {
                                            mesh_start: vstarts.last().copied().unwrap_or(0),
                                            flex_desc: r.i32_at(fb),
                                            targets: [
                                                r.f32_at(fb + 4),
                                                r.f32_at(fb + 8),
                                                r.f32_at(fb + 12),
                                                r.f32_at(fb + 16),
                                            ],
                                            partner: r.i32_at(fb + 28),
                                            vert_anims: vanims,
                                        });
                                    }
                                }
                            }
                        }
                        // Eyeballs: count at +100, offset at +104,
                        // 172-byte records (ReadEyeballs in the ++).
                        let mut eyeballs = Vec::new();
                        let eye_count = r.i32_at(mb + 100);
                        let eye_off = r.i32_at(mb + 104);
                        if eye_count > 0 && eye_count < 64 && eye_off != 0 {
                            let ebase = mb + eye_off as usize;
                            for e in 0..eye_count as usize {
                                let eb = ebase + e * 172;
                                if eb + 124 > data.len() {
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
                        for (mtype, mparam, tex_idx) in mesh_eyeball_tex {
                            if mtype == 1 && mparam >= 0 {
                                if let Some(eye) = eyeballs.get_mut(mparam as usize) {
                                    eye.texture = tex_idx;
                                }
                            }
                        }
                        models.push(SubModel {
                            name: mname,
                            mesh_materials: mats,
                            mesh_vertex_starts: vstarts,
                            vertex_count: r.i32_at(mb + 80),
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
        }

        if seq_count > 0 && seq_count < 8192 {
            // mstudio seqdesc: baseHeaderOffset first, nameOffset second
            // (relative to record start); record size is 212 bytes in
            // all versions (v48/49 read 5 extra fields + 2 unused,
            // older versions read 7 unused instead).
            let stride = 212usize;
            for i in 0..seq_count as usize {
                let base = seq_off + i * stride;
                if base + 72 > data.len() {
                    break;
                }
                let mut found = String::new();
                let off = r.i32_at(base + 4);
                if off != 0 {
                    let s = r.cstr_at(((base as i32) + off) as usize);
                    if sane_name(&s) {
                        found = s;
                    }
                }
                if found.is_empty() {
                    found = format!("sequence{}", i);
                }
                let mut activity_name = String::new();
                let aoff = r.i32_at(base + 8);
                if aoff != 0 {
                    let s = r.cstr_at(((base as i32) + aoff) as usize);
                    if sane_name(&s) {
                        activity_name = s;
                    }
                }
                let anim_idx_rel = r.i32_at(base + 60);
                let mut seq_kv = String::new();
                let kv_off = r.i32_at(base + 172);
                let kv_size = r.i32_at(base + 176);
                if kv_off != 0 && kv_size > 0 && kv_size < 65536 {
                    let at = ((base as i32) + kv_off) as usize;
                    if at < data.len() {
                        let s = r.cstr_at(at);
                        if s.len() <= kv_size as usize {
                            seq_kv = s;
                        }
                    }
                }
                let anim_index_abs = if anim_idx_rel != 0 {
                    ((base as i32) + anim_idx_rel) as usize
                } else {
                    0
                };
                let mut anim_indexes: Vec<i16> = Vec::new();
                let blend_count = r.i32_at(base + 56);
                if anim_index_abs != 0 && blend_count > 0 && blend_count <= 16 {
                    for k in 0..blend_count as usize {
                        let at = anim_index_abs + k * 2;
                        if at + 2 <= data.len() {
                            anim_indexes
                                .push(i16::from_le_bytes([data[at], data[at + 1]]));
                        }
                    }
                }
                mdl.sequences.push(found.clone());
                mdl.seq_details.push(SeqInfo {
                    name: found,
                    activity_name,
                    activity: r.i32_at(base + 16),
                    anim_index_offset: anim_index_abs,
                    record_offset: base,
                    keyvalues: seq_kv,
                    flags: r.i32_at(base + 12),
                    anim_indexes,
                    direct_anim_index: -1,
                });
            }
        }

        // Animation descriptions. v49/v52: 100-byte records (52 trades
        // one unused int for compressedIkErrorOffset, same offsets).
        // v53+: 72-byte records with animOffset at +32, sections at +52.
        if anim_count > 0 && anim_count < 8192 && anim_off != 0 {
            let is53 = mdl.version >= 53;
            let stride = if is53 { 72 } else { 100 };
            for i in 0..anim_count as usize {
                let base = anim_off + i * stride;
                if base + stride > data.len() {
                    break;
                }
                let name_off = r.i32_at(base + 4);
                let mut aname = String::new();
                if name_off != 0 {
                    let s = r.cstr_at(((base as i32) + name_off) as usize);
                    if sane_name(&s) {
                        aname = s;
                    }
                }
                if aname.is_empty() {
                    aname = format!("animation{}", i);
                }
                let (anim_block, anim_offset, section_offset, section_frames) = if is53 {
                    (
                        0,
                        r.i32_at(base + 32),
                        r.i32_at(base + 52),
                        r.i32_at(base + 56),
                    )
                } else {
                    (
                        r.i32_at(base + 52),
                        r.i32_at(base + 56),
                        r.i32_at(base + 80),
                        r.i32_at(base + 84),
                    )
                };
                let (ik_count, ik_off_rel) = if is53 {
                    (r.i32_at(base + 36), r.i32_at(base + 40))
                } else {
                    (r.i32_at(base + 60), r.i32_at(base + 64))
                };
                let mut ik_rules: Vec<IkRule> = Vec::new();
                if ik_count > 0 && ik_count < 256 && ik_off_rel != 0 {
                    let rb = (base as i32 + ik_off_rel) as usize;
                    for k in 0..ik_count as usize {
                        let at = rb + k * 152;
                        if at + 152 > data.len() {
                            break;
                        }
                        let ao = r.i32_at(at + 120);
                        let attachment_name = if ao != 0 {
                            r.cstr_at(((at as i32) + ao) as usize)
                        } else {
                            String::new()
                        };
                        ik_rules.push(IkRule {
                            rule_type: r.i32_at(at + 4),
                            chain: r.i32_at(at + 8),
                            bone: r.i32_at(at + 12),
                            slot: r.i32_at(at + 16),
                            height: r.f32_at(at + 20),
                            radius: r.f32_at(at + 24),
                            floor: r.f32_at(at + 28),
                            pos: [
                                r.f32_at(at + 32),
                                r.f32_at(at + 36),
                                r.f32_at(at + 40),
                            ],
                            quat: [
                                r.f32_at(at + 44),
                                r.f32_at(at + 48),
                                r.f32_at(at + 52),
                                r.f32_at(at + 56),
                            ],
                            influence: [
                                r.f32_at(at + 76),
                                r.f32_at(at + 80),
                                r.f32_at(at + 84),
                                r.f32_at(at + 88),
                            ],
                            contact: r.f32_at(at + 96),
                            attachment_name,
                        });
                    }
                }
                mdl.animations.push(AnimDesc {
                    name: aname,
                    fps: r.f32_at(base + 8),
                    flags: r.i32_at(base + 12),
                    frame_count: r.i32_at(base + 16),
                    anim_block,
                    anim_offset,
                    section_offset,
                    section_frame_count: section_frames,
                    record_offset: base,
                    ik_rules,
                    legacy: None,
                });
            }
            mdl.local_animation_count = anim_count;
        }

        // Flex descriptors: one i32 name offset per record.
        if flexdesc_count > 0 && flexdesc_count < 8192 && flexdesc_off != 0 {
            for i in 0..flexdesc_count as usize {
                let base = flexdesc_off + i * 4;
                if base + 4 > data.len() {
                    break;
                }
                let off = r.i32_at(base);
                let nm = if off != 0 {
                    r.cstr_at(((base as i32) + off) as usize)
                } else {
                    String::new()
                };
                mdl.flex_descs.push(nm);
            }
        }

        // Flex controllers: 20-byte records (typeOff,nameOff,localToGlobal,min,max).
        if flexctrl_count > 0 && flexctrl_count < 8192 && flexctrl_off != 0 {
            for i in 0..flexctrl_count as usize {
                let base = flexctrl_off + i * 20;
                if base + 20 > data.len() {
                    break;
                }
                let toff = r.i32_at(base);
                let noff = r.i32_at(base + 4);
                let type_name = if toff != 0 {
                    r.cstr_at(((base as i32) + toff) as usize)
                } else {
                    String::new()
                };
                let mut cname = if noff != 0 {
                    r.cstr_at(((base as i32) + noff) as usize)
                } else {
                    String::new()
                };
                // de-duplicate names with a numeric suffix, as the ++ does
                let original = cname.clone();
                let mut n = 1;
                while mdl.flex_controllers.iter().any(|c| c.name == cname) {
                    n += 1;
                    cname = format!("{}{}", original, n);
                }
                mdl.flex_controllers.push(FlexController {
                    type_name,
                    name: cname,
                    min: r.f32_at(base + 12),
                    max: r.f32_at(base + 16),
                });
            }
        }

        // Flex rules: 12-byte records, then ops (op1 value f32, else index i32).
        if flexrule_count > 0 && flexrule_count < 8192 && flexrule_off != 0 {
            for i in 0..flexrule_count as usize {
                let base = flexrule_off + i * 12;
                if base + 12 > data.len() {
                    break;
                }
                let flex_index = r.i32_at(base);
                let op_count = r.i32_at(base + 4);
                let op_off = r.i32_at(base + 8);
                let mut ops = Vec::new();
                if op_count > 0 && op_count < 4096 && op_off != 0 {
                    let obase = (base as i32 + op_off) as usize;
                    for k in 0..op_count as usize {
                        let at = obase + k * 8;
                        if at + 8 > data.len() {
                            break;
                        }
                        let op = r.i32_at(at);
                        if op == 1 {
                            ops.push(FlexOp {
                                op,
                                index: 0,
                                value: r.f32_at(at + 4),
                            });
                        } else {
                            ops.push(FlexOp {
                                op,
                                index: r.i32_at(at + 4),
                                value: 0.0,
                            });
                        }
                    }
                }
                mdl.flex_rules.push(FlexRule { flex_index, ops });
            }
        }

        // Attachments: 92-byte records (nameOff,flags,bone,12 matrix floats,unused[8]).
        if attach_count > 0 && attach_count < 1024 && attach_off != 0 {
            for i in 0..attach_count as usize {
                let base = attach_off + i * 92;
                if base + 92 > data.len() {
                    break;
                }
                let noff = r.i32_at(base);
                let name = if noff != 0 {
                    r.cstr_at(((base as i32) + noff) as usize)
                } else {
                    String::new()
                };
                let mut matrix = [0.0f32; 12];
                for m in 0..12 {
                    matrix[m] = r.f32_at(base + 12 + m * 4);
                }
                mdl.attachments.push(Attachment {
                    name,
                    bone: r.i32_at(base + 8),
                    matrix,
                });
            }
        }

        // Hitbox sets: 12-byte records; hitboxes 68-byte v49 records
        // (bone,group,min3,max3,nameOff,pitchYawRoll z,x,y,unknown,unused[4]).
        if hitbox_count > 0 && hitbox_count < 256 && hitbox_off != 0 {
            for i in 0..hitbox_count as usize {
                let base = hitbox_off + i * 12;
                if base + 12 > data.len() {
                    break;
                }
                let noff = r.i32_at(base);
                let hcount = r.i32_at(base + 4);
                let hoff = r.i32_at(base + 8);
                let sname = if noff > 0 {
                    r.cstr_at(((base as i32) + noff) as usize)
                } else {
                    String::new()
                };
                let mut hitboxes = Vec::new();
                if hcount > 0 && hcount < 8192 && hoff != 0 {
                    let hbase = (base as i32 + hoff) as usize;
                    for k in 0..hcount as usize {
                        let hb = hbase + k * 68;
                        if hb + 68 > data.len() {
                            break;
                        }
                        let hn_off = r.i32_at(hb + 32);
                        let hname = if hn_off != 0 && mdl.version >= 49 {
                            r.cstr_at(((hb as i32) + hn_off) as usize)
                        } else {
                            String::new()
                        };
                        hitboxes.push(Hitbox {
                            bone: r.i32_at(hb),
                            group: r.i32_at(hb + 4),
                            min: [
                                r.f32_at(hb + 8),
                                r.f32_at(hb + 12),
                                r.f32_at(hb + 16),
                            ],
                            max: [
                                r.f32_at(hb + 20),
                                r.f32_at(hb + 24),
                                r.f32_at(hb + 28),
                            ],
                            pitch_yaw_roll: [
                                r.f32_at(hb + 40),
                                r.f32_at(hb + 36),
                                r.f32_at(hb + 44),
                            ],
                            unknown: r.f32_at(hb + 48),
                            name: hname,
                        });
                    }
                }
                mdl.hitbox_sets.push(HitboxSet {
                    name: sname,
                    hitboxes,
                });
            }
        }

        // Mouths: 20-byte records (bone, forward vec3, flexDescIndex).
        if mouth_count > 0 && mouth_count < 1024 && mouth_off != 0 {
            for i in 0..mouth_count as usize {
                let base = mouth_off + i * 20;
                if base + 20 > data.len() {
                    break;
                }
                mdl.mouths.push(Mouth {
                    bone: r.i32_at(base),
                    forward: [
                        r.f32_at(base + 4),
                        r.f32_at(base + 8),
                        r.f32_at(base + 12),
                    ],
                    flex_desc: r.i32_at(base + 16),
                });
            }
        }

        // IK chains: 16-byte records (nameOff,linkType,linkCount,linkOff);
        // links are 24-byte records (bone, bend vec3, unused vec3).
        if ikchain_count > 0 && ikchain_count < 1024 && ikchain_off != 0 {
            for i in 0..ikchain_count as usize {
                let base = ikchain_off + i * 16;
                if base + 16 > data.len() {
                    break;
                }
                let noff = r.i32_at(base);
                let lcount = r.i32_at(base + 8);
                let loff = r.i32_at(base + 12);
                let name = if noff != 0 {
                    r.cstr_at(((base as i32) + noff) as usize)
                } else {
                    String::new()
                };
                let mut links = Vec::new();
                if lcount > 0 && lcount < 256 && loff != 0 {
                    let lbase = (base as i32 + loff) as usize;
                    for k in 0..lcount as usize {
                        let lb = lbase + k * 24;
                        if lb + 24 > data.len() {
                            break;
                        }
                        links.push(IkLink {
                            bone: r.i32_at(lb),
                            bend: [
                                r.f32_at(lb + 4),
                                r.f32_at(lb + 8),
                                r.f32_at(lb + 12),
                            ],
                        });
                    }
                }
                mdl.ik_chains.push(IkChain { name, links });
            }
        }

        // IK autoplay locks: 32-byte records from the header tail.
        if iklock_count > 0 && iklock_count < 1024 && iklock_off != 0 {
            for i in 0..iklock_count as usize {
                let base = iklock_off + i * 32;
                if base + 32 > data.len() {
                    break;
                }
                mdl.ik_locks.push(IkLock {
                    chain: r.i32_at(base),
                    pos_weight: r.f32_at(base + 4),
                    localq_weight: r.f32_at(base + 8),
                });
            }
        }

        // Included models: 8-byte records (labelOff, fileNameOff).
        if include_count > 0 && include_count < 1024 && include_off != 0 {
            for i in 0..include_count as usize {
                let base = include_off + i * 8;
                if base + 8 > data.len() {
                    break;
                }
                let foff = r.i32_at(base + 4);
                if foff != 0 {
                    mdl.include_models
                        .push(r.cstr_at(((base as i32) + foff) as usize));
                }
            }
        }

        // Per-sequence bone weights at seqRecord+weightOffset (+156).
        for seq in &mdl.seq_details {
            let woff = r.i32_at(seq.record_offset + 156);
            if woff != 0 && !mdl.bones.is_empty() {
                let wbase = (seq.record_offset as i32 + woff) as usize;
                let mut ws = Vec::new();
                for bi in 0..mdl.bones.len() {
                    ws.push(r.f32_at(wbase + bi * 4));
                }
                mdl.seq_weights.push(ws);
            } else {
                mdl.seq_weights.push(Vec::new());
            }
        }

        // Pose parameters: 20-byte records (nameOff,flags,start,end,looping).
        if pose_count > 0 && pose_count < 1024 && pose_off != 0 {
            for i in 0..pose_count as usize {
                let base = pose_off + i * 20;
                if base + 20 > data.len() {
                    break;
                }
                let noff = r.i32_at(base);
                let name = if noff != 0 {
                    r.cstr_at(((base as i32) + noff) as usize)
                } else {
                    String::new()
                };
                mdl.pose_params.push(PoseParam {
                    name,
                    flags: r.i32_at(base + 4),
                    start: r.f32_at(base + 8),
                    end: r.f32_at(base + 12),
                    looping: r.f32_at(base + 16),
                });
            }
        }

        // Accessed-byte ranges for decompile-MDL.txt.
        {
            let len = data.len();
            let mut add = |start: usize, size: usize, desc: &str| {
                if size > 0 && start < len {
                    mdl.debug_sections.push((
                        start,
                        (start + size).min(len),
                        desc.to_string(),
                    ));
                }
            };
            add(0, (tail_p + 96).min(len), "MDL header");
            add(bone_off, bone_count.max(0) as usize * 216, "bones");
            add(tex_off, tex_count.max(0) as usize * 64, "textures");
            add(texpath_off, texpath_count.max(0) as usize * 4, "texture paths");
            add(
                skin_off,
                mdl.skin_families.len() * skin_ref_count.max(0) as usize * 2,
                "skin families",
            );
            add(bp_off, bp_count.max(0) as usize * 16, "bodyparts");
            add(seq_off, seq_count.max(0) as usize * 212, "sequences");
            add(
                anim_off,
                anim_count.max(0) as usize * if mdl.version >= 53 { 72 } else { 100 },
                "animation descs",
            );
            add(flexdesc_off, flexdesc_count.max(0) as usize * 4, "flex descs");
            add(
                flexctrl_off,
                flexctrl_count.max(0) as usize * 20,
                "flex controllers",
            );
            add(flexrule_off, flexrule_count.max(0) as usize * 12, "flex rules");
            add(ikchain_off, ikchain_count.max(0) as usize * 16, "ik chains");
            add(attach_off, attach_count.max(0) as usize * 96, "attachments");
            add(pose_off, pose_count.max(0) as usize * 20, "pose params");
            add(mouth_off, mouth_count.max(0) as usize * 20, "mouths");
            add(hitbox_off, hitbox_count.max(0) as usize * 12, "hitbox sets");
            add(
                include_off,
                include_count.max(0) as usize * 4,
                "include models",
            );
            add(kv_off, kv_size.max(0) as usize, "keyvalues");
        }
        Ok(mdl)
    }
}
