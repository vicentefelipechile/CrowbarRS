use crowbar_rs::decompile::decompile_model_with_settings;
use crowbar_rs::mdl::{effective_mdl_version, Mdl};
use crowbar_rs::settings::load_settings;
use std::path::{Path, PathBuf};

const CONCHA: &str =
    "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl";

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-ovr-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn version_routing_matches_crowbar() {
    assert_eq!(effective_mdl_version(35), 36);
    for v in [54, 55, 56, 58, 59] {
        assert_eq!(effective_mdl_version(v), 49, "v{}", v);
    }
    assert_eq!(effective_mdl_version(48), 48);
}

#[test]
fn override_49_on_v48_concha_and_v35_fixture() {
    if !Path::new(CONCHA).exists() {
        return;
    }
    let data = std::fs::read(CONCHA).unwrap();
    let normal = Mdl::parse(&data).unwrap();
    let over = Mdl::parse_with_override(&data, Some(49)).unwrap();
    assert_eq!(normal.version, 48);
    assert_eq!(over.version, 49);
    assert_eq!(over.bones.len(), normal.bones.len());
    assert_eq!(over.body_parts.len(), normal.body_parts.len());
    assert_eq!(over.sequences.len(), normal.sequences.len());
    // v54 routes to the v49 parser as in Crowbar++ SourceModel.Create.
    let over54 = Mdl::parse_with_override(&data, Some(54)).unwrap();
    assert_eq!(over54.version, 49);
    assert_eq!(over54.bones.len(), normal.bones.len());

    // Decompile with override 49 produces the same geometry counts.
    let root = tmp("concha");
    let out_n = root.join("normal");
    let out_o = root.join("override");
    let s_n = load_settings();
    let r_n = decompile_model_with_settings(Path::new(CONCHA), &out_n, &s_n).unwrap();
    let mut s_o = load_settings();
    s_o.decompile_override_version = 49;
    let r_o = decompile_model_with_settings(Path::new(CONCHA), &out_o, &s_o).unwrap();
    assert_eq!(r_o.triangle_count, r_n.triangle_count);
    assert_eq!(r_o.vertex_count, r_n.vertex_count);
    assert_eq!(r_o.physics_faces, r_n.physics_faces);
    assert!(out_o.join("concha.qc").is_file());
    let _ = std::fs::remove_dir_all(&root);

    // Actual v35 fixture (v36 layout) uses the v36 parser automatically.
    let gen = PathBuf::from("/tmp/opencode/oldtest/gen_old.py");
    if gen.exists() {
        let _ = std::process::Command::new("python3").arg(&gen).status();
    }
    let v36 = PathBuf::from("/tmp/opencode/oldtest/models/testv36/testv36.mdl");
    if v36.exists() {
        let mut d = std::fs::read(&v36).unwrap();
        d[4..8].copy_from_slice(&35i32.to_le_bytes());
        let m35 = Mdl::parse(&d).unwrap();
        assert_eq!(m35.version, 36);
        assert_eq!(m35.bones.len(), 2);
        assert_eq!(m35.body_parts.len(), 1);
    }
}
