use crowbar_rs::packages::{
    apk_pack, apk_unpack, create_models_folder_tree, gma_pack, gma_read_metadata, gma_unpack,
    list_vpk_entries, pack_package, unpack_folder, unpack_package, unpack_package_with,
    vpk_pack_multi, vpk_unpack, UnpackOptions,
};
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "crowbar_rs-pkgx-{}-{}",
        tag,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn u32le(v: u32) -> [u8; 4] {
    v.to_le_bytes()
}

/// Hand-built APK per decompiled ApkFile.ReadHeader/ReadEntries:
/// id=9047, offsetOfFiles, fileCount, offsetOfDirectory, then file
/// blobs, then entries (nameSize, path NUL, dataOffset, dataSize,
/// nextEntryOffset, unknown).
fn build_apk(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let header = 16u32;
    let mut blobs: Vec<u8> = Vec::new();
    let mut offsets: Vec<u32> = Vec::new();
    let mut off = header;
    for (_, data) in entries {
        offsets.push(off);
        blobs.extend_from_slice(data);
        off += data.len() as u32;
    }
    let dir_off = header + blobs.len() as u32;
    let mut dir: Vec<u8> = Vec::new();
    for (i, (name, data)) in entries.iter().enumerate() {
        let entry_size = 4 + (name.len() as u32 + 1) + 16;
        let next = if i + 1 < entries.len() { entry_size } else { 0 };
        dir.extend_from_slice(&u32le(name.len() as u32 + 1));
        dir.extend_from_slice(name.as_bytes());
        dir.push(0);
        dir.extend_from_slice(&u32le(offsets[i]));
        dir.extend_from_slice(&u32le(data.len() as u32));
        dir.extend_from_slice(&u32le(next));
        dir.extend_from_slice(&u32le(0));
    }
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&u32le(9047)); // APK_ID
    out.extend_from_slice(&u32le(header)); // offsetOfFiles
    out.extend_from_slice(&u32le(entries.len() as u32));
    out.extend_from_slice(&u32le(dir_off));
    out.extend_from_slice(&blobs);
    out.extend_from_slice(&dir);
    out
}

#[test]
fn apk_handbuilt_unpack() {
    let root = tmpdir("apk");
    let apk = root.join("game.apk");
    std::fs::write(
        &apk,
        build_apk(&[
            ("models/a.mdl", b"MDL-data"),
            ("lua/b.lua", b"print(2)\n"),
        ]),
    )
    .unwrap();
    let out = root.join("out");
    let n = apk_unpack(&apk, &out).unwrap();
    assert_eq!(n, 2);
    assert_eq!(std::fs::read(out.join("models/a.mdl")).unwrap(), b"MDL-data");
    assert_eq!(std::fs::read(out.join("lua/b.lua")).unwrap(), b"print(2)\n");
    // Dispatch by extension routes .apk to the APK reader.
    let out2 = root.join("out2");
    assert_eq!(unpack_package(&apk, &out2).unwrap(), 2);
    assert_eq!(std::fs::read(out2.join("models/a.mdl")).unwrap(), b"MDL-data");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn apk_pack_roundtrip_and_bad_id() {
    let root = tmpdir("apkpack");
    let src = root.join("mod");
    std::fs::create_dir_all(src.join("sound")).unwrap();
    std::fs::write(src.join("sound/hit.wav"), b"RIFFfake").unwrap();
    std::fs::write(src.join("readme.txt"), b"hi").unwrap();
    let apk = root.join("mod.apk");
    assert_eq!(apk_pack(&src, &apk).unwrap(), 2);
    let out = root.join("out");
    assert_eq!(unpack_package(&apk, &out).unwrap(), 2);
    assert_eq!(std::fs::read(out.join("sound/hit.wav")).unwrap(), b"RIFFfake");
    assert_eq!(std::fs::read(out.join("readme.txt")).unwrap(), b"hi");

    let bad = root.join("bad.apk");
    std::fs::write(&bad, b"\x39\x30\x00\x00xxxx").unwrap(); // id 12345
    let err = apk_unpack(&bad, &root.join("o2")).unwrap_err().to_string();
    assert!(err.contains("not an APK"), "{}", err);
    let _ = std::fs::remove_dir_all(&root);
}

/// Hand-built FPX: Valve VPK layout with FPX_ID (872366386), one entry
/// in sibling archive _000.fpx and one inline (archive 0x7FFF).
fn build_fpx(sibling: &[u8], inline: &[u8]) -> Vec<u8> {
    let entry = |name: &str, arc: u16, off: u32, len: u32| -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(name.as_bytes());
        v.push(0);
        v.extend_from_slice(&u32le(0)); // crc
        v.extend_from_slice(&0u16.to_le_bytes()); // preload bytes
        v.extend_from_slice(&arc.to_le_bytes());
        v.extend_from_slice(&u32le(off));
        v.extend_from_slice(&u32le(len));
        v.extend_from_slice(&0xFFFFu16.to_le_bytes());
        v
    };
    let tree = |inline_off: u32| -> Vec<u8> {
        let mut t = Vec::new();
        t.extend_from_slice(b"txt\0");
        t.extend_from_slice(b"materials\0");
        t.extend_from_slice(&entry("a", 0, 0, sibling.len() as u32));
        t.extend_from_slice(&entry("b", 0x7FFF, inline_off, inline.len() as u32));
        t.push(0); // end filenames
        t.push(0); // end paths
        t.push(0); // end extensions
        t
    };
    let dir_len = tree(0).len() as u32;
    let mut out = Vec::new();
    out.extend_from_slice(&u32le(872_366_386)); // FPX_ID
    out.extend_from_slice(&u32le(1)); // version
    out.extend_from_slice(&u32le(dir_len));
    out.extend_from_slice(&tree(0));
    out.extend_from_slice(inline);
    out
}

