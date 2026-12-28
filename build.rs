// Builds the vendored LZHAM decompressor (public domain, see
// vendor/lzham/LICENSE) and the tiny C ABI shim with the cc crate, so
// the same source compiles on Linux (gcc/g++) and Windows (MSVC or
// MinGW). Only the decompressor half is vendored; Crowbar++ only
// needs it to unpack Titanfall VPK entries.
fn main() {
    const DECOMP_SOURCES: &[&str] = &[
        "lzham_assert.cpp",
        "lzham_checksum.cpp",
        "lzham_huffman_codes.cpp",
        "lzham_lzdecomp.cpp",
        "lzham_lzdecompbase.cpp",
        "lzham_mem.cpp",
        "lzham_platform.cpp",
        "lzham_prefix_coding.cpp",
        "lzham_symbol_codec.cpp",
        "lzham_timer.cpp",
        "lzham_vector.cpp",
    ];
    let mut build = cc::Build::new();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // MSVC does not predefine WIN32; lzham uses it to select its
        // Win32/Win64 implementation (versions with MSVC support).
        build.define("WIN32", "1");
    }
    build
        .cpp(true)
        .include("vendor/lzham/include")
        .include("vendor/lzham/lzhamdecomp")
        .file("vendor/lzham/lzham_shim.cpp")
        .define("_LARGEFILE64_SOURCE", "1")
        .define("_FILE_OFFSET_BITS", "64")
        .flag_if_supported("-fno-strict-aliasing")
        .opt_level(2)
        .warnings(false);
    for src in DECOMP_SOURCES {
        build.file(format!("vendor/lzham/lzhamdecomp/{}", src));
    }
    build.compile("lzham_decomp");
    println!("cargo:rerun-if-changed=vendor/lzham");
    println!("cargo:rerun-if-changed=build.rs");
}
