use crowbar_rs::filemanager::*;
use std::path::PathBuf;

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-fm-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn path_helpers_clean_tested_longest_top_relative() {
    assert_eq!(
        get_path_file_name_without_extension("a/b/c.txt"),
        "a/b/c"
    );
    assert_eq!(get_path_file_name_without_extension("c.txt"), "c");
    assert_eq!(get_clean_path("a/b<bad>:c/", false), "a/bbad:c");
    assert_eq!(get_clean_path("a/b\\", false), "a/b");

    let root = tmp("paths");
    let file = root.join("x.txt");
    std::fs::write(&file, b"1").unwrap();
    let s = file.to_string_lossy().into_owned();
    assert_eq!(
        get_tested_path_file_name(&s),
        format!("{}/x(1).txt", root.to_string_lossy())
    );
    std::fs::write(root.join("x(1).txt"), b"2").unwrap();
    assert_eq!(
        get_tested_path_file_name(&s),
        format!("{}/x(2).txt", root.to_string_lossy())
    );
    let dir = root.join("d");
    std::fs::create_dir(&dir).unwrap();
    let ds = dir.to_string_lossy().into_owned();
    assert_eq!(get_tested_path(&ds), format!("{}(1)", ds));

    let exist = root.join("exist");
    std::fs::create_dir_all(&exist).unwrap();
    let deep = exist.join("a/b/c");
    let (extant, top_missing) = get_longest_extant_path(&deep.to_string_lossy());
    assert_eq!(PathBuf::from(&extant), exist);
    // C# recursion leaves the shallowest non-existing path in
    // topNonextantPath (every level overwrites it while unwinding).
    assert_eq!(PathBuf::from(&top_missing), exist.join("a"));
    let (extant2, top_missing2) =
        get_longest_extant_path(&exist.to_string_lossy());
    assert_eq!(PathBuf::from(&extant2), exist);
    assert_eq!(top_missing2, "");

    assert_eq!(get_top_folder_path("a/b/c.txt"), "a");
    assert_eq!(get_top_folder_path("/a/b/c.txt"), "/a");
    assert_eq!(get_top_folder_path("file.txt"), "");
    assert_eq!(get_top_folder_path("C:\\a\\b\\c.txt"), "C:/a");

    let rel = get_relative_path_file_name("/a/b/c", "/a/b/d/e.txt");
    assert_eq!(rel, "../d/e.txt");
    let rel = get_relative_path_file_name("/a/b", "/a/b/c/d.txt");
    assert_eq!(rel, "c/d.txt");
    assert_eq!(get_relative_path_file_name("", "/x/y.txt"), "/x/y.txt");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn keyvalue_tokens_lines_and_path_creation() {
    assert_eq!(read_null_terminated_string(b"abc\0def"), "abc");
    assert_eq!(read_null_terminated_string(b"abcdef"), "abcdef");
    assert_eq!(read_null_terminated_string(b"\0x"), "");

    let mut buf = "  // comment\n\"GameInfo\"\n{\n\tgame\t\t\"Test Game\"\n\tSearchPaths { }\n}".to_string();
    assert_eq!(read_key_value_token(&mut buf), "GameInfo");
    assert_eq!(read_key_value_token(&mut buf), "{");
    assert_eq!(read_key_value_token(&mut buf), "game");
    assert_eq!(read_key_value_token(&mut buf), "Test Game");
    assert_eq!(read_key_value_token(&mut buf), "SearchPaths");
    assert_eq!(read_key_value_token(&mut buf), "{");
    assert_eq!(read_key_value_token(&mut buf), "}");
    assert_eq!(read_key_value_token(&mut buf), "}");
    assert_eq!(read_key_value_token(&mut buf), "");
    let mut comment_only = "// no newline".to_string();
    assert_eq!(read_key_value_token(&mut comment_only), "");
    let mut quoted = "\"a b\" rest".to_string();
    assert_eq!(read_key_value_token(&mut quoted), "a b");
    assert_eq!(quoted, " rest");

    assert_eq!(
        read_key_value_line("\"key\" \"value\""),
        ("key".to_string(), "value".to_string(), true)
    );
    // Leading text before the first quote yields 4 parts -> fallback.
    assert_eq!(
        read_key_value_line("\t\"key\" \"value\""),
        (
            "\t\"key\" \"value\"".to_string(),
            "\t\"key\" \"value\"".to_string(),
            false
        )
    );
    assert_eq!(
        read_key_value_line("bare"),
        ("bare".to_string(), "bare".to_string(), false)
    );
    assert_eq!(
        read_key_value_line(""),
        ("".to_string(), "".to_string(), false)
    );

    let root = tmp("createpath");
    let nested = root.join("a/b/c");
    let s = nested.to_string_lossy().into_owned();
    create_path(&s).unwrap();
    assert!(nested.is_dir());
    assert!(path_exists_after_try_to_create(&s));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn delete_empty_subpath_copy_size_and_folder_files() {
    let root = tmp("fs");
    let empty = root.join("empty1");
    std::fs::create_dir_all(empty.join("empty2")).unwrap();
    let full = root.join("full");
    std::fs::create_dir_all(&full).unwrap();
    std::fs::write(full.join("keep.txt"), b"keep").unwrap();

    let _ = delete_empty_subpath(&root.to_string_lossy());
    assert!(root.is_dir());
    assert!(!empty.exists());
    assert!(full.join("keep.txt").is_file());
    assert_eq!(delete_empty_subpath(&root.to_string_lossy()), "");
    // Single empty directory: returns its path after deleting it.
    let only_root = tmp("onlyempty");
    let only = only_root.join("only");
    std::fs::create_dir_all(&only).unwrap();
    let last = delete_empty_subpath(&only.to_string_lossy());
    assert_eq!(PathBuf::from(last), only);
    assert!(!only.exists());
    assert!(only_root.is_dir());

    // CopyFolder (overwrite true copies everything; false rejects existing).
    let src = tmp("copysrc");
    std::fs::create_dir_all(src.join("sub")).unwrap();
    std::fs::write(src.join("a.txt"), b"aaa").unwrap();
    std::fs::write(src.join("sub/b.txt"), b"bb").unwrap();
    let dst = tmp("copydst");
    copy_folder(&src, &dst, true).unwrap();
    assert_eq!(std::fs::read(dst.join("a.txt")).unwrap(), b"aaa");
    assert_eq!(std::fs::read(dst.join("sub/b.txt")).unwrap(), b"bb");
    std::fs::write(src.join("a.txt"), b"aaaa").unwrap();
    copy_folder(&src, &dst, true).unwrap();
    assert_eq!(std::fs::read(dst.join("a.txt")).unwrap(), b"aaaa");
    let err = copy_folder(&src, &dst, false).unwrap_err().to_string();
    assert!(err.contains("already exists"), "{}", err);

    assert_eq!(get_folder_size(&src), 4 + 2);
    assert_eq!(get_folder_size(&root.join("missing")), 0);

    let pack = tmp("files");
    std::fs::write(pack.join("a.gma"), b"1").unwrap();
    std::fs::write(pack.join("B.GMA"), b"22").unwrap();
    std::fs::write(pack.join("c.txt"), b"333").unwrap();
    std::fs::create_dir_all(pack.join("sub")).unwrap();
    std::fs::write(pack.join("sub/d.gma"), b"4").unwrap();
    let gmas: Vec<String> = get_folder_files(&pack, "*.gma")
        .into_iter()
        .map(|p| {
            PathBuf::from(p)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(gmas, vec!["B.GMA", "a.gma"]);
    let all: Vec<String> = get_folder_files(&pack, "*")
        .into_iter()
        .map(|p| {
            PathBuf::from(p)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(all, vec!["B.GMA", "a.gma", "c.txt"]);
    let pref = get_folder_files(&pack, "a.*");
    assert_eq!(pref.len(), 1);
    let _ = std::fs::remove_dir_all(&src);
    let _ = std::fs::remove_dir_all(&dst);
    let _ = std::fs::remove_dir_all(&pack);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&only_root);
}
