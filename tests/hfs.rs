use crowbar_rs::hfs::{parse_hfs, HFS_ID, HFS_MAIN_SIGNATURE};
use crowbar_rs::hfs_key::HFS_FILE_NAME_KEY;
use crowbar_rs::packages::unpack_package;
use std::path::PathBuf;

fn enc(name: &str, pos: usize) -> Vec<u8> {
    name.as_bytes()
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ HFS_FILE_NAME_KEY[(pos + i) & (HFS_FILE_NAME_KEY.len() - 1)])
        .collect()
}

fn put_u16(d: &mut Vec<u8>, at: usize, v: u16) {
    d[at..at + 2].copy_from_slice(&v.to_le_bytes());
}
fn put_u32(d: &mut Vec<u8>, at: usize, v: u32) {
    d[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn push_main_entry(d: &mut Vec<u8>, name: &str, data_header_offset: u32) {
    let start = d.len();
    d.resize(start + 46, 0);
    put_u32(d, start, HFS_ID);
    put_u16(d, start + 28, name.len() as u16);
    put_u32(d, start + 42, data_header_offset);
    let name_pos = d.len();
    d.extend_from_slice(&enc(name, name_pos));
}

fn push_data_block(d: &mut Vec<u8>, name: &str, payload: &[u8]) -> u32 {
    let start = d.len();
    d.resize(start + 30, 0);
    put_u32(d, start, HFS_ID);
    put_u32(d, start + 18, payload.len() as u32); // compressed
    put_u32(d, start + 22, payload.len() as u32); // decompressed
    put_u16(d, start + 26, name.len() as u16);
    let name_pos = d.len();
    d.extend_from_slice(&enc(name, name_pos));
    d.extend_from_slice(payload);
    start as u32
}

fn build_hfs() -> Vec<u8> {
    // 0..4 id, 4..8 main signature, 8..28 main header (6 pad, count,
    // u32, dirOffset), entries from 28.
    let mut d = vec![0u8; 28];
    put_u32(&mut d, 0, HFS_ID);
    put_u32(&mut d, 4, HFS_MAIN_SIGNATURE);
    put_u16(&mut d, 14, 2); // count
    put_u32(&mut d, 20, 28); // directory offset
    let e1_start = d.len();
    push_main_entry(&mut d, "file1.bin", 0);
    let e1_name = 9usize;
    let e2_start = d.len();
    push_main_entry(&mut d, "sub/secret.comp", 0);
    let e2_name = 15usize;
    let b1 = push_data_block(&mut d, "file1.bin", b"HELLO");
    let b2 = push_data_block(&mut d, "sub/secret.comp", b"COMPDATA");
    put_u32(&mut d, e2_start + 42, b2);
    put_u32(&mut d, e1_start + 42, b1);
    let _ = e1_name + e2_name;
    d
}

#[test]
fn hfs_parse_and_unpack() {
    let data = build_hfs();
    let entries = parse_hfs(&data).unwrap();
    assert_eq!(entries.len(), 2, "{:?}", entries);
    assert_eq!(entries[0].file_name, "file1.bin");
    assert_eq!(entries[0].display_name, "file1.bin");
    assert_eq!(entries[0].compressed_size, 5);
    assert_eq!(entries[1].file_name, "sub/secret.comp");
    assert_eq!(entries[1].display_name, "secret");
    assert_eq!(entries[1].compressed_size, 8);
    assert_eq!(
        &data[entries[0].data_offset..entries[0].data_offset + 5],
        b"HELLO"
    );
    assert_eq!(
        &data[entries[1].data_offset..entries[1].data_offset + 8],
        b"COMPDATA"
    );

    let root = std::env::temp_dir().join(format!("crowbar_rs-hfs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let archive = root.join("test.hfs");
    std::fs::write(&archive, &data).unwrap();
    let out = root.join("out");
    let n = unpack_package(&archive, &out).unwrap();
    assert_eq!(n, 2);
    assert_eq!(std::fs::read(out.join("file1.bin")).unwrap(), b"HELLO");
    assert_eq!(std::fs::read(out.join("secret")).unwrap(), b"COMPDATA");

    // Wrong id is rejected.
    let mut bad = data.clone();
    bad[0] = 0;
    assert!(parse_hfs(&bad).is_err());
    let _ = std::fs::remove_dir_all(&root);
}
