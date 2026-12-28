use crowbar_rs::packages::{gma_pack, gma_unpack, vpk_pack, vpk_unpack};
use crowbar_rs::reader::crc32;
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-test-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn crc32_known_vector() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
}

#[test]
fn gma_roundtrip() {
    let root = tmpdir("gma");
    let src = root.join("addon");
    std::fs::create_dir_all(src.join("lua")).unwrap();
    std::fs::write(src.join("lua/test.lua"), b"print(1)\n").unwrap();
    std::fs::write(src.join("data.txt"), b"hello gma").unwrap();
    let gma = root.join("test.gma");
    let n = gma_pack(&src, &gma).unwrap();
    assert_eq!(n, 2);
    let out = root.join("out");
    gma_unpack(&gma, &out).unwrap();
    assert_eq!(std::fs::read(out.join("lua/test.lua")).unwrap(), b"print(1)\n");
    assert_eq!(std::fs::read(out.join("data.txt")).unwrap(), b"hello gma");
}

#[test]
fn vpk_roundtrip() {
    let root = tmpdir("vpk");
    let src = root.join("content");
    std::fs::create_dir_all(src.join("materials")).unwrap();
    std::fs::write(src.join("materials/a.vmt"), b"\"VertexLitGeneric\" {}").unwrap();
    let vpk = root.join("test_dir.vpk");
    let n = vpk_pack(&src, &vpk).unwrap();
    assert_eq!(n, 1);
    let out = root.join("out");
    let m = vpk_unpack(&vpk, &out).unwrap();
    assert_eq!(m, 1);
    assert_eq!(
        std::fs::read(out.join("materials/a.vmt")).unwrap(),
        b"\"VertexLitGeneric\" {}"
    );
}
