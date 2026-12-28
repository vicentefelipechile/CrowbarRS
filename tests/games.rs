use crowbar_rs::games::{
    content_extension, info_by_name, info_for_app, STEAM_APP_INFOS,
};
use crowbar_rs::tools::gma_destination_name;

#[test]
fn steam_app_infos_match_crowbar_profiles() {
    assert_eq!(STEAM_APP_INFOS.len(), 13);
    let ids: Vec<u32> = STEAM_APP_INFOS.iter().map(|g| g.app_id).collect();
    for expected in [
        266430u32, 362890, 355180, 238430, 1583720, 397680, 4000, 723390, 2158860, 550, 1012110,
        313240, 17500,
    ] {
        assert!(ids.contains(&expected), "missing app {}", expected);
    }
    let gmod = info_for_app(4000).unwrap();
    assert_eq!(gmod.name, "Garry's Mod");
    assert!(gmod.uses_steam_ugc);
    assert!(gmod.can_use_content_folder_or_file);
    assert_eq!(content_extension(4000), Some("gma"));
    // Type enum (9) + style checkboxes (9) + Addon.
    assert_eq!(gmod.tags.len(), 19);
    assert!(gmod.tags.contains(&"Model"));
    assert!(gmod.tags.contains(&"Server Content"));
    assert!(gmod.tags.contains(&"Build"));
    assert!(gmod.tags.contains(&"Addon"));
    // Tags from the per-game TagsUserControls.
    let l4d2 = info_for_app(550).unwrap();
    assert_eq!(l4d2.tags.len(), 50);
    assert!(l4d2.tags.contains(&"Campaigns") && l4d2.tags.contains(&"Survivors"));
    let contagion = info_for_app(238430).unwrap();
    assert!(contagion.tags.contains(&"Weapons (Model/Texture) "));
    let zps = info_for_app(17500).unwrap();
    assert!(zps.tags.contains(&"Characters Sounds"));
    let mc = info_for_app(1012110).unwrap();
    assert!(mc.tags.contains(&"Maps ( Port )"));
    // Profiles whose TagsUserControl has no tags stay empty.
    assert!(info_for_app(266430).unwrap().tags.is_empty());
    assert!(info_for_app(362890).unwrap().tags.len() == 6);
    assert!(info_for_app(2158860).unwrap().tags.len() == 6);
    assert!(info_for_app(4000).is_some());
    assert!(info_for_app(723390).unwrap().tags.len() == 5);
    assert!(info_for_app(313240).unwrap().tags.len() == 7);
    assert_eq!(info_for_app(397680).unwrap().tags.len(), 11);
    assert_eq!(info_for_app(355180).unwrap().tags.len(), 9);
    assert_eq!(info_for_app(1583720).unwrap().tags.len(), 9);
    assert_eq!(content_extension(550), Some("vpk"));
    assert_eq!(content_extension(238430), Some("vpk"));
    assert!(!info_for_app(550).unwrap().uses_steam_ugc);
    assert_eq!(info_by_name("left 4 dead 2").unwrap().app_id, 550);
    assert!(info_for_app(440).is_none());
}

#[test]
fn autodetect_uses_profile_name_without_manifest_name() {
    let root = std::env::temp_dir().join(format!(
        "crowbar_rs-games-autodetect-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let steamapps = root.join("steamapps");
    let l4d2 = steamapps.join("common/Left 4 Dead 2");
    std::fs::create_dir_all(l4d2.join("left4dead2")).unwrap();
    std::fs::write(l4d2.join("left4dead2/gameinfo.txt"), b"GameInfo").unwrap();
    std::fs::create_dir_all(&steamapps).unwrap();
    // No "name" key in the manifest: fall back to the ++ profile name.
    std::fs::write(
        steamapps.join("appmanifest_550.acf"),
        "\"AppState\"\n{\n\t\"appid\"\t\t\"550\"\n\t\"installdir\"\t\t\"Left 4 Dead 2\"\n}\n",
    )
    .unwrap();
    let detected =
        crowbar_rs::settings::autodetect_from_libraries(&[root.to_string_lossy().into_owned()]);
    assert_eq!(detected.len(), 1);
    assert_eq!(detected[0].name, "Left 4 Dead 2");
    assert_eq!(detected[0].app_id, "550");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gmod_single_gma_rename() {
    assert_eq!(gma_destination_name(4000, 123456, "addon.gma", 1), "123456.gma");
    assert_eq!(gma_destination_name(4000, 123456, "addon.gma", 2), "addon.gma");
    assert_eq!(gma_destination_name(550, 123456, "addon.vpk", 1), "addon.vpk");
}
