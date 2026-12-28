use anyhow::{bail, Result};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct TextureImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 3]>, // row-major top-to-bottom as stored
}

impl TextureImage {
    pub fn sample(&self, u: f32, v: f32) -> [u8; 3] {
        if self.width == 0 || self.height == 0 {
            return [128, 128, 128];
        }
        let uu = u - u.floor();
        let vv = v - v.floor();
        let x = ((uu * self.width as f32) as i32).clamp(0, self.width as i32 - 1) as usize;
        let y = ((vv * self.height as f32) as i32).clamp(0, self.height as i32 - 1) as usize;
        // VTF/DX textures are stored top-down already in our decoded
        // buffer for the highest mip; V coordinate in SMD is flipped
        // at write time (1-v), so sample direct.
        self.pixels
            .get(y * self.width as usize + x)
            .copied()
            .unwrap_or([128, 128, 128])
    }
}

fn rgb565(v: u16) -> [u8; 3] {
    let r = ((v >> 11) & 0x1f) as u8;
    let g = ((v >> 5) & 0x3f) as u8;
    let b = (v & 0x1f) as u8;
    [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)]
}

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

fn vtf_image_size(format: u32, width: u32, height: u32) -> Option<usize> {
    let w = width.max(1) as usize;
    let h = height.max(1) as usize;
    let blocks = w.div_ceil(4) * h.div_ceil(4);
    Some(match format {
        0 | 1 | 11 | 12 => w * h * 4,
        2 | 3 => w * h * 3,
        4 | 6 | 15 => {
            if format == 15 {
                blocks * 16
            } else {
                w * h * 2
            }
        }
        5 | 8 => w * h,
        7 => w * h,
        13 => blocks * 8,
        14 => blocks * 16,
        _ => return None,
    })
}

fn decode_block_dxt1(data: &[u8], out: &mut [[u8; 3]; 16]) {
    if data.len() < 8 {
        return;
    }
    let c0 = u16::from_le_bytes([data[0], data[1]]);
    let c1 = u16::from_le_bytes([data[2], data[3]]);
    let bits = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    let col0 = rgb565(c0);
    let col1 = rgb565(c1);
    let mut palette = [col0, col1, [0; 3], [0; 3]];
    if c0 > c1 {
        for c in 0..3 {
            palette[2][c] = lerp(col0[c], col1[c], 1.0 / 3.0);
            palette[3][c] = lerp(col0[c], col1[c], 2.0 / 3.0);
        }
    } else {
        for c in 0..3 {
            palette[2][c] = lerp(col0[c], col1[c], 0.5);
            palette[3][c] = 0;
        }
    }
    for i in 0..16 {
        out[i] = palette[((bits >> (i * 2)) & 3) as usize];
    }
}

fn decode_block_dxt3(data: &[u8], out: &mut [[u8; 3]; 16]) {
    // color part identical to DXT1 4-color at offset 8
    if data.len() < 16 {
        return;
    }
    decode_block_dxt1(&data[8..16], out);
}

fn decode_block_dxt5(data: &[u8], out: &mut [[u8; 3]; 16]) {
    if data.len() < 16 {
        return;
    }
    decode_block_dxt1(&data[8..16], out);
}

