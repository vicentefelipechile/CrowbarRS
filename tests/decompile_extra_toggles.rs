use crowbar_rs::decompile::decompile_model_with_settings;
use crowbar_rs::settings::load_settings;
use std::path::{Path, PathBuf};

fn gen_v37() -> Option<PathBuf> {
    let gen = PathBuf::from("/tmp/opencode/oldtest/gen_v37.py");
    if gen.exists() {
        let _ = std::process::Command::new("python3").arg(&gen).status();
    }
    let src = PathBuf::from("/tmp/opencode/oldtest/models/testv37/testv37.mdl");
    if src.exists() { Some(src) } else { None }
}

fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("crowbar_rs-ex-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn copy_fixture(src: &Path, dir: &Path, with_proc: bool) {
    let mut data = std::fs::read(src).unwrap();
    if with_proc {
        // v37 bone0: proceduralRuleType at +148, proceduralRuleOffset
        // at +152 (relative to bone record at 400). Place a quat-interp
        // block (controlBone=1, 1 trigger) at file offset 2100.
        let bone0 = 400usize;
        data[bone0 + 148..bone0 + 152].copy_from_slice(&2i32.to_le_bytes());
        data[bone0 + 152..bone0 + 156].copy_from_slice(&1700i32.to_le_bytes());
        let at = 2100usize;
        data[at..at + 4].copy_from_slice(&1i32.to_le_bytes());
        data[at + 4..at + 8].copy_from_slice(&1i32.to_le_bytes());
        data[at + 8..at + 12].copy_from_slice(&12i32.to_le_bytes());
        let t = at + 12;
        data[t..t + 4].copy_from_slice(&1.0f32.to_le_bytes());
        for (k, v) in [0.0f32, 0.0, 0.0, 1.0].iter().enumerate() {
            data[t + 4 + k * 4..t + 8 + k * 4].copy_from_slice(&v.to_le_bytes());
        }
        for (k, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
            data[t + 20 + k * 4..t + 24 + k * 4].copy_from_slice(&v.to_le_bytes());
        }
        for (k, v) in [0.0f32, 0.0, 0.0, 1.0].iter().enumerate() {
            data[t + 32 + k * 4..t + 36 + k * 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    std::fs::write(dir.join("testv37.mdl"), &data).unwrap();
    std::fs::copy(
        "/tmp/opencode/oldtest/models/testv37/testv37.dx90.vtx",
        dir.join("testv37.dx90.vtx"),
    )
    .unwrap();
}

fn base() -> crowbar_rs::settings::Settings {
    let mut s = load_settings();
    s.out_qc = true;
    s.out_reference_smd = true;
    s.out_lod_smd = true;
    s.out_physics_smd = true;
    s.out_vta = true;
    s.out_bone_anim_smd = true;
    s.out_log = false;
    s.debug_info = false;
    s.debug_info_files = false;
    s.procedural_bones_vrd = true;
    s.declare_sequence_qci = false;
    s.group_into_qci = false;
    s.folder_for_each_model = false;
    s.prefix_file_names_with_model_name = true;
    s.use_non_valve_uv_conversion = false;
    s.qc_include_define_bone_lines = true;
    s.qc_only_changed_materials = true;
    s.remove_path_from_smd_materials = true;
    s
}

#[test]
fn vrd_declaresequence_group_folder_prefix_toggles() {
    let Some(src) = gen_v37() else { return; };
    let root = tmp_dir("main");
    let dir = root.join("model");
    std::fs::create_dir_all(&dir).unwrap();
    copy_fixture(&src, &dir, true);
    let mdl = dir.join("testv37.mdl");

    // VRD on: .vrd written with helper/trigger, QC references it.
    let out = root.join("vrd_on");
    let s = base();
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    let vrd = std::fs::read_to_string(out.join("testv37.vrd")).expect("vrd written");
    assert!(vrd.contains("<helper> Bip01_Pelvis"), "{}", vrd);
    assert!(vrd.contains("<basepos> 0 0 0"), "{}", vrd);
    assert!(vrd.contains("<trigger> 57.29578"), "{}", vrd);
    assert!(vrd.contains("1 2 3"), "{}", vrd);
    let qc = std::fs::read_to_string(out.join("testv37.qc")).unwrap();
    assert!(qc.contains("$proceduralbones \"testv37.vrd\""), "{}", qc);

    // VRD off: no .vrd file, QC still has $proceduralbones.
    let out = root.join("vrd_off");
    let mut s = base();
    s.procedural_bones_vrd = false;
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    assert!(!out.join("testv37.vrd").exists());
    let qc = std::fs::read_to_string(out.join("testv37.qc")).unwrap();
    assert!(qc.contains("$proceduralbones"), "{}", qc);

    // DeclareSequence QCI on/off.
    let out = root.join("declseq_on");
    let mut s = base();
    s.declare_sequence_qci = true;
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    let qci = std::fs::read_to_string(out.join("testv37_DeclareSequence.qci")).unwrap();
    assert!(qci.contains("$declaresequence \"idle\""), "{}", qci);
    let out = root.join("declseq_off");
    let mut s = base();
    s.declare_sequence_qci = false;
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    assert!(!out.join("testv37_DeclareSequence.qci").exists());

    // GroupIntoQciFiles: bone + animation QCI files and includes in QC.
    let out = root.join("group_on");
    let mut s = base();
    s.group_into_qci = true;
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    let bone_qci = std::fs::read_to_string(out.join("testv37_bone.qci")).unwrap();
    assert!(bone_qci.contains("$definebone \"ValveBiped.Bip01_Pelvis\""), "{}", bone_qci);
    let anim_qci = std::fs::read_to_string(out.join("testv37_animation.qci")).unwrap();
    assert!(anim_qci.contains("$animation \"idle\""), "{}", anim_qci);
    let qc = std::fs::read_to_string(out.join("testv37.qc")).unwrap();
    assert!(qc.contains("$include \"testv37_bone.qci\""), "{}", qc);
    assert!(qc.contains("$include \"testv37_animation.qci\""), "{}", qc);
    assert!(!qc.contains("$definebone"), "{}", qc);
    assert!(!qc.contains("$animation \"idle\""), "{}", qc);
    let out = root.join("group_off");
    let mut s = base();
    s.group_into_qci = false;
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    assert!(!out.join("testv37_bone.qci").exists());
    let qc = std::fs::read_to_string(out.join("testv37.qc")).unwrap();
    assert!(qc.contains("$definebone"), "{}", qc);

    // FolderForEachModel on/off.
    let out = root.join("folder_on");
    let mut s = base();
    s.folder_for_each_model = true;
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    assert!(out.join("testv37/testv37.qc").is_file());
    assert!(out.join("testv37/testv37_body.smd").is_file());
    assert!(!out.join("testv37.qc").exists());
    let out = root.join("folder_off");
    let s = base();
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    assert!(out.join("testv37.qc").is_file());
    assert!(!out.join("testv37/testv37.qc").exists());

    // PrefixFileNamesWithModelName off: body.smd instead of
    // testv37_body.smd (SourceFileNamesModule naming); on keeps prefix.
    let out = root.join("prefix_off");
    let mut s = base();
    s.prefix_file_names_with_model_name = false;
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    assert!(out.join("body.smd").is_file());
    assert!(!out.join("testv37_body.smd").exists());
    let qc = std::fs::read_to_string(out.join("testv37.qc")).unwrap();
    assert!(qc.contains("studio \"body.smd\""), "{}", qc);
    let out = root.join("prefix_on");
    let s = base();
    decompile_model_with_settings(&mdl, &out, &s).unwrap();
    assert!(out.join("testv37_body.smd").is_file());

    // NonValve UV conversion toggle: normalized modern VVD UVs make no
    // numeric difference, both runs must produce identical SMDs.
    let out_on = root.join("uv_on");
    let mut s = base();
    s.use_non_valve_uv_conversion = true;
    decompile_model_with_settings(&mdl, &out_on, &s).unwrap();
    let out_off = root.join("uv_off");
    decompile_model_with_settings(&mdl, &out_off, &base()).unwrap();
    assert_eq!(
        std::fs::read(out_on.join("testv37_body.smd")).unwrap(),
        std::fs::read(out_off.join("testv37_body.smd")).unwrap()
    );
    let _ = std::fs::remove_dir_all(&root);
}
