use crowbar_rs::decompile::{changed_skin_families, decompile_model_with_settings};
use crowbar_rs::settings::load_settings;
use std::path::PathBuf;

fn fixture_dir(tag: &str) -> Option<PathBuf> {
    let gen = PathBuf::from("/tmp/opencode/oldtest/gen_v37.py");
    if gen.exists() {
        let _ = std::process::Command::new("python3").arg(&gen).status();
    }
    let src = PathBuf::from("/tmp/opencode/oldtest/models/testv37/testv37.mdl");
    if !src.exists() {
        return None;
    }
    let dir = std::env::temp_dir().join(format!("crowbar_rs-qtog-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // Add one skin family [0] (skin fields at v37 header offsets
    // 240/244/248; table placed in free space at 2460).
    let mut data = std::fs::read(&src).unwrap();
    data[240..244].copy_from_slice(&1i32.to_le_bytes());
    data[244..248].copy_from_slice(&1i32.to_le_bytes());
    data[248..252].copy_from_slice(&2460u32.to_le_bytes());
    data[2460..2462].copy_from_slice(&0i16.to_le_bytes());
    std::fs::write(dir.join("testv37.mdl"), &data).unwrap();
    std::fs::copy(
        "/tmp/opencode/oldtest/models/testv37/testv37.dx90.vtx",
        dir.join("testv37.dx90.vtx"),
    )
    .unwrap();
    Some(dir)
}

fn base_settings() -> crowbar_rs::settings::Settings {
    let mut s = load_settings();
    s.out_qc = true;
    s.out_reference_smd = true;
    s.out_bone_anim_smd = true;
    s.out_log = false;
    s.debug_info = false;
    s.debug_info_files = false;
    s.remove_path_from_smd_materials = true;
    s.qc_only_changed_materials = true;
    s.qc_include_define_bone_lines = true;
    s.mixed_case = false;
    s
}

#[test]
fn remove_path_definebone_and_debug_info_toggles() {
    let Some(dir) = fixture_dir("main") else {
        return;
    };
    let mdl = dir.join("testv37.mdl");

    // Defaults: RemovePath on, DefineBone lines on, DebugInfo off.
    let out = dir.join("defaults");
    decompile_model_with_settings(&mdl, &out, &base_settings()).unwrap();
    let qc = std::fs::read_to_string(out.join("testv37.qc")).unwrap();
    let smd = std::fs::read_to_string(out.join("testv37_body.smd")).unwrap();
    assert!(smd.contains("triangles\nflat\n"), "SMD should use basename material:\n{}", smd);
    assert!(!smd.contains("test\\flat"), "{}", smd);
    assert!(qc.contains("$cdmaterials \"test\\\""), "dir moved to cdmaterials:\n{}", qc);
    assert!(qc.contains("$definebone \"ValveBiped.Bip01_Pelvis\" \"\""), "{}", qc);
    assert!(
        qc.contains("$definebone \"ValveBiped.Bip01_Spine\" \"ValveBiped.Bip01_Pelvis\" 0 5 10"),
        "{}",
        qc
    );
    assert!(!qc.contains("This list shows the VMT"), "{}", qc);
    assert!(!out.join("testv37 decompile-MDL.txt").exists());

    // Keep material path + no definebone lines + debug info files.
    let out2 = dir.join("changed");
    let mut s = base_settings();
    s.remove_path_from_smd_materials = false;
    s.qc_include_define_bone_lines = false;
    s.debug_info_files = true;
    decompile_model_with_settings(&mdl, &out2, &s).unwrap();
    let qc2 = std::fs::read_to_string(out2.join("testv37.qc")).unwrap();
    let smd2 = std::fs::read_to_string(out2.join("testv37_body.smd")).unwrap();
    assert!(smd2.contains("triangles\ntest\\flat\n"), "SMD should keep path:\n{}", smd2);
    assert!(!qc2.contains("$cdmaterials \"test\\\""), "{}", qc2);
    assert!(!qc2.contains("$definebone"), "{}", qc2);
    assert!(qc2.contains("This list shows the VMT"), "{}", qc2);
    assert!(qc2.contains("// \"flat.vmt\""), "{}", qc2);
    assert!(out2.join("testv37 decompile-MDL.txt").is_file());
    assert!(out2.join("testv37 decompile-VTX.txt").is_file());

    // Single skin family is omitted with OnlyChangedMaterials (default),
    // emitted when "all skin families" is selected.
    assert!(!qc.contains("$texturegroup"), "single family should be omitted:\n{}", qc);
    let out3 = dir.join("allfam");
    let mut s3 = base_settings();
    s3.qc_only_changed_materials = false;
    decompile_model_with_settings(&mdl, &out3, &s3).unwrap();
    let qc3 = std::fs::read_to_string(out3.join("testv37.qc")).unwrap();
    assert!(qc3.contains("$texturegroup \"skinfamilies\""), "{}", qc3);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn changed_skin_families_keeps_only_differing_columns() {
    let fams = vec![
        vec!["a".to_string(), "b".to_string(), "c".to_string()],
        vec!["a".to_string(), "b2".to_string(), "c".to_string()],
        vec!["a".to_string(), "b3".to_string(), "c".to_string()],
    ];
    let filtered = changed_skin_families(&fams);
    assert_eq!(
        filtered,
        vec![
            vec!["b".to_string()],
            vec!["b2".to_string()],
            vec!["b3".to_string()]
        ]
    );
    // Equal columns across all families are dropped entirely.
    let same = vec![
        vec!["a".to_string(), "b".to_string()],
        vec!["a".to_string(), "b".to_string()],
    ];
    assert!(changed_skin_families(&same).iter().all(|r| r.is_empty()));
}