#[test]
fn fpx_sibling_and_inline_unpack() {
    let root = tmpdir("fpx");
    let dir_file = root.join("test_fdr.fpx");
    let sibling = b"sibling-content";
    let inline = b"inline-content";
    std::fs::write(&dir_file, build_fpx(sibling, inline)).unwrap();
    std::fs::write(root.join("test_000.fpx"), sibling).unwrap();
    let out = root.join("out");
    let n = vpk_unpack(&dir_file, &out).unwrap();
    assert_eq!(n, 2);
    assert_eq!(
        std::fs::read(out.join("materials/a.txt")).unwrap(),
        sibling
    );
    assert_eq!(
        std::fs::read(out.join("materials/b.txt")).unwrap(),
        inline
    );
    // Dispatch by extension routes .fpx to the same reader.
    let out2 = root.join("out2");
    assert_eq!(unpack_package(&dir_file, &out2).unwrap(), 2);
    // Packing .fpx is not offered (the ++ packs only .gma/.vpk).
    assert!(pack_package(&root, &root.join("x.fpx")).is_err());
    let _ = std::fs::remove_dir_all(&root);
}

/// Hand-built VTMB VPK: file blobs first, then the directory
/// (nameLen u32, name chars without NUL, dataOffset, dataLength),
/// then footer (entryCount, directoryOffset, trailing 0 byte).
fn build_vtmb() -> Vec<u8> {
    let b1 = b"vtmb-hello";
    let b2 = b"second-file!";
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b1);
    out.extend_from_slice(b2);
    let dir_off = out.len() as u32;
    for (name, off, len) in [("data/a.txt", 0u32, b1.len() as u32), ("data/b.txt", b1.len() as u32, b2.len() as u32)] {
        out.extend_from_slice(&u32le(name.len() as u32));
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&u32le(off));
        out.extend_from_slice(&u32le(len));
    }
    out.extend_from_slice(&u32le(2)); // entryCount
    out.extend_from_slice(&u32le(dir_off));
    out.push(0);
    out
}

