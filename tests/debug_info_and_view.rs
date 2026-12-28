use crowbar_rs::decompile::{decompile_model_with_settings, model_info, write_accessed_bytes_debug};
use crowbar_rs::settings::load_settings;
use std::path::{Path, PathBuf};

const CONCHA: &str =
    "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl";
const MILLIE: &str = "/home/gmod/servidor/garrysmod/addons/entity-servercontent-playermodels/models/custom/cmankarthecat/helluvaboss/millie_pm.mdl";

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-dbg-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn check_debug_format(text: &str, expect_desc: &str) {
    assert!(text.contains("====== File Size ======"), "{}", text);
    assert!(text.contains("====== File Seek Log ======"), "{}", text);
    assert!(text.contains("========================"), "{}", text);
    assert!(
        text.lines().any(|l| l.starts_with('\t') && l.contains(" - ")),
        "no range lines:\n{}",
        text
    );
    assert!(text.contains(expect_desc), "missing {:?}:\n{}", expect_desc, text);
}

#[test]
fn detailed_debug_files_for_concha() {
    if !Path::new(CONCHA).exists() {
        return;
    }
    let root = tmp("concha");
    let out = root.join("out");
    let mut s = load_settings();
    s.debug_info_files = true;
    s.out_qc = true;
    decompile_model_with_settings(Path::new(CONCHA), &out, &s).unwrap();
    let mdl = std::fs::read_to_string(out.join("concha decompile-MDL.txt")).unwrap();
    check_debug_format(&mdl, "MDL header");
    assert!(mdl.contains(" bones"), "{}", mdl);
    assert!(mdl.contains(" bodyparts"), "{}", mdl);
    assert!(mdl.contains(" animation descs"), "{}", mdl);
    assert!(mdl.contains(" sequences"), "{}", mdl);
    let vtx = std::fs::read_to_string(out.join("concha decompile-VTX.txt")).unwrap();
    check_debug_format(&vtx, "VTX header");
    assert!(vtx.contains("VTX bodyparts"), "{}", vtx);
    let vvd = std::fs::read_to_string(out.join("concha decompile-VVD.txt")).unwrap();
    check_debug_format(&vvd, "VVD header");
    assert!(vvd.contains("VVD LOD0 vertices"), "{}", vvd);
    let phy = std::fs::read_to_string(out.join("concha decompile-PHY.txt")).unwrap();
    check_debug_format(&phy, "PHY header");
    assert!(phy.contains("PHY solids and data"), "{}", phy);

    // ANI debug file writer accepts anim block ranges.
    let ani_dbg = root.join("test decompile-ANI.txt");
    write_accessed_bytes_debug(
        &ani_dbg,
        5000,
        &[
            (0, 16, "ANI header".to_string()),
            (16, 2000, "anim block 1".to_string()),
        ],
    )
    .unwrap();
    let atext = std::fs::read_to_string(&ani_dbg).unwrap();
    check_debug_format(&atext, "ANI header");
    assert!(atext.contains("anim block 1"), "{}", atext);
    assert!(atext.contains("5,000"), "{}", atext);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn data_viewer_info_lists_model_details() {
    if Path::new(CONCHA).exists() {
        let info = model_info(Path::new(CONCHA)).unwrap();
        for expect in [
            "bones: 1",
            "bone 0: \"Bone\" parent=-1",
            "skinfamily 0: [0]",
            "texture: Main_Concha",
            "bodygroup: Concha_Refence (1 models)",
            "Concha_Refence.SMD (3187 vertices, 1 meshes, materials [0]",
            "mesh 0: material Some(0) vertexStart 0",
            "sequence: idle",
            "hitboxset: default (1 hitboxes)",
            "hitbox: bone=0 group=0",
        ] {
            assert!(info.contains(expect), "missing {:?}:\n{}", expect, info);
        }
    }
    if Path::new(MILLIE).exists() {
        let info = model_info(Path::new(MILLIE)).unwrap();
        for expect in ["flexdesc 0:", "flexrule:", "jiggle=true", "skin families:"] {
            assert!(info.contains(expect), "missing {:?}", expect);
        }
    }
}
