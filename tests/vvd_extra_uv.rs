use crowbar_rs::decompile::decompile_model_with_settings;
use crowbar_rs::settings::load_settings;
use crowbar_rs::vvd::Vvd;
use std::path::{Path, PathBuf};

const CONCHA: &str =
    "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl";

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-uvx-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn synth_vvd(extra_channels: usize) -> Vec<u8> {
    let mut d = Vec::new();
    d.extend_from_slice(b"IDSV");
    d.extend_from_slice(&4i32.to_le_bytes()); // version
    d.extend_from_slice(&0i32.to_le_bytes()); // checksum
    d.extend_from_slice(&1i32.to_le_bytes()); // lod count
    let lods = [2i32, 2, 2, 2, 2, 2, 2, 2];
    for l in lods {
        d.extend_from_slice(&l.to_le_bytes());
    }
    d.extend_from_slice(&0i32.to_le_bytes()); // fixup count
    d.extend_from_slice(&64i32.to_le_bytes()); // fixup offset
    d.extend_from_slice(&64i32.to_le_bytes()); // vertex offset
    let vertex_off = 64usize;
    let stride = 48usize;
    let tangent_off = vertex_off + 2 * stride;
    d.extend_from_slice(&(tangent_off as i32).to_le_bytes());
    d.resize(vertex_off, 0);
    for i in 0..2 {
        for w in [1.0f32, 0.0, 0.0] {
            d.extend_from_slice(&w.to_le_bytes());
        }
        d.extend_from_slice(&[0u8, 0, 0, 1]);
        for f in [i as f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.5, 0.5] {
            d.extend_from_slice(&f.to_le_bytes());
        }
    }
    assert_eq!(d.len(), tangent_off);
    // Tangents: 2 * 16 bytes.
    d.resize(tangent_off + 2 * 16, 0);
    if extra_channels > 0 {
        let uv_bytes = (2 * 8) as i32;
        d.extend_from_slice(&(extra_channels as i32).to_le_bytes());
        d.extend_from_slice(&uv_bytes.to_le_bytes());
        for ch in 0..extra_channels {
            d.extend_from_slice(&(ch as i32 + 1).to_le_bytes()); // type
            d.extend_from_slice(&0i32.to_le_bytes()); // offset
            d.extend_from_slice(&8i32.to_le_bytes()); // bytes per vertex
            for v in 0..2 {
                let x = 0.1 + ch as f32 * 0.5 + v as f32 * 0.01;
                let y = 0.2 + v as f32 * 0.1;
                d.extend_from_slice(&x.to_le_bytes());
                d.extend_from_slice(&y.to_le_bytes());
            }
        }
    }
    d
}

#[test]
fn vvd_parse_extra_uv_channels() {
    let v = Vvd::parse(&synth_vvd(2), 48).unwrap();
    assert_eq!(v.vertices.len(), 2);
    assert_eq!(v.extra_datas.len(), 2);
    assert_eq!(v.extra_datas[0].attr_type, 1);
    assert_eq!(v.extra_datas[0].bytes_per_vertex, 8);
    assert_eq!(v.extra_datas[0].uvs.len(), 2);
    assert!((v.extra_datas[0].uvs[0][0] - 0.1).abs() < 1e-6);
    assert!((v.extra_datas[0].uvs[1][1] - 0.3).abs() < 1e-6);
    assert!((v.extra_datas[1].uvs[0][0] - 0.6).abs() < 1e-6);

    // Version 52+ ignores extra data (SourceModel52/53 do not emit _uvN).
    let v52 = Vvd::parse(&synth_vvd(1), 52).unwrap();
    assert!(v52.extra_datas.is_empty());
    // No extra section.
    let v0 = Vvd::parse(&synth_vvd(0), 48).unwrap();
    assert!(v0.extra_datas.is_empty());
}

#[test]
fn decompile_concha_with_extra_uv_writes_uv_smds() {
    let src = Path::new(CONCHA);
    if !src.exists() {
        return;
    }
    let root = tmp("concha");
    let dir = root.join("models/gbonn");
    std::fs::create_dir_all(&dir).unwrap();
    for f in std::fs::read_dir(src.parent().unwrap()).unwrap().flatten() {
        let p = f.path();
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.starts_with("concha.") {
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
    }
    let vvd_path = dir.join("concha.vvd");
    let mut data = std::fs::read(&vvd_path).unwrap();
    let lod0 = i32::from_le_bytes(data[16..20].try_into().unwrap()) as usize;
    // Append one extra UV channel with a distinctive UV for every vertex.
    data.extend_from_slice(&1i32.to_le_bytes());
    data.extend_from_slice(&((lod0 * 8) as i32).to_le_bytes());
    data.extend_from_slice(&1i32.to_le_bytes());
    data.extend_from_slice(&0i32.to_le_bytes());
    data.extend_from_slice(&8i32.to_le_bytes());
    for _ in 0..lod0 {
        data.extend_from_slice(&0.125f32.to_le_bytes());
        data.extend_from_slice(&0.5f32.to_le_bytes());
    }
    std::fs::write(&vvd_path, &data).unwrap();
    let parsed = Vvd::parse(&data, 48).unwrap();
    assert_eq!(parsed.extra_datas.len(), 1);
    assert_eq!(parsed.extra_datas[0].uvs.len(), lod0);

    let out = root.join("out");
    let mut s = load_settings();
    s.out_qc = true;
    s.out_reference_smd = true;
    s.out_lod_smd = false;
    s.out_physics_smd = false;
    s.out_vta = false;
    s.out_bone_anim_smd = false;
    s.out_texture_bmp = false;
    decompile_model_with_settings(&dir.join("concha.mdl"), &out, &s).unwrap();
    let ref_smd = out.join("Concha_Refence.smd");
    let uv_smd = out.join("Concha_Refence_uv0.smd");
    assert!(ref_smd.is_file());
    assert!(uv_smd.is_file(), "expected extra UV SMD {:?}", uv_smd);
    let ref_text = std::fs::read_to_string(&ref_smd).unwrap();
    let uv_text = std::fs::read_to_string(&uv_smd).unwrap();
    assert_ne!(ref_text, uv_text);
    assert!(
        uv_text.contains("0.125000 0.500000"),
        "extra UV channel should be written (V flipped): {}",
        uv_text.lines().take(12).collect::<Vec<_>>().join("\n")
    );
    let _ = std::fs::remove_dir_all(&root);
}
