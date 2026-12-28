//! SourceModule06 / SourceModule10 / SourceModule2531 studio control
//! flags and text helpers.

pub const STUDIO_X: i32 = 1;
pub const STUDIO_Y: i32 = 2;
pub const STUDIO_Z: i32 = 4;
pub const STUDIO_XR: i32 = 8;
pub const STUDIO_YR: i32 = 16;
pub const STUDIO_ZR: i32 = 32;
pub const STUDIO_LX: i32 = 64;
pub const STUDIO_LY: i32 = 128;
pub const STUDIO_LZ: i32 = 256;
pub const STUDIO_AX: i32 = 512;
pub const STUDIO_AY: i32 = 1024;
pub const STUDIO_AZ: i32 = 2048;
pub const STUDIO_AXR: i32 = 4096;
pub const STUDIO_AYR: i32 = 8192;
pub const STUDIO_AZR: i32 = 16384;
pub const STUDIO_RLOOP: i32 = 32768;
pub const MAXSTUDIOBLENDS: i32 = 16;

fn control_text(type_: i32, default: &str) -> String {
    let name = match type_ {
        STUDIO_X => "X",
        STUDIO_Y => "Y",
        STUDIO_Z => "Z",
        STUDIO_XR => "XR",
        STUDIO_YR => "YR",
        STUDIO_ZR => "ZR",
        STUDIO_LX => "LX",
        STUDIO_LY => "LY",
        STUDIO_LZ => "LZ",
        STUDIO_AX => "AX",
        STUDIO_AY => "AY",
        STUDIO_AZ => "AZ",
        STUDIO_AXR => "AXR",
        STUDIO_AYR => "AYR",
        STUDIO_AZR => "AZR",
        x if x == (STUDIO_XR | STUDIO_RLOOP) => "XR",
        x if x == (STUDIO_YR | STUDIO_RLOOP) => "YR",
        x if x == (STUDIO_ZR | STUDIO_RLOOP) => "ZR",
        _ => return default.to_string(),
    };
    name.to_string()
}

/// SourceModule06.GetControlText.
pub fn module06_control_text(type_: i32) -> String {
    control_text(type_, "")
}

/// SourceModule10.GetControlText (unknown -> "N").
pub fn module10_control_text(type_: i32) -> String {
    control_text(type_, "N")
}

/// SourceModule2531.GetControlText.
pub fn module2531_control_text(type_: i32) -> String {
    control_text(type_, "")
}

/// SourceModule06/10.GetMultipleControlText.
pub fn multiple_control_text(type_: i32) -> String {
    let flags = [
        (STUDIO_X, "X"),
        (STUDIO_Y, "Y"),
        (STUDIO_Z, "Z"),
        (STUDIO_XR, "XR"),
        (STUDIO_YR, "YR"),
        (STUDIO_ZR, "ZR"),
        (STUDIO_LX, "LX"),
        (STUDIO_LY, "LY"),
        (STUDIO_LZ, "LZ"),
        (STUDIO_AX, "AX"),
        (STUDIO_AY, "AY"),
        (STUDIO_AZ, "AZ"),
        (STUDIO_AXR, "AXR"),
        (STUDIO_AYR, "AYR"),
        (STUDIO_AZR, "AZR"),
    ];
    let mut text = String::new();
    for (bit, name) in flags {
        if type_ & bit == bit {
            text.push(' ');
            text.push_str(name);
        }
    }
    text.trim().to_string()
}
