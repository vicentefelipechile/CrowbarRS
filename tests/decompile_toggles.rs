use crowbar_rs::decompile::decompile_model_with_settings;
use crowbar_rs::settings::load_settings;
use std::path::{Path, PathBuf};

const CONCHA: &str =
    "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl";
const MILLIE: &str = "/home/gmod/servidor/garrysmod/addons/entity-servercontent-playermodels/models/custom/cmankarthecat/helluvaboss/millie_pm.mdl";
const GOLD: &str = "/tmp/opencode/goldtest/models/test_gold.mdl";

fn tmpdir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-toggles-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn walk_files(dir: &Path, out: &mut Vec<String>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk_files(&p, out);
            } else if let Ok(rel) = p.strip_prefix(dir) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}

fn all_on() -> crowbar_rs::settings::Settings {
    let mut s = load_settings();
    s.out_qc = true;
    s.out_reference_smd = true;
    s.out_lod_smd = true;
    s.out_physics_smd = true;
    s.out_vta = true;
    s.out_bone_anim_smd = true;
    s.out_texture_bmp = true;
    s.out_log = false;
    s.debug_info = false;
    s
}

#[test]
fn source_output_toggles_concha() {
    if !Path::new(CONCHA).exists() {
        return;
    }
    // All outputs on.
    let dir = tmpdir("concha-on");
    let out = dir.join("out");
    let mut s = all_on();
    s.out_reference_smd = true;
    decompile_model_with_settings(Path::new(CONCHA), &out, &s).unwrap();
    let mut files = Vec::new();
    walk_files(&out, &mut files);
    assert!(files.iter().any(|f| f == "concha.qc"), "{:?}", files);
    assert!(files.iter().any(|f| f == "Concha_Refence.smd"), "{:?}", files);
    assert!(
        files.iter().any(|f| f.ends_with("_physics.smd")),
        "{:?}",
        files
    );
    assert!(
        files.iter().any(|f| f.ends_with(".smd")
            && f != "Concha_Refence.smd"
            && !f.ends_with("_physics.smd")),
        "expected animation SMD: {:?}",
        files
    );
    assert!(!files.iter().any(|f| f.ends_with("_DEC_LOG.txt")), "{:?}", files);

    // Everything off except the log file.
    let out = dir.join("out-off");
    let mut s = all_on();
    s.out_qc = false;
    s.out_reference_smd = false;
    s.out_lod_smd = false;
    s.out_physics_smd = false;
    s.out_vta = false;
    s.out_bone_anim_smd = false;
    s.out_texture_bmp = false;
    s.out_log = true;
    decompile_model_with_settings(Path::new(CONCHA), &out, &s).unwrap();
    let mut files = Vec::new();
    walk_files(&out, &mut files);
    assert!(
        files.iter().all(|f| f == "concha_DEC_LOG.txt"),
        "only log expected, got {:?}",
        files
    );
    assert!(out.join("concha_DEC_LOG.txt").is_file());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn source_output_toggles_vta_lod_anim_millie() {
    if !Path::new(MILLIE).exists() {
        return;
    }
    let dir = tmpdir("millie");
    let out_on = dir.join("on");
    let s = all_on();
    decompile_model_with_settings(Path::new(MILLIE), &out_on, &s).unwrap();
    let mut on_files = Vec::new();
    walk_files(&out_on, &mut on_files);
    assert!(on_files.iter().any(|f| f.ends_with(".vta")), "{:?}", on_files);
    assert!(
        on_files.iter().any(|f| f.ends_with("sit.smd")),
        "{:?}",
        on_files
    );
    let has_lod = on_files.iter().any(|f| f.contains("_lod"));
    assert!(has_lod, "millie fixture should have LOD SMDs: {:?}", on_files);

    let out_off = dir.join("off");
    let mut s2 = all_on();
    s2.out_vta = false;
    s2.out_lod_smd = false;
    s2.out_bone_anim_smd = false;
    decompile_model_with_settings(Path::new(MILLIE), &out_off, &s2).unwrap();
    let mut off_files = Vec::new();
    walk_files(&out_off, &mut off_files);
    assert!(off_files.iter().any(|f| f.ends_with(".qc")));
    assert!(
        off_files.iter().any(|f| f.ends_with("millie_pm_millie_ref.smd")),
        "reference SMD expected: {:?}",
        off_files
    );
    assert!(!off_files.iter().any(|f| f.ends_with(".vta")), "{:?}", off_files);
    assert!(!off_files.iter().any(|f| f.contains("_lod")), "{:?}", off_files);
    assert!(
        !off_files.iter().any(|f| f.ends_with("sit.smd")),
        "{:?}",
        off_files
    );
    assert!(
        !off_files.iter().any(|f| f.contains("_anims/")),
        "{:?}",
        off_files
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn goldsrc_texture_bmp_toggle() {
    if !Path::new(GOLD).exists() {
        return;
    }
    let dir = tmpdir("gold");
    let out_on = dir.join("on");
    let s = all_on();
    let r = decompile_model_with_settings(Path::new(GOLD), &out_on, &s).unwrap();
    let mut files = Vec::new();
    walk_files(&out_on, &mut files);
    let _ = r;
    // If the fixture has embedded textures, BMPs must be present with the
    // toggle on and absent with it off.
    let bmps_on: Vec<&String> = files.iter().filter(|f| f.ends_with(".bmp")).collect();
    if !bmps_on.is_empty() {
        let out_off = dir.join("off");
        let mut s2 = all_on();
        s2.out_texture_bmp = false;
        decompile_model_with_settings(Path::new(GOLD), &out_off, &s2).unwrap();
        let mut files2 = Vec::new();
        walk_files(&out_off, &mut files2);
        assert!(
            files2.iter().all(|f| !f.ends_with(".bmp")),
            "BMPs should be skipped when off: {:?}",
            files2
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
