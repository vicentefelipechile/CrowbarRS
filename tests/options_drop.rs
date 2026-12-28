use crowbar_rs::options::{resolve_drop_path, resolve_drop_url_text};
use crowbar_rs::settings::{load_settings, Settings};
use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-opt-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn defaults() -> Settings {
    let mut s = load_settings();
    s.opt_auto_vpk = true;
    s.opt_auto_vpk_action = "unpack".into();
    s.opt_auto_gma = true;
    s.opt_auto_gma_action = "unpack".into();
    s.opt_auto_fpx = true;
    s.opt_auto_mdl = true;
    s.opt_auto_mdl_preview = false;
    s.opt_auto_mdl_decompile = true;
    s.opt_auto_mdl_view = false;
    s.opt_auto_mdl_action = "decompile".into();
    s.opt_auto_qc = true;
    s.opt_auto_folder_action = "decompile".into();
    s.opt_drag_vpk_action = "unpack".into();
    s.opt_drag_gma_action = "unpack".into();
    s.opt_drag_mdl_preview = false;
    s.opt_drag_mdl_decompile = true;
    s.opt_drag_mdl_view = false;
    s.opt_drag_mdl_action = "decompile".into();
    s.opt_drag_folder_action = "decompile".into();
    s
}

fn has_val(r: &crowbar_rs::options::DropResult, key: &str, val: &str) -> bool {
    r.values.iter().any(|(k, v)| k == key && v == val)
}

