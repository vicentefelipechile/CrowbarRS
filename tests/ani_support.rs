use crowbar_rs::anim::write_animation_smd_with_ani;
use crowbar_rs::mdl::{AnimDesc, Bone, Mdl};

fn root_mdl() -> Mdl {
    let mut mdl = Mdl::default();
    mdl.version = 49;
    mdl.bones.push(Bone {
        name: "root".to_string(),
        parent: -1,
        pos: [0.0; 3],
        quat: [0.0, 0.0, 0.0, 1.0],
        rotation: [0.0; 3],
        pos_scale: [1.0; 3],
        rot_scale: [1.0; 3],
        pose_to_bone: [[0.0; 3]; 4],
        contents: 0,
        proc_type: 0,
        proc_offset: 0,
        jiggle: None,
        quat_interp: None,
        aim_at: None,
    });
    mdl
}

fn desc(block: i32) -> AnimDesc {
    AnimDesc {
        name: "test".to_string(),
        fps: 30.0,
        flags: 0,
        frame_count: 2,
        anim_block: block,
        anim_offset: 0,
        section_offset: 0,
        section_frame_count: 0,
        record_offset: 0,
        ik_rules: Vec::new(),
        legacy: None,
    }
}

/// One-bone standard animation record: bone 0, flags 0x03 (quat48 +
/// half-float position), next_off 0, identity quat48, position (1,2,3).
fn one_bone_anim_record() -> Vec<u8> {
    let mut v = vec![0u8, 0x03, 0, 0];
    // quat48 identity: x=32768, y=32768, z=0|wneg=0 (16384), w=+1
    let quat48 = 32768u16.to_le_bytes();
    v.extend_from_slice(&quat48); // x
    v.extend_from_slice(&32768u16.to_le_bytes()); // y
    v.extend_from_slice(&16384u16.to_le_bytes()); // z / w sign
    // half floats 1.0, 2.0, 3.0
    v.extend_from_slice(&0x3C00u16.to_le_bytes());
    v.extend_from_slice(&0x4000u16.to_le_bytes());
    v.extend_from_slice(&0x4200u16.to_le_bytes());
    v
}

#[test]
fn external_ani_block_decodes_frames() {
    let mut mdl = root_mdl();
    // Put the block at offset 8 in the .ani file: block index 1 -> start 8.
    let mut ani = vec![0u8; 8];
    ani.extend_from_slice(&one_bone_anim_record());
    mdl.anim_blocks.push((0, 0));
    mdl.anim_blocks.push((8, 0));
    let d = desc(1);
    let smd = write_animation_smd_with_ani(&mdl, &[], Some(&ani), &d).unwrap();
    assert!(smd.contains("time 0"), "{}", smd);
    // Root adjustment (y, -x, z) and z - pi/2.
    assert!(
        smd.contains("0  2.000000 -1.000000 3.000000") && smd.contains("-1.570796"),
        "{}",
        smd
    );
    assert!(smd.contains("time 1"), "{}", smd);
}

#[test]
fn missing_ani_falls_back_without_crash() {
    let mut mdl = root_mdl();
    mdl.anim_blocks.push((0, 0));
    let d = desc(1);
    // No .ani file: output still has valid frames with the reference pose.
    let smd = write_animation_smd_with_ani(&mdl, &[], None, &d).unwrap();
    assert!(smd.contains("time 0"), "{}", smd);
    assert!(
        smd.contains("0  0.000000 -0.000000 0.000000") && smd.contains("-1.570796"),
        "{}",
        smd
    );
    // Inline animation (anim_block 0) still decodes from the MDL slice:
    // MSDL section with the same record works via write_animation_smd.
    let mut d0 = desc(0);
    d0.anim_offset = 0;
    let md = one_bone_anim_record();
    let smd0 = crowbar_rs::anim::write_animation_smd(&mdl, &md, &d0).unwrap();
    assert!(smd0.contains("2.000000 -1.000000 3.000000"), "{}", smd0);
}
