//! Crowbar++ HfsFile/HfsFileData/HfsDirectoryEntry/HfsMainDirectoryEntry:
//! HFS package reader (XOR-obfuscated file names with the 4096-byte
//! fileNameKey table, raw entry payloads).

use crate::reader::Reader;
use crate::hfs_key::HFS_FILE_NAME_KEY;
use anyhow::{bail, Result};

pub const HFS_ID: u32 = 33_637_960; // 0x02014648 "HF\x01\x02"
pub const HFS_MAIN_SIGNATURE: u32 = 101_008_968; // 0x06054648 "HF\x05\x06"

#[derive(Debug, Clone, Default)]
pub struct HfsEntry {
    pub file_name: String,
    pub display_name: String,
    pub data_offset: usize,
    pub compressed_size: u32,
    pub decompressed_size: u32,
}

pub fn decode_block_with_key(offset: usize, bytes: &mut [u8]) {
    for (i, b) in bytes.iter_mut().enumerate() {
        *b ^= HFS_FILE_NAME_KEY[(offset + i) & (HFS_FILE_NAME_KEY.len() - 1)];
    }
}

fn decode_name(data: &[u8], pos: usize, size: usize) -> String {
    if pos + size > data.len() {
        return String::new();
    }
    let mut bytes = data[pos..pos + size].to_vec();
    decode_block_with_key(pos, &mut bytes);
    let stop = bytes.iter().position(|&c| c == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..stop]).into_owned()
}

/// HfsFile.ReadEntries: parse file entries from an HFS archive.
/// Returns an error only when the archive id is not HFS; malformed
/// entries stop parsing like the ++ catch block.
pub fn parse_hfs(data: &[u8]) -> Result<Vec<HfsEntry>> {
    if data.len() < 4 {
        bail!("not an HFS file (too small)");
    }
    let id = u32::from_le_bytes(data[0..4].try_into().unwrap());
    if id != HFS_ID {
        bail!("not an HFS file (id {})", id);
    }
    // ReadHeader: scan backwards for byte 6 where the 4 bytes ending
    // at that byte equal HFS_MAIN_SIGNATURE.
    let mut main_header_off: Option<usize> = None;
    for num in 1..=data.len() {
        let pos = data.len() - num;
        if data[pos] == 6 {
            if pos >= 3 {
                let start = pos - 3;
                let v = u32::from_le_bytes(data[start..start + 4].try_into().unwrap());
                if v == HFS_MAIN_SIGNATURE {
                    main_header_off = Some(pos + 1);
                    break;
                }
            }
        }
    }
    let Some(base) = main_header_off else {
        return Ok(Vec::new());
    };
    let mut entries = Vec::new();
    let mut r = Reader::new(data);
    let mut parse = || -> Result<Vec<HfsEntry>> {
        let mut out = Vec::new();
        r.seek(base + 6);
        let count = r.u16()? as usize;
        let _size_a = r.u32()?;
        let dir_offset = r.u32()? as usize;
        r.seek(dir_offset);
        for _ in 0..count {
            let _signature = r.u32()?;
            let _u01 = r.u16()?;
            let _u02 = r.u16()?;
            let _u03 = r.u16()?;
            let _u04 = r.u16()?;
            let _mod_time = r.u16()?;
            let _mod_date = r.u16()?;
            let _crc = r.u32()?;
            let _comp = r.u32()?;
            let _decomp = r.u32()?;
            let name_size = r.u16()? as usize;
            let extra_size = r.u16()? as usize;
            let comment_size = r.u16()? as usize;
            let _u05 = r.u16()?;
            let _u06 = r.u16()?;
            let _u07 = r.u32()?;
            let file_data_header_offset = r.u32()? as usize;
            if name_size > 0 {
                let pos = r.pos;
                let _ = decode_name(data, pos, name_size);
                r.bytes(name_size)?;
            }
            if extra_size > 0 {
                r.bytes(extra_size)?;
            }
            if comment_size > 0 {
                r.bytes(comment_size)?;
            }
            let saved = r.pos;
            r.seek(file_data_header_offset);
            let sig = r.u32()?;
            if sig != HFS_ID {
                // HfsFile.ReadEntries only sets a debug marker and keeps
                // reading the directory entry.
            }
            let _u01 = r.u16()?;
            let _u02 = r.u16()?;
            let _u03 = r.u16()?;
            let _time = r.u16()?;
            let _date = r.u16()?;
            let _skipped_crc = r.u32()?;
            let compressed_size = r.u32()?;
            let decompressed_size = r.u32()?;
            let file_name_size = r.u16()? as usize;
            let file_extra_size = r.u16()? as usize;
            let mut file_name = String::new();
            let mut display_name = String::new();
            if file_name_size > 0 {
                let pos = r.pos;
                file_name = decode_name(data, pos, file_name_size);
                r.bytes(file_name_size)?;
                let ext = crate::filenames::get_extension(&file_name).to_lowercase();
                display_name = if ext == ".comp" {
                    crate::filenames::get_file_name_without_extension(&file_name)
                } else {
                    file_name.clone()
                };
            }
            if file_extra_size > 0 {
                r.bytes(file_extra_size)?;
            }
            let data_offset = if compressed_size > 0 && decompressed_size > 0 {
                r.pos
            } else {
                0
            };
            out.push(HfsEntry {
                file_name,
                display_name,
                data_offset,
                compressed_size,
                decompressed_size,
            });
            r.seek(saved);
        }
        Ok(out)
    };
    match parse() {
        Ok(v) => entries = v,
        Err(_) => {}
    }
    Ok(entries)
}
