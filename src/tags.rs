//! Crowbar++ Base_TagsUserControl / GarrysModTagsUserControl semantics:
//! checkbox / radio / combo / textbox tag widgets, ItemTags get/set and
//! the GMod two-style limit (Addon always set).

#[derive(Debug, Clone)]
pub struct CheckBoxTag {
    pub tag: String,
    pub checked: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct RadioTag {
    pub tag: String,
    pub checked: bool,
}

#[derive(Debug, Clone)]
pub struct ComboTag {
    pub tag_enabled: bool,
    /// (Key, Display Value) pairs like EnumHelper.ToList.
    pub options: Vec<(String, String)>,
    pub selected: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct TextBoxTag {
    pub tag_enabled: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum TagWidget {
    CheckBox(CheckBoxTag),
    Radio(RadioTag),
    Combo(ComboTag),
    TextBox(TextBoxTag),
}

/// Base_TagsUserControl: GetAllWidgets only keeps CheckBoxEx/RadioButton
/// with a string Tag and ComboBox/TextBox whose Tag is "TagsEnabled".
#[derive(Debug, Clone, Default)]
pub struct BaseTagsControl {
    pub widgets: Vec<TagWidget>,
}

impl BaseTagsControl {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_checkbox(&mut self, tag: &str) {
        self.widgets.push(TagWidget::CheckBox(CheckBoxTag {
            tag: tag.to_string(),
            checked: false,
            enabled: true,
        }));
    }

    pub fn add_radio(&mut self, tag: &str) {
        self.widgets.push(TagWidget::Radio(RadioTag {
            tag: tag.to_string(),
            checked: false,
        }));
    }

    /// Added only when Tag == "TagsEnabled" (like GetAllWidgets).
    pub fn add_combo(&mut self, tag: &str, options: &[(&str, &str)], selected: Option<usize>) {
        if tag != "TagsEnabled" {
            return;
        }
        self.widgets.push(TagWidget::Combo(ComboTag {
            tag_enabled: true,
            options: options
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            selected,
        }));
    }

    /// Added only when Tag == "TagsEnabled".
    pub fn add_textbox(&mut self, tag: &str) {
        if tag != "TagsEnabled" {
            return;
        }
        self.widgets.push(TagWidget::TextBox(TextBoxTag {
            tag_enabled: true,
            text: String::new(),
        }));
    }

    /// Base_TagsUserControl.ItemTags getter.
    pub fn get_tags(&self) -> Vec<String> {
        let mut out = Vec::new();
        for w in &self.widgets {
            match w {
                TagWidget::CheckBox(c) => {
                    if c.checked {
                        out.push(c.tag.clone());
                    }
                }
                TagWidget::Radio(r) => {
                    if r.checked {
                        out.push(r.tag.clone());
                    }
                }
                TagWidget::Combo(c) => {
                    if c.tag_enabled {
                        if let Some(idx) = c.selected {
                            if let Some((key, _)) = c.options.get(idx) {
                                out.push(key.clone());
                            }
                        }
                    }
                }
                TagWidget::TextBox(t) => {
                    if t.tag_enabled && !t.text.is_empty() {
                        out.push(t.text.clone());
                    }
                }
            }
        }
        out
    }

    /// Base_TagsUserControl.ItemTags setter.
    pub fn set_tags(&mut self, values: &[String]) {
        // Reset checkboxes/radios/textboxes; combo selection is not reset
        // by the ++ setter.
        for w in self.widgets.iter_mut() {
            match w {
                TagWidget::CheckBox(c) => c.checked = false,
                TagWidget::Radio(r) => r.checked = false,
                TagWidget::TextBox(t) => {
                    if t.tag_enabled {
                        t.text.clear();
                    }
                }
                TagWidget::Combo(_) => {}
            }
        }
        for item in values {
            let mut found = false;
            for w in self.widgets.iter_mut() {
                match w {
                    TagWidget::CheckBox(c) => {
                        if item == &c.tag {
                            c.checked = true;
                            found = true;
                            break;
                        }
                    }
                    TagWidget::Combo(c) => {
                        if c.tag_enabled {
                            let lower = item.to_lowercase();
                            if let Some(idx) = c
                                .options
                                .iter()
                                .position(|(k, _)| k.to_lowercase() == lower)
                            {
                                c.selected = Some(idx);
                                found = true;
                                break;
                            }
                        }
                    }
                    TagWidget::Radio(r) => {
                        if item == &r.tag {
                            r.checked = true;
                            found = true;
                            break;
                        }
                    }
                    TagWidget::TextBox(_) => {}
                }
            }
            if found {
                continue;
            }
            // Second pass: first empty TagsEnabled TextBox.
            for w in self.widgets.iter_mut() {
                if let TagWidget::TextBox(t) = w {
                    if t.tag_enabled && t.text.is_empty() {
                        t.text = item.clone();
                        break;
                    }
                }
            }
        }
    }

    pub fn set_checkbox(&mut self, tag: &str, checked: bool) {
        for w in self.widgets.iter_mut() {
            if let TagWidget::CheckBox(c) = w {
                if c.tag == tag {
                    c.checked = checked;
                }
            }
        }
    }

    pub fn checkbox_enabled(&self, tag: &str) -> Option<bool> {
        for w in &self.widgets {
            if let TagWidget::CheckBox(c) = w {
                if c.tag == tag {
                    return Some(c.enabled);
                }
            }
        }
        None
    }
}

/// GarrysModTagsUserControl: Type combo + nine style checkboxes (max two
/// selectable in the UI) + Addon checkbox always set.
#[derive(Debug, Clone)]
pub struct GmodTagsControl {
    pub base: BaseTagsControl,
    pub style_indices: Vec<usize>,
    pub addon_index: usize,
}

pub const GMOD_TYPE_KEYS: [(&str, &str); 9] = [
    ("Effects", "Effects"),
    ("Gamemode", "Game Mode"),
    ("Map", "Map"),
    ("Model", "Model"),
    ("NPC", "NPC"),
    ("ServerContent", "Server Content"),
    ("Tool", "Tool"),
    ("Vehicle", "Vehicle"),
    ("Weapon", "Weapon"),
];

pub const GMOD_STYLE_TAGS: [&str; 9] = [
    "Build",
    "Cartoon",
    "Comic",
    "Fun",
    "Movie",
    "Realism",
    "Roleplay",
    "Scenic",
    "Water",
];

impl GmodTagsControl {
    pub fn new() -> Self {
        let mut base = BaseTagsControl::new();
        // ComboBox1 selected value defaults to ServerContent in Init().
        base.add_combo("TagsEnabled", &GMOD_TYPE_KEYS, Some(5));
        let mut style_indices = Vec::new();
        for tag in GMOD_STYLE_TAGS {
            base.add_checkbox(tag);
            style_indices.push(base.widgets.len() - 1);
        }
        base.add_checkbox("Addon");
        let addon_index = base.widgets.len() - 1;
        Self {
            base,
            style_indices,
            addon_index,
        }
    }

    fn set_style_enabled_by_checked(&mut self) {
        for &idx in &self.style_indices {
            if let TagWidget::CheckBox(c) = &mut self.base.widgets[idx] {
                c.enabled = c.checked;
            }
        }
    }

    fn enable_all_styles(&mut self) {
        for &idx in &self.style_indices {
            if let TagWidget::CheckBox(c) = &mut self.base.widgets[idx] {
                c.enabled = true;
            }
        }
    }

    /// GarrysModTagsUserControl.ItemTags getter.
    pub fn get_tags(&self) -> Vec<String> {
        self.base.get_tags()
    }

    /// GarrysModTagsUserControl.ItemTags setter: base setter, ensure
    /// "Addon" (case-sensitive Contains) is present and checked, then
    /// enable only checked styles when two styles are already checked.
    pub fn set_tags(&mut self, values: &[String]) {
        self.base.set_tags(values);
        let tags = self.base.get_tags();
        if !tags.iter().any(|t| t == "Addon") {
            if let TagWidget::CheckBox(c) = &mut self.base.widgets[self.addon_index] {
                c.checked = true;
            }
        }
        let mut checked_count = 0usize;
        for &idx in &self.style_indices {
            if let TagWidget::CheckBox(c) = &self.base.widgets[idx] {
                if c.checked {
                    if checked_count < 2 {
                        checked_count += 1;
                    }
                    if checked_count == 2 {
                        self.set_style_enabled_by_checked();
                        return;
                    }
                }
            }
        }
        self.enable_all_styles();
    }

    /// OnCheckBox_CheckedChanged for a style checkbox: disabled boxes
    /// cannot be toggled; checking a box when two others are already
    /// checked keeps the limit and disables unchecked boxes; unchecking
    /// re-enables all.
    pub fn click_style(&mut self, tag: &str, checked: bool) -> bool {
        let Some(&idx) = self.style_indices.iter().find(|&&i| {
            matches!(&self.base.widgets[i], TagWidget::CheckBox(c) if c.tag == tag)
        }) else {
            return false;
        };
        let (was_checked, enabled) = match &self.base.widgets[idx] {
            TagWidget::CheckBox(c) => (c.checked, c.enabled),
            _ => return false,
        };
        if was_checked == checked {
            return true;
        }
        if !enabled {
            return false;
        }
        if checked {
            let count = self
                .style_indices
                .iter()
                .filter(|&&i| matches!(&self.base.widgets[i], TagWidget::CheckBox(c) if c.checked))
                .count();
            if count >= 2 {
                // The ++ counts up to 2 checked boxes and disables the
                // rest; with 2 already checked the target is disabled.
                self.set_style_enabled_by_checked();
                return false;
            }
            if let TagWidget::CheckBox(c) = &mut self.base.widgets[idx] {
                c.checked = true;
            }
            let new_count = self
                .style_indices
                .iter()
                .filter(|&&i| matches!(&self.base.widgets[i], TagWidget::CheckBox(c) if c.checked))
                .count();
            if new_count == 2 {
                self.set_style_enabled_by_checked();
            } else {
                self.enable_all_styles();
            }
        } else {
            if let TagWidget::CheckBox(c) = &mut self.base.widgets[idx] {
                c.checked = false;
            }
            self.enable_all_styles();
        }
        true
    }
}

impl Default for GmodTagsControl {
    fn default() -> Self {
        Self::new()
    }
}
