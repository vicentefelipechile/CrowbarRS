use std::path::PathBuf;

fn write_settings(dir: &std::path::Path, seqkv: bool) -> PathBuf {
    let p = dir.join("settings.txt");
    std::fs::write(
        &p,
        format!(
            "selected=0\nstricter=1\ndebuginfo=0\nanims_subfolder=1\nmixedcase=0\nseqkvsequence={}\nlastqc=\nsetup|GarrysMod||||4000||\n",
            if seqkv { 1 } else { 0 }
        ),
    )
    .unwrap();
    p
}

#[test]
fn seq_keyvalues_roundtrip_via_sequence_block() {
    let src = PathBuf::from("/tmp/opencode/tftest/models/testtf/model.mdl");
    if !src.exists() {
        return;
    }
    let dir = std::env::temp_dir().join(format!(
        "crowbar_rs-seqkv-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();

    // Option ON: real $sequence block carrying the keyvalues.
    let settings_on = write_settings(&dir, true);
    std::env::set_var("CROWBARRS_SETTINGS", &settings_on);
    let out_on = dir.join("on");
    crowbar_rs::decompile::decompile_model(&src, &out_on).unwrap();
    let qc_on = std::fs::read_to_string(out_on.join("model.qc")).unwrap();
    assert!(
        qc_on.contains("$sequence \"idle\""),
        "expected $sequence block:\n{}",
        qc_on
    );
    assert!(
        qc_on.contains("keyvalues"),
        "expected keyvalues block:\n{}",
        qc_on
    );
    assert!(
        qc_on.contains("\"mykey\" \"myvalue\""),
        "keyvalue pair lost:\n{}",
        qc_on
    );
    assert!(
        !qc_on.contains("$animation \"idle\""),
        "should not use $animation in sequence mode:\n{}",
        qc_on
    );

    // Option OFF (default): sequences with keyvalues also use the
    // studiomdl++-compatible single-line `$sequence` + keyvalues block
    // (no comment loss).
    let settings_off = write_settings(&dir, false);
    std::env::set_var("CROWBARRS_SETTINGS", &settings_off);
    let out_off = dir.join("off");
    crowbar_rs::decompile::decompile_model(&src, &out_off).unwrap();
    let qc_off = std::fs::read_to_string(out_off.join("model.qc")).unwrap();
    assert!(
        qc_off.contains("$sequence \"idle\" \"model_anims/idle.smd\" keyvalues"),
        "{}",
        qc_off
    );
    assert!(qc_off.contains("\"mykey\" \"myvalue\""), "{}", qc_off);
    assert!(
        !qc_off
            .lines()
            .any(|l| l.trim_start().starts_with("//") && l.contains("mykey")),
        "keyvalues must not be commented:\n{}",
        qc_off
    );
    assert!(
        !qc_off.contains("$animation \"idle\""),
        "{}",
        qc_off
    );

    std::env::remove_var("CROWBARRS_SETTINGS");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn studiomdlpp_compiles_and_keeps_sequence_keyvalues() {
    use crowbar_rs::settings::load_settings;
    use crowbar_rs::tools::{compile_qc_with_options, CompileOptions};
    let concha = std::path::Path::new(
        "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl",
    );
    let game = std::path::Path::new("/home/gmod/servidor/garrysmod");
    let studiomdl = std::path::Path::new(
        "/home/gmod/opencode-sandbox/model-tools/bin/studiomdl++",
    );
    if !concha.exists() || !game.exists() || !studiomdl.exists() {
        return;
    }
    let root = std::env::temp_dir().join(format!(
        "crowbar_rs-seqkv-smdl-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let src_dir = root.join("src");
    let mut s = load_settings();
    s.out_qc = true;
    s.out_reference_smd = true;
    s.out_lod_smd = false;
    s.out_physics_smd = true;
    s.out_vta = false;
    s.out_bone_anim_smd = true;
    s.out_texture_bmp = false;
    s.out_log = false;
    s.bone_anim_subfolder = true;
    s.prefix_file_names_with_model_name = true;
    s.seqkv_as_sequence = false;
    crowbar_rs::decompile::decompile_model_with_settings(concha, &src_dir, &s).unwrap();
    let qc_path = src_dir.join("concha.qc");
    let qc = std::fs::read_to_string(&qc_path).unwrap();
    let old_line = "$animation \"idle\" \"concha_anims/idle.smd\"";
    assert!(qc.contains(old_line), "{}", qc);
    // Use the exact single-line $sequence + keyvalues syntax emitted by
    // the QC writer for sequences with keyvalues.
    let new_block = "$sequence \"idle\" \"concha_anims/idle.smd\" keyvalues\n{\n\t\"mykey\" \"myvalue\"\n}";
    std::fs::write(&qc_path, qc.replace(old_line, new_block)).unwrap();
    let out_dir = root.join("compiled");
    std::fs::create_dir_all(&out_dir).unwrap();
    compile_qc_with_options(
        &qc_path,
        Some(game),
        Some(&out_dir),
        Some(studiomdl),
        &[],
        &CompileOptions::default(),
    )
    .unwrap();
    let compiled = out_dir.join("gbonn/concha.mdl");
    assert!(compiled.is_file(), "missing {:?}", compiled);
    let data = std::fs::read(&compiled).unwrap();
    let mdl = crowbar_rs::mdl::Mdl::parse(&data).unwrap();
    let kv = mdl
        .seq_details
        .iter()
        .map(|q| q.keyvalues.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        kv.contains("mykey") && kv.contains("myvalue"),
        "sequence keyvalues lost after studiomdl++ compile: {:?}",
        kv
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn decompile_and_studiomdlpp_roundtrip_real_sequence_keyvalues() {
    use crowbar_rs::settings::load_settings;
    use crowbar_rs::tools::{compile_qc_with_options, CompileOptions};
    let concha = std::path::Path::new(
        "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl",
    );
    let game = std::path::Path::new("/home/gmod/servidor/garrysmod");
    let studiomdl = std::path::Path::new(
        "/home/gmod/opencode-sandbox/model-tools/bin/studiomdl++",
    );
    if !concha.exists() || !game.exists() || !studiomdl.exists() {
        return;
    }
    let root = std::env::temp_dir().join(format!(
        "crowbar_rs-seqkv-e2e-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("models/gbonn");
    std::fs::create_dir_all(&dir).unwrap();
    for f in std::fs::read_dir(concha.parent().unwrap()).unwrap().flatten() {
        let name = f.file_name().to_string_lossy().to_string();
        if name.starts_with("concha.") {
            std::fs::copy(f.path(), dir.join(&name)).unwrap();
        }
    }
    // Inject a sequence keyvalues block into the concha MDL copy.
    let mdl_path = dir.join("concha.mdl");
    let mut data = std::fs::read(&mdl_path).unwrap();
    let mdl = crowbar_rs::mdl::Mdl::parse(&data).unwrap();
    let seq_base = mdl.seq_details[0].record_offset;
    let kv_abs = data.len();
    let mut kv_text = b"{\n\t\"mykey\" \"myvalue\"\n}\0".to_vec();
    let kv_len = kv_text.len() as i32;
    data.append(&mut kv_text);
    data[seq_base + 172..seq_base + 176]
        .copy_from_slice(&((kv_abs - seq_base) as i32).to_le_bytes());
    data[seq_base + 176..seq_base + 180].copy_from_slice(&kv_len.to_le_bytes());
    std::fs::write(&mdl_path, &data).unwrap();
    let patched = crowbar_rs::mdl::Mdl::parse(&data).unwrap();
    assert!(parsed_contains_kv(&patched));

    let src_dir = root.join("decompiled");
    let mut s = load_settings();
    s.out_qc = true;
    s.out_reference_smd = true;
    s.out_lod_smd = false;
    s.out_physics_smd = true;
    s.out_vta = false;
    s.out_bone_anim_smd = true;
    s.out_texture_bmp = false;
    s.out_log = false;
    s.bone_anim_subfolder = true;
    s.prefix_file_names_with_model_name = true;
    s.seqkv_as_sequence = false;
    crowbar_rs::decompile::decompile_model_with_settings(&mdl_path, &src_dir, &s).unwrap();
    let qc = std::fs::read_to_string(src_dir.join("concha.qc")).unwrap();
    assert!(
        qc.contains("$sequence \"idle\" \"concha_anims/idle.smd\" keyvalues"),
        "{}",
        qc
    );
    assert!(qc.contains("\"mykey\" \"myvalue\""), "{}", qc);
    assert!(!qc.contains("$animation \"idle\""), "{}", qc);

    let out_dir = root.join("compiled");
    std::fs::create_dir_all(&out_dir).unwrap();
    compile_qc_with_options(
        &src_dir.join("concha.qc"),
        Some(game),
        Some(&out_dir),
        Some(studiomdl),
        &[],
        &CompileOptions::default(),
    )
    .unwrap();
    let compiled = out_dir.join("gbonn/concha.mdl");
    let cdata = std::fs::read(&compiled).unwrap();
    let cmdl = crowbar_rs::mdl::Mdl::parse(&cdata).unwrap();
    assert!(
        parsed_contains_kv(&cmdl),
        "sequence keyvalues lost after studiomdl++ compile"
    );
    let _ = std::fs::remove_dir_all(&root);
}

fn parsed_contains_kv(mdl: &crowbar_rs::mdl::Mdl) -> bool {
    mdl.seq_details.iter().any(|q| {
        q.keyvalues.contains("mykey") && q.keyvalues.contains("myvalue")
    })
}
