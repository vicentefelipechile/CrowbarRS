use crowbar_rs::decompile::decompile_model_with_settings;
use crowbar_rs::settings::load_settings;
use std::path::{Path, PathBuf};

const CONCHA: &str =
    "/home/gmod/servidor/garrysmod/addons/entity-servercontent-contenido/models/gbonn/concha.mdl";
const MILLIE: &str = "/home/gmod/servidor/garrysmod/addons/entity-servercontent-playermodels/models/custom/cmankarthecat/helluvaboss/millie_pm.mdl";

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("crowbar_rs-fni-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn settings() -> crowbar_rs::settings::Settings {
    let mut s = load_settings();
    s.out_qc = true;
    s.out_reference_smd = true;
    s.out_lod_smd = true;
    s.out_bone_anim_smd = true;
    s.out_vta = false;
    s.out_texture_bmp = false;
    s.out_physics_smd = false;
    s.out_log = false;
    s.debug_info_files = false;
    s.prefix_file_names_with_model_name = true;
    s.bone_anim_subfolder = true;
    s
}

#[test]
fn decompile_uses_source_file_names_module() {
    if !Path::new(CONCHA).exists() || !Path::new(MILLIE).exists() {
        return;
    }
    let root = tmp("names");
    // Concha: single body model name "Concha_Refence.SMD", model stem
    // "concha" starts with it -> no model prefix. Animation "@idle" in
    // <model>_anims -> concha_anims/idle.smd.
    let out = root.join("concha");
    decompile_model_with_settings(Path::new(CONCHA), &out, &settings()).unwrap();
    assert!(out.join("Concha_Refence.smd").is_file());
    assert!(!out.join("concha_reference.smd").exists());
    assert!(out.join("concha_anims/idle.smd").is_file());
    let qc = std::fs::read_to_string(out.join("concha.qc")).unwrap();
    assert!(qc.contains("studio \"Concha_Refence.smd\""), "{}", qc);
    assert!(
        qc.contains("$animation \"idle\" \"concha_anims/idle.smd\""),
        "{}",
        qc
    );

    // Millie: body model "millie_ref.smd" does not start with stem
    // "millie_pm" -> prefixed; LOD1 gets _lod1; animations keep names.
    let out = root.join("millie");
    decompile_model_with_settings(Path::new(MILLIE), &out, &settings()).unwrap();
    assert!(out.join("millie_pm_millie_ref.smd").is_file());
    assert!(out.join("millie_pm_millie_ref_lod1.smd").is_file());
    assert!(out.join("millie_pm_anims/sit.smd").is_file());
    let corr = std::fs::read_dir(out.join("millie_pm_anims"))
        .unwrap()
        .flatten()
        .any(|e| {
            e.file_name()
                .to_string_lossy()
                .ends_with("_corrective_animation.smd")
        });
    assert!(corr, "expected corrective animation SMD in millie_pm_anims");
    let qc = std::fs::read_to_string(out.join("millie_pm.qc")).unwrap();
    assert!(
        qc.contains("\"millie_pm_millie_ref.smd\""),
        "{}",
        qc.lines().take(12).collect::<Vec<_>>().join("\n")
    );
    assert!(qc.contains("millie_pm_millie_ref_lod1.smd"), "{}", qc);
    assert!(qc.contains("$animation \"sit\" \"millie_pm_anims/sit.smd\""), "{}", qc);
    let _ = std::fs::remove_dir_all(&root);
}
