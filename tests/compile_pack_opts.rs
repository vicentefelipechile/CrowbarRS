use crowbar_rs::tools::{
    compile_qc_with_options, pack_package_with_options, CompileOptions, PackOptions,
};
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-cpopts-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[cfg(unix)]
#[test]
fn compile_options_args_log_and_definebones() {
    use std::os::unix::fs::PermissionsExt;
    let root = tmpdir("compile");
    let qc = root.join("test.qc");
    std::fs::write(&qc, b"$modelname \"x.mdl\"").unwrap();
    let fake = root.join("fake-studiomdl");
    std::fs::write(
        &fake,
        "#!/bin/sh\nfor a in \"$@\"; do echo \"ARG:$a\"; done\necho '  $definebone \"b\" \"parent\" 0 0 0 0 0 0 0 0'\necho '  $definebone \"c\" \"b\" 1 2 3 0 0 0 0 0'\necho 'normal output'\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake, perms).unwrap();

    let opts = CompileOptions {
        options_text: "-foo \"bar baz\" -quiet".to_string(),
        nop4: true,
        verbose: true,
        log_file: true,
        define_bones: true,
        define_bones_create_file: true,
        define_bones_overwrite_qci: false,
        define_bones_modify_qc: false,
        qci_file_name: "MyBones".to_string(),
        auto_lod: false,
        auto_lod_levels: 2,
        auto_lod_distances: crowbar_rs::autolod::default_lod_distances(),
    };
    let out = compile_qc_with_options(&qc, None, None, Some(&fake), &[], &opts).unwrap();
    for expect in [
        "ARG:-foo",
        "ARG:bar baz",
        "ARG:-quiet",
        "ARG:-nop4",
        "ARG:-verbose",
        "normal output",
    ] {
        assert!(out.output.contains(expect), "missing {:?}:\n{}", expect, out.output);
    }
    // The QC path is passed as the last argument.
    assert!(
        out.output.contains(&format!("ARG:{}", qc.to_string_lossy())),
        "{}",
        out.output
    );
    // DefineBones QCI extracted from compiler output.
    let qci = out.qci_path.expect("qci path");
    assert_eq!(qci.file_name().unwrap(), "MyBones.qci");
    let qci_text = std::fs::read_to_string(&qci).unwrap();
    assert!(qci_text.contains("$definebone \"b\" \"parent\""), "{}", qci_text);
    assert!(qci_text.contains("$definebone \"c\" \"b\""), "{}", qci_text);
    assert_eq!(qci_text.lines().count(), 2, "{}", qci_text);
    // Compile log written next to the QC.
    let log = out.log_path.expect("log path");
    assert_eq!(log.file_name().unwrap(), "test compile-log.txt");
    let log_text = std::fs::read_to_string(&log).unwrap();
    assert!(log_text.contains("ARG:-nop4"), "{}", log_text);
    assert!(log_text.contains("ARG:-verbose"), "{}", log_text);
    assert!(log_text.contains("normal output"), "{}", log_text);

    // Without define_bones/log flags no extra files are produced.
    let opts2 = CompileOptions {
        options_text: String::new(),
        nop4: false,
        verbose: false,
        log_file: false,
        define_bones: false,
        define_bones_create_file: false,
        define_bones_overwrite_qci: false,
        define_bones_modify_qc: false,
        qci_file_name: String::new(),
        auto_lod: false,
        auto_lod_levels: 2,
        auto_lod_distances: crowbar_rs::autolod::default_lod_distances(),
    };
    let qc2 = root.join("plain.qc");
    std::fs::write(&qc2, b"x").unwrap();
    let out2 = compile_qc_with_options(&qc2, None, None, Some(&fake), &[], &opts2).unwrap();
    assert!(out2.qci_path.is_none());
    assert!(out2.log_path.is_none());
    assert!(!out2.output.contains("ARG:-nop4"), "{}", out2.output);
    assert!(!out2.output.contains("ARG:-verbose"), "{}", out2.output);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn pack_options_log_and_whitelist_warnings() {
    let root = tmpdir("pack");
    let src = root.join("addon");
    std::fs::create_dir_all(src.join("lua")).unwrap();
    std::fs::write(src.join("lua/a.lua"), b"print(1)").unwrap();
    std::fs::write(src.join("data.txt"), b"hello").unwrap();
    std::fs::write(src.join("art.psd"), b"psd").unwrap();

    let out1 = root.join("out1/addon.gma");
    let opts = PackOptions {
        options_text: "-custom \"two words\"".to_string(),
        ignore_whitelist_warnings: false,
        log_file: true,
        vpk_chunk_size: 0,
    };
    let n = pack_package_with_options(&src, &out1, false, &opts).unwrap();
    assert_eq!(n, 3);
    let log1 = std::fs::read_to_string(root.join("out1/pack-log.txt")).unwrap();
    assert!(log1.contains("options: -custom \"two words\""), "{}", log1);
    assert!(log1.contains("forwarded options: -custom two words"), "{}", log1);
    assert!(log1.contains("WARNING: file outside typical addon whitelist: art.psd"), "{}", log1);
    assert!(log1.contains("file: lua/a.lua"), "{}", log1);
    assert!(log1.contains("packed files: 3"), "{}", log1);

    // Ignore whitelist warnings: no warning lines in the log.
    let out2 = root.join("out2/addon.gma");
    let opts2 = PackOptions {
        options_text: "-other".to_string(),
        ignore_whitelist_warnings: true,
        log_file: true,
        vpk_chunk_size: 0,
    };
    pack_package_with_options(&src, &out2, false, &opts2).unwrap();
    let log2 = std::fs::read_to_string(root.join("out2/pack-log.txt")).unwrap();
    assert!(!log2.contains("WARNING:"), "{}", log2);
    assert!(log2.contains("options: -other"), "{}", log2);
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn compile_folder_modes() {
    use crowbar_rs::settings::load_settings;
    use crowbar_rs::tools::compile_folder_with_options;
    use std::os::unix::fs::PermissionsExt;
    let root = tmpdir("compilefolder");
    std::fs::create_dir_all(root.join("qcs/a/b")).unwrap();
    std::fs::write(root.join("qcs/top.qc"), b"$modelname \"top.mdl\"").unwrap();
    std::fs::write(root.join("qcs/a/a.qc"), b"$modelname \"a.mdl\"").unwrap();
    std::fs::write(root.join("qcs/a/b/b.qc"), b"$modelname \"b.mdl\"").unwrap();
    let fake = root.join("fake-studiomdl");
    std::fs::write(&fake, "#!/bin/sh\nexit 0\n").unwrap();
    let mut perms = std::fs::metadata(&fake).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake, perms).unwrap();
    let mut s = load_settings();
    s.compile_output_option = "subfolder".to_string();
    s.compile_output_subfolder_name = "compiled_out".to_string();
    s.compile_output_work_path = root.join("work").to_string_lossy().into_owned();
    s.setups.clear();
    let opts = CompileOptions {
        log_file: true,
        ..Default::default()
    };
    // Folder mode (non-recursive): only top.qc.
    let res = compile_folder_with_options(
        &root.join("qcs"),
        false,
        None,
        None,
        Some(&fake),
        &[],
        &opts,
        &s,
    )
    .unwrap();
    assert_eq!(res.len(), 1, "{:?}", res);
    assert!(root.join("qcs/top compile-log.txt").is_file());
    assert!(!root.join("qcs/a/a compile-log.txt").exists());
    // Folder and subfolders: 3 QC files, each output resolved per QC.
    let res = compile_folder_with_options(
        &root.join("qcs"),
        true,
        None,
        None,
        Some(&fake),
        &[],
        &opts,
        &s,
    )
    .unwrap();
    assert_eq!(res.len(), 3, "{:?}", res);
    assert!(root.join("qcs/top compile-log.txt").is_file());
    assert!(root.join("qcs/a/a compile-log.txt").is_file());
    assert!(root.join("qcs/a/b/b compile-log.txt").is_file());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn linux_modelname_slash_normalization() {
    use crowbar_rs::tools::normalize_modelname_slashes;
    let qc = "$modelname \"gbonn\\concha.mdl\"\n$bodygroup \"x\"\n{\n\tstudio \"sub\\thing.smd\"\n}\n";
    let fixed = normalize_modelname_slashes(qc).expect("should change");
    assert!(fixed.contains("$modelname \"gbonn/concha.mdl\""), "{}", fixed);
    // Other lines keep their backslashes.
    assert!(fixed.contains("studio \"sub\\thing.smd\""), "{}", fixed);
    assert!(normalize_modelname_slashes("$modelname \"a/b.mdl\"\n").is_none());
    let upper = normalize_modelname_slashes("$ModelName \"a\\b.mdl\"\n").unwrap();
    assert!(upper.contains("$ModelName \"a/b.mdl\""), "{}", upper);
}

#[cfg(unix)]
#[test]
fn definebones_create_overwrite_and_modify_qc() {
    use std::os::unix::fs::PermissionsExt;
    let root = tmpdir("dbflags");
    let qc = root.join("model.qc");
    std::fs::write(&qc, b"$modelname \"model.mdl\"\n").unwrap();
    let fake = root.join("fake-studiomdl");
    std::fs::write(
        &fake,
        "#!/bin/sh\necho '  $definebone \"b\" \"parent\" 0 0 0 0 0 0 0 0'\necho '  $definebone \"c\" \"b\" 1 2 3 0 0 0 0 0'\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake, perms).unwrap();

    // CreateFile off: no QCI written even though $definebone lines exist.
    let mut o = CompileOptions {
        define_bones: true,
        qci_file_name: "Bones".to_string(),
        ..Default::default()
    };
    let out = compile_qc_with_options(&qc, None, None, Some(&fake), &[], &o).unwrap();
    assert!(out.qci_path.is_none());
    assert!(!root.join("Bones.qci").exists());
    assert!(!std::fs::read_to_string(&qc).unwrap().contains("$include"));

    // CreateFile on + ModifyQc: QCI written and $include appended.
    o.define_bones_create_file = true;
    o.define_bones_modify_qc = true;
    let out = compile_qc_with_options(&qc, None, None, Some(&fake), &[], &o).unwrap();
    let qci = out.qci_path.unwrap();
    assert_eq!(qci, root.join("Bones.qci"));
    let qtext = std::fs::read_to_string(&qci).unwrap();
    assert_eq!(qtext.lines().count(), 2, "{}", qtext);
    let qc_text = std::fs::read_to_string(&qc).unwrap();
    assert!(qc_text.contains("$include \"Bones.qci\""), "{}", qc_text);

    // Existing QCI + Overwrite off: preflight fails before compiling.
    std::fs::write(&qci, b"old").unwrap();
    let err = compile_qc_with_options(&qc, None, None, Some(&fake), &[], &o)
        .unwrap_err()
        .to_string();
    assert!(err.contains("already exists"), "{}", err);
    // Overwrite on: replaces it.
    o.define_bones_overwrite_qci = true;
    let out = compile_qc_with_options(&qc, None, None, Some(&fake), &[], &o).unwrap();
    assert!(out.qci_path.is_some());
    assert_ne!(std::fs::read_to_string(&qci).unwrap(), "old");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn pack_settings_defaults_title_tags_and_multifile_vpk() {
    let root = tmpdir("packsettings");
    let settings = root.join("settings.txt");
    std::fs::write(
        &settings,
        "selected=0\npackgmatitle=SavedPackTitle\npackgmatags=Model, Prop\npackmultifilevpk=1\n",
    )
    .unwrap();
    let addon = root.join("addon");
    std::fs::create_dir_all(addon.join("lua")).unwrap();
    std::fs::write(addon.join("lua/x.lua"), b"print(1)").unwrap();

    // GMA: title/tags come from persisted AppSettings (PackGmaTitle/PackGmaItemTags).
    let gma = root.join("out.gma");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args(["pack", addon.to_str().unwrap(), gma.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let meta = crowbar_rs::tools::read_addon_json(&addon.join("addon.json")).unwrap();
    assert_eq!(meta.title, "SavedPackTitle");
    assert!(meta.type_name.eq_ignore_ascii_case("model"), "{}", meta.type_name);
    assert_eq!(meta.tags, vec!["Prop".to_string()]);

    // VPK: PackOptionMultiFileVpkIsChecked persisted as multi-file default.
    let vpk = root.join("out.vpk");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args(["pack", addon.to_str().unwrap(), vpk.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(root.join("out_dir.vpk").is_file(), "expected multi-file VPK dir archive");
    assert!(root.join("out_000.vpk").is_file(), "expected multi-file VPK sibling");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("sibling archives"), "{}", stdout);
    let _ = std::fs::remove_dir_all(&root);
}
