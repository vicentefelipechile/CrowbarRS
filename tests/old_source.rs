use std::path::PathBuf;

fn ensure_fixture() -> Option<PathBuf> {
    let root = PathBuf::from("/tmp/opencode/oldtest/models/testv37/testv37.mdl");
    if root.exists() {
        return Some(root);
    }
    let gen = PathBuf::from("/tmp/opencode/oldtest/gen_v37.py");
    if !gen.exists() {
        return None;
    }
    let status = std::process::Command::new("python3").arg(&gen).status().ok()?;
    if status.success() && root.exists() {
        Some(root)
    } else {
        None
    }
}

#[test]
fn old_source_v27_v30_parse_and_decompile() {
    let gen = PathBuf::from("/tmp/opencode/oldtest/gen_old_low.py");
    if !gen.exists() {
        return;
    }
    let _ = std::process::Command::new("python3").arg(&gen).status();
    for ver in [27, 28, 29, 30] {
        let name = format!("testv{ver}");
        let mdl_path = PathBuf::from(&format!(
            "/tmp/opencode/oldtest/models/{}/{}.mdl",
            name, name
        ));
        if !mdl_path.exists() {
            continue;
        }
        let data = std::fs::read(&mdl_path).unwrap();
        let mdl = crowbar_rs::mdl::Mdl::parse(&data).unwrap();
        assert_eq!(mdl.version, ver);
        assert_eq!(mdl.checksum, 0x12345678);
        assert_eq!(mdl.bones.len(), 2, "v{}", ver);
        assert_eq!(mdl.bones[0].name, "ValveBiped.Bip01_Pelvis");
        assert_eq!(mdl.bones[1].name, "ValveBiped.Bip01_Spine");
        assert_eq!(mdl.bones[1].parent, 0);
        assert_eq!(mdl.bones[1].pos, [0.0, 5.0, 10.0]);
        assert_eq!(mdl.bones[0].rot_scale, [0.01, 0.01, 0.01]);
        assert_eq!(mdl.surface_prop, "default");
        assert_eq!(mdl.textures, vec!["test/flat".to_string()]);
        assert_eq!(mdl.texture_paths, vec![format!("models/{}/", name)]);
        assert_eq!(mdl.body_parts.len(), 1, "v{}", ver);
        assert_eq!(mdl.body_parts[0].name, "body");
        assert_eq!(mdl.body_parts[0].models[0].vertex_count, 3);
        assert_eq!(mdl.legacy_vertices.len(), 3, "v{}", ver);
        let v1 = &mdl.legacy_vertices[1];
        assert_eq!(v1.pos, [10.0, 0.0, 0.0], "v{}", ver);
        assert_eq!(v1.normal, [0.0, 0.0, 1.0], "v{}", ver);
        assert_eq!(v1.uv, [1.0, 0.0], "v{}", ver);
        assert_eq!(v1.weights, [1.0, 0.0, 0.0], "v{}", ver);
        assert_eq!(v1.bones, [0, 0, 0], "v{}", ver);
        assert_eq!(v1.bone_count, 1, "v{}", ver);
        assert_eq!(mdl.sequences, vec!["idle".to_string()]);
        assert_eq!(mdl.seq_details[0].activity_name, "ACT_IDLE");
        assert_eq!(mdl.seq_details[0].anim_indexes, vec![0i16]);
        assert_eq!(mdl.animations.len(), 1);
        let a = &mdl.animations[0];
        assert_eq!(a.name, "test_anim");
        assert_eq!(a.frame_count, 2);
        let legacy = a.legacy.as_ref().expect("legacy anim");
        assert_eq!(legacy.bones.len(), 2);
        assert_eq!(legacy.bones[0].values[0], vec![0x0202, 10, 20]);
        assert_eq!(legacy.bones[0].values[3], vec![0x0202, 0, 50]);

        let out = std::env::temp_dir().join(format!(
            "crowbar_rs-oldv{}-out-{}",
            ver,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&out);
        crowbar_rs::decompile::decompile_model(&mdl_path, &out).unwrap();
        let qc = std::fs::read_to_string(out.join(format!("{}.qc", name))).unwrap();
        assert!(qc.contains(&format!("$modelname \"{}\\{}.mdl\"", name, name)), "v{}: {}", ver, qc);
        assert!(qc.contains("$bodygroup \"body\""), "v{}: {}", ver, qc);
        assert_eq!(
            qc.matches(&format!("$animation \"idle\" \"{}_anims/test_anim.smd\"", name))
                .count(),
            1,
            "v{}: {}",
            ver,
            qc
        );
        let refsmd = std::fs::read_to_string(out.join(format!("{}_body.smd", name))).unwrap();
        assert!(refsmd.contains("0 \"ValveBiped.Bip01_Pelvis\" -1"));
        assert!(refsmd.contains("1 \"ValveBiped.Bip01_Spine\" 0"));
        assert!(refsmd.contains("0 0.000000 0.000000 0.000000"), "v{}", ver);
        assert!(refsmd.contains("0 10.000000 0.000000 0.000000"), "v{}", ver);
        assert!(refsmd.contains("0 0.000000 10.000000 0.000000"), "v{}", ver);
        assert_eq!(refsmd.matches("1 0 1.000000").count(), 3, "v{}", ver);
        let anim =
            std::fs::read_to_string(out.join(format!("{}_anims/test_anim.smd", name))).unwrap();
        assert!(
            anim.contains("0  0.000000 -10.000000 0.000000  0.000000 0.000000 -1.570796"),
            "v{}: {}",
            ver,
            anim
        );
        assert!(
            anim.contains("0  0.000000 -20.000000 0.000000  0.500000 0.000000 -1.570796"),
            "v{}: {}",
            ver,
            anim
        );
        assert_eq!(anim.matches("1  0.000000 5.000000 10.000000").count(), 2);
        let _ = std::fs::remove_dir_all(&out);
    }
}

#[test]
fn qc_flags_eyeposition_and_texturegroup() {
    let gen = PathBuf::from("/tmp/opencode/oldtest/gen_v37.py");
    if gen.exists() {
        let _ = std::process::Command::new("python3").arg(&gen).status();
    }
    let src = PathBuf::from("/tmp/opencode/oldtest/models/testv37/testv37.mdl");
    if !src.exists() {
        return;
    }
    let mut data = std::fs::read(&src).unwrap();
    // v37 header: eye position at 80, flags at 152, skin fields at
    // 240 (referenceCount), 244 (familyCount), 248 (skinOffset).
    data[80..84].copy_from_slice(&1.0f32.to_le_bytes());
    data[84..88].copy_from_slice(&2.0f32.to_le_bytes());
    data[88..92].copy_from_slice(&3.0f32.to_le_bytes());
    let flags: i32 = 4 | 0x200 | 0x40000 | 0x20000 | 0x800 | 0x1000;
    data[152..156].copy_from_slice(&flags.to_le_bytes());
    let skin_off: u32 = 2460;
    data[240..244].copy_from_slice(&1i32.to_le_bytes());
    data[244..248].copy_from_slice(&1i32.to_le_bytes());
    data[248..252].copy_from_slice(&skin_off.to_le_bytes());
    data[2460..2462].copy_from_slice(&0i16.to_le_bytes());

    let dir = std::env::temp_dir().join(format!("crowbar_rs-skins-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mdl_path = dir.join("testskins.mdl");
    std::fs::write(&mdl_path, &data).unwrap();
    let vtx = std::fs::read("/tmp/opencode/oldtest/models/testv37/testv37.dx90.vtx").unwrap();
    std::fs::write(dir.join("testskins.dx90.vtx"), &vtx).unwrap();
    let out = dir.join("out");
    let mut settings = crowbar_rs::settings::load_settings();
    // Single skin family: emit texturegroup only with the "all
    // skin families" option off (++ default keeps only changed
    // materials and omits single-family groups).
    settings.qc_only_changed_materials = false;
    crowbar_rs::decompile::decompile_model_with_settings(&mdl_path, &out, &settings).unwrap();
    let qc = std::fs::read_to_string(out.join("testskins.qc")).unwrap();
    for expect in [
        "$eyeposition 2 -1 3",
        "$opaque",
        "$obsolete",
        "$casttextureshadows",
        "$donotcastshadows",
        "$noforcedfade",
        "$forcephonemecrossfade",
        "$texturegroup \"skinfamilies\"",
        "\"test/flat\"",
    ] {
        assert!(qc.contains(expect), "missing {:?} in:\n{}", expect, qc);
    }
    assert!(!qc.contains("$mostlyopaque"), "{}", qc);
    assert!(!qc.contains("$ambientboost"), "v37 has no ambientboost flag: {}", qc);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn old_source_v32_v36_v31_parse_and_decompile() {
    let gen = PathBuf::from("/tmp/opencode/oldtest/gen_old.py");
    if gen.exists() {
        let _ = std::process::Command::new("python3").arg(&gen).status();
    }
    for ver in [32, 36, 31] {
        let name = format!("testv{ver}");
        let mdl_path = PathBuf::from(&format!(
            "/tmp/opencode/oldtest/models/{}/{}.mdl",
            name, name
        ));
        if !mdl_path.exists() {
            continue;
        }
        let data = std::fs::read(&mdl_path).unwrap();
        let mdl = crowbar_rs::mdl::Mdl::parse(&data).unwrap();
        assert_eq!(mdl.version, ver);
        assert_eq!(mdl.bones.len(), 2, "v{}", ver);
        assert_eq!(mdl.bones[0].name, "ValveBiped.Bip01_Pelvis");
        assert_eq!(mdl.bones[1].parent, 0);
        assert_eq!(mdl.bones[1].pos, [0.0, 5.0, 10.0]);
        assert_eq!(mdl.surface_prop, "default");
        assert_eq!(mdl.body_parts.len(), 1, "v{}", ver);
        assert_eq!(mdl.body_parts[0].name, "body");
        assert_eq!(mdl.body_parts[0].models[0].vertex_count, 3);
        assert_eq!(mdl.legacy_vertices.len(), 3, "v{}", ver);
        assert_eq!(mdl.legacy_vertices[1].pos, [10.0, 0.0, 0.0]);
        assert_eq!(mdl.sequences, vec!["idle".to_string()]);
        assert_eq!(mdl.seq_details[0].activity_name, "ACT_IDLE");
        assert_eq!(mdl.animations.len(), 1);
        let a = &mdl.animations[0];
        assert_eq!(a.name, "test_anim");
        assert_eq!(a.frame_count, 2);
        let legacy = a.legacy.as_ref().expect("legacy anim");
        assert_eq!(legacy.bones.len(), 2);
        assert_eq!(legacy.bones[0].values[0], vec![0x0202, 10, 20]);
        assert_eq!(legacy.bones[0].values[3], vec![0x0202, 0, 50]);

        let out = std::env::temp_dir().join(format!(
            "crowbar_rs-oldv{}-out-{}",
            ver,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&out);
        crowbar_rs::decompile::decompile_model(&mdl_path, &out).unwrap();
        let qc = std::fs::read_to_string(out.join(format!("{}.qc", name))).unwrap();
        assert!(qc.contains(&format!("$modelname \"{}\\{}.mdl\"", name, name)), "v{}: {}", ver, qc);
        assert!(qc.contains("$bodygroup \"body\""), "v{}: {}", ver, qc);
        assert_eq!(
            qc.matches(&format!("$animation \"idle\" \"{}_anims/test_anim.smd\"", name))
                .count(),
            1,
            "v{}: {}",
            ver,
            qc
        );
        let refsmd = std::fs::read_to_string(out.join(format!("{}_body.smd", name))).unwrap();
        assert!(refsmd.contains("0 \"ValveBiped.Bip01_Pelvis\" -1"));
        assert!(refsmd.contains("0 10.000000 0.000000 0.000000"), "v{}", ver);
        assert_eq!(refsmd.matches("1 0 1.000000").count(), 3, "v{}", ver);
        let anim =
            std::fs::read_to_string(out.join(format!("{}_anims/test_anim.smd", name))).unwrap();
        assert!(
            anim.contains("0  0.000000 -10.000000 0.000000  0.000000 0.000000 -1.570796"),
            "v{}: {}",
            ver,
            anim
        );
        assert!(
            anim.contains("0  0.000000 -20.000000 0.000000  0.500000 0.000000 -1.570796"),
            "v{}: {}",
            ver,
            anim
        );
        assert_eq!(anim.matches("1  0.000000 5.000000 10.000000").count(), 2);
        let _ = std::fs::remove_dir_all(&out);
    }
}

#[test]
fn old_source_v37_parse_and_decompile() {
    let Some(mdl_path) = ensure_fixture() else {
        return;
    };
    let data = std::fs::read(&mdl_path).unwrap();
    let mdl = crowbar_rs::mdl::Mdl::parse(&data).unwrap();
    assert_eq!(mdl.version, 37);
    assert_eq!(mdl.bones.len(), 2);
    assert_eq!(mdl.bones[0].name, "ValveBiped.Bip01_Pelvis");
    assert_eq!(mdl.bones[1].name, "ValveBiped.Bip01_Spine");
    assert_eq!(mdl.bones[1].parent, 0);
    assert_eq!(mdl.bones[1].pos, [0.0, 5.0, 10.0]);
    assert_eq!(mdl.bones[0].rot_scale, [0.01, 0.01, 0.01]);
    assert_eq!(mdl.surface_prop, "default");
    assert_eq!(mdl.textures, vec!["test/flat".to_string()]);
    assert_eq!(mdl.texture_paths, vec!["models/testv37/".to_string()]);
    assert_eq!(mdl.body_parts.len(), 1);
    assert_eq!(mdl.body_parts[0].name, "body");
    assert_eq!(mdl.body_parts[0].models.len(), 1);
    let m = &mdl.body_parts[0].models[0];
    assert_eq!(m.name, "body");
    assert_eq!(m.vertex_count, 3);
    assert_eq!(m.mesh_materials, vec![0]);
    assert_eq!(mdl.legacy_vertices.len(), 3);
    assert_eq!(mdl.legacy_vertices[1].pos, [10.0, 0.0, 0.0]);
    assert_eq!(mdl.legacy_vertices[2].normal, [0.0, 0.0, 1.0]);
    assert_eq!(mdl.sequences, vec!["idle".to_string()]);
    assert_eq!(mdl.seq_details[0].activity_name, "ACT_IDLE");
    assert_eq!(mdl.seq_details[0].anim_indexes, vec![0i16]);
    assert_eq!(mdl.animations.len(), 1);
    let a = &mdl.animations[0];
    assert_eq!(a.name, "test_anim");
    assert_eq!(a.frame_count, 2);
    let legacy = a.legacy.as_ref().expect("legacy anim");
    assert_eq!(legacy.bones.len(), 2);
    assert_eq!(legacy.bones[0].flags, 3);
    assert_eq!(legacy.bones[0].values[0], vec![0x0202, 10, 20]);
    assert_eq!(legacy.bones[0].values[3], vec![0x0202, 0, 50]);
    assert_eq!(legacy.bones[1].flags, 1);

    // VTX v6 companion: one model/LOD/mesh with 3 vertices and one triangle.
    let vtx_path = mdl_path.with_file_name("testv37.dx90.vtx");
    let vtx_data = std::fs::read(&vtx_path).unwrap();
    let vtx = crowbar_rs::vtx::parse06(&vtx_data).unwrap();
    assert_eq!(vtx.len(), 1);
    let tris = &vtx[0][0].lods[0].meshes[0].tris;
    // Crowbar++ writes VTX triangle indices in k, k+2, k+1 order.
    assert_eq!(tris, &vec![[0u32, 2, 1]]);

    // Full decompile: QC + reference SMD + legacy animation SMD.
    let out = std::env::temp_dir().join(format!(
        "crowbar_rs-oldv37-out-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&out);
    crowbar_rs::decompile::decompile_model(&mdl_path, &out).unwrap();
    let qc = std::fs::read_to_string(out.join("testv37.qc")).unwrap();
    assert!(qc.contains("$modelname \"testv37\\testv37.mdl\""), "{}", qc);
    assert!(qc.contains("$bodygroup \"body\""), "{}", qc);
    assert!(qc.contains("$cdmaterials \"models\\testv37\\\""), "{}", qc);
    assert!(qc.contains("$surfaceprop \"default\""), "{}", qc);
    assert!(
        qc.contains("$animation \"idle\" \"testv37_anims/test_anim.smd\""),
        "{}",
        qc
    );
    let refsmd = std::fs::read_to_string(out.join("testv37_body.smd")).unwrap();
    assert!(refsmd.contains("0 \"ValveBiped.Bip01_Pelvis\" -1"), "{}", refsmd);
    assert!(refsmd.contains("1 \"ValveBiped.Bip01_Spine\" 0"), "{}", refsmd);
    assert!(refsmd.contains("1  0.000000 5.000000 10.000000"), "{}", refsmd);
    assert!(refsmd.contains("0 10.000000 0.000000 0.000000"), "{}", refsmd);
    assert!(refsmd.contains("0 0.000000 10.000000 0.000000"), "{}", refsmd);
    assert_eq!(refsmd.matches("1 0 1.000000").count(), 3, "{}", refsmd);

    let anim = std::fs::read_to_string(out.join("testv37_anims/test_anim.smd")).unwrap();
    // Frame 0: animated X position 10 (scale 1), root adjustment (y, -x).
    assert!(anim.contains("time 0"), "{}", anim);
    assert!(anim.contains("0  0.000000 -10.000000 0.000000  0.000000 0.000000 -1.570796"), "{}", anim);
    // Frame 1: X position 20, animated X rotation 50*0.01 = 0.5 rad.
    assert!(anim.contains("time 1"), "{}", anim);
    assert!(anim.contains("0  0.000000 -20.000000 0.000000  0.500000 0.000000 -1.570796"), "{}", anim);
    // Bone 1 constant position from the bone record on every frame.
    assert_eq!(anim.matches("1  0.000000 5.000000 10.000000").count(), 2, "{}", anim);

    let _ = std::fs::remove_dir_all(&out);
}
