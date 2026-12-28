use crowbar_rs::tags::{BaseTagsControl, GmodTagsControl};

fn s(v: &str) -> String {
    v.to_string()
}

#[test]
fn base_tags_widgets_get_and_set() {
    let mut c = BaseTagsControl::new();
    c.add_combo(
        "TagsEnabled",
        &[("Effects", "Effects"), ("Gamemode", "Game Mode")],
        Some(1),
    );
    c.add_combo("NotEnabled", &[("Ignored", "Ignored")], None);
    c.add_checkbox("Build");
    c.add_checkbox("Cartoon");
    c.add_radio("Bold");
    c.add_radio("Italic");
    c.add_textbox("TagsEnabled");
    c.add_textbox("TagsEnabled");
    c.add_textbox("NotEnabled");

    // Initial getter order: combo key, checked checkbox, checked radio,
    // non-empty textboxes (non-TagsEnabled widgets are ignored).
    c.set_checkbox("Build", true);
    // Radio check via set_tags first? Set directly through setter.
    c.set_tags(&[s("Italic")]);
    assert_eq!(c.get_tags(), vec![s("Gamemode"), s("Italic")]);

    // Setter: exact match for checkbox/radio, case-insensitive key match
    // for combo, fallback fills empty textboxes in order.
    c.set_tags(&[
        s("gamemode"),
        s("Build"),
        s("Italic"),
        s("custom1"),
        s("custom2"),
    ]);
    assert_eq!(
        c.get_tags(),
        vec![
            s("Gamemode"),
            s("Build"),
            s("Italic"),
            s("custom1"),
            s("custom2")
        ]
    );

    // Checkbox/radio matching is case-sensitive; unmatched strings go to
    // the textboxes; combo selection is not reset by the setter.
    c.set_tags(&[s("build"), s("BOLD")]);
    assert_eq!(c.get_tags(), vec![s("Gamemode"), s("build"), s("BOLD")]);

    // Only two textboxes exist; extra unmatched tags are ignored.
    c.set_tags(&[s("a"), s("b"), s("c")]);
    assert_eq!(c.get_tags(), vec![s("Gamemode"), s("a"), s("b")]);

    // Empty value is ignored by the getter for empty textboxes.
    c.set_tags(&[]);
    assert_eq!(c.get_tags(), vec![s("Gamemode")]);
}

#[test]
fn gmod_type_combo_and_two_style_limit() {
    let mut g = GmodTagsControl::new();
    assert_eq!(g.get_tags(), vec![s("ServerContent")]);

    // Addon is always added (and checked) when missing; style checkboxes
    // are enabled until two are checked.
    g.set_tags(&[s("Model"), s("Build"), s("Cartoon")]);
    let tags = g.get_tags();
    assert_eq!(tags, vec![s("Model"), s("Build"), s("Cartoon"), s("Addon")]);
    assert_eq!(g.base.checkbox_enabled("Build"), Some(true));
    assert_eq!(g.base.checkbox_enabled("Cartoon"), Some(true));
    assert_eq!(g.base.checkbox_enabled("Comic"), Some(false));
    assert_eq!(g.base.checkbox_enabled("Water"), Some(false));

    // Third style cannot be clicked while two are checked.
    assert!(!g.click_style("Comic", true));
    assert!(!g.get_tags().contains(&s("Comic")));

    // Removing one style re-enables all; then a new one can be checked.
    assert!(g.click_style("Build", false));
    assert_eq!(g.base.checkbox_enabled("Comic"), Some(true));
    assert_eq!(g.base.checkbox_enabled("Water"), Some(true));
    assert!(g.click_style("Comic", true));
    assert_eq!(g.base.checkbox_enabled("Water"), Some(false));
    assert_eq!(
        g.get_tags(),
        vec![s("Model"), s("Cartoon"), s("Comic"), s("Addon")]
    );

    // Combo key matching is case-insensitive ("gamemode" -> Gamemode).
    g.set_tags(&[s("gamemode"), s("Water")]);
    assert_eq!(g.get_tags(), vec![s("Gamemode"), s("Water"), s("Addon")]);
    // Description text ("Game Mode") is not an enum key; combo keeps its
    // previous selection and Addon is still set.
    g.set_tags(&[s("Game Mode")]);
    assert_eq!(g.get_tags(), vec![s("Gamemode"), s("Addon")]);
    // Addon is already present: no duplicate.
    g.set_tags(&[s("Addon"), s("Map")]);
    assert_eq!(g.get_tags(), vec![s("Map"), s("Addon")]);
}