#[test]
fn vtmb_footer_unpack_and_garbage_rejected() {
    let root = tmpdir("vtmb");
    let vpk = root.join("data.vpk");
    std::fs::write(&vpk, build_vtmb()).unwrap();
    let out = root.join("out");
    let n = vpk_unpack(&vpk, &out).unwrap();
    assert_eq!(n, 2);
    assert_eq!(std::fs::read(out.join("data/a.txt")).unwrap(), b"vtmb-hello");
    assert_eq!(std::fs::read(out.join("data/b.txt")).unwrap(), b"second-file!");

    let junk = root.join("junk.vpk");
    std::fs::write(&junk, b"garbage-not-a-package").unwrap();
    assert!(vpk_unpack(&junk, &root.join("o2")).is_err());
    let _ = std::fs::remove_dir_all(&root);
}

fn hex_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    (0..b.len() / 2)
        .map(|i| {
            u8::from_str_radix(std::str::from_utf8(&b[i * 2..i * 2 + 2]).unwrap(), 16).unwrap()
        })
        .collect()
}

#[test]
fn lzham_decompress_known_vector() {
    // 540 bytes of "Titanfall VPK LZHAM block! " repeated 20 times,
    // compressed with lzham_codec 1.x dict_log2=20 uber (the stream
    // layout Titanfall VPK blocks use).
    let plain = b"Titanfall VPK LZHAM block! ".repeat(20);
    let cmp = hex_decode(
        "40831ab00546974616e66616c0d4c56504b204c005a48414d20616b6e626a21205400ea843fbc600c0ede0ae61",
    );
    let out = crowbar_rs::lzham::decompress_titanfall(&cmp, plain.len()).unwrap();
    assert_eq!(out, plain);
    // Garbage input must fail cleanly, not panic.
    assert!(crowbar_rs::lzham::decompress_titanfall(&[0u8; 8], 100).is_err());
}

