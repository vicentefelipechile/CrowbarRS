use crowbar_rs::gameapp::{game_dir_for_arg, run_game_app, split_command_line};
use std::path::PathBuf;
use std::process::Command;

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-ga-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn split_command_line_quotes() {
    assert_eq!(split_command_line(""), Vec::<String>::new());
    assert_eq!(
        split_command_line(" -console +sv_cheats 1 "),
        vec!["-console", "+sv_cheats", "1"]
    );
    assert_eq!(
        split_command_line("-w \"1280 720\" -name \"a \\\"b\\\"\""),
        vec!["-w", "1280 720", "-name", "a \"b\""]
    );
    assert_eq!(split_command_line("-x 'y z'"), vec!["-x", "'y", "z'"]);
}

#[test]
fn game_dir_and_preflight() {
    let root = tmp("pre");
    let game = root.join("garrysmod");
    std::fs::create_dir_all(&game).unwrap();
    let gi = game.join("gameinfo.txt");
    std::fs::write(&gi, b"GameInfo {}").unwrap();
    assert_eq!(game_dir_for_arg(&gi), game);
    assert_eq!(game_dir_for_arg(&game), game);
    let missing = root.join("missing.exe");
    let err = run_game_app(&gi, &missing, "", "", &[]).unwrap_err().to_string();
    assert!(
        err.contains("The game's executable") && err.contains("does not exist"),
        "{}",
        err
    );
}

#[cfg(unix)]
#[test]
fn cli_game_app_args_env_and_setup_defaults() {
    use std::os::unix::fs::PermissionsExt;
    let root = tmp("cli");
    let game = root.join("garrysmod");
    std::fs::create_dir_all(&game).unwrap();
    let gi = game.join("gameinfo.txt");
    std::fs::write(&gi, b"GameInfo {}").unwrap();
    let fake = root.join("fake-game");
    std::fs::write(
        &fake,
        "#!/bin/sh\nd=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\nprintf '%s\\n' \"$@\" > \"$d/args.txt\"\nprintf '%s|%s' \"$SteamAppId\" \"$SteamGameId\" > \"$d/steam.txt\"\nexit 0\n",
    )
    .unwrap();
    let mut p = std::fs::metadata(&fake).unwrap().permissions();
    p.set_mode(0o755);
    std::fs::set_permissions(&fake, p).unwrap();

    // Explicit flags: gameinfo.txt resolves to its folder; options are
    // split like a Windows command line and extra args are appended.
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "game-app",
            "--game",
            gi.to_str().unwrap(),
            "--exe",
            fake.to_str().unwrap(),
            "--args",
            "-console -w \"1280 720\"",
            "--app-id",
            "4000",
            "--",
            "-extra",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let args: Vec<String> = std::fs::read_to_string(root.join("args.txt"))
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        args,
        vec![
            "-game",
            game.to_str().unwrap(),
            "-console",
            "-w",
            "1280 720",
            "-extra"
        ]
    );
    assert_eq!(std::fs::read_to_string(root.join("steam.txt")).unwrap(), "4000|4000");

    // Selected game setup supplies the defaults when no flags are given.
    let settings = root.join("settings.txt");
    std::fs::write(
        &settings,
        format!(
            "selected=0\nsetup|Test Game|{}|/usr/bin/studiomdl|4000|||Source|{}|-nop4 -foo||/usr/bin/packer\n",
            gi.display(),
            fake.display()
        ),
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args(["game-app"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let args: Vec<String> = std::fs::read_to_string(root.join("args.txt"))
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        args,
        vec!["-game", game.to_str().unwrap(), "-nop4", "-foo"]
    );
    assert_eq!(std::fs::read_to_string(root.join("steam.txt")).unwrap(), "4000|4000");
    let _ = std::fs::remove_dir_all(&root);
}
