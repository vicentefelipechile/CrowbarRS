//! Minimal dependency-free animated GIF89a encoder for previews.
//! Frames are RGBA8 with the same width/height; a single global
//! 256-colour palette is built with median cut over all frames and the
//! output loops forever (NETSCAPE2.0 extension).

use anyhow::{bail, Result};
use std::io::Write;

const BIN_COUNT: usize = 32768; // 5 bits per channel

fn bin_of(r: u8, g: u8, b: u8) -> usize {
    (((r >> 3) as usize) << 10) | (((g >> 3) as usize) << 5) | ((b >> 3) as usize)
}

fn bin_color(bin: usize) -> [u8; 3] {
    let r = (bin >> 10) & 31;
    let g = (bin >> 5) & 31;
    let b = bin & 31;
    [
        ((r * 255 + 15) / 31) as u8,
        ((g * 255 + 15) / 31) as u8,
        ((b * 255 + 15) / 31) as u8,
    ]
}

struct ColorBox {
    bins: Vec<(usize, u32)>,
    count: u64,
}

impl ColorBox {
    fn new(bins: Vec<(usize, u32)>) -> Self {
        let count = bins.iter().map(|(_, c)| *c as u64).sum();
        Self { bins, count }
    }

    fn ranges(&self) -> ([u8; 3], [u8; 3]) {
        let mut lo = [31u8; 3];
        let mut hi = [0u8; 3];
        for &(bin, _) in &self.bins {
            let v = [
                ((bin >> 10) & 31) as u8,
                ((bin >> 5) & 31) as u8,
                (bin & 31) as u8,
            ];
            for c in 0..3 {
                lo[c] = lo[c].min(v[c]);
                hi[c] = hi[c].max(v[c]);
            }
        }
        (lo, hi)
    }

    fn split(&mut self) -> Option<ColorBox> {
        if self.bins.len() <= 1 {
            return None;
        }
        let (lo, hi) = self.ranges();
        let mut axis = 0usize;
        let mut best = 0u8;
        for c in 0..3 {
            let span = hi[c].saturating_sub(lo[c]);
            if span > best {
                best = span;
                axis = c;
            }
        }
        if best == 0 {
            return None;
        }
        let shift = [10usize, 5, 0][axis];
        self.bins.sort_by_key(|(bin, _)| (bin >> shift) & 31);
        let half = self.count / 2;
        let mut acc: u64 = 0;
        let mut cut = 1usize;
        for (i, (_, c)) in self.bins.iter().enumerate() {
            acc += *c as u64;
            if acc >= half {
                cut = (i + 1).clamp(1, self.bins.len() - 1);
                break;
            }
        }
        if cut == 0 || cut >= self.bins.len() {
            cut = self.bins.len() / 2;
        }
        let right = self.bins.split_off(cut);
        self.count = self.bins.iter().map(|(_, c)| *c as u64).sum();
        Some(ColorBox::new(right))
    }

    fn color(&self) -> [u8; 3] {
        let mut acc = [0u64; 3];
        let mut total = 0u64;
        for &(bin, count) in &self.bins {
            let c = bin_color(bin);
            let w = count as u64;
            acc[0] += c[0] as u64 * w;
            acc[1] += c[1] as u64 * w;
            acc[2] += c[2] as u64 * w;
            total += w;
        }
        if total == 0 {
            return [0, 0, 0];
        }
        [
            ((acc[0] + total / 2) / total) as u8,
            ((acc[1] + total / 2) / total) as u8,
            ((acc[2] + total / 2) / total) as u8,
        ]
    }
}

fn build_palette(frames: &[Vec<u8>]) -> [u8; 768] {
    let mut hist = vec![0u32; BIN_COUNT];
    for frame in frames {
        for px in frame.chunks_exact(4) {
            hist[bin_of(px[0], px[1], px[2])] = hist[bin_of(px[0], px[1], px[2])].saturating_add(1);
        }
    }
    let bins: Vec<(usize, u32)> = hist
        .iter()
        .enumerate()
        .filter(|(_, c)| **c > 0)
        .map(|(i, c)| (i, *c))
        .collect();
    let mut boxes = vec![ColorBox::new(bins)];
    while boxes.len() < 256 {
        let Some((idx, _)) = boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.bins.len() > 1)
            .max_by_key(|(_, b)| b.count.saturating_mul(b.bins.len() as u64))
        else {
            break;
        };
        let Some(right) = boxes[idx].split() else {
            break;
        };
        boxes.push(right);
    }
    let mut palette = [0u8; 768];
    for (i, b) in boxes.iter().enumerate() {
        let c = b.color();
        palette[i * 3] = c[0];
        palette[i * 3 + 1] = c[1];
        palette[i * 3 + 2] = c[2];
    }
    palette
}