/// Minimal VTF decoder for preview tinting: highest mip level,
/// uncompressed BGRA/RGBA/BGR/RGB and DXT1/DXT3/DXT5.
pub fn load_vtf(path: &Path) -> Result<TextureImage> {
    let data = std::fs::read(path)?;
    if data.len() < 80 || &data[0..3] != b"VTF" {
        bail!("not a VTF file");
    }
    let u32_at = |o: usize| -> u32 {
        u32::from_le_bytes(data[o..o + 4].try_into().unwrap_or([0; 4]))
    };
    let header_size = u32_at(12) as usize;
    let width = u16::from_le_bytes([data[16], data[17]]) as u32;
    let height = u16::from_le_bytes([data[18], data[19]]) as u32;
    let format = u32_at(52);
    // VTF header: offset 56 = mipmapCount (u8), offset 57 = low-res
    // image format (u32), offset 61/62 = low-res width/height (u8).
    let low_res_format = u32_at(57);
    let low_res_w = data.get(61).copied().unwrap_or(0) as u32;
    let low_res_h = data.get(62).copied().unwrap_or(0) as u32;
    if width == 0 || height == 0 || width > 8192 || height > 8192 {
        bail!("bad VTF dimensions {}x{}", width, height);
    }
    // A low-res thumbnail sits between the header and mip 0. Ignoring it
    // shifts the whole decoded image and breaks UV alignment.
    let low_res_bytes = if low_res_format != u32::MAX && low_res_w > 0 && low_res_h > 0 {
        vtf_image_size(low_res_format, low_res_w, low_res_h).ok_or_else(|| {
            anyhow::anyhow!("unsupported VTF low-res format {}", low_res_format)
        })?
    } else {
        0
    };
    let mut pixels = vec![[0u8; 3]; (width * height) as usize];
    // VTF stores the mip chain smallest-to-largest, so mip 0 (full
    // resolution) sits after all the smaller mip levels.
    let mip_count = data.get(56).copied().unwrap_or(1).max(1) as usize;
    if vtf_image_size(format, width, height).is_none() {
        bail!("unsupported VTF format {}", format);
    }
    let mut smaller_mips = 0usize;
    let mut mw = width;
    let mut mh = height;
    for _ in 1..mip_count {
        mw = (mw / 2).max(1);
        mh = (mh / 2).max(1);
        smaller_mips += vtf_image_size(format, mw, mh).unwrap_or(0);
    }
    let image_base = header_size.saturating_add(low_res_bytes);
    let src = image_base.saturating_add(smaller_mips).min(data.len());
    match format {
        13 => {
            // DXT1
            let blocks_x = ((width + 3) / 4) as usize;
            let blocks_y = ((height + 3) / 4) as usize;
            for by in 0..blocks_y {
                for bx in 0..blocks_x {
                    let off = src + (by * blocks_x + bx) * 8;
                    if off + 8 > data.len() {
                        break;
                    }
                    let mut blk = [[0u8; 3]; 16];
                    decode_block_dxt1(&data[off..off + 8], &mut blk);
                    for py in 0..4 {
                        for px in 0..4 {
                            let x = bx * 4 + px;
                            let y = by * 4 + py;
                            if x < width as usize && y < height as usize {
                                pixels[y * width as usize + x] = blk[py * 4 + px];
                            }
                        }
                    }
                }
            }
        }
        14 | 15 => {
            let blocks_x = ((width + 3) / 4) as usize;
            let blocks_y = ((height + 3) / 4) as usize;
            for by in 0..blocks_y {
                for bx in 0..blocks_x {
                    let off = src + (by * blocks_x + bx) * 16;
                    if off + 16 > data.len() {
                        break;
                    }
                    let mut blk = [[0u8; 3]; 16];
                    if format == 14 {
                        decode_block_dxt3(&data[off..off + 16], &mut blk);
                    } else {
                        decode_block_dxt5(&data[off..off + 16], &mut blk);
                    }
                    for py in 0..4 {
                        for px in 0..4 {
                            let x = bx * 4 + px;
                            let y = by * 4 + py;
                            if x < width as usize && y < height as usize {
                                pixels[y * width as usize + x] = blk[py * 4 + px];
                            }
                        }
                    }
                }
            }
        }
        0 | 12 => {
            // RGBA8888 / BGRA8888
            for i in 0..pixels.len() {
                let o = src + i * 4;
                if o + 4 > data.len() {
                    break;
                }
                pixels[i] = if format == 12 {
                    [data[o + 2], data[o + 1], data[o]]
                } else {
                    [data[o], data[o + 1], data[o + 2]]
                };
            }
        }
        2 | 3 => {
            for i in 0..pixels.len() {
                let o = src + i * 3;
                if o + 3 > data.len() {
                    break;
                }
                pixels[i] = if format == 3 {
                    [data[o + 2], data[o + 1], data[o]]
                } else {
                    [data[o], data[o + 1], data[o + 2]]
                };
            }
        }
        _ => bail!("unsupported VTF format {}", format),
    }
    Ok(TextureImage {
        width,
        height,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dxt1_solid(rgb565: u16) -> [u8; 8] {
        let mut b = [0u8; 8];
        b[0..2].copy_from_slice(&rgb565.to_le_bytes());
        b[2..4].copy_from_slice(&rgb565.to_le_bytes());
        b
    }

    #[test]
    fn vtf_skips_thumbnail_and_reads_last_mip_first() {
        // Header (80) + 4x4 low-res thumbnail (8) + mip1 (8) + mip0 (32).
        let mut data = vec![0u8; 80];
        data[0..4].copy_from_slice(b"VTF\0");
        data[4..8].copy_from_slice(&7u32.to_le_bytes());
        data[8..12].copy_from_slice(&2u32.to_le_bytes());
        data[12..16].copy_from_slice(&80u32.to_le_bytes());
        data[16..18].copy_from_slice(&8u16.to_le_bytes());
        data[18..20].copy_from_slice(&8u16.to_le_bytes());
        data[24..26].copy_from_slice(&1u16.to_le_bytes());
        data[52..56].copy_from_slice(&13u32.to_le_bytes()); // DXT1
        data[56] = 2; // mip count
        data[57..61].copy_from_slice(&13u32.to_le_bytes()); // low-res DXT1
        data[61] = 4;
        data[62] = 4;
        data.extend_from_slice(&dxt1_solid(0x001F)); // thumbnail: blue
        data.extend_from_slice(&dxt1_solid(0xF800)); // mip1: red
        for _ in 0..4 {
            data.extend_from_slice(&dxt1_solid(0x07E0)); // mip0 blocks: green
        }
        let dir = std::env::temp_dir().join(format!("crowbarrs-vtf-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.vtf");
        std::fs::write(&path, data).unwrap();
        let tex = load_vtf(&path).unwrap();
        assert_eq!((tex.width, tex.height), (8, 8));
        assert_eq!(tex.pixels[0], [0, 255, 0]);
        assert_eq!(tex.pixels[63], [0, 255, 0]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn vtf_image_sizes() {
        assert_eq!(vtf_image_size(13, 1024, 1024), Some(524288));
        assert_eq!(vtf_image_size(14, 4, 4), Some(16));
        assert_eq!(vtf_image_size(0, 16, 16), Some(1024));
        assert_eq!(vtf_image_size(2, 4, 4), Some(48));
    }
}
