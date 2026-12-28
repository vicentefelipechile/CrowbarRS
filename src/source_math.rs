//! Crowbar++ SourceFloat8bits / SourceFloat16bits / SourceVector48bits /
//! SourceQuaternion48bits* / SourceQuaternion64bits decoders.

/// SourceFloat8bits.TheFloatValue (returns f64 like the ++ double property).
pub fn float8_to_f64(v: u8) -> f64 {
    let sign_bit = (v & 0x80) >> 7;
    let sign = if sign_bit != 0 { -1.0f32 } else { 1.0f32 };
    let mantissa = (v & 7) as u32;
    let exp = ((v & 0x78) >> 3) as u32;
    if exp == 15 && mantissa == 0 {
        return (122880.0f32 * sign) as f64;
    }
    if exp == 15 && mantissa != 0 {
        return 0.0;
    }
    if exp == 0 && mantissa != 0 {
        let f = mantissa as f32 / 8.0f32;
        return (sign * f * 0.125f32) as f64;
    }
    let bits = ((sign_bit as u32) << 31)
        | (if exp != 0 {
            ((exp as i32 - 7 + 127) as u32) << 23
        } else {
            0
        })
        | (mantissa << 20);
    f32::from_bits(bits) as f64
}

/// SourceFloat16bits.TheFloatValue.
pub fn float16_to_f64(v: u16) -> f64 {
    let sign_bit = ((v & 0x8000) >> 15) as u32;
    let sign = if sign_bit != 0 { -1.0f32 } else { 1.0f32 };
    let mantissa = (v & 0x3FF) as u32;
    let exp = ((v & 0x7C00) >> 10) as u32;
    if exp == 31 && mantissa == 0 {
        return (65504.0f32 * sign) as f64;
    }
    if exp == 31 && mantissa != 0 {
        return 0.0;
    }
    if exp == 0 && mantissa != 0 {
        let f = mantissa as f32 / 1024.0f32;
        return (sign * f * 6.1035156e-05f32) as f64;
    }
    let bits = (sign_bit << 31)
        | (if exp != 0 {
            ((exp as i32 - 15 + 127) as u32) << 23
        } else {
            0
        })
        | (mantissa << 13);
    f32::from_bits(bits) as f64
}

/// IEEE-style half conversion (matches SourceFloat16bits for normal,
/// subnormal, infinity and NaN inputs; used by the animation parser).
pub fn float16_to_f32(v: u16) -> f32 {
    float16_to_f64(v) as f32
}

/// SourceVector48bits (three SourceFloat16bits).
pub fn vector48bits(x: u16, y: u16, z: u16) -> [f64; 3] {
    [
        float16_to_f64(x),
        float16_to_f64(y),
        float16_to_f64(z),
    ]
}

/// SourceQuaternion48bits.
pub fn quat48bits(x_in: u16, y_in: u16, zw_in: u16) -> [f64; 4] {
    let x = (x_in as i32 - 32768) as f64 * 3.0517578125e-05;
    let y = (y_in as i32 - 32768) as f64 * 3.0517578125e-05;
    let z = ((zw_in & 0x7FFF) as i32 - 16384) as f64 * 6.103515625e-05;
    let wneg = if zw_in & 0x8000 != 0 { -1.0 } else { 1.0 };
    let w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt() * wneg;
    [x, y, z, w]
}

/// SourceQuaternion48bitsAssumedW.
pub fn quat48bits_assumed_w(x_in: u16, y_in: u16, zw_in: u16) -> [f64; 4] {
    let x = (x_in as i32 - 32768) as f64 * 3.0517578125e-05;
    let y = (y_in as i32 - 32768) as f64 * 3.0517578125e-05;
    let z = (zw_in as i32 - 32768) as f64 * 3.0517578125e-05;
    let w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
    [x, y, z, w]
}

fn missing_component(a: f64, b: f64, c: f64, sign: f64) -> f64 {
    (1.0 - a * a - b * b - c * c).max(0.0).sqrt() * sign
}

