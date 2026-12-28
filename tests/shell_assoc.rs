use crowbar_rs::shell::{
    apply_reg_ops, build_assoc_plan, create_association_ops, delete_association_ops,
    RegOp, ASSOC_SPECS,
};
use crowbar_rs::settings::{load_settings, Settings};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-shell-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn base() -> Settings {
    let mut s = load_settings();
    s.opt_auto_vpk = true;
    s.opt_auto_gma = true;
    s.opt_auto_fpx = true;
    s.opt_auto_mdl = true;
    s.opt_auto_qc = true;
    s
}

#[test]
fn association_ops_and_plan() {
    let exe = r"C:\Tools\CrowbarRS.exe";
    let ops = create_association_ops("vpk", "vpkFile", "VPK File", exe);
    assert_eq!(ops.len(), 5);
    let lines: Vec<String> = ops.iter().map(|o| o.display_line()).collect();
    assert_eq!(
        lines[0],
        r"reg add HKCU\Software\Classes\.vpk /ve /t REG_SZ /d vpkFile /f"
    );
    assert_eq!(
        lines[1],
        r"reg add HKCU\Software\Classes\vpkFile /ve /t REG_SZ /d VPK File /f"
    );
    assert_eq!(
        lines[2],
        format!(
            r"reg add HKCU\Software\Classes\vpkFile\DefaultIcon /ve /t REG_SZ /d {},0 /f",
            exe
        )
    );
    assert_eq!(
        lines[3],
        r"reg add HKCU\Software\Classes\vpkFile\Shell /ve /t REG_SZ /d Open /f"
    );
    assert_eq!(
        lines[4],
        format!(
            r#"reg add HKCU\Software\Classes\vpkFile\Shell\Open\Command /ve /t REG_SZ /d {} "%1" /f"#,
            exe
        )
    );
    let dels = delete_association_ops("vpk", "vpkFile");
    assert_eq!(dels.len(), 6);
    assert_eq!(
        dels[0],
        RegOp::DeleteKey {
            key: r"HKCU\Software\Classes\vpkFile\Shell\Open\Command".to_string()
        }
    );
    assert_eq!(
        dels[5],
        RegOp::DeleteKey {
            key: r"HKCU\Software\Classes\.vpk".to_string()
        }
    );

    // Defaults (all AutoOpen checked) and nothing assigned -> create all 5 * 5.
    let s = base();
    let assigned: HashMap<String, bool> = HashMap::new();
    let plan = build_assoc_plan(&s, exe, &assigned);
    assert_eq!(plan.len(), ASSOC_SPECS.len() * 5);
    assert!(plan
        .iter()
        .any(|o| o.display_line().contains(r"HKCU\Software\Classes\.mdl")));

    // Already assigned -> no create ops.
    let assigned: HashMap<String, bool> = ASSOC_SPECS
        .iter()
        .map(|x| (x.ext.to_string(), true))
        .collect();
    assert!(build_assoc_plan(&s, exe, &assigned).is_empty());

    // Unchecked + assigned -> delete only that extension (6 ops).
    let mut s2 = s.clone();
    s2.opt_auto_vpk = false;
    let plan = build_assoc_plan(&s2, exe, &assigned);
    assert_eq!(plan.len(), 6);
    assert!(plan.iter().all(|o| matches!(o, RegOp::DeleteKey { .. })));
    assert!(plan[0].display_line().contains("vpkFile"));
    // Unchecked + not assigned -> nothing to delete.
    let empty: HashMap<String, bool> = HashMap::new();
    let mut s3 = s.clone();
    s3.opt_auto_vpk = false;
    // other 4 still unchecked? no: they are checked -> 4*5=20 creates.
    assert_eq!(build_assoc_plan(&s3, exe, &empty).len(), 20);
}

#[cfg(unix)]
#[test]
fn apply_reg_ops_with_fake_reg_and_cli() {
    use std::os::unix::fs::PermissionsExt;
    let root = tmp("reg");
    let fake = root.join("fake-reg");
    std::fs::write(
        &fake,
        "#!/bin/sh\nd=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\nprintf '%s\\n' \"$*\" >> \"$d/reg-log.txt\"\nif [ \"$1\" = \"query\" ]; then\n  case \"$*\" in *vpkFile*) echo 'HKEY_CURRENT_USER'; echo '    (Default)    REG_SZ    /opt/CrowbarRS \"%1\"';; *) exit 1;; esac\nfi\nexit 0\n",
    )
    .unwrap();
    let mut p = std::fs::metadata(&fake).unwrap().permissions();
    p.set_mode(0o755);
    std::fs::set_permissions(&fake, p).unwrap();

    // Direct apply of two ops logs both invocations.
    let ops = vec![
        RegOp::Add {
            key: r"HKCU\Software\Classes\.qc".to_string(),
            value: "/ve".to_string(),
            data: "qcFile".to_string(),
        },
        RegOp::DeleteKey {
            key: r"HKCU\Software\Classes\qcFile".to_string(),
        },
    ];
    apply_reg_ops(&ops, Some(&fake)).unwrap();
    let log = std::fs::read_to_string(root.join("reg-log.txt")).unwrap();
    assert!(log.contains(r"add HKCU\Software\Classes\.qc /ve /t REG_SZ /d qcFile /f"), "{}", log);
    assert!(log.contains(r"delete HKCU\Software\Classes\qcFile /f"), "{}", log);

    // CLI with fake reg: only vpk assigned; settings keep vpk unchecked and
    // the other extensions checked. Query returns our exe for vpk only.
    let settings = root.join("settings.txt");
    std::fs::write(
        &settings,
        "selected=0\nopt_auto_vpk=0\nopt_auto_gma=1\nopt_auto_fpx=1\nopt_auto_mdl=1\nopt_auto_qc=1\n",
    )
    .unwrap();
    let _ = std::fs::remove_file(root.join("reg-log.txt"));
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args([
            "file-associations",
            "--exe",
            "/opt/CrowbarRS",
            "--apply",
            "--reg",
            fake.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    // 6 deletes for vpk + 4*5 creates = 26 registry operations.
    assert!(text.contains("applied 26 registry operation(s)"), "{}", text);
    assert!(text.contains(r"reg delete HKCU\Software\Classes\vpkFile\Shell\Open\Command /f"), "{}", text);
    assert!(text.contains(r"reg add HKCU\Software\Classes\.mdl /ve /t REG_SZ /d mdlFile /f"), "{}", text);
    assert!(!text.contains(r"reg add HKCU\Software\Classes\.vpk"), "{}", text);
    let log = std::fs::read_to_string(root.join("reg-log.txt")).unwrap();
    assert!(log.contains("query HKCU\\Software\\Classes\\vpkFile\\Shell\\Open\\Command /ve"), "{}", log);
    let _ = std::fs::remove_dir_all(&root);
}
