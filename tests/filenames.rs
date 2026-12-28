use crowbar_rs::filenames::*;

#[test]
fn unique_registry_case_insensitive() {
    let mut r = SmdNameRegistry::new();
    assert_eq!(r.unique("model"), "model");
    assert_eq!(r.unique("model"), "model_2");
    assert_eq!(r.unique("Model"), "Model_3");
    assert_eq!(r.unique("model"), "model_4");
    assert!(r.contains("MODEL"));
    assert!(!r.contains("other"));
    r.clear();
    assert_eq!(r.unique("model"), "model");
}

#[test]
fn bodygroup_smd_names() {
    let mut r = SmdNameRegistry::new();
    // Given name with extra UV channel (lod 0 only) and lod > 0 unchanged.
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "foo.smd", 0, 0, 0, "m", "x", 0, true),
        "foo_uv0.smd"
    );
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "foo.smd", 0, 0, 1, "m", "x", 0, true),
        "foo.smd"
    );
    // Body model name that already starts with the model name: no prefix.
    assert_eq!(
        create_body_group_smd_file_name(
            &mut r,
            "",
            0,
            0,
            0,
            "concha",
            "Concha_Refence.SMD",
            -1,
            true
        ),
        "Concha_Refence.smd"
    );
    // Prefix with model name when it does not start with it.
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "", 0, 0, 0, "concha", "model.smd", -1, true),
        "concha_model.smd"
    );
    // Without prefix + uniqueness.
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "", 0, 0, 0, "concha", "model.smd", -1, false),
        "model.smd"
    );
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "", 0, 0, 0, "concha", "model.smd", -1, false),
        "model_2.smd"
    );
    // LOD and extra UV suffixes.
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "", 1, 2, 0, "m", "part.smd", 1, true),
        "m_part_uv1.smd"
    );
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "", 1, 2, 3, "m", "part.smd", -1, true),
        "m_part_lod3.smd"
    );
    // Invalid body model name -> body<bp>_model<mi>; prefix still applies
    // when the fallback does not start with the model name.
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "", 1, 2, 0, "m", "<bad>.smd", -1, true),
        "m_body1_model2.smd"
    );
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "", 1, 2, 0, "m", "<bad>.smd", -1, false),
        "body1_model2.smd"
    );
    // Reserved DOS device name -> temp.
    assert_eq!(
        create_body_group_smd_file_name(&mut r, "", 0, 0, 0, "con", "con.smd", -1, false),
        "temp.smd"
    );
}

#[test]
fn animation_and_aux_file_names() {
    let mut r = SmdNameRegistry::new();
    assert_eq!(get_animation_smd_relative_path("millie", true), "millie_anims");
    assert_eq!(get_animation_smd_relative_path("millie", false), "");
    assert_eq!(
        create_animation_smd_relative_path_file_name(&mut r, "", "millie", "@idle", -2, true),
        "millie_anims/idle.smd"
    );
    assert_eq!(
        create_animation_smd_relative_path_file_name(&mut r, "", "millie", "@idle", -2, true),
        "millie_anims/idle_2.smd"
    );
    assert_eq!(
        create_animation_smd_relative_path_file_name(&mut r, "", "millie", "idle", 0, true),
        "millie_anims/idle_blend01.smd"
    );
    assert_eq!(
        create_animation_smd_relative_path_file_name(&mut r, "", "millie", "idle", -1, true),
        "millie_anims/idle_3.smd"
    );
    assert_eq!(
        create_animation_smd_relative_path_file_name(&mut r, "", "m", "@idle", -2, false),
        "m_anim_@idle.smd"
    );
    assert_eq!(
        create_animation_smd_relative_path_file_name(&mut r, "", "m", "a:b", -2, true),
        "m_anims/ab.smd"
    );
    assert_eq!(
        create_animation_smd_relative_path_file_name(&mut r, "", "m", "", -2, true),
        "m_anims/anim.smd"
    );
    assert_eq!(
        create_animation_smd_relative_path_file_name(&mut r, "given.smd", "m", "x", -2, true),
        "given.smd"
    );

    assert_eq!(
        create_corrective_animation_name("idle.smd"),
        "idle.smd_corrective_animation"
    );
    assert_eq!(
        create_corrective_animation_smd_relative_path_file_name("idle.smd", "millie", true),
        "millie_anims/idle.smd_corrective_animation.smd"
    );
    assert_eq!(
        create_corrective_animation_smd_relative_path_file_name("idle.smd", "millie", false),
        "idle.smd_corrective_animation.smd"
    );

    assert_eq!(get_vrd_file_name("concha"), "concha.vrd");
    assert_eq!(get_vta_file_name("concha", 0), "concha_01.vta");
    assert_eq!(get_vta_file_name("concha", 9), "concha_10.vta");
    assert_eq!(get_declare_sequence_qci_file_name("concha"), "concha_DeclareSequence.qci");
    assert_eq!(
        create_physics_smd_file_name(&mut r, "", "concha"),
        "concha_physics.smd"
    );
    assert_eq!(
        create_physics_smd_file_name(&mut r, "", "concha"),
        "concha_physics_2.smd"
    );
    assert_eq!(
        create_physics_smd_file_name(&mut r, "given_physics.smd", "concha"),
        "given_physics.smd"
    );
}

#[test]
fn path_helpers_and_texture_path_moves() {
    assert_eq!(get_path("C:\\gma\\addons"), "C:/gma");
    assert_eq!(get_path("C:\\"), "C:/");
    assert_eq!(get_path("file.txt"), "");
    assert_eq!(get_file_name("a\\b\\c.vmt"), "c.vmt");
    assert_eq!(get_extension("a/b/c.vmt"), ".vmt");
    assert_eq!(get_file_name_without_extension("a/b/c.vmt"), "c");
    assert!(file_path_has_invalid_chars(""));
    assert!(file_path_has_invalid_chars("a/b"));
    assert!(!file_path_has_invalid_chars("model_01.smd"));
    assert_eq!(
        get_clean_path_file_name("materials/models/bad:name?.vmt", false),
        "materials/models/badname.vmt"
    );
    assert_eq!(get_clean_file_name_without_extension("NUL"), "temp");
    assert_eq!(get_clean_file_name_without_extension("com1"), "temp");
    assert_eq!(get_clean_file_name_without_extension("model"), "model");

    let mut paths = vec!["materials/models".to_string()];
    let mut files = vec![
        "materials/models/a.vmt".to_string(),
        "textures\\foo\\b.vmt".to_string(),
        "plain.vmt".to_string(),
        "Materials/Models/c.vmt".to_string(),
    ];
    move_paths_from_texture_file_names_to_texture_paths(&mut paths, &mut files);
    assert_eq!(paths, vec!["textures/foo", "materials/models"]);
    assert_eq!(files, vec!["a.vmt", "b.vmt", "plain.vmt", "c.vmt"]);
}
