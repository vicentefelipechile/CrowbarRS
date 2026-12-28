use std::path::PathBuf;

#[test]
fn autodetect_fixture_library() {
    let root = std::env::temp_dir().join(format!(
        "crowbar_rs-autodetect-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let steamapps = root.join("steamapps");
    let gmod = steamapps.join("common/GarrysMod");
    let tf2 = steamapps.join("common/Team Fortress 2");
    for (dir, files) in [
        (
            gmod.join("garrysmod"),
            vec!["gameinfo.txt"],
        ),
        (tf2.join("tf"), vec!["gameinfo.txt"]),
    ] {
        std::fs::create_dir_all(&dir).unwrap();
        for f in files {
            std::fs::write(dir.join(f), b"GameInfo").unwrap();
        }
    }
    for base in [&gmod, &tf2] {
        std::fs::create_dir_all(base.join("bin")).unwrap();
        std::fs::write(base.join("bin/studiomdl.exe"), b"").unwrap();
    }
    std::fs::create_dir_all(&steamapps).unwrap();
    std::fs::write(
        steamapps.join("appmanifest_4000.acf"),
        "\"AppState\"\n{\n\t\"appid\"\t\t\"4000\"\n\t\"name\"\t\t\"Garry's Mod\"\n\t\"installdir\"\t\t\"GarrysMod\"\n}\n",
    )
    .unwrap();
    std::fs::write(
        steamapps.join("appmanifest_440.acf"),
        "\"AppState\"\n{\n\t\"appid\"\t\t\"440\"\n\t\"name\"\t\t\"Team Fortress 2\"\n\t\"installdir\"\t\t\"Team Fortress 2\"\n}\n",
    )
    .unwrap();

    let libs = vec![root.to_string_lossy().into_owned()];
    let detected = crowbar_rs::settings::autodetect_from_libraries(&libs);
    assert_eq!(detected.len(), 2, "detected: {:?}", detected.iter().map(|g| &g.app_id).collect::<Vec<_>>());

    let gmod_hit = detected.iter().find(|g| g.app_id == "4000").unwrap();
    assert!(gmod_hit.game_dir.ends_with("garrysmod"), "{:?}", gmod_hit.game_dir);
    assert_eq!(
        gmod_hit.studiomdl.file_name().unwrap().to_string_lossy(),
        "studiomdl.exe"
    );
    assert_eq!(gmod_hit.name, "Garry's Mod");

    let tf2_hit = detected.iter().find(|g| g.app_id == "440").unwrap();
    assert!(tf2_hit.game_dir.ends_with("tf"), "{:?}", tf2_hit.game_dir);

    // Flat dedicated-server layout: manifest in <root>/steamapps,
    // gameinfo in <root>/garrysmod, installdir named differently.
    let flat = root.join("flatserver");
    std::fs::create_dir_all(flat.join("steamapps")).unwrap();
    std::fs::create_dir_all(flat.join("garrysmod")).unwrap();
    std::fs::write(flat.join("garrysmod/gameinfo.txt"), b"GameInfo").unwrap();
    std::fs::write(
        flat.join("steamapps/appmanifest_4020.acf"),
        "\"AppState\"\n{\n\t\"appid\"\t\t\"4020\"\n\t\"name\"\t\t\"Garry's Mod Dedicated Server\"\n\t\"installdir\"\t\t\"GarrysModDS\"\n}\n",
    )
    .unwrap();
    let detected_flat =
        crowbar_rs::settings::autodetect_from_libraries(&[flat.to_string_lossy().into_owned()]);
    assert_eq!(detected_flat.len(), 1, "flat: {:?}", detected_flat);
    assert_eq!(detected_flat[0].app_id, "4020");
    assert!(
        detected_flat[0].game_dir.ends_with("garrysmod"),
        "{:?}",
        detected_flat[0].game_dir
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = PathBuf::new();
}
