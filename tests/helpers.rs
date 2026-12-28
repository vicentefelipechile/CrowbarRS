use crowbar_rs::helpers::*;
use crowbar_rs::studio_controls::*;

#[test]
fn studio_control_flags_and_text() {
    for v in [
        STUDIO_X, STUDIO_Y, STUDIO_Z, STUDIO_XR, STUDIO_YR, STUDIO_ZR, STUDIO_LX,
        STUDIO_LY, STUDIO_LZ, STUDIO_AX, STUDIO_AY, STUDIO_AZ, STUDIO_AXR, STUDIO_AYR,
        STUDIO_AZR,
    ] {
        assert_eq!(module06_control_text(v), module10_control_text(v));
        assert_eq!(module06_control_text(v), module2531_control_text(v));
        assert!(!module06_control_text(v).is_empty());
    }
    assert_eq!(module06_control_text(STUDIO_X), "X");
    assert_eq!(module06_control_text(STUDIO_AZR), "AZR");
    assert_eq!(module06_control_text(STUDIO_XR | STUDIO_RLOOP), "XR");
    assert_eq!(module06_control_text(STUDIO_ZR | STUDIO_RLOOP), "ZR");
    assert_eq!(module06_control_text(0), "");
    assert_eq!(module2531_control_text(0), "");
    assert_eq!(module10_control_text(0), "N");
    assert_eq!(MAXSTUDIOBLENDS, 16);

    assert_eq!(multiple_control_text(0), "");
    assert_eq!(multiple_control_text(STUDIO_X | STUDIO_Z), "X Z");
    assert_eq!(
        multiple_control_text(STUDIO_X | STUDIO_LY | STUDIO_AXR),
        "X LY AXR"
    );
    // STUDIO_RLOOP alone is not in the multiple-control list.
    assert_eq!(multiple_control_text(STUDIO_RLOOP), "");
}

#[test]
fn string_class_helpers() {
    assert_eq!(
        convert_from_null_terminated_or_full_length_string("abc\0def"),
        "abc"
    );
    assert_eq!(
        convert_from_null_terminated_or_full_length_string("abc"),
        "abc"
    );
    assert_eq!(
        convert_from_null_terminated_or_full_length_string("\0abc"),
        ""
    );
    assert_eq!(
        remove_upto_and_including_first_dot_character_from_string("a.b.c"),
        "b.c"
    );
    assert_eq!(
        remove_upto_and_including_first_dot_character_from_string(".hidden"),
        "hidden"
    );
    assert_eq!(
        remove_upto_and_including_first_dot_character_from_string("nodot"),
        "nodot"
    );
}

#[test]
fn generics_lists_are_equal() {
    assert!(lists_are_equal_f64(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]));
    assert!(lists_are_equal_f64(&[], &[]));
    assert!(!lists_are_equal_f64(&[1.0], &[1.0, 2.0]));
    assert!(!lists_are_equal_f64(&[1.0, 2.0], &[1.0, 2.0000001]));
}

#[test]
fn enum_helper_operations() {
    let pairs = [
        ("Effects", "Effects"),
        ("Gamemode", "Game Mode"),
        ("ServerContent", "Server Content"),
    ];
    assert_eq!(enum_get_description(&pairs, "Gamemode"), "Game Mode");
    assert_eq!(enum_get_description(&pairs, "Missing"), "Missing");
    assert_eq!(
        enum_find_key_from_description(&pairs, "Game Mode"),
        Some("Gamemode".to_string())
    );
    assert_eq!(enum_find_key_from_description(&pairs, "game mode"), None);
    assert_eq!(enum_index_of_key_as_string(&pairs, "Gamemode"), Some(1));
    assert_eq!(enum_index_of_key_as_string(&pairs, "gamemode"), None);
    assert_eq!(
        enum_index_of_key_as_case_insensitive_string(&pairs, "gAmEmOdE"),
        Some(1)
    );
    assert_eq!(
        enum_index_of_key_as_case_insensitive_string(&pairs, "Game Mode"),
        None
    );
    assert_eq!(
        enum_to_list(&pairs),
        vec![
            ("Effects".to_string(), "Effects".to_string()),
            ("Gamemode".to_string(), "Game Mode".to_string()),
            ("ServerContent".to_string(), "Server Content".to_string())
        ]
    );
}

#[test]
fn workaround_anchor_and_steam_library_path() {
    // widget_is_parent: width - padding.Right - margin.Right - left.
    assert_eq!(
        workaround_anchor_width(10, 4, 0, 0, 200, 6, true),
        180
    );
    // Sibling: left - margin.Left - margin.Right - left.
    assert_eq!(
        workaround_anchor_width(10, 4, 150, 5, 999, 999, false),
        131
    );

    let mut p = SteamLibraryPathEntry {
        library_path: "C:/SteamLibrary".to_string(),
        macro_name: "STEAM".to_string(),
        use_count: 3,
    };
    let c = p.clone_entry();
    assert_eq!(p, c);
    p.library_path = "changed".to_string();
    assert_eq!(c.library_path, "C:/SteamLibrary");
    assert_eq!(c.macro_name, "STEAM");
    assert_eq!(c.use_count, 3);

    let u = SteamAppUserInfo::new();
    assert_eq!(u.app_id, 0);
    assert!(u.draft_template_and_changed_items.is_empty());
    let u2 = SteamAppUserInfo::with_app_id(4000);
    assert_eq!(u2.app_id, 4000);
    assert!(u2.draft_template_and_changed_items.is_empty());
}

#[test]
fn source_vector_cross_and_normalize() {
    let a = SourceVector::new(1.0, 0.0, 0.0);
    let b = SourceVector::new(0.0, 1.0, 0.0);
    assert_eq!(a.cross_product(b), SourceVector::new(0.0, 0.0, 1.0));
    assert_eq!(b.cross_product(a), SourceVector::new(0.0, 0.0, -1.0));
    let n = SourceVector::new(3.0, 4.0, 0.0).normalize();
    assert!((n.x - 0.6).abs() < 1e-12);
    assert!((n.y - 0.8).abs() < 1e-12);
    assert_eq!(n.z, 0.0);
    let n2 = SourceVector::new(0.0, 0.0, -5.0).normalize();
    assert_eq!(n2, SourceVector::new(0.0, 0.0, -1.0));
    assert_eq!(SourceVector::default(), SourceVector::new(0.0, 0.0, 0.0));
}
