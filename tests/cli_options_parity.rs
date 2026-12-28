use std::path::PathBuf;
use std::process::Command;

const CONCHA: &str =
    "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl";

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_CrowbarRS")
}

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-cli-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn cli_info_override_version() {
    if !std::path::Path::new(CONCHA).exists() {
        return;
    }
    let out = Command::new(bin())
        .args(["info", CONCHA, "--override-version", "49"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("version: 49"), "{}", text);
    let out = Command::new(bin()).args(["info", CONCHA]).output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("version: 48"), "{}", text);
}

#[test]
fn cli_decompile_format_and_anim_toggles() {
    if !std::path::Path::new(CONCHA).exists() {
        return;
    }
    let root = tmp("fmt");
    // Isolate settings so the user's settings.txt does not interfere.
    let settings = root.join("settings.txt");
    std::fs::write(&settings, "stricterformat=1\nbonemanimsubfolder=1\nmixedcase=0\nseqkvsequence=0\n").unwrap();
    let out = root.join("out");
    let res = Command::new(bin())
        .env("CROWBARRS_SETTINGS", &settings)
        .args([
            "decompile",
            CONCHA,
            "-o",
            out.to_str().unwrap(),
            "--no-stricter-format",
            "--no-bone-anim-subfolder",
            "--mixed-case",
            "--seqkv-sequence",
        ])
        .output()
        .unwrap();
    assert!(res.status.success(), "{}", String::from_utf8_lossy(&res.stderr));
    let qc = std::fs::read_to_string(out.join("concha.qc")).unwrap();
    // Mixed-case QC keywords.
    assert!(qc.contains("$ModelName"), "{}", qc);
    assert!(qc.contains("$BodyGroup") || qc.contains("$Bodygroup") || qc.contains("{\n"), "{}", qc);
    // Bone animation SMD next to the QC (subfolder off), non-strict indented time lines.
    let direct = out.join("concha_idle.smd");
    let all: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        direct.exists() || all.iter().any(|n| n.contains("idle") && n.ends_with(".smd")),
        "expected anim SMD in output root, got {:?}",
        all
    );
    assert!(!out.join("concha_anims").exists(), "anim subfolder should be disabled, got {:?}", all);
    let anim_file = if direct.exists() {
        direct
    } else {
        out.join(all.iter().find(|n| n.contains("idle") && n.ends_with(".smd")).unwrap())
    };
    let anim = std::fs::read_to_string(&anim_file).unwrap();
    assert!(
        anim.lines().any(|l| l.trim_start().starts_with("time ")),
        "{}",
        anim
    );
    // Stricter default path uses <stem>_anims folder.
    let out2 = root.join("out2");
    let res = Command::new(bin())
        .env("CROWBARRS_SETTINGS", &settings)
        .args(["decompile", CONCHA, "-o", out2.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(res.status.success(), "{}", String::from_utf8_lossy(&res.stderr));
    assert!(out2.join("concha_anims").is_dir(), "expected concha_anims folder");
    let qc2 = std::fs::read_to_string(out2.join("concha.qc")).unwrap();
    assert!(qc2.contains("$modelname"), "{}", qc2);
    let _ = std::fs::remove_dir_all(&root);
}