#[test]
fn titanfall_vpk_v196610_unpack() {
    let dir = PathBuf::from("/tmp/opencode/tftest/tf/englishclient_mp_test.bsp_dir.vpk");
    if !dir.exists() {
        return;
    }
    let root = tmpdir("tfvpk");
    let out = root.join("out");
    let n = unpack_package(&dir, &out).unwrap();
    assert_eq!(n, 4);
    let plain = "Titanfall VPK LZHAM block! ".repeat(20);
    assert_eq!(
        std::fs::read(out.join("materials/stored.txt")).unwrap(),
        b"PRE:1STORED"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("materials/compressed.txt")).unwrap(),
        plain
    );
    assert_eq!(
        std::fs::read_to_string(out.join("scripts/multi.txt")).unwrap(),
        format!("AAAA{}", plain)
    );
    assert_eq!(std::fs::read(out.join("root.txt")).unwrap(), b"INLN");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn unpack_options_match_crowbar_settings() {
    let root = tmpdir("unpackopts");
    let src = root.join("addon");
    std::fs::create_dir_all(src.join("materials")).unwrap();
    std::fs::create_dir_all(src.join("scripts")).unwrap();
    std::fs::write(src.join("materials/a.vmt"), b"vmt").unwrap();
    std::fs::write(src.join("scripts/b.txt"), b"script").unwrap();
    let gma = root.join("mypkg.gma");
    assert_eq!(gma_pack(&src, &gma).unwrap(), 2);

    // folder_per_package: unpack into <out>/mypkg/...
    let out = root.join("out_folder");
    let opts = UnpackOptions {
        folder_per_package: true,
        keep_full_path: false,
        selected_relative_path: String::new(),
        log_file: false,
        append_log: false,
    };
    assert_eq!(unpack_package_with(&gma, &out, &opts).unwrap(), 2);
    assert_eq!(std::fs::read(out.join("mypkg/materials/a.vmt")).unwrap(), b"vmt");
    assert_eq!(std::fs::read(out.join("mypkg/scripts/b.txt")).unwrap(), b"script");

    // strip selected relative path prefix unless keep_full_path is set.
    let out = root.join("out_strip");
    let opts = UnpackOptions {
        folder_per_package: false,
        keep_full_path: false,
        selected_relative_path: "materials".to_string(),
        log_file: true,
        append_log: false,
    };
    assert_eq!(unpack_package_with(&gma, &out, &opts).unwrap(), 2);
    assert_eq!(std::fs::read(out.join("a.vmt")).unwrap(), b"vmt");
    assert_eq!(std::fs::read(out.join("scripts/b.txt")).unwrap(), b"script");
    assert!(!out.join("materials/a.vmt").exists());
    let log = std::fs::read_to_string(out.join("unpack-log.txt")).unwrap();
    assert!(log.contains("Unpacking from"), "{}", log);
    assert!(log.contains("materials/a.vmt"), "{}", log);

    // keep_full_path disables stripping.
    let out = root.join("out_keep");
    let opts = UnpackOptions {
        folder_per_package: false,
        keep_full_path: true,
        selected_relative_path: "materials".to_string(),
        log_file: false,
        append_log: false,
    };
    assert_eq!(unpack_package_with(&gma, &out, &opts).unwrap(), 2);
    assert_eq!(std::fs::read(out.join("materials/a.vmt")).unwrap(), b"vmt");

    // Default unpack_package keeps full path (no prefix selected).
    let out = root.join("out_default");
    assert_eq!(unpack_package(&gma, &out).unwrap(), 2);
    assert_eq!(std::fs::read(out.join("materials/a.vmt")).unwrap(), b"vmt");

    // Legacy public helpers still work.
    let out = root.join("out_gma");
    assert_eq!(gma_unpack(&gma, &out).unwrap(), 2);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gma_pack_uses_addon_json_title() {
    let root = tmpdir("gma-title");
    let src = root.join("addon");
    std::fs::create_dir_all(src.join("lua")).unwrap();
    std::fs::write(src.join("lua/test.lua"), b"print(1)").unwrap();
    // Crowbar++ Pack GMA regenerates addon.json from title/tags first.
    crowbar_rs::tools::create_addon_json(
        &src,
        "Mi Addon Title",
        &["Model".to_string(), "Tool".to_string()],
    )
    .unwrap();
    let gma = root.join("addon.gma");
    let n = gma_pack(&src, &gma).unwrap();
    assert_eq!(n, 2, "addon.json + lua file");
    let data = std::fs::read(&gma).unwrap();
    assert_eq!(&data[0..4], b"GMAD");
    // header: GMAD(4) version(1) steamid(8) timestamp(8) required(cstr) name(cstr)
    let mut pos = 4 + 1 + 8 + 8;
    assert_eq!(data[pos], 0, "empty requiredContent");
    pos += 1;
    let start = pos;
    while data[pos] != 0 {
        pos += 1;
    }
    let name = std::str::from_utf8(&data[start..pos]).unwrap();
    assert_eq!(name, "Mi Addon Title");
    // Unpacking returns addon.json too.
    let out = root.join("out");
    unpack_package(&gma, &out).unwrap();
    assert!(out.join("addon.json").is_file());
    let info = crowbar_rs::tools::read_addon_json(&out.join("addon.json")).unwrap();
    assert_eq!(info.title, "Mi Addon Title");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gma_metadata_description_author_from_addon_json() {
    let root = tmpdir("gma-meta");
    let src = root.join("addon");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("data.txt"), b"x").unwrap();
    std::fs::write(
        src.join("addon.json"),
        "{\n\t\"title\": \"Full Meta\",\n\t\"type\": \"model\",\n\t\"tags\": [\"tool\"],\n\t\"ignore\": [\"*.psd\"],\n\t\"description\": \"A description\\nwith newline\",\n\t\"author\": \"Tester\"\n}\n",
    )
    .unwrap();
    let gma = root.join("meta.gma");
    gma_pack(&src, &gma).unwrap();
    let meta = gma_read_metadata(&gma).unwrap();
    assert_eq!(meta.version, 3);
    assert_eq!(meta.required_content, "");
    assert_eq!(meta.name, "Full Meta");
    assert_eq!(meta.description, "A description\nwith newline");
    assert_eq!(meta.author, "Tester");
    assert_eq!(meta.addon_version, 1);
    // And the addon.json metadata parser exposes the same fields.
    let info = crowbar_rs::tools::read_addon_json(&src.join("addon.json")).unwrap();
    assert_eq!(info.title, "Full Meta");
    assert_eq!(info.type_name, "Model");
    assert_eq!(info.tags, vec!["Tool".to_string()]);
    assert_eq!(info.ignore, vec!["*.psd".to_string()]);
    assert_eq!(info.description, "A description\nwith newline");
    assert_eq!(info.author, "Tester");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn models_folder_tree_from_game_vpk() {
    let root = tmpdir("models-tree");
    let game = root.join("game");
    let gamemod = game.join("garrysmod");
    std::fs::create_dir_all(&gamemod).unwrap();
    std::fs::write(gamemod.join("gameinfo.txt"), b"GameInfo").unwrap();
    // VPK inside the game setup folder with models/ and non-models entries.
    let src = root.join("addon_src");
    std::fs::create_dir_all(src.join("models/player")).unwrap();
    std::fs::create_dir_all(src.join("models/weapons")).unwrap();
    std::fs::create_dir_all(src.join("materials")).unwrap();
    std::fs::write(src.join("models/player/foo.mdl"), b"mdl").unwrap();
    std::fs::write(src.join("models/weapons/bar.mdl"), b"mdl2").unwrap();
    std::fs::write(src.join("materials/x.vmt"), b"vmt").unwrap();
    // Use multi so the scanner also exercises _NNN -> _dir resolution
    // and dedupe.
    vpk_pack_multi(&src, &game.join("addon.vpk"), 0).unwrap();
    assert!(game.join("addon_dir.vpk").exists());
    assert!(game.join("addon_000.vpk").exists());

    let entries = list_vpk_entries(&game.join("addon_dir.vpk")).unwrap();
    assert!(entries.contains(&"models/player/foo.mdl".to_string()), "{:?}", entries);
    assert!(entries.contains(&"materials/x.vmt".to_string()), "{:?}", entries);

    let tree = create_models_folder_tree(&game).unwrap();
    assert_eq!(tree.packages_scanned, 1, "{:?}", tree);
    assert_eq!(tree.packages_failed, 0, "{:?}", tree);
    assert_eq!(tree.model_entries, 2, "{:?}", tree);
    assert_eq!(tree.dirs_created, 2, "{:?}", tree);
    assert!(game.join("models/player").is_dir());
    assert!(game.join("models/weapons").is_dir());
    assert!(!game.join("materials").exists());
    // Second run is idempotent: dirs already exist.
    let tree2 = create_models_folder_tree(&game).unwrap();
    assert_eq!(tree2.dirs_created, 0, "{:?}", tree2);
    assert_eq!(tree2.model_entries, 2);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn unpack_folder_modes() {
    let root = tmpdir("folder-modes");
    let pkgs = root.join("pkgs");
    std::fs::create_dir_all(pkgs.join("nested")).unwrap();
    // top-level a.gma
    let a_src = root.join("a_src");
    std::fs::create_dir_all(a_src.join("materials")).unwrap();
    std::fs::write(a_src.join("materials/top.vmt"), b"top").unwrap();
    gma_pack(&a_src, &pkgs.join("a.gma")).unwrap();
    // nested b.gma
    let b_src = root.join("b_src");
    std::fs::create_dir_all(&b_src).unwrap();
    std::fs::write(b_src.join("nested.txt"), b"nested").unwrap();
    gma_pack(&b_src, &pkgs.join("nested/b.gma")).unwrap();
    // top-level multi-file VPK: alpha_dir.vpk + alpha_000.vpk
    let v_src = root.join("v_src");
    std::fs::create_dir_all(v_src.join("scripts")).unwrap();
    std::fs::write(v_src.join("scripts/v.txt"), b"vpkc").unwrap();
    vpk_pack_multi(&v_src, &pkgs.join("alpha.vpk"), 0).unwrap();
    assert!(pkgs.join("alpha_dir.vpk").exists());
    assert!(pkgs.join("alpha_000.vpk").exists());

    // Folder mode (non-recursive): a.gma + alpha_dir (deduped) only.
    let opts = UnpackOptions {
        log_file: true,
        ..Default::default()
    };
    let out = root.join("out_folder");
    let (pkgs_n, files_n) = unpack_folder(&pkgs, &out, false, &opts).unwrap();
    assert_eq!((pkgs_n, files_n), (2, 2), "folder mode");
    assert_eq!(std::fs::read(out.join("materials/top.vmt")).unwrap(), b"top");
    assert_eq!(std::fs::read(out.join("scripts/v.txt")).unwrap(), b"vpkc");
    assert!(!out.join("nested.txt").exists());
    let log = std::fs::read_to_string(out.join("unpack-log.txt")).unwrap();
    assert!(log.contains("Unpacking folder"), "{}", log);
    assert_eq!(log.matches("Unpacking from").count(), 2, "{}", log);

    // Folder and subfolders: includes nested/b.gma.
    let out = root.join("out_recursive");
    let opts = UnpackOptions {
        log_file: true,
        folder_per_package: true,
        ..Default::default()
    };
    let (pkgs_n, files_n) = unpack_folder(&pkgs, &out, true, &opts).unwrap();
    assert_eq!((pkgs_n, files_n), (3, 3), "recursive mode");
    assert_eq!(std::fs::read(out.join("a/materials/top.vmt")).unwrap(), b"top");
    assert_eq!(std::fs::read(out.join("b/nested.txt")).unwrap(), b"nested");
    assert_eq!(std::fs::read(out.join("alpha_dir/scripts/v.txt")).unwrap(), b"vpkc");
    let log = std::fs::read_to_string(out.join("unpack-log.txt")).unwrap();
    assert_eq!(log.matches("Unpacking from").count(), 3, "{}", log);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vpk_multi_split_roundtrip() {
    let root = tmpdir("vpk-multi");
    let src = root.join("content");
    std::fs::create_dir_all(src.join("materials")).unwrap();
    std::fs::write(src.join("materials/a.txt"), b"aaaaaaaa").unwrap(); // 8
    std::fs::write(src.join("materials/b.txt"), b"bbbbbbbb").unwrap(); // 8
    std::fs::write(src.join("materials/c.txt"), b"cccccccc").unwrap(); // 8

    // Chunk 10: each 8-byte file needs its own archive.
    let dir_file = root.join("bundle_dir.vpk");
    let n = vpk_pack_multi(&src, &dir_file, 10).unwrap();
    assert_eq!(n, 3);
    for sib in ["bundle_000.vpk", "bundle_001.vpk", "bundle_002.vpk"] {
        assert!(root.join(sib).exists(), "missing {}", sib);
        assert_eq!(std::fs::read(root.join(sib)).unwrap().len(), 8, "{}", sib);
    }
    let out = root.join("out");
    assert_eq!(vpk_unpack(&dir_file, &out).unwrap(), 3);
    assert_eq!(std::fs::read(out.join("materials/a.txt")).unwrap(), b"aaaaaaaa");
    assert_eq!(std::fs::read(out.join("materials/b.txt")).unwrap(), b"bbbbbbbb");
    assert_eq!(std::fs::read(out.join("materials/c.txt")).unwrap(), b"cccccccc");

    // Output without _dir suffix is normalized to *_dir.vpk.
    let plain = root.join("plain.vpk");
    vpk_pack_multi(&src, &plain, 0).unwrap();
    let normalized = root.join("plain_dir.vpk");
    assert!(normalized.exists());
    assert!(root.join("plain_000.vpk").exists());
    assert_eq!(std::fs::read(root.join("plain_000.vpk")).unwrap().len(), 24);
    let out2 = root.join("out2");
    assert_eq!(unpack_package(&normalized, &out2).unwrap(), 3);
    assert_eq!(std::fs::read(out2.join("materials/c.txt")).unwrap(), b"cccccccc");
    let _ = std::fs::remove_dir_all(&root);
}
