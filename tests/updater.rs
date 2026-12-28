use crowbar_rs::updater::{
    binary_byte_units, check_release_status, parse_latest_release,
};
use std::path::PathBuf;
use std::process::Command;

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-upd-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn fixture_json(tag: &str, asset: bool) -> String {
    let vtag = tag.trim_start_matches('v');
    let assets = if asset {
        format!(
            r#"[{{"name":"Crowbar_{v}.7z","browser_download_url":"https://example.invalid/Crowbar_{v}.7z","size":2097152}},{{"name":"Crowbar_x64_{v}.7z","browser_download_url":"https://example.invalid/Crowbar_x64_{v}.7z","size":1048576}}]"#,
            v = vtag
        )
    } else {
        "[]".to_string()
    };
    format!(
        r#"{{"tag_name":"{}","body":"Release notes here","assets":{}}}"#,
        tag, assets
    )
}

#[test]
fn updater_parse_check_and_units() {
    let rel = parse_latest_release(&fixture_json("v0.76", true)).unwrap();
    assert_eq!(rel.tag, "v0.76");
    assert_eq!(rel.version, "0.76");
    assert_eq!(rel.body, "Release notes here");
    let asset = rel.asset.unwrap();
    assert_eq!(asset.name, "Crowbar_0.76.7z");
    assert_eq!(asset.size, 2_097_152);
    assert!(asset.url.ends_with("Crowbar_0.76.7z"));

    // Remote newer than current: update available with size.
    let st = check_release_status("0.75", &fixture_json("v0.76", true), true, true);
    assert!(st.update_available);
    assert!(st.status_message.contains("Update to version 0.76 available."), "{}", st.status_message);
    assert!(st.status_message.contains("Size: 2 M"), "{}", st.status_message);
    assert!(st.download_is_enabled && st.update_is_enabled);

    // Equal or older remote: up to date.
    let st = check_release_status("0.76", &fixture_json("v0.76", true), false, false);
    assert!(!st.update_available);
    assert_eq!(st.status_message, "Crowbar++ is up to date.");
    let st = check_release_status("0.80", &fixture_json("v0.76", true), false, false);
    assert!(!st.update_available);

    // Missing asset or invalid JSON: unavailable message.
    let st = check_release_status("0.75", &fixture_json("v0.76", false), true, false);
    assert!(!st.update_available);
    assert!(st.status_message.contains("Unable to get update info"), "{}", st.status_message);
    let st = check_release_status("0.75", "not json", true, false);
    assert!(!st.update_available);
    assert!(st.status_message.contains("Unable to get update info"));

    assert_eq!(binary_byte_units(999), "999");
    assert_eq!(binary_byte_units(1024), "1 K");
    assert_eq!(binary_byte_units(1536), "1.5 K");
    assert_eq!(binary_byte_units(1048576), "1 M");
    assert_eq!(binary_byte_units(1073741824), "1 G");
    assert_eq!(binary_byte_units(1099511627776), "1 T");
}

