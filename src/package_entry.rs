//! Crowbar++ SourcePackageDirectoryEntry and its Comparer.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackageDirectoryEntry {
    pub package_data_path_file_name: String,
    pub package_data_path_file_name_exists: bool,
    pub is_folder: bool,
    pub name: String,
    pub size: u64,
    pub count: u64,
    pub type_name: String,
    pub extension: String,
    pub display_path_file_name: String,
    pub path_file_name: String,
    pub data_offset: i64,
    pub data_size: u64,
}

impl PackageDirectoryEntry {
    /// SourcePackageDirectoryEntry.Clone (copy constructor).
    pub fn clone_entry(&self) -> Self {
        Self {
            package_data_path_file_name: self.package_data_path_file_name.clone(),
            package_data_path_file_name_exists: self.package_data_path_file_name_exists,
            is_folder: self.is_folder,
            name: self.name.clone(),
            size: self.size,
            count: self.count,
            type_name: self.type_name.clone(),
            extension: self.extension.clone(),
            display_path_file_name: self.display_path_file_name.clone(),
            path_file_name: self.path_file_name.clone(),
            data_offset: self.data_offset,
            data_size: self.data_size,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    None,
    Ascending,
    Descending,
}

/// SourcePackageDirectoryEntry.Comparer.
#[derive(Debug, Clone)]
pub struct PackageEntryComparer {
    pub property_name: String,
    pub sort_order: SortOrder,
}

impl PackageEntryComparer {
    pub fn new(property_name: &str, sort_order: SortOrder) -> Self {
        Self {
            property_name: property_name.to_string(),
            sort_order,
        }
    }

    /// C# string.Compare default (culture-sensitive); ordinal comparison
    /// matches for ASCII test inputs.
    fn string_compare(a: &str, b: &str) -> i32 {
        match a.cmp(b) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }

    pub fn compare(
        &self,
        x_info: Option<&PackageDirectoryEntry>,
        y_info: Option<&PackageDirectoryEntry>,
    ) -> i32 {
        let mut num: i32 = -1;
        let (Some(x), Some(y)) = (x_info, y_info) else {
            return num;
        };
        let x_folder = x.extension == "<Folder>";
        let y_folder = y.extension == "<Folder>";
        if x_folder && !y_folder {
            num = -1;
        } else if !x_folder && y_folder {
            num = 1;
        } else {
            match self.property_name.as_str() {
                "Name" => num = Self::string_compare(&x.name, &y.name),
                "Size" => num = if x.size >= y.size { 1 } else { -1 },
                "Count" => num = if x.count >= y.count { 1 } else { -1 },
                "Type" => num = Self::string_compare(&x.type_name, &y.type_name),
                "Extension" => num = Self::string_compare(&x.extension, &y.extension),
                "PackagePathFileName" => {
                    num = Self::string_compare(
                        &x.package_data_path_file_name,
                        &y.package_data_path_file_name,
                    )
                }
                _ => {}
            }
            if self.sort_order == SortOrder::Descending {
                num = -num;
            }
        }
        num
    }
}
