//! Small Crowbar++ utility classes with real logic:
//! StringClass, GenericsModule and SourceVector.

/// StringClass.ConvertFromNullTerminatedOrFullLengthString.
pub fn convert_from_null_terminated_or_full_length_string(input: &str) -> String {
    match input.find('\0') {
        Some(pos) => input[..pos].to_string(),
        None => input.to_string(),
    }
}

/// StringClass.RemoveUptoAndIncludingFirstDotCharacterFromString.
pub fn remove_upto_and_including_first_dot_character_from_string(input: &str) -> String {
    match input.find('.') {
        Some(pos) => input[pos + 1..].to_string(),
        None => input.to_string(),
    }
}

/// GenericsModule.ListsAreEqual: exact equality element by element.
pub fn lists_are_equal_f64(list1: &[f64], list2: &[f64]) -> bool {
    if list1.len() != list2.len() {
        return false;
    }
    list1.iter().zip(list2.iter()).all(|(a, b)| a == b)
}

/// EnumHelper.GetDescription: lookup a key in (key, description) pairs.
pub fn enum_get_description(pairs: &[(&str, &str)], value: &str) -> String {
    pairs
        .iter()
        .find(|(k, _)| *k == value)
        .map(|(_, d)| (*d).to_string())
        .unwrap_or_else(|| value.to_string())
}

/// EnumHelper.FindKeyFromDescription (exact, case-sensitive).
pub fn enum_find_key_from_description(pairs: &[(&str, &str)], description: &str) -> Option<String> {
    pairs
        .iter()
        .find(|(_, d)| *d == description)
        .map(|(k, _)| (*k).to_string())
}

/// EnumHelper.IndexOfKeyAsString (exact, case-sensitive).
pub fn enum_index_of_key_as_string(pairs: &[(&str, &str)], key_text: &str) -> Option<usize> {
    pairs.iter().position(|(k, _)| *k == key_text)
}

/// EnumHelper.IndexOfKeyAsCaseInsensitiveString.
pub fn enum_index_of_key_as_case_insensitive_string(
    pairs: &[(&str, &str)],
    key_text: &str,
) -> Option<usize> {
    let lower = key_text.to_lowercase();
    pairs
        .iter()
        .position(|(k, _)| k.to_lowercase() == lower)
}

/// EnumHelper.ToList: clone pairs into a list.
pub fn enum_to_list(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, d)| ((*k).to_string(), (*d).to_string()))
        .collect()
}

/// SteamAppUserInfo container; both constructors call Create() to
/// initialize DraftTemplateAndChangedItems to an empty list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SteamAppUserInfo {
    pub app_id: u32,
    pub draft_template_and_changed_items: Vec<String>,
}

impl SteamAppUserInfo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_app_id(app_id: u32) -> Self {
        Self {
            app_id,
            draft_template_and_changed_items: Vec::new(),
        }
    }
}

/// Workarounds.WorkaroundForFrameworkAnchorRightSizingBug: computes the
/// anchored control width from sibling/parent padding and margins.
#[allow(clippy::too_many_arguments)]
pub fn workaround_anchor_width(
    anchored_left: i32,
    anchored_margin_right: i32,
    sibling_or_parent_left: i32,
    sibling_margin_left: i32,
    sibling_or_parent_width: i32,
    sibling_padding_right: i32,
    widget_is_parent: bool,
) -> i32 {
    if widget_is_parent {
        sibling_or_parent_width - sibling_padding_right - anchored_margin_right - anchored_left
    } else {
        sibling_or_parent_left
            - sibling_margin_left
            - anchored_margin_right
            - anchored_left
    }
}

/// SteamLibraryPath container + Clone.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SteamLibraryPathEntry {
    pub library_path: String,
    pub macro_name: String,
    pub use_count: i32,
}

impl SteamLibraryPathEntry {
    pub fn clone_entry(&self) -> Self {
        Self {
            library_path: self.library_path.clone(),
            macro_name: self.macro_name.clone(),
            use_count: self.use_count,
        }
    }
}

/// SourceVector.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SourceVector {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl SourceVector {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// SourceVector.CrossProduct.
    pub fn cross_product(self, other: SourceVector) -> SourceVector {
        SourceVector {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    /// SourceVector.Normalize.
    pub fn normalize(self) -> SourceVector {
        let n = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        SourceVector {
            x: self.x / n,
            y: self.y / n,
            z: self.z / n,
        }
    }
}
