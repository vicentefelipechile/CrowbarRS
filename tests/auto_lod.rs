use std::path::Path;

#[test]
fn auto_lod_compile_with_real_studiomdlpp() {
    use crowbar_rs::settings::load_settings;
    use crowbar_rs::tools::{compile_qc_with_options, CompileOptions};

    let concha = Path::new(
        "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl",
    );
    let game = Path::new("/home/gmod/servidor/garrysmod");
    let studiomdl =
        Path::new("/home/gmod/opencode-sandbox/model-tools/bin/studiomdl++");
    if !concha.exists() || !game.exists() || !studiomdl.exists() {
        return;
    }
    let root = std::env::temp_dir().join(format!(
        "crowbar_rs-autolod-real-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let src_dir = root.join("src");
    std::fs::create_dir_all(&src_dir).unwrap();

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
    let qc_before = std::fs::read_to_string(&qc_path).unwrap();
    assert!(qc_before.contains("Concha_Refence.smd"), "{}", qc_before);

    let out_dir = root.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let opts = CompileOptions {
        auto_lod: true,
        auto_lod_levels: 2,
        ..Default::default()
    };
    // Use a forward-slash modelname so out/gbonn is created consistently
    // on Linux (the compile helper also normalizes backslashes).
    let qc_fixed = qc_before.replace("gbonn\\concha.mdl", "gbonn/concha.mdl");
    std::fs::write(&qc_path, &qc_fixed).unwrap();
    let outcome = compile_qc_with_options(
        &qc_path,
        Some(game),
        Some(&out_dir),
        Some(studiomdl),
        &[],
        &opts,
    )
    .unwrap();
    assert_eq!(
        outcome.auto_lod_files.len(),
        2,
        "expected two generated LOD SMDs: {:?}",
        outcome.auto_lod_files
    );
    for f in &outcome.auto_lod_files {
        assert!(f.is_file(), "missing generated LOD {:?}", f);
        assert!(f
            .file_name()
            .unwrap()
            .to_string_lossy()
            .contains("_lod"));
    }
    // The source QC must be restored untouched after compilation.
    assert_eq!(
        std::fs::read_to_string(&qc_path).unwrap(),
        qc_fixed,
        "QC was modified by auto-LOD injection"
    );

    let compiled = out_dir.join("gbonn/concha.mdl");
    assert!(compiled.is_file(), "missing compiled model {:?}", compiled);
    let mdl = crowbar_rs::mdl::Mdl::parse(&std::fs::read(&compiled).unwrap()).unwrap();
    let vtx_path = out_dir.join("gbonn/concha.dx90.vtx");
    let vtx = crowbar_rs::vtx::parse_all(
        &std::fs::read(&vtx_path).unwrap(),
        (52..=59).contains(&mdl.version),
    )
    .unwrap();
    let max_lods = vtx
        .iter()
        .flatten()
        .map(|m| m.lods.len())
        .max()
        .unwrap_or(0);
    assert!(
        max_lods >= 3,
        "expected base + 2 LODs in compiled VTX, got {}",
        max_lods
    );
    let first = &vtx[0][0];
    let counts: Vec<usize> = first
        .lods
        .iter()
        .map(|l| l.meshes.iter().map(|m| m.tris.len()).sum::<usize>())
        .collect();
    assert!(
        counts.len() >= 3 && counts[0] > counts[1] && counts[1] > counts[2],
        "expected decreasing LOD triangle counts, got {:?}",
        counts
    );
    let _ = std::fs::remove_dir_all(&root);
}
