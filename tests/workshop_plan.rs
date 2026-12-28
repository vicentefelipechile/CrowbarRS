use crowbar_rs::tools::{
    create_addon_json, download_plan, ensure_addon_json, find_workshop_content, publish_plan,
    publish_vdf_plan, publish_workshop_full, publish_workshop_steamcmd, read_addon_json,
    vdf_field, workshop_vdf,
};
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-ws-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn download_plan_anonymous_and_user() {
    assert_eq!(
        download_plan(4000, 123, None),
        vec![
            "+@ShutdownOnFailedCommand",
            "1",
            "+login",
            "anonymous",
            "+workshop_download_item",
            "4000",
            "123",
            "+quit"
        ]
    );
    let with_user = download_plan(4000, 123, Some("bob"));
    assert_eq!(with_user[3], "bob");
    let blank = download_plan(4000, 123, Some("  "));
    assert_eq!(blank[3], "anonymous");
}

#[test]
fn publish_plan_and_preflight() {
    let dir = tmpdir("plan");
    let folder = dir.join("myaddon");
    std::fs::create_dir_all(&folder).unwrap();
    assert_eq!(
        publish_plan(&folder, &["-icon".into(), "icon.jpg".into()]),
        vec![
            folder.to_string_lossy().into_owned(),
            "-icon".to_string(),
            "icon.jpg".to_string()
        ]
    );
    // Missing icon must fail preflight before invoking any tool.
    let err = publish_workshop_full(
        &folder,
        Some(PathBuf::from("/nonexistent/gmpublish").as_path()),
        &["-icon".to_string(), "/nonexistent/icon.jpg".to_string()],
        None,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("icon"), "{}", err);
    // addon.json is created when missing, with the given title.
    let json = ensure_addon_json(&folder, Some("My Title")).unwrap();
    let text = std::fs::read_to_string(&json).unwrap();
    assert!(text.contains("\"My Title\""), "{}", text);
    // Existing addon.json is left untouched.
    let before = std::fs::read(&json).unwrap();
    ensure_addon_json(&folder, Some("Other")).unwrap();
    assert_eq!(std::fs::read(&json).unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn workshop_vdf_for_vpk_games() {
    let folder = std::path::Path::new("/tmp/my addon");
    let tags = vec!["coop".to_string(), "versus".to_string()];
    let vdf = workshop_vdf(
        550,
        0,
        folder,
        "/tmp/preview \"x\".jpg",
        0,
        "My \"Title\"",
        "Line1\nLine2",
        "Initial",
        &tags,
    );
    assert!(vdf.contains("\"appid\"\t\t\"550\""), "{}", vdf);
    assert!(vdf.contains("\"publishedfileid\"\t\t\"0\""), "{}", vdf);
    assert!(vdf.contains("\"contentfolder\"\t\t\"/tmp/my addon\""), "{}", vdf);
    assert!(vdf.contains("\"previewfile\"\t\t\"/tmp/preview \\\"x\\\".jpg\""), "{}", vdf);
    assert!(vdf.contains("\"title\"\t\t\"My \\\"Title\\\"\""), "{}", vdf);
    assert!(vdf.contains("\"tags\"\t\t\"coop,versus\""), "{}", vdf);
    assert_eq!(vdf_field(&vdf, "appid").as_deref(), Some("550"));
    assert_eq!(vdf_field(&vdf, "title").as_deref(), Some("My \"Title\""));
    assert_eq!(vdf_field(&vdf, "publishedfileid").as_deref(), Some("0"));
    assert_eq!(
        publish_vdf_plan(std::path::Path::new("/tmp/x.vdf"), Some("bob")),
        vec![
            "+@ShutdownOnFailedCommand",
            "1",
            "+login",
            "bob",
            "+workshop_build_item",
            "/tmp/x.vdf",
            "+quit"
        ]
    );
    // Preflight errors happen before running steamcmd.
    let root = tmpdir("vdf-preflight");
    let addon = root.join("addon");
    std::fs::create_dir_all(&addon).unwrap();
    let err = publish_workshop_steamcmd(
        550,
        0,
        &addon,
        Some(&root.join("missing.jpg")),
        0,
        "T",
        "",
        "",
        &[],
        Some(&root.join("fake-steamcmd")),
        None,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("preview"), "{}", err);
    let err = publish_workshop_steamcmd(
        550,
        0,
        &addon,
        None,
        0,
        "  ",
        "",
        "",
        &[],
        Some(&root.join("fake-steamcmd")),
        None,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("title"), "{}", err);
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn workshop_vdf_steamcmd_flow_with_fake_tool() {
    use std::os::unix::fs::PermissionsExt;
    let root = tmpdir("vdf-flow");
    let addon = root.join("addon");
    std::fs::create_dir_all(&addon).unwrap();
    std::fs::write(addon.join("pak01_dir.vpk"), b"x").unwrap();
    let preview = root.join("preview.jpg");
    std::fs::write(&preview, b"jpg").unwrap();
    let fake = root.join("fake-steamcmd");
    std::fs::write(
        &fake,
        "#!/bin/sh\nvdf=\"\"\nprev=0\nfor a in \"$@\"; do\n  if [ \"$prev\" = 1 ]; then vdf=\"$a\"; fi\n  prev=0\n  if [ \"$a\" = \"+workshop_build_item\" ]; then prev=1; fi\ndone\nsed -i 's/\"publishedfileid\"[[:space:]]*\"0\"/\"publishedfileid\"\t\t\"424242\"/' \"$vdf\"\necho \"Published file id: 424242\"\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake, perms).unwrap();
    let msg = publish_workshop_steamcmd(
        550,
        0,
        &addon,
        Some(&preview),
        0,
        "VPK Addon",
        "desc",
        "note",
        &["coop".to_string()],
        Some(&fake),
        Some("bob"),
    )
    .unwrap();
    assert!(msg.contains("424242"), "{}", msg);
    assert!(msg.contains("550"), "{}", msg);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn addon_json_matches_crowbar_format() {
    let dir = tmpdir("addonjson");
    // Type-like tag moves to front and lowercased; rest lowercased.
    let tags: Vec<String> = ["Addon", "Model", "ServerContent"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let p = create_addon_json(&dir, "My \"Quoted\" Addon", &tags).unwrap();
    let text = std::fs::read_to_string(&p).unwrap();
    assert!(text.contains("\"title\": \"My \\\"Quoted\\\" Addon\""), "{}", text);
    assert!(text.contains("\"type\": \"model\""), "{}", text);
    assert!(text.contains("\"Addon\""), "{}", text);
    assert!(text.contains("\"ServerContent\""), "{}", text);
    // Read back with ++ capitalization rules.
    let info = read_addon_json(&p).unwrap();
    assert_eq!(info.title, "My \"Quoted\" Addon");
    assert_eq!(info.type_name, "Model");
    assert_eq!(info.tags, vec!["Addon".to_string(), "ServerContent".to_string()]);

    // Empty tags default to ServerContent; existing file is replaced.
    create_addon_json(&dir, "Second", &[]).unwrap();
    let info2 = read_addon_json(&p).unwrap();
    assert_eq!(info2.title, "Second");
    assert_eq!(info2.type_name, "ServerContent");
    assert!(info2.tags.is_empty());

    // Single type, no tags array.
    let only = create_addon_json(&dir, "Third", &["Weapon".into()]).unwrap();
    let t3 = std::fs::read_to_string(&only).unwrap();
    assert!(t3.contains("\"type\": \"weapon\""), "{}", t3);
    assert!(!t3.contains("\"tags\""), "{}", t3);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn find_content_fixture() {
    let root = tmpdir("find");
    let exe = root.join("steamcmd");
    std::fs::write(&exe, b"").unwrap();
    let content = root
        .join("steamapps/workshop/content/4000/123456")
        .join("addon.gma");
    std::fs::create_dir_all(content.parent().unwrap()).unwrap();
    std::fs::write(&content, b"gma").unwrap();
    let found = find_workshop_content(4000, 123456, &exe).expect("fixture not found");
    assert!(found.ends_with("123456"), "{:?}", found);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn download_output_name_matches_crowbar() {
    use crowbar_rs::tools::{download_output_file_name, format_unix_utc, DownloadNameOptions};
    assert_eq!(format_unix_utc(0), "1970-01-01-0000");
    assert_eq!(format_unix_utc(1577934240), "2020-01-02-0304");
    let opts = DownloadNameOptions::default();
    assert_eq!(
        download_output_file_name("Example Title With Spaces", 123456, "addon.gma", 1577934240, &opts),
        "Example_Title_With_Spaces_123456_2020-01-02-0304.gma"
    );
    let mut o = opts.clone();
    o.use_item_id = false;
    assert_eq!(
        download_output_file_name("Title", 123456, "orig_file.gma", 1577934240, &o),
        "Title_orig_file_2020-01-02-0304.gma"
    );
    o.prepend_title = false;
    o.append_datetime = false;
    assert_eq!(
        download_output_file_name("Title", 123456, "orig_file.gma", 1577934240, &o),
        "orig_file.gma"
    );
    let mut o2 = opts.clone();
    o2.replace_spaces = false;
    assert_eq!(
        download_output_file_name("A B", 7, "x.vpk", 0, &o2),
        "A B_7.vpk"
    );
    assert_eq!(format_unix_utc(0).len(), 15);
}

#[cfg(unix)]
#[test]
fn download_named_with_fake_steamcmd_and_unpack() {
    use crowbar_rs::tools::{download_workshop_full_with_options, DownloadNameOptions};
    use std::os::unix::fs::PermissionsExt;
    let root = tmpdir("dlname");
    let addon = root.join("addon");
    std::fs::create_dir_all(addon.join("lua")).unwrap();
    std::fs::write(addon.join("lua/x.lua"), b"print(1)").unwrap();
    let src_gma = root.join("source.gma");
    crowbar_rs::packages::gma_pack(&addon, &src_gma).unwrap();
    let fake = root.join("fake-steamcmd");
    std::fs::write(
        &fake,
        "#!/bin/sh\nd=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\ncase \"$*\" in *\"+workshop_download_item 4000 123456\"*) mkdir -p \"$d/steamapps/workshop/content/4000/123456\"; cp \"$d/source.gma\" \"$d/steamapps/workshop/content/4000/123456/addon.gma\";; esac\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake, perms).unwrap();
    let out = root.join("out");
    let naming = DownloadNameOptions::default();
    let outcome = download_workshop_full_with_options(
        4000,
        123456,
        None,
        Some(&fake),
        Some(&out),
        true,
        &naming,
        Some("Example Title With Spaces"),
        Some(1577934240),
    )
    .unwrap();
    assert_eq!(outcome.gma_files.len(), 1);
    let dest = out.join("Example_Title_With_Spaces_123456_2020-01-02-0304.gma");
    assert!(dest.is_file(), "missing dest {:?}", dest);
    assert!(out
        .join("Example_Title_With_Spaces_123456_2020-01-02-0304/lua/x.lua")
        .is_file());
    // Title/date read from GMA metadata when no override is supplied.
    let out2 = root.join("out2");
    let outcome2 = download_workshop_full_with_options(
        4000,
        123456,
        None,
        Some(&fake),
        Some(&out2),
        false,
        &naming,
        None,
        None,
    )
    .unwrap();
    assert_eq!(outcome2.gma_files.len(), 1);
    // gma_pack writes current unix time and addon name from folder name.
    let files: Vec<String> = std::fs::read_dir(&out2)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(files.len(), 1, "{:?}", files);
    assert!(files[0].starts_with("addon_123456_"), "{:?}", files);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gmpublish_plans_and_delete_preflight() {
    use crowbar_rs::tools::{
        delete_item_preflight, delete_workshop_item, gmpublish_create_plan,
        gmpublish_list_plan, gmpublish_update_plan,
    };
    let gma = std::path::Path::new("/tmp/addon.gma");
    let icon = std::path::Path::new("/tmp/icon.jpg");
    assert_eq!(
        gmpublish_create_plan(gma, icon),
        vec!["create", "-icon", "/tmp/icon.jpg", "-addon", "/tmp/addon.gma"]
    );
    assert_eq!(
        gmpublish_update_plan(42, Some(gma), Some(icon), "fixed").unwrap(),
        vec![
            "update", "-id", "42", "-addon", "/tmp/addon.gma", "-icon", "/tmp/icon.jpg",
            "-changes", "fixed"
        ]
    );
    assert_eq!(
        gmpublish_update_plan(42, None, Some(icon), "").unwrap(),
        vec!["update", "-id", "42", "-icon", "/tmp/icon.jpg"]
    );
    assert!(gmpublish_update_plan(0, Some(gma), None, "").is_err());
    assert!(gmpublish_update_plan(42, None, None, "").is_err());
    assert_eq!(gmpublish_list_plan(), vec!["list"]);
    assert!(delete_item_preflight(0, true).unwrap_err().to_string().contains("item ID"));
    assert!(delete_item_preflight(5, false)
        .unwrap_err()
        .to_string()
        .contains("confirmation"));
    assert!(delete_item_preflight(5, true).is_ok());
    let err = delete_workshop_item(5, true).unwrap_err().to_string();
    assert!(err.contains("Steamworks") && err.contains("DeleteItem"), "{}", err);
}

#[cfg(unix)]
#[test]
fn gmpublish_create_and_update_with_fake_tool() {
    use crowbar_rs::tools::{
        list_workshop_gmpublish, publish_workshop_gmpublish,
    };
    use std::os::unix::fs::PermissionsExt;
    let root = tmpdir("gmpub");
    let addon = root.join("addon");
    std::fs::create_dir_all(addon.join("lua")).unwrap();
    std::fs::write(addon.join("lua/x.lua"), b"print(1)").unwrap();
    let icon = root.join("icon.jpg");
    std::fs::write(&icon, b"jpg").unwrap();
    let fake = root.join("fake-gmpublish");
    std::fs::write(
        &fake,
        "#!/bin/sh\nd=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\nprintf '%s\\n' \"$@\" > \"$d/args.txt\"\ncase \"$1\" in\n list) echo 'Workshop items:'; echo '42 My Addon';;\n create) echo 'Successfully created item 999';;\n update) echo 'Successfully updated item';;\nesac\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake, perms).unwrap();

    let msg = publish_workshop_gmpublish(
        &addon,
        0,
        Some("My Title"),
        &["Model".to_string()],
        Some(&icon),
        "",
        Some(&fake),
    )
    .unwrap();
    assert!(msg.contains("Published new"), "{}", msg);
    let args = std::fs::read_to_string(root.join("args.txt")).unwrap();
    let lines: Vec<&str> = args.lines().collect();
    assert_eq!(lines[0], "create");
    assert_eq!(lines[1], "-icon");
    assert_eq!(lines[2], icon.to_string_lossy());
    assert_eq!(lines[3], "-addon");
    assert!(lines[4].ends_with(".gma"), "{}", lines[4]);
    let json = crowbar_rs::tools::read_addon_json(&addon.join("addon.json")).unwrap();
    assert_eq!(json.title, "My Title");

    let msg = publish_workshop_gmpublish(
        &addon,
        42,
        Some("My Title"),
        &[],
        Some(&icon),
        "fixed bug",
        Some(&fake),
    )
    .unwrap();
    assert!(msg.contains("Updated Workshop item 42"), "{}", msg);
    let args = std::fs::read_to_string(root.join("args.txt")).unwrap();
    let lines: Vec<&str> = args.lines().collect();
    assert_eq!(&lines[0..3], &["update", "-id", "42"]);
    assert!(lines.contains(&"-changes") && lines.contains(&"fixed bug"));
    // Create requires icon; update accepts icon-only or addon.
    assert!(publish_workshop_gmpublish(&addon, 0, None, &[], None, "", Some(&fake)).is_err());
    // List.
    let out = list_workshop_gmpublish(Some(&fake)).unwrap();
    assert!(out.contains("Workshop items:") && out.contains("42 My Addon"), "{}", out);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn process_after_download_gmod_folder_layout() {
    use crowbar_rs::tools::process_file_after_download_gmod;
    let root = tmpdir("postfolder");
    let addon = root.join("addon");
    std::fs::create_dir_all(addon.join("lua")).unwrap();
    std::fs::write(addon.join("lua/x.lua"), b"print(1)").unwrap();
    let gma = root.join("src.gma");
    crowbar_rs::packages::gma_pack(&addon, &gma).unwrap();

    // Directory with one .gma -> "<folder name>.gma" sibling, folder removed.
    let item = root.join("123456");
    std::fs::create_dir_all(&item).unwrap();
    std::fs::copy(&gma, item.join("addon.gma")).unwrap();
    let res = process_file_after_download_gmod(&item, None).unwrap();
    assert_eq!(res, root.join("123456.gma"));
    assert!(res.is_file());
    assert!(!item.exists(), "empty folder should be removed");
    assert_eq!(std::fs::read(&res).unwrap(), std::fs::read(&gma).unwrap());

    // Existing target gets the "(1)" unique suffix.
    let item2 = root.join("123456");
    std::fs::create_dir_all(&item2).unwrap();
    std::fs::copy(&gma, item2.join("addon.gma")).unwrap();
    let res2 = process_file_after_download_gmod(&item2, None).unwrap();
    assert_eq!(res2, root.join("123456(1).gma"));
    assert!(res2.is_file());

    // Directory with multiple .gma files is returned unchanged.
    let multi = root.join("multi");
    std::fs::create_dir_all(&multi).unwrap();
    std::fs::copy(&gma, multi.join("a.gma")).unwrap();
    std::fs::copy(&gma, multi.join("b.gma")).unwrap();
    let res3 = process_file_after_download_gmod(&multi, None).unwrap();
    assert_eq!(res3, multi);
    assert!(multi.join("a.gma").is_file() && multi.join("b.gma").is_file());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn process_after_download_gmod_lzma() {
    use crowbar_rs::tools::process_file_after_download_gmod;
    if std::process::Command::new("lzma")
        .arg("--version")
        .output()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        return;
    }
    let root = tmpdir("postlzma");
    let addon = root.join("addon");
    std::fs::create_dir_all(addon.join("lua")).unwrap();
    std::fs::write(addon.join("lua/x.lua"), b"print(42)").unwrap();
    let gma = root.join("src.gma");
    crowbar_rs::packages::gma_pack(&addon, &gma).unwrap();
    // Compress with the system lzma CLI: lzma -z -c src.gma > download.gma
    let comp = std::process::Command::new("lzma")
        .args(["-z", "-c", gma.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(comp.status.success());
    let download = root.join("download.gma");
    std::fs::write(&download, &comp.stdout).unwrap();
    let res = process_file_after_download_gmod(&download, None).unwrap();
    assert_eq!(res, root.join("download.gma"));
    assert_eq!(std::fs::read(&res).unwrap(), std::fs::read(&gma).unwrap());
    assert!(!root.join("download.lzma").exists(), ".lzma should be deleted");
    // The decompressed GMA is valid.
    let out = root.join("unpacked");
    crowbar_rs::packages::gma_unpack(&res, &out).unwrap();
    assert_eq!(std::fs::read(out.join("lua/x.lua")).unwrap(), b"print(42)");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn download_gmod_lzma_with_fake_steamcmd_and_convert() {
    use crowbar_rs::tools::{
        download_workshop_full_with_post_options, DownloadNameOptions, DownloadPostOptions,
    };
    use std::os::unix::fs::PermissionsExt;
    if std::process::Command::new("lzma")
        .arg("--version")
        .output()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        return;
    }
    let root = tmpdir("dllzma");
    let addon = root.join("addon");
    std::fs::create_dir_all(addon.join("lua")).unwrap();
    std::fs::write(addon.join("lua/x.lua"), b"print(7)").unwrap();
    let gma = root.join("source.gma");
    crowbar_rs::packages::gma_pack(&addon, &gma).unwrap();
    let comp = std::process::Command::new("lzma")
        .args(["-z", "-c", gma.to_str().unwrap()])
        .output()
        .unwrap();
    std::fs::write(root.join("source.lzma"), &comp.stdout).unwrap();
    let fake = root.join("fake-steamcmd");
    std::fs::write(
        &fake,
        "#!/bin/sh\nd=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\ncase \"$*\" in *\"+workshop_download_item 4000 777\"*) mkdir -p \"$d/steamapps/workshop/content/4000/777\"; cp \"$d/source.lzma\" \"$d/steamapps/workshop/content/4000/777/addon.lzma\";; esac\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake, perms).unwrap();
    let out = root.join("out");
    let mut naming = DownloadNameOptions::default();
    naming.prepend_title = false;
    naming.append_datetime = false;
    let post = DownloadPostOptions {
        convert_expected: true,
        lzma_exe: None,
    };
    let outcome = download_workshop_full_with_post_options(
        4000,
        777,
        None,
        Some(&fake),
        Some(&out),
        false,
        &naming,
        Some("ignored"),
        Some(0),
        &post,
    )
    .unwrap();
    assert_eq!(outcome.gma_files.len(), 1);
    let converted = out.join("777.gma");
    assert!(converted.is_file(), "expected converted gma at {:?}", converted);
    assert!(!out.join("777.lzma").exists());
    let unpacked = root.join("unpacked");
    crowbar_rs::packages::gma_unpack(&converted, &unpacked).unwrap();
    assert_eq!(std::fs::read(unpacked.join("lua/x.lua")).unwrap(), b"print(7)");
    let _ = std::fs::remove_dir_all(&root);
}
