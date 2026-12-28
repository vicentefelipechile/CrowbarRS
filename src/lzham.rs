//! LZHAM decompression via the vendored lzham_codec decompressor
//! (public domain), matching Crowbar++ `LzhamApi.Decompress`:
//! memory decompression with OUTPUT_UNBUFFERED and dict size 2^20.

use anyhow::{bail, Result};

const LZHAM_DECOMP_STATUS_SUCCESS: i32 = 3;

extern "C" {
    fn cp_lzham_decompress_memory(
        src: *const u8,
        src_len: u64,
        dst: *mut u8,
        dst_len: *mut u64,
        dict_size_log2: u32,
    ) -> i32;
}

/// Decompress a raw LZHAM stream into exactly `uncompressed_size` bytes
/// (Titanfall VPK blocks use dictionary size log2 = 20).
pub fn decompress(src: &[u8], uncompressed_size: usize, dict_size_log2: u32) -> Result<Vec<u8>> {
    if dict_size_log2 < 15 || dict_size_log2 > 29 {
        bail!("invalid LZHAM dictionary size 2^{}", dict_size_log2);
    }
    let mut dst = vec![0u8; uncompressed_size];
    let mut dst_len = uncompressed_size as u64;
    let status = unsafe {
        cp_lzham_decompress_memory(
            src.as_ptr(),
            src.len() as u64,
            dst.as_mut_ptr(),
            &mut dst_len,
            dict_size_log2,
        )
    };
    if status != LZHAM_DECOMP_STATUS_SUCCESS {
        bail!("LZHAM decompression failed (status {})", status);
    }
    dst.truncate(dst_len as usize);
    Ok(dst)
}

/// Titanfall VPK block decompression (dict log2 20, as in the ++).
pub fn decompress_titanfall(src: &[u8], uncompressed_size: usize) -> Result<Vec<u8>> {
    decompress(src, uncompressed_size, 20)
}
