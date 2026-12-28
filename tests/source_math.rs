use crowbar_rs::source_math::*;

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-5, "{} != {}", a, b);
}

#[test]
fn float8_and_float16_decoders() {
    close(float8_to_f64(0x38), 1.0);
    close(float8_to_f64(0xB8), -1.0);
    close(float8_to_f64(0x3F), 1.875);
    close(float8_to_f64(0x01), 1.0 / 8.0 * 0.125);
    close(float8_to_f64(0x00), 0.0);
    close(float8_to_f64(0x78), 122880.0);
    close(float8_to_f64(0xF8), -122880.0);
    close(float8_to_f64(0x79), 0.0);

    close(float16_to_f64(0x3C00), 1.0);
    close(float16_to_f64(0xC000), -2.0);
    close(float16_to_f64(0x4000), 2.0);
    close(float16_to_f64(0x0000), 0.0);
    close(float16_to_f64(0x0001), 5.960464477539063e-8);
    close(float16_to_f64(0x03FF), 6.097555160522461e-5);
    close(float16_to_f64(0x7C00), 65504.0);
    close(float16_to_f64(0xFC00), -65504.0);
    close(float16_to_f64(0x7E00), 0.0);
    assert_eq!(float16_to_f32(0x3C00), 1.0f32);
    close(
        float16_to_f64(0x0001),
        // ++ subnormal formula: 1/1024 * 6.1035156E-05
        (1.0f32 / 1024.0f32 * 6.1035156e-05f32) as f64,
    );
}

#[test]
fn vector48_and_quaternion_decoders() {
    let v = vector48bits(0x3C00, 0x4000, 0xC000);
    close(v[0], 1.0);
    close(v[1], 2.0);
    close(v[2], -2.0);

    // SourceQuaternion48bits: identity and negative-w identity.
    let q = quat48bits(32768, 32768, 16384);
    assert_eq!(q, [0.0, 0.0, 0.0, 1.0]);
    let q = quat48bits(32768, 32768, 16384 | 0x8000);
    assert_eq!(q, [0.0, 0.0, 0.0, -1.0]);
    let q = quat48bits(32768 + 8192, 32768, 16384); // x = 0.25
    close(q[0], 0.25);
    close(q[3], (1.0f64 - 0.25 * 0.25).sqrt());

    // SourceQuaternion48bitsAssumedW: x=y=z=0, w=1.
    let q = quat48bits_assumed_w(32768, 32768, 32768);
    assert_eq!(q, [0.0, 0.0, 0.0, 1.0]);

    // SourceQuaternion48bitsViaBytes: missing-W identity.
    let bytes = [0x00u8, 0x40, 0x00, 0x40, 0x00, 0x40];
    let q = quat48bits_via_bytes(&bytes);
    assert_eq!(q, [0.0, 0.0, 0.0, 1.0]);
    // Missing-X case: num6 == 1 (bytes[3] high bit), identity-like.
    let mut b2 = bytes;
    b2[3] |= 0x80;
    let q = quat48bits_via_bytes(&b2);
    close(q[0], 1.0);
    close(q[1], 0.0);
    close(q[2], 0.0);
    close(q[3], 0.0);

    // SourceQuaternion48bitsSmallest3: missing-W identity.
    let q = quat48bits_smallest3(0xC200, 0x0200, 0x0400);
    close(q[0], 0.0);
    close(q[1], 0.0);
    close(q[2], 0.0);
    close(q[3], 1.0);
}

#[test]
fn quaternion64_decoder_and_radians() {
    // x=y=z=0, w=+1.
    let bytes: [u8; 8] = [0, 0, 0x10, 0, 0, 2, 0, 0x40];
    let q = quat64bits(&bytes);
    close(q[0], 0.0);
    close(q[1], 0.0);
    close(q[2], 0.0);
    close(q[3], 1.0);
    let rad = quat64_radians(q);
    assert_eq!(rad, [0.0, 0.0, 0.0]);

    // Negative w sign bit.
    let mut neg = bytes;
    neg[7] |= 0x80;
    let q = quat64bits(&neg);
    close(q[3], -1.0);

    // q = (0.5, 0, 0, sqrt(3)/2): xRadians = 0.5 / 0.5 = 1.0.
    let rad = quat64_radians([0.5, 0.0, 0.0, (3.0f64).sqrt() / 2.0]);
    close(rad[0], 1.0);
    close(rad[1], 0.0);
    close(rad[2], 0.0);
    // Tiny vector: fallback denominator 1.0.
    let rad = quat64_radians([0.0, 0.0, 0.0, 1.0]);
    assert_eq!(rad, [0.0, 0.0, 0.0]);

    // XOffset/YOffset/ZOffset are little-endian u16 of bytes 0..5.
    let off = quat64_offsets(&[0x34, 0x12, 0x78, 0x56, 0xBC, 0x9A, 0x00, 0x00]);
    assert_eq!(off, [0x1234, 0x5678, 0x9ABC]);
}