#[cfg(unix)]
#[test]
fn cli_update_check_and_install_with_fake_tools() {
    use std::os::unix::fs::PermissionsExt;
    let root = tmp("cli");
    let fixture = root.join("latest.json");
    std::fs::write(&fixture, fixture_json("v0.76", true)).unwrap();

    // Check only (newer and up-to-date).
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "update",
            "--check",
            "--release-json",
            fixture.to_str().unwrap(),
            "--current-version",
            "0.75",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("Update to version 0.76 available."), "{}", s);
    assert!(s.contains("Release notes here"), "{}", s);
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "update",
            "--release-json",
            fixture.to_str().unwrap(),
            "--current-version",
            "0.76",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("up to date"));

    // Fake curl: writes a payload to the -o path and logs every argument.
    let fake_curl = root.join("fake-curl");
    std::fs::write(
        &fake_curl,
        "#!/bin/sh\nd=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\nprintf '%s\\n' \"$@\" > \"$d/curl-args.txt\"\nprev=\"\"\nfor a in \"$@\"; do\n  if [ \"$prev\" = \"-o\" ]; then printf 'PAYLOAD-7Z' > \"$a\"; fi\n  prev=\"$a\"\ndone\nexit 0\n",
    )
    .unwrap();
    let fake_7z = root.join("fake-7z");
    std::fs::write(
        &fake_7z,
        "#!/bin/sh\nd=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\nprintf '%s\\n' \"$@\" > \"$d/7z-args.txt\"\nfor a in \"$@\"; do\n  case \"$a\" in -o*) dir=\"${a#-o}\"; mkdir -p \"$dir\"; printf 'EXTRACTED' > \"$dir/extracted.exe\";; esac\ndone\necho 'Everything is Ok'\nexit 0\n",
    )
    .unwrap();
    for f in [&fake_curl, &fake_7z] {
        let mut p = std::fs::metadata(f).unwrap().permissions();
        p.set_mode(0o755);
        std::fs::set_permissions(f, p).unwrap();
    }
    let settings = root.join("settings.txt");
    std::fs::write(
        &settings,
        format!(
            "selected=0\nupdatedownloadpath={}\nupdatetonewpath=0\nupdateupdatedownloadpath={}\nupdatecopysettings=1\n",
            root.join("dl").display(),
            root.join("newver").display()
        ),
    )
    .unwrap();
    let dl = root.join("dl");
    let target = root.join("target");
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args([
            "update",
            "--install",
            "--release-json",
            fixture.to_str().unwrap(),
            "--current-version",
            "0.75",
            "--curl",
            fake_curl.to_str().unwrap(),
            "--sevenz",
            fake_7z.to_str().unwrap(),
            "--download-dir",
            dl.to_str().unwrap(),
            "--update-dir",
            target.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("downloaded update archive:"), "{}", s);
    assert!(s.contains("extracted update into"), "{}", s);
    assert!(dl.join("Crowbar_0.76.7z").is_file());
    assert_eq!(std::fs::read(dl.join("Crowbar_0.76.7z")).unwrap(), b"PAYLOAD-7Z");
    assert_eq!(std::fs::read(target.join("extracted.exe")).unwrap(), b"EXTRACTED");
    // Settings copied to the update folder (UpdateCopySettingsIsChecked).
    assert!(target.join("settings.txt").is_file());
    let cargs = std::fs::read_to_string(root.join("curl-args.txt")).unwrap();
    assert!(cargs.contains("-fsSL") && cargs.contains("ZeqMacaw_Crowbar"), "{}", cargs);
    assert!(cargs.contains("https://example.invalid/Crowbar_0.76.7z"), "{}", cargs);
    let zargs = std::fs::read_to_string(root.join("7z-args.txt")).unwrap();
    assert!(zargs.contains("x") && zargs.contains("-y"), "{}", zargs);
    assert!(zargs.contains(&format!("-o{}", target.display())), "{}", zargs);

    // Second download gets a unique "(1)" filename.
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args([
            "update",
            "--download",
            "--release-json",
            fixture.to_str().unwrap(),
            "--current-version",
            "0.75",
            "--curl",
            fake_curl.to_str().unwrap(),
            "--download-dir",
            dl.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(dl.join("Crowbar_0.76(1).7z").is_file());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn apply_extracted_update_overwrites_and_adds() {
    use crowbar_rs::updater::apply_extracted_update;
    let root = tmp("apply");
    let src = root.join("staging");
    let dst = root.join("install");
    std::fs::create_dir_all(src.join("sub")).unwrap();
    std::fs::create_dir_all(&dst).unwrap();
    std::fs::write(src.join("CrowbarRS"), b"new-exe").unwrap();
    std::fs::write(src.join("sub/lib.txt"), b"new-lib").unwrap();
    std::fs::write(dst.join("CrowbarRS"), b"old-exe").unwrap();
    std::fs::write(dst.join("keep.txt"), b"keep").unwrap();
    let n = apply_extracted_update(&src, &dst).unwrap();
    assert_eq!(n, 2);
    assert_eq!(std::fs::read(dst.join("CrowbarRS")).unwrap(), b"new-exe");
    assert_eq!(std::fs::read(dst.join("sub/lib.txt")).unwrap(), b"new-lib");
    assert_eq!(std::fs::read(dst.join("keep.txt")).unwrap(), b"keep");
    // Source == target is rejected.
    assert!(apply_extracted_update(&dst, &dst).is_err());
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn pid_wait_and_update_launcher_cli() {
    use crowbar_rs::updater::{pid_exists, wait_for_pid_exit};
    use std::os::unix::fs::PermissionsExt;
    let root = tmp("launcher");
    // Nonexistent PID returns immediately.
    assert!(!pid_exists(999_999));
    let t = std::time::Instant::now();
    assert!(wait_for_pid_exit(999_999, std::time::Duration::from_secs(1)));
    assert!(t.elapsed() < std::time::Duration::from_millis(200));

    // Wait for a real short-lived process (reaped by another thread so
    // it does not stay as a zombie under /proc).
    let mut child = Command::new("sleep").arg("0.4").spawn().unwrap();
    let pid = child.id();
    let reaper = std::thread::spawn(move || {
        let _ = child.wait();
    });
    assert!(pid_exists(pid), "spawned pid {} should exist", pid);
    let t = std::time::Instant::now();
    assert!(wait_for_pid_exit(pid, std::time::Duration::from_secs(5)));
    assert!(
        t.elapsed() >= std::time::Duration::from_millis(150),
        "waited only {:?}",
        t.elapsed()
    );
    reaper.join().unwrap();

    // update-launcher applies the staged files to the target and copies
    // the settings file.
    let staging = root.join("staging");
    let target = root.join("install");
    std::fs::create_dir_all(staging.join("bin")).unwrap();
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(staging.join("CrowbarRS"), b"new-exe").unwrap();
    std::fs::write(staging.join("bin/data.txt"), b"data").unwrap();
    std::fs::write(target.join("CrowbarRS"), b"old-exe").unwrap();
    let sf = root.join("my-settings.txt");
    std::fs::write(&sf, b"selected=0\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "update-launcher",
            "--wait-pid",
            "999999",
            "--source",
            staging.to_str().unwrap(),
            "--target",
            target.to_str().unwrap(),
            "--settings-file",
            sf.to_str().unwrap(),
            "--no-launch",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("applied 2 updated file(s)"), "{}", text);
    assert_eq!(std::fs::read(target.join("CrowbarRS")).unwrap(), b"new-exe");
    assert_eq!(std::fs::read(target.join("bin/data.txt")).unwrap(), b"data");
    assert_eq!(std::fs::read(target.join("settings.txt")).unwrap(), b"selected=0\n");

    // Launch-exe path is spawned after applying (use a fake executable).
    let marker = root.join("launched.txt");
    let fake_exe = root.join("fake-new-exe");
    std::fs::write(
        &fake_exe,
        format!("#!/bin/sh\necho launched > \"{}\"\n", marker.display()),
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake_exe).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake_exe, perms).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "update-launcher",
            "--wait-pid",
            "999999",
            "--source",
            staging.to_str().unwrap(),
            "--target",
            target.to_str().unwrap(),
            "--launch-exe",
            fake_exe.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("relaunched"));
    for _ in 0..30 {
        if marker.is_file() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(marker.is_file(), "fake new executable was not launched");
    let _ = std::fs::remove_dir_all(&root);
}
