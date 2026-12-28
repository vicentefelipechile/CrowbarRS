use anyhow::{bail, Result};

/// Little-endian cursor over a byte slice (Source engine files are LE).
pub struct Reader<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    pub fn seek(&mut self, pos: usize) {
        self.pos = pos;
    }
    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.pos + n > self.data.len() {
            bail!("unexpected EOF at {} (need {})", self.pos, n);
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.bytes(1)?[0])
    }
    pub fn u16(&mut self) -> Result<u16> {
        let b = self.bytes(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    pub fn i16(&mut self) -> Result<i16> {
        Ok(self.u16()? as i16)
    }
    pub fn u32(&mut self) -> Result<u32> {
        let b = self.bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    pub fn i32(&mut self) -> Result<i32> {
        Ok(self.u32()? as i32)
    }
    pub fn u64(&mut self) -> Result<u64> {
        let b = self.bytes(8)?;
        Ok(u64::from_le_bytes(b.try_into().unwrap()))
    }
    pub fn i64(&mut self) -> Result<i64> {
        Ok(self.u64()? as i64)
    }
    pub fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }
    pub fn vec3(&mut self) -> Result<[f32; 3]> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }
    pub fn cstr(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.data.len() && self.data[self.pos] != 0 {
            self.pos += 1;
        }
        let s = String::from_utf8_lossy(&self.data[start..self.pos]).into_owned();
        self.pos += 1; // skip NUL
        s
    }
    pub fn cstr_at(&self, abs: usize) -> String {
        if abs >= self.data.len() {
            return String::new();
        }
        let mut end = abs;
        while end < self.data.len() && self.data[end] != 0 {
            end += 1;
        }
        String::from_utf8_lossy(&self.data[abs..end]).into_owned()
    }
    pub fn i32_at(&self, abs: usize) -> i32 {
        if abs + 4 > self.data.len() {
            return 0;
        }
        i32::from_le_bytes(self.data[abs..abs + 4].try_into().unwrap())
    }
    pub fn u32_at(&self, abs: usize) -> u32 {
        self.i32_at(abs) as u32
    }
    pub fn i16_at(&self, abs: usize) -> i16 {
        if abs + 2 > self.data.len() {
            return 0;
        }
        i16::from_le_bytes(self.data[abs..abs + 2].try_into().unwrap())
    }
    pub fn f32_at(&self, abs: usize) -> f32 {
        f32::from_bits(self.u32_at(abs))
    }
    pub fn fixed_str_at(&self, abs: usize, len: usize) -> String {
        if abs >= self.data.len() {
            return String::new();
        }
        let end = (abs + len).min(self.data.len());
        let raw = &self.data[abs..end];
        let stop = raw.iter().position(|&c| c == 0).unwrap_or(raw.len());
        String::from_utf8_lossy(&raw[..stop]).into_owned()
    }
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}
