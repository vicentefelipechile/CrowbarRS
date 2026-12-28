//! Crowbar++ SourceFileNamesModule + FileManager path helpers used by
//! the decompiler output naming (including GetUniqueSmdFileName).

use std::collections::HashSet;

/// Main.TheApp.SmdFileNames: case-insensitive set of already used SMD
/// base names within one decompile run.
#[derive(Debug, Default, Clone)]
pub struct SmdNameRegistry {
    names: HashSet<String>,
}

impl SmdNameRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.names.clear();
    }

    pub fn contains(&self, name: &str) -> bool {
        self.names.contains(&name.to_lowercase())
    }

    /// SourceFileNamesModule.GetUniqueSmdFileName.
    pub fn unique(&mut self, given: &str) -> String {
        let mut text = given.to_string();
        let mut num = 1usize;
        while self.names.contains(&text.to_lowercase()) {
            num += 1;
            text = format!("{}_{}", given, num);
        }
        self.names.insert(text.to_lowercase());
        text
    }
}

fn is_invalid_path_char(c: char) -> bool {
    (c as u32) < 32 || matches!(c, '"' | '<' | '>' | '|')
}

fn is_invalid_file_name_char(c: char) -> bool {
    (c as u32) < 32 || matches!(c, '"' | '<' | '>' | '|' | ':' | '*' | '?' | '\\' | '/')
}

/// FileManager.FilePathHasInvalidChars (Windows character sets).
pub fn file_path_has_invalid_chars(path: &str) -> bool {
    if path.is_empty() {
        return true;
    }
    path.chars()
        .any(|c| is_invalid_path_char(c) || is_invalid_file_name_char(c))
}

/// FileManager.GetNormalizedPathFileName.
pub fn get_normalized_path_file_name(path: &str) -> String {
    path.replace('\\', "/")
}

/// FileManager.GetPath: folder part of a path, "" when there is none.
pub fn get_path(path_file_name: &str) -> String {
    let p = get_normalized_path_file_name(path_file_name);
    let Some(pos) = p.rfind('/') else {
        return String::new();
    };
    if pos < 1 {
        return String::new();
    }
    let mut out = p[..pos].to_string();
    if out.len() == 2 && out.as_bytes()[1] == b':' {
        out.push('/');
    }
    out
}

/// .NET Path.GetFileName on Windows separators (returns file part).
pub fn get_file_name(path_file_name: &str) -> String {
    let p = get_normalized_path_file_name(path_file_name);
    match p.rfind('/') {
        Some(i) => p[i + 1..].to_string(),
        None => p,
    }
}

pub fn get_extension(path_file_name: &str) -> String {
    let name = get_file_name(path_file_name);
    match name.rfind('.') {
        Some(i) if i + 1 < name.len() || name.len() > 1 => name[i..].to_string(),
        _ => String::new(),
    }
}

pub fn get_file_name_without_extension(path_file_name: &str) -> String {
    let name = get_file_name(path_file_name);
    match name.rfind('.') {
        Some(i) => name[..i].to_string(),
        None => name,
    }
}

/// FileManager.GetCleanPathFileName(given, returnFullPathFileName=false)
/// on Windows rules: strip invalid path chars, clean invalid filename
/// chars from the file part, keep the folder part and recombine.
pub fn get_clean_path_file_name(given: &str, return_full_path: bool) -> String {
    let mut text: String = given.chars().filter(|c| !is_invalid_path_char(*c)).collect();
    if return_full_path {
        // Best-effort: absolute path cleaning when possible.
        if let Ok(abs) = std::fs::canonicalize(&text) {
            text = abs.to_string_lossy().into_owned();
        } else {
            text = text.replace(':', "");
        }
    }
    let name: String = get_file_name(&text)
        .chars()
        .filter(|c| !is_invalid_file_name_char(*c))
        .collect();
    let path = get_path(&text);
    let mut combined = if !name.is_empty() {
        if path.is_empty() {
            name
        } else {
            format!("{}/{}", path, name)
        }
    } else {
        text
    };
    while combined.ends_with('/') || combined.ends_with('\\') {
        combined.pop();
    }
    combined
}

/// FileManager.GetCleanFileNameWithoutExtension: reserved DOS device
/// names become "temp".
pub fn get_clean_file_name_without_extension(file_name: &str) -> String {
    const RESERVED: [&str; 24] = [
        "con", "prn", "aux", "nul", "com0", "com1", "com2", "com3", "com4", "com5",
        "com6", "com7", "com8", "com9", "lpt0", "lpt1", "lpt2", "lpt3", "lpt4",
        "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
    ];
    let lower = file_name.to_lowercase();
    if RESERVED.contains(&lower.as_str()) {
        "temp".to_string()
    } else {
        file_name.to_string()
    }
}