fn build_lut(palette: &[u8; 768]) -> Vec<u8> {
    let mut lut = vec![0u8; BIN_COUNT];
    for bin in 0..BIN_COUNT {
        let c = bin_color(bin);
        let mut best = 0usize;
        let mut best_d = u32::MAX;
        // 256 entries max; palette padded with zeroes is harmless.
        for i in 0..256 {
            let r = palette[i * 3] as i32 - c[0] as i32;
            let g = palette[i * 3 + 1] as i32 - c[1] as i32;
            let b = palette[i * 3 + 2] as i32 - c[2] as i32;
            let d = (r * r + g * g + b * b) as u32;
            if d < best_d {
                best_d = d;
                best = i;
                if d == 0 {
                    break;
                }
            }
        }
        lut[bin] = best as u8;
    }
    lut
}

fn lzw_encode(indices: &[u8], min_code_size: u8, out: &mut Vec<u8>) {
    let clear = 1u16 << min_code_size;
    let eoi = clear + 1;
    let mut code_size = min_code_size + 1;
    let mut next_code = eoi + 1;
    let mut dict: std::collections::HashMap<u32, u16> = std::collections::HashMap::new();
    let mut bytes: Vec<u8> = Vec::new();
    let mut bitbuf: u32 = 0;
    let mut bitcnt: u8 = 0;
    let emit = |code: u16, bits: u8, bytes: &mut Vec<u8>, bitbuf: &mut u32, bitcnt: &mut u8| {
        *bitbuf |= (code as u32) << *bitcnt;
        *bitcnt += bits;
        while *bitcnt >= 8 {
            bytes.push((*bitbuf & 0xff) as u8);
            *bitbuf >>= 8;
            *bitcnt -= 8;
        }
    };
    emit(clear, code_size, &mut bytes, &mut bitbuf, &mut bitcnt);
    if !indices.is_empty() {
        let mut prefix = indices[0] as u16;
        for &k in &indices[1..] {
            let key = ((prefix as u32) << 8) | k as u32;
            if let Some(&code) = dict.get(&key) {
                prefix = code;
                continue;
            }
            emit(prefix, code_size, &mut bytes, &mut bitbuf, &mut bitcnt);
            if next_code < 4096 {
                dict.insert(key, next_code);
                next_code += 1;
                if next_code > (1u16 << code_size) && code_size < 12 {
                    code_size += 1;
                }
            } else {
                emit(clear, code_size, &mut bytes, &mut bitbuf, &mut bitcnt);
                dict.clear();
                next_code = eoi + 1;
                code_size = min_code_size + 1;
            }
            prefix = k as u16;
        }
        emit(prefix, code_size, &mut bytes, &mut bitbuf, &mut bitcnt);
    }
    emit(eoi, code_size, &mut bytes, &mut bitbuf, &mut bitcnt);
    if bitcnt > 0 {
        bytes.push((bitbuf & 0xff) as u8);
    }
    let mut pos = 0usize;
    while pos < bytes.len() {
        let n = (bytes.len() - pos).min(255);
        out.push(n as u8);
        out.extend_from_slice(&bytes[pos..pos + n]);
        pos += n;
    }
    out.push(0);
}

/// Save an animated GIF89a looping forever. `delay_cs` is the frame
/// delay in hundredths of a second (3 ≈ 30 fps).
pub fn save_gif(
    path: &std::path::Path,
    width: u32,
    height: u32,
    frames: &[Vec<u8>],
    delay_cs: u16,
) -> Result<()> {
    if frames.is_empty() {
        bail!("no frames for GIF");
    }
    let w = width.clamp(1, 65535) as usize;
    let h = height.clamp(1, 65535) as usize;
    let expected = w * h * 4;
    for f in frames {
        if f.len() != expected {
            bail!("GIF frame size mismatch (expected {} bytes, got {})", expected, f.len());
        }
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let palette = build_palette(frames);
    let lut = build_lut(&palette);
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(b"GIF89a");
    out.extend_from_slice(&(w as u16).to_le_bytes());
    out.extend_from_slice(&(h as u16).to_le_bytes());
    out.push(0xF7); // global colour table, 256 entries
    out.push(0); // background colour index
    out.push(0); // pixel aspect ratio
    out.extend_from_slice(&palette);
    // NETSCAPE2.0 loop extension (0 = forever)
    out.extend_from_slice(&[0x21, 0xFF, 0x0B]);
    out.extend_from_slice(b"NETSCAPE2.0");
    out.extend_from_slice(&[0x03, 0x01, 0x00, 0x00, 0x00]);
    for frame in frames {
        // Graphic Control Extension
        out.extend_from_slice(&[0x21, 0xF9, 0x04, 0x04]);
        out.extend_from_slice(&delay_cs.to_le_bytes());
        out.extend_from_slice(&[0x00, 0x00]);
        // Image Descriptor
        out.push(0x2C);
        out.extend_from_slice(&[0, 0, 0, 0]);
        out.extend_from_slice(&(w as u16).to_le_bytes());
        out.extend_from_slice(&(h as u16).to_le_bytes());
        out.push(0x00);
        // Image data
        out.push(8); // LZW minimum code size
        let mut indices = Vec::with_capacity(w * h);
        for px in frame.chunks_exact(4) {
            indices.push(lut[bin_of(px[0], px[1], px[2])]);
        }
        lzw_encode(&indices, 8, &mut out);
    }
    out.push(0x3B);
    let mut f = std::fs::File::create(path)?;
    f.write_all(&out)?;
    Ok(())
}
