use crowbar_rs::gameinfo::{
    backup_path, insert_game_search_path, restore_game_info_file, write_new_game_path,
};
use std::path::PathBuf;
use std::process::Command;

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-gi-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

const GAMEINFO: &str = "\"GameInfo\"\n{\n\tgame\t\t\t\"Test Game\"\n\tFileSystem\n\t{\n\t\tSteamAppId\t\t4000\n\t\tSearchPaths\n\t\t{\n\t\t\tGame\t\t\t\t|gameinfo_path|.\n\t\t\tGame\t\t\t\t|all_source_engine_paths|garrysmod\n\t\t\tplatform\t\t|all_source_engine_paths|platform\n\t\t}\n\t}\n}\n";

#[test]
fn insert_game_path_matches_crowbar() {
    let out = insert_game_search_path(GAMEINFO, "crowbar").expect("should insert");
    let expect = "\"GameInfo\"\n{\n\tgame\t\t\t\"Test Game\"\n\tFileSystem\n\t{\n\t\tSteamAppId\t\t4000\n\t\tSearchPaths\n\t\t{\n\t\t\tGame\t\t\t\tcrowbar\n\t\t\tGame\t\t\t\t|gameinfo_path|.\n\t\t\tGame\t\t\t\t|all_source_engine_paths|garrysmod\n\t\t\tplatform\t\t|all_source_engine_paths|platform\n\t\t}\n\t}\n}\n";
    assert_eq!(out, expect);
    // Already first Game entry with same path -> no change.
    assert!(insert_game_search_path(&out, "crowbar").is_none());
    // Different path -> inserts another Game entry.
    let out2 = insert_game_search_path(&out, "other").unwrap();
    assert!(out2.contains("\t\t\tGame\t\t\t\tother\n\t\t\tGame\t\t\t\tcrowbar\n"));
    // Comments in keyvalue style are skipped like ReadKeyValueToken.
    let commented = "// head comment\n\"GameInfo\"\n{\n\tFileSystem\n\t{\n\t\tSearchPaths\n\t\t{\n\t\t\t// comment\n\t\t\tGame\t\t\t\tcrowbar\n\t\t}\n\t}\n}\n";
    assert!(insert_game_search_path(commented, "crowbar").is_none());
    // Not a GameInfo file.
    assert!(insert_game_search_path("hello", "crowbar").is_none());
}

#[test]
fn write_and_restore_with_backup() {
    let root = tmp("file");
    let gi = root.join("gameinfo.txt");
    std::fs::write(&gi, GAMEINFO).unwrap();
    assert_eq!(backup_path(&gi, "crowbar"), root.join("gameinfo_crowbar.txt"));

    assert!(write_new_game_path(&gi, "crowbar").unwrap());
    let modified = std::fs::read_to_string(&gi).unwrap();
    assert!(modified.contains("\t\t\tGame\t\t\t\tcrowbar\n"), "{}", modified);
    let backup = root.join("gameinfo_crowbar.txt");
    assert!(backup.is_file());
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), GAMEINFO);

    // Second call with same path is a no-op and keeps the original backup.
    assert!(!write_new_game_path(&gi, "crowbar").unwrap());
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), GAMEINFO);

    assert!(restore_game_info_file(&gi, "crowbar").unwrap());
    assert_eq!(std::fs::read_to_string(&gi).unwrap(), GAMEINFO);
    assert!(!backup.exists());
    assert!(!restore_game_info_file(&gi, "crowbar").unwrap());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn cli_gameinfo_set_and_restore() {
    let root = tmp("cli");
    let gi = root.join("gameinfo.txt");
    std::fs::write(&gi, GAMEINFO).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "game-info",
            gi.to_str().unwrap(),
            "--set",
            "crowbar",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("Game crowbar inserted"), "{}", text);
    assert!(std::fs::read_to_string(&gi).unwrap().contains("Game\t\t\t\tcrowbar"));
    assert!(root.join("gameinfo_crowbar.txt").is_file());

    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args(["game-info", gi.to_str().unwrap(), "--restore"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("restored"));
    assert_eq!(std::fs::read_to_string(&gi).unwrap(), GAMEINFO);
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn mapping_tool_args_and_preflight() {
    use std::os::unix::fs::PermissionsExt;
    let root = tmp("map");
    let game = root.join("garrysmod");
    std::fs::create_dir_all(&game).unwrap();
    let gi = game.join("gameinfo.txt");
    std::fs::write(&gi, GAMEINFO).unwrap();
    let fake = root.join("fake-mapping-tool");
    std::fs::write(
        &fake,
        "#!/bin/sh\nd=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\nprintf '%s\\n' \"$@\" > \"$d/map-args.txt\"\necho mapping-ok\nexit 0\n",
    )
    .unwrap();
    let mut p = std::fs::metadata(&fake).unwrap().permissions();
    p.set_mode(0o755);
    std::fs::set_permissions(&fake, p).unwrap();

    // Challenge/MappingTool: -nop4 -game "<dir>".
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "map",
            gi.to_str().unwrap(),
            "--tool",
            fake.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("mapping tool"));
    let args: Vec<String> = std::fs::read_to_string(root.join("map-args.txt"))
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(args, vec!["-nop4", "-game", game.to_str().unwrap()]);

    // Also accepts the game directory directly and forwards extra args.
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "map",
            game.to_str().unwrap(),
            "--tool",
            fake.to_str().unwrap(),
            "--",
            "-extra",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let args: Vec<String> = std::fs::read_to_string(root.join("map-args.txt"))
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(args, vec!["-nop4", "-game", game.to_str().unwrap(), "-extra"]);

    // Missing mapping tool -> the ++ error message.
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "map",
            game.to_str().unwrap(),
            "--tool",
            root.join("missing-tool").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("does not exist"));
    let _ = std::fs::remove_dir_all(&root);
}