#[test]
fn drop_rules_auto_open_and_mdl_flags() {
    let root = tmp("lib");
    let mdl = root.join("m.mdl");
    std::fs::write(&mdl, b"x").unwrap();
    let s = defaults();

    // Auto-open MDL default: decompile, assigns DecompileMdlPathFileName.
    let r = resolve_drop_path(&mdl, true, None, &s);
    assert_eq!(r.action, "decompile");
    assert_eq!(r.tab, "decompile");
    assert!(has_val(&r, "decompile_mdl", &mdl.to_string_lossy()));
    assert!(!has_val(&r, "preview_mdl", "x"));

    // Auto-open MDL configured for Preview + all path fields.
    let mut s2 = s.clone();
    s2.opt_auto_mdl_action = "preview".into();
    s2.opt_auto_mdl_preview = true;
    s2.opt_auto_mdl_decompile = true;
    s2.opt_auto_mdl_view = true;
    let r = resolve_drop_path(&mdl, true, None, &s2);
    assert_eq!(r.action, "preview");
    assert_eq!(r.tab, "preview");
    assert!(has_val(&r, "preview_mdl", &mdl.to_string_lossy()));
    assert!(has_val(&r, "decompile_mdl", &mdl.to_string_lossy()));
    assert!(has_val(&r, "view_mdl", &mdl.to_string_lossy()));

    // Auto-open disabled -> unknown.
    let mut s3 = s.clone();
    s3.opt_auto_mdl = false;
    let r = resolve_drop_path(&mdl, true, None, &s3);
    assert_eq!(r.action, "unknown");

    // Drag-drop MDL on Decompile tab overrides the drag-drop option and
    // sets the path; with ForDecompile also fills the other checked fields.
    let mut s4 = s.clone();
    s4.opt_drag_mdl_action = "view".into();
    s4.opt_drag_mdl_view = true;
    let r = resolve_drop_path(&mdl, false, Some("decompile"), &s4);
    assert_eq!(r.action, "decompile");
    assert_eq!(r.tab, "decompile");
    assert!(has_val(&r, "decompile_mdl", &mdl.to_string_lossy()));
    assert!(has_val(&r, "view_mdl", &mdl.to_string_lossy()));

    // Drag-drop on an unrelated tab uses OptionsDragAndDropMdlFileOption.
    let r = resolve_drop_path(&mdl, false, Some("pack"), &s4);
    assert_eq!(r.action, "view");
    assert_eq!(r.tab, "view");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn drop_rules_packages_unknown_and_folder_sniff() {
    let root = tmp("pkg");
    let vpk = root.join("a.vpk");
    let gma = root.join("a.gma");
    let fpx = root.join("a.fpx");
    let qc = root.join("a.qc");
    let png = root.join("a.png");
    let url = root.join("a.url");
    for f in [&vpk, &gma, &fpx, &qc, &png] {
        std::fs::write(f, b"x").unwrap();
    }
    std::fs::write(&url, "[InternetShortcut]\nURL=https://steamcommunity.com/x\n").unwrap();
    let s = defaults();

    let r = resolve_drop_path(&vpk, true, None, &s);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("unpack", "unpack"));
    assert!(has_val(&r, "unpack_package", &vpk.to_string_lossy()));
    let r = resolve_drop_path(&gma, false, Some("publish"), &s);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("publish", "publish"));
    assert!(has_val(&r, "publish_content", &gma.to_string_lossy()));
    let r = resolve_drop_path(&fpx, true, None, &s);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("unpack", "unpack"));
    let r = resolve_drop_path(&qc, true, None, &s);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("compile", "compile"));
    assert!(has_val(&r, "compile_qc", &qc.to_string_lossy()));
    let r = resolve_drop_path(&png, true, None, &s);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("publish", "publish"));
    assert!(has_val(&r, "publish_preview", &png.to_string_lossy()));
    let r = resolve_drop_path(&url, true, None, &s);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("download", "download"));
    assert!(has_val(&r, "download_item_url", "https://steamcommunity.com/x"));
    let r = resolve_drop_url_text("https://example.invalid/item?id=5");
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("download", "download"));

    // Disabled auto-open VPK is ignored.
    let mut s2 = s.clone();
    s2.opt_auto_vpk = false;
    assert_eq!(resolve_drop_path(&vpk, true, None, &s2).action, "unknown");

    // Drag-drop option overrides when not on unpack/publish.
    let mut s3 = s.clone();
    s3.opt_drag_vpk_action = "publish".into();
    let r = resolve_drop_path(&vpk, false, Some("pack"), &s3);
    assert_eq!(r.action, "publish");
    // On Unpack tab drag-drop always unpacks.
    let r = resolve_drop_path(&vpk, false, Some("unpack"), &s3);
    assert_eq!(r.action, "unpack");

    // Folder sniffing (SetFolderDrop): package -> unpack, mdl -> decompile, qc -> compile.
    let d_pkg = root.join("d_pkg");
    let d_mdl = root.join("d_mdl");
    let d_qc = root.join("d_qc");
    let d_empty = root.join("d_empty");
    for d in [&d_pkg, &d_mdl, &d_qc, &d_empty] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(d_pkg.join("x.gma"), b"x").unwrap();
    std::fs::write(d_mdl.join("x.mdl"), b"x").unwrap();
    std::fs::write(d_qc.join("x.qc"), b"x").unwrap();
    let mut s4 = s.clone();
    s4.opt_auto_folder_action = "pack".into();
    s4.opt_drag_folder_action = "pack".into();
    let r = resolve_drop_path(&d_pkg, true, None, &s4);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("unpack", "unpack"));
    let r = resolve_drop_path(&d_mdl, true, None, &s4);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("decompile", "decompile"));
    let r = resolve_drop_path(&d_qc, true, None, &s4);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("compile", "compile"));
    // Empty folder falls back to configured option (pack).
    let r = resolve_drop_path(&d_empty, true, None, &s4);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("pack", "pack"));
    assert!(has_val(&r, "pack_input", &d_empty.to_string_lossy()));
    // On Pack tab drag-drop folder forces Pack without sniffing.
    let r = resolve_drop_path(&d_mdl, false, Some("pack"), &s);
    assert_eq!((r.action.as_str(), r.tab.as_str()), ("pack", "pack"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn cli_open_uses_persisted_options() {
    let root = tmp("cli");
    let mdl = root.join("m.mdl");
    let vpk = root.join("a.vpk");
    std::fs::write(&mdl, b"x").unwrap();
    std::fs::write(&vpk, b"x").unwrap();
    let settings = root.join("settings.txt");
    std::fs::write(
        &settings,
        "selected=0\nopt_auto_mdl=1\nopt_auto_mdl_decompile=1\nopt_auto_mdl_action=decompile\nopt_auto_vpk=0\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args(["open", mdl.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("action: decompile"), "{}", text);
    assert!(text.contains("tab: decompile"), "{}", text);
    assert!(text.contains(&format!("decompile_mdl: {}", mdl.display())), "{}", text);

    // opt_auto_vpk=0 persisted -> ignored on auto-open.
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args(["open", vpk.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("action: unknown"));

    // Drag-drop over Publish tab forces Publish even with auto-open disabled.
    let out = Command::new(env!("CARGO_BIN_EXE_CrowbarRS"))
        .env("CROWBARRS_SETTINGS", &settings)
        .args([
            "open",
            vpk.to_str().unwrap(),
            "--drop",
            "--current-tab",
            "publish",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("action: publish"), "{}", text);
    assert!(text.contains(&format!("publish_content: {}", vpk.display())), "{}", text);
    let _ = std::fs::remove_dir_all(&root);
}