/// SourceQuaternion48bitsViaBytes.ComputeQuaternion.
pub fn quat48bits_via_bytes(bytes: &[u8; 6]) -> [f64; 4] {
    let num3 = (((bytes[1] & 0x7F) as u32) << 8) | bytes[0] as u32;
    let num4 = (((bytes[3] & 0x7F) as u32) << 8) | bytes[2] as u32;
    let num5 = (((bytes[5] & 0x7F) as u32) << 8) | bytes[4] as u32;
    let num6 = ((bytes[1] & 0x80) >> 6) | ((bytes[3] & 0x80) >> 7);
    let sign = if bytes[5] & 0x80 != 0 { -1.0 } else { 1.0 };
    let a = (num3 as i64 - 16384) as f64 / 23168.0;
    let b = (num4 as i64 - 16384) as f64 / 23168.0;
    let c = (num5 as i64 - 16384) as f64 / 23168.0;
    match num6 {
        1 => [missing_component(a, b, c, sign), a, b, c],
        2 => [c, missing_component(a, b, c, sign), a, b],
        3 => [b, c, missing_component(a, b, c, sign), a],
        _ => [a, b, c, missing_component(a, b, c, sign)],
    }
}

/// SourceQuaternion48bitsSmallest3.ComputeQuaternion.
pub fn quat48bits_smallest3(a_in: u16, b_in: u16, c_in: u16) -> [f64; 4] {
    const MIN: f64 = -0.7071065623731627;
    const SCALE: f64 = 1.4142131247463254;
    let missing = (a_in & 0xC000) >> 14;
    let num2 = (a_in & 0x1FFF) as u32 | (((b_in & 0xC000) >> 14) as u32);
    let num3 = (b_in & 0x3FFF) as u32 | (((c_in & 0x8000) >> 15) as u32);
    let num4 = ((c_in & 0x7FFF) >> 1) as u32;
    let a = (num2 as f32 / 1024.0f32) as f64 * SCALE + MIN;
    let b = (num3 as f32 / 1024.0f32) as f64 * SCALE + MIN;
    let c = (num4 as f32 / 1024.0f32) as f64 * SCALE + MIN;
    let m = |a: f64, b: f64, c: f64| (1.0 - a * a - b * b - c * c).max(0.0).sqrt();
    match missing {
        0 => [m(a, b, c), a, b, c],
        1 => [a, m(a, b, c), b, c],
        2 => [a, b, m(a, b, c), c],
        _ => [a, b, c, m(a, b, c)],
    }
}

fn sign_extend_i32(v: i32) -> f64 {
    v as f64
}

/// SourceQuaternion64bits (theBytes[8]).
pub fn quat64bits(b: &[u8; 8]) -> [f64; 4] {
    const SCALE: f64 = 9.53673861659116e-07;
    let x_raw = (b[0] as i32) | ((b[1] as i32) << 8) | (((b[2] & 0x1F) as i32) << 16);
    let y_raw = (((b[2] & 0xE0) >> 5) as i32)
        | ((b[3] as i32) << 3)
        | ((b[4] as i32) << 11)
        | (((b[5] & 3) as i32) << 19);
    let z_raw = (((b[5] & 0xFC) >> 2) as i32)
        | ((b[6] as i32) << 6)
        | (((b[7] & 0x7F) as i32) << 14);
    let x = sign_extend_i32(x_raw - 1048576) * SCALE;
    let y = sign_extend_i32(y_raw - 1048576) * SCALE;
    let z = sign_extend_i32(z_raw - 1048576) * SCALE;
    let wneg = if b[7] & 0x80 != 0 { -1.0 } else { 1.0 };
    let w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt() * wneg;
    [x, y, z, w]
}

/// SourceQuaternion64bits xRadians/yRadians/zRadians.
pub fn quat64_radians(q: [f64; 4]) -> [f64; 3] {
    let w = q[3];
    let num3 = {
        let mut v = (1.0 - w * w).max(0.0).sqrt();
        let _angle = w.clamp(-1.0, 1.0).acos() * 2.0;
        if v.abs() < 5e-06 {
            v = 1.0;
        }
        v
    };
    [q[0] / num3, q[1] / num3, q[2] / num3]
}

/// SourceQuaternion64bits XOffset/YOffset/ZOffset (little-endian u16).
pub fn quat64_offsets(b: &[u8; 8]) -> [u16; 3] {
    [
        u16::from_le_bytes([b[0], b[1]]),
        u16::from_le_bytes([b[2], b[3]]),
        u16::from_le_bytes([b[4], b[5]]),
    ]
}
