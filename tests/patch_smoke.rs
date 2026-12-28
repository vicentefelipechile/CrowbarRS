use crowbar_rs::patch::{patch_mdl, PatchOptions};
use std::path::PathBuf;

#[test]
fn patch_concha_copy() {
    let src = PathBuf::from(
        "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl",
    );
    if !src.exists() {
        return; // corpus not present on this machine
    }
    let dir = std::env::temp_dir().join(format!("crowbar_rs-patch-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("concha.mdl");
    std::fs::copy(&src, &input).unwrap();
    let output = dir.join("concha_patched.mdl");
    let opts = PatchOptions {
        internal_name: Some("gbonn/Patched.mdl".to_string()),
        illum: Some([1.0, 2.0, 3.0]),
        ambient_boost: true,
        opaque: true,
        hitbox: Some((0, 7, [-9.0, -8.0, -7.0], [9.0, 8.0, 7.0])),
        ..Default::default()
    };
    let log = patch_mdl(&input, &output, &opts).unwrap();
    assert!(log.iter().any(|l| l.contains("internal name")), "{:?}", log);
    let data = std::fs::read(&output).unwrap();
    assert_eq!(&data[8..8 + "gbonn/Patched.mdl".len()], b"gbonn/Patched.mdl");
    let illum_x = f32::from_le_bytes(data[92..96].try_into().unwrap());
    assert_eq!(illum_x, 1.0);
    let flags = i32::from_le_bytes(data[152..156].try_into().unwrap());
    assert_ne!(flags & 0x10000, 0, "ambient boost bit (v45+)");
    assert_ne!(flags & 4, 0, "opaque bit");
    // hitbox 0 of first set: group/min/max patched
    let get_i32 = |d: &[u8], o: usize| i32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    let get_f32 = |d: &[u8], o: usize| f32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    let set_off = get_i32(&data, 176) as usize;
    let rel = get_i32(&data, set_off + 8) as usize;
    let rec = set_off + rel;
    assert_eq!(get_i32(&data, rec + 4), 7, "hitbox group");
    assert_eq!(get_f32(&data, rec + 8), -9.0, "hitbox min x");
    assert_eq!(get_f32(&data, rec + 20), 9.0, "hitbox max x");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn patch_hitbox_v44_pi_tree() {
    let src = PathBuf::from(
        "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/trees/pi_tree3.mdl",
    );
    if !src.exists() {
        return;
    }
    let dir = std::env::temp_dir().join(format!(
        "crowbar_rs-patch-v44-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("pi_tree3.mdl");
    std::fs::copy(&src, &input).unwrap();
    let output = dir.join("pi_tree3_patched.mdl");
    let opts = PatchOptions {
        hitbox: Some((0, 7, [-9.0, -8.0, -7.0], [9.0, 8.0, 7.0])),
        ..Default::default()
    };
    let log = patch_mdl(&input, &output, &opts).unwrap();
    assert!(
        log.iter().any(|l| l.contains("hitbox 0 patched")),
        "{:?}",
        log
    );
    let data = std::fs::read(&output).unwrap();
    let get_i32 = |o: usize| i32::from_le_bytes(data[o..o + 4].try_into().unwrap());
    let get_f32 = |o: usize| f32::from_le_bytes(data[o..o + 4].try_into().unwrap());
    let set_off = get_i32(176) as usize;
    let rel = get_i32(set_off + 8) as usize;
    let rec = set_off + rel;
    assert_eq!(get_i32(rec + 4), 7, "group");
    assert_eq!(get_f32(rec + 8), -9.0, "min x");
    assert_eq!(get_f32(rec + 16), -7.0, "min z");
    assert_eq!(get_f32(rec + 20), 9.0, "max x");
    assert_eq!(get_f32(rec + 28), 7.0, "max z");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn patch_hitbox_tf53_synthetic() {
    let src = PathBuf::from("/tmp/opencode/tftest/models/testtf/model.mdl");
    if !src.exists() {
        return;
    }
    let dir = std::env::temp_dir().join(format!(
        "crowbar_rs-patch-tf53-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("model.mdl");
    std::fs::copy(&src, &input).unwrap();
    let output = dir.join("model_patched.mdl");
    let opts = PatchOptions {
        hitbox: Some((0, 7, [-9.0, -8.0, -7.0], [9.0, 8.0, 7.0])),
        ..Default::default()
    };
    let log = patch_mdl(&input, &output, &opts).unwrap();
    assert!(log.iter().any(|l| l.contains("hitbox 0 patched")), "{:?}", log);
    let data = std::fs::read(&output).unwrap();
    let get_i32 = |o: usize| i32::from_le_bytes(data[o..o + 4].try_into().unwrap());
    let get_f32 = |o: usize| f32::from_le_bytes(data[o..o + 4].try_into().unwrap());
    assert_eq!(get_i32(4), 53, "synthetic TF53 version");
    let set_off = get_i32(176) as usize;
    let rel = get_i32(set_off + 8) as usize;
    let rec = set_off + rel;
    assert_eq!(get_i32(rec + 4), 7, "group");
    assert_eq!(get_f32(rec + 8), -9.0, "min x");
    assert_eq!(get_f32(rec + 16), -7.0, "min z");
    assert_eq!(get_f32(rec + 20), 9.0, "max x");
    assert_eq!(get_f32(rec + 28), 7.0, "max z");
    let _ = std::fs::remove_dir_all(&dir);
}

fn concha_src() -> Option<PathBuf> {
    let p = PathBuf::from(
        "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl",
    );
    if p.exists() { Some(p) } else { None }
}

#[test]
fn cli_patch_single_model() {
    let Some(src) = concha_src() else { return };
    let dir = std::env::temp_dir().join(format!("crowbar_rs-patch-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("concha.mdl");
    std::fs::copy(&src, &input).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args([
            "patch",
            input.to_str().unwrap(),
            "--internal-name",
            "gbonn/CliPatched.mdl",
            "--illum",
            "4",
            "5",
            "6",
            "--ambient-boost",
            "--hitbox-group",
            "7",
            "--hitbox-min",
            "-9",
            "-8",
            "-7",
            "--hitbox-max",
            "9",
            "8",
            "7",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("patched 1 model(s)"), "{}", stdout);
    let patched = dir.join("concha_patched.mdl");
    assert!(patched.is_file());
    let data = std::fs::read(&patched).unwrap();
    assert_eq!(&data[8..8 + "gbonn/CliPatched.mdl".len()], b"gbonn/CliPatched.mdl");
    assert_eq!(f32::from_le_bytes(data[92..96].try_into().unwrap()), 4.0);
    let flags = i32::from_le_bytes(data[152..156].try_into().unwrap());
    assert_ne!(flags & 0x10000, 0);
    // Partial hitbox options are rejected.
    let bad = std::process::Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .args(["patch", input.to_str().unwrap(), "--hitbox-group", "1"])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_patch_folder_and_recursive() {
    let Some(src) = concha_src() else { return };
    let dir = std::env::temp_dir().join(format!("crowbar_rs-patch-clidir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::copy(&src, dir.join("top.mdl")).unwrap();
    std::fs::copy(&src, dir.join("sub/nested.mdl")).unwrap();
    // Folder mode: only top-level MDLs.
    let run = |extra: &[&str]| {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_CrowbarRS"));
        cmd.args(["patch", dir.to_str().unwrap(), "--ambient-boost"]);
        cmd.args(extra);
        cmd.output().unwrap()
    };
    let out = run(&[]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(dir.join("top_patched.mdl").is_file());
    assert!(!dir.join("sub/nested_patched.mdl").exists());
    // Folder and subfolders.
    let out = run(&["--recursive"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(dir.join("sub/nested_patched.mdl").is_file());
    // Re-running skips *_patched outputs.
    let out = run(&["--recursive"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!dir.join("top_patched_patched.mdl").exists());
    assert!(!dir.join("sub/nested_patched_patched.mdl").exists());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("patched 2 model(s)"), "{}", stdout);
    let _ = std::fs::remove_dir_all(&dir);
}