/// SourceFileNamesModule.CreateBodyGroupSmdFileName.
/// `prefix_file_names_with_model_name` is
/// DecompilePrefixFileNamesWithModelNameIsChecked.
#[allow(clippy::too_many_arguments)]
pub fn create_body_group_smd_file_name(
    reg: &mut SmdNameRegistry,
    given_body_group_smd_file_name: &str,
    body_part_index: usize,
    model_index: usize,
    lod_index: usize,
    model_name: &str,
    body_model_name: &str,
    extra_uv_channel_index: i32,
    prefix_file_names_with_model_name: bool,
) -> String {
    if !given_body_group_smd_file_name.is_empty() {
        let mut text = given_body_group_smd_file_name.to_string();
        if lod_index == 0 && extra_uv_channel_index >= 0 {
            text = format!(
                "{}_uv{}{}",
                get_file_name_without_extension(given_body_group_smd_file_name),
                extra_uv_channel_index,
                get_extension(given_body_group_smd_file_name)
            );
        }
        return text;
    }
    let trimmed = body_model_name.trim_matches('\0');
    let mut text2 = get_file_name(trimmed);
    if file_path_has_invalid_chars(&text2) {
        text2 = format!("body{}_model{}", body_part_index, model_index);
    }
    let text3 = get_file_name_without_extension(&text2);
    let mut text = String::new();
    if prefix_file_names_with_model_name
        && !text2
            .to_lowercase()
            .starts_with(&model_name.to_lowercase())
    {
        text.push_str(model_name);
        text.push('_');
    }
    text.push_str(&text3);
    if lod_index == 0 {
        if extra_uv_channel_index >= 0 {
            text.push_str(&format!("_uv{}", extra_uv_channel_index));
        }
    } else {
        text.push_str(&format!("_lod{}", lod_index));
    }
    let clean = get_clean_file_name_without_extension(&text);
    let unique = reg.unique(&clean);
    format!("{}.smd", unique)
}

/// SourceFileNamesModule.GetAnimationSmdRelativePath.
pub fn get_animation_smd_relative_path(model_name: &str, in_subfolder: bool) -> String {
    if in_subfolder {
        format!("{}_anims", model_name)
    } else {
        String::new()
    }
}

/// SourceFileNamesModule.CreateAnimationSmdRelativePathFileName.
pub fn create_animation_smd_relative_path_file_name(
    reg: &mut SmdNameRegistry,
    given_animation_smd_relative_path_file_name: &str,
    model_name: &str,
    animation_name: &str,
    blend_index: i32,
    in_subfolder: bool,
) -> String {
    if !given_animation_smd_relative_path_file_name.is_empty() {
        return given_animation_smd_relative_path_file_name.to_string();
    }
    let mut anim: String = animation_name
        .trim_matches('\0')
        .chars()
        .filter(|c| !is_invalid_file_name_char(*c))
        .collect();
    if file_path_has_invalid_chars(&anim) {
        anim = "anim".to_string();
    }
    let mut path = if blend_index >= 0 {
        format!("{}_blend{:02}", anim, blend_index + 1)
    } else if blend_index == -1 {
        anim.clone()
    } else if anim.is_empty() {
        String::new()
    } else if anim.starts_with('@') {
        anim[1..].to_string()
    } else {
        anim.clone()
    };
    if !in_subfolder {
        path = format!("{}_anim_{}", model_name, anim);
    }
    let dir = get_animation_smd_relative_path(model_name, in_subfolder);
    let mut text = if dir.is_empty() || path.is_empty() {
        if dir.is_empty() { path } else { dir }
    } else {
        format!("{}/{}", dir, path)
    };
    text = reg.unique(&text);
    if get_extension(&text) != ".smd" {
        text.push_str(".smd");
    }
    text
}

/// SourceFileNamesModule.CreateCorrectiveAnimationName.
pub fn create_corrective_animation_name(given_animation_smd_relative_path_file_name: &str) -> String {
    format!("{}_corrective_animation", given_animation_smd_relative_path_file_name)
}

/// SourceFileNamesModule.CreateCorrectiveAnimationSmdRelativePathFileName.
pub fn create_corrective_animation_smd_relative_path_file_name(
    given_animation_smd_relative_path_file_name: &str,
    model_name: &str,
    in_subfolder: bool,
) -> String {
    let path = format!(
        "{}.smd",
        create_corrective_animation_name(given_animation_smd_relative_path_file_name)
    );
    let dir = get_animation_smd_relative_path(model_name, in_subfolder);
    if dir.is_empty() {
        path
    } else {
        format!("{}/{}", dir, path)
    }
}

pub fn get_vrd_file_name(model_name: &str) -> String {
    format!("{}.vrd", model_name)
}

pub fn get_vta_file_name(model_name: &str, body_part_index: usize) -> String {
    format!("{}_{:02}.vta", model_name, body_part_index + 1)
}

pub fn create_physics_smd_file_name(
    reg: &mut SmdNameRegistry,
    given_physics_smd_file_name: &str,
    model_name: &str,
) -> String {
    if !given_physics_smd_file_name.is_empty() {
        return given_physics_smd_file_name.to_string();
    }
    let text = format!("{}_physics", model_name);
    let unique = reg.unique(&text);
    format!("{}.smd", unique)
}

pub fn get_declare_sequence_qci_file_name(model_name: &str) -> String {
    format!("{}_DeclareSequence.qci", model_name)
}

/// SourceFileNamesModule.MovePathsFromTextureFileNamesToTexturePaths.
pub fn move_paths_from_texture_file_names_to_texture_paths(
    texture_paths: &mut Vec<String>,
    texture_path_file_names: &mut Vec<String>,
) {
    let mut list: Vec<String> = texture_paths.iter().map(|p| p.to_lowercase()).collect();
    for i in 0..texture_path_file_names.len() {
        let cleaned = get_clean_path_file_name(&texture_path_file_names[i], false);
        let path = get_path(&cleaned);
        let file_name = get_file_name(&cleaned);
        let lower = cleaned.to_lowercase();
        let path2 = get_path(&lower);
        if !path2.is_empty() {
            if !list.contains(&path2)
                && !list.contains(&format!("{}/", path2))
                && !list.contains(&format!("{}\\", path2))
            {
                texture_paths.insert(0, path);
                list.insert(0, path2);
            }
            texture_path_file_names[i] = file_name;
        }
    }
}
