use crowbar_rs::settings::{
    load_settings, resolve_download_output, resolve_pack_output, resolve_unpack_output,
};
use std::path::{Path, PathBuf};

fn tmpdir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-paths-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn unpack_output_path_options() {
    let root = tmpdir("unpack");
    let pkg_dir = root.join("pkg");
    std::fs::create_dir_all(&pkg_dir).unwrap();
    let file = pkg_dir.join("addon.gma");
    std::fs::write(&file, b"x").unwrap();
    let mut s = load_settings();

    // SameFolder (default): package's folder for files, itself for folders.
    s.unpack_output_option = "same_folder".to_string();
    assert_eq!(resolve_unpack_output(&file, None, &s), pkg_dir);
    assert_eq!(resolve_unpack_output(&pkg_dir, None, &s), pkg_dir);
    let explicit = root.join("explicit");
    assert_eq!(
        resolve_unpack_output(&file, Some(&explicit), &s),
        explicit
    );

    // Subfolder (of package).
    s.unpack_output_option = "subfolder".to_string();
    s.unpack_output_subfolder_name = "unpacked test".to_string();
    assert_eq!(
        resolve_unpack_output(&file, None, &s),
        pkg_dir.join("unpacked test")
    );
    assert_eq!(
        resolve_unpack_output(&pkg_dir, None, &s),
        pkg_dir.join("unpacked test")
    );

    // Work folder (++ UnpackOutputFullPath).
    s.unpack_output_option = "work_folder".to_string();
    s.unpack_output_work_path = root.join("work").to_string_lossy().into_owned();
    assert_eq!(resolve_unpack_output(&file, None, &s), root.join("work"));

    // Game's addons folder from selected setup.
    s.unpack_output_option = "game_addons".to_string();
    s.setups.push(crowbar_rs::settings::GameSetup {
        name: "GMod".to_string(),
        game_dir: "/game/garrysmod".to_string(),
        ..Default::default()
    });
    s.selected_setup = s.setups.len() - 1;
    assert_eq!(
        resolve_unpack_output(&file, None, &s),
        PathBuf::from("/game/garrysmod/addons")
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn download_and_pack_output_path_options() {
    let root = tmpdir("dlpack");
    let mut s = load_settings();
    s.download_output_option = "work_folder".to_string();
    s.download_work_path = root.join("dlwork").to_string_lossy().into_owned();
    assert_eq!(resolve_download_output(&s), root.join("dlwork"));
    s.download_output_option = "documents_folder".to_string();
    let docs = resolve_download_output(&s);
    assert_eq!(docs.file_name().unwrap(), "Documents");

    let parent = root.join("pkgs");
    std::fs::create_dir_all(&parent).unwrap();
    s.pack_mode = "parent_folder".to_string();
    s.pack_output_option = "parent_folder".to_string();
    s.pack_output_parent_path = String::new();
    assert_eq!(resolve_pack_output(&parent, None, &s), parent);
    s.pack_output_parent_path = root.join("outparent").to_string_lossy().into_owned();
    assert_eq!(resolve_pack_output(&parent, None, &s), root.join("outparent"));
    s.pack_output_option = "work_folder".to_string();
    s.pack_work_path = root.join("packwork").to_string_lossy().into_owned();
    assert_eq!(resolve_pack_output(&parent, None, &s), root.join("packwork"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn pack_parent_folder_mode() {
    use crowbar_rs::tools::{pack_parent_folder_with_options, PackOptions};
    let root = tmpdir("packparent");
    let parent = root.join("parent");
    std::fs::create_dir_all(parent.join("addon_a/lua")).unwrap();
    std::fs::create_dir_all(parent.join("addon_b/lua")).unwrap();
    std::fs::write(parent.join("addon_a/lua/a.lua"), b"print('a')").unwrap();
    std::fs::write(parent.join("addon_b/lua/b.lua"), b"print('b')").unwrap();
    std::fs::write(parent.join("ignored.txt"), b"not a folder").unwrap();
    let out = root.join("out");
    let opts = PackOptions {
        options_text: "-custom".to_string(),
        ignore_whitelist_warnings: true,
        log_file: true,
        vpk_chunk_size: 0,
    };
    let produced = pack_parent_folder_with_options(&parent, &out, false, &opts).unwrap();
    assert_eq!(produced.len(), 2, "{:?}", produced);
    assert!(out.join("addon_a.gma").is_file());
    assert!(out.join("addon_b.gma").is_file());
    assert!(!out.join("ignored.gma").exists());
    let unpacked = root.join("unpacked_a");
    crowbar_rs::packages::gma_unpack(&out.join("addon_a.gma"), &unpacked).unwrap();
    assert_eq!(
        std::fs::read(unpacked.join("lua/a.lua")).unwrap(),
        b"print('a')"
    );
    let log = std::fs::read_to_string(out.join("pack-log.txt")).unwrap();
    assert!(log.contains("(ParentFolder mode)"), "{}", log);
    assert_eq!(log.matches("packed folder:").count(), 2, "{}", log);
    assert!(log.contains("options: -custom"), "{}", log);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn decompile_and_compile_output_path_options() {
    use crowbar_rs::settings::{resolve_compile_output, resolve_decompile_output};
    let root = tmpdir("dccomp");
    let model_dir = root.join("models");
    std::fs::create_dir_all(&model_dir).unwrap();
    let mdl = model_dir.join("thing.mdl");
    std::fs::write(&mdl, b"x").unwrap();
    let qc_dir = root.join("src");
    std::fs::create_dir_all(&qc_dir).unwrap();
    let qc = qc_dir.join("thing.qc");
    std::fs::write(&qc, b"x").unwrap();

    let mut s = load_settings();
    s.decompile_output_option = "work_folder".to_string();
    s.decompile_output_work_path = root.join("dcwork").to_string_lossy().into_owned();
    assert_eq!(resolve_decompile_output(&mdl, None, &s), root.join("dcwork"));

    s.decompile_output_option = "subfolder".to_string();
    s.decompile_output_subfolder_name = "decompiled test".to_string();
    assert_eq!(
        resolve_decompile_output(&mdl, None, &s),
        model_dir.join("decompiled test")
    );
    assert_eq!(
        resolve_decompile_output(&model_dir, None, &s),
        model_dir.join("decompiled test")
    );
    assert_eq!(
        resolve_decompile_output(&root.join("missing.mdl"), None, &s),
        root.join("dcwork")
    );
    let ex = root.join("explicit-dc");
    assert_eq!(resolve_decompile_output(&mdl, Some(&ex), &s), ex);

    // Compile: GameModelsFolder from -game override or selected setup.
    s.compile_output_option = "game_models_folder".to_string();
    let game = root.join("garrysmod");
    assert_eq!(
        resolve_compile_output(&qc, None, Some(&game), &s),
        game.join("models")
    );
    s.setups.push(crowbar_rs::settings::GameSetup {
        name: "GMod".to_string(),
        game_dir: "/srv/garrysmod".to_string(),
        ..Default::default()
    });
    s.selected_setup = s.setups.len() - 1;
    assert_eq!(
        resolve_compile_output(&qc, None, None, &s),
        PathBuf::from("/srv/garrysmod/models")
    );
    // Subfolder of QC input.
    s.compile_output_option = "subfolder".to_string();
    s.compile_output_subfolder_name = "compiled test".to_string();
    assert_eq!(
        resolve_compile_output(&qc, None, None, &s),
        qc_dir.join("compiled test")
    );
    assert_eq!(
        resolve_compile_output(&qc_dir, None, None, &s),
        qc_dir.join("compiled test")
    );
    assert_eq!(
        resolve_compile_output(&root.join("missing.qc"), None, None, &s),
        PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string()))
    );
    // Work folder and explicit.
    s.compile_output_option = "work_folder".to_string();
    s.compile_output_work_path = root.join("cwork").to_string_lossy().into_owned();
    assert_eq!(resolve_compile_output(&qc, None, None, &s), root.join("cwork"));
    assert_eq!(
        resolve_compile_output(&qc, Some(&ex), None, &s),
        ex
    );
    let _ = std::fs::remove_dir_all(&root);
}
