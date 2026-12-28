use crowbar_rs::package_entry::{PackageDirectoryEntry, PackageEntryComparer, SortOrder};

fn entry(name: &str, ext: &str, size: u64, count: u64) -> PackageDirectoryEntry {
    PackageDirectoryEntry {
        package_data_path_file_name: format!("C:/pkg/{}", name),
        package_data_path_file_name_exists: true,
        is_folder: ext == "<Folder>",
        name: name.to_string(),
        size,
        count,
        type_name: format!("type-{}", ext),
        extension: ext.to_string(),
        display_path_file_name: format!("display-{}", name),
        path_file_name: format!("path-{}", name),
        data_offset: 123,
        data_size: size,
    }
}

#[test]
fn entry_clone_copies_all_fields() {
    let mut a = entry("a.gma", ".gma", 10, 1);
    a.is_folder = false;
    let b = a.clone_entry();
    assert_eq!(a, b);
    a.name = "changed".to_string();
    assert_eq!(b.name, "a.gma");
    assert_eq!(b.package_data_path_file_name, "C:/pkg/a.gma");
    assert!(b.package_data_path_file_name_exists);
    assert_eq!(b.data_offset, 123);
    assert_eq!(b.data_size, 10);
    assert_eq!(b.display_path_file_name, "display-a.gma");
    assert_eq!(b.path_file_name, "path-a.gma");
}

#[test]
fn comparer_folders_and_null_handling() {
    let folder = entry("dir", "<Folder>", 0, 3);
    let file = entry("file.txt", ".txt", 5, 1);
    let cmp = PackageEntryComparer::new("Name", SortOrder::Ascending);
    // Null entries always return -1 (even both null).
    assert_eq!(cmp.compare(None, None), -1);
    assert_eq!(cmp.compare(Some(&file), None), -1);
    assert_eq!(cmp.compare(None, Some(&file)), -1);
    // Folders sort before files, regardless of direction.
    for order in [SortOrder::Ascending, SortOrder::Descending] {
        let c = PackageEntryComparer::new("Name", order);
        assert_eq!(c.compare(Some(&folder), Some(&file)), -1);
        assert_eq!(c.compare(Some(&file), Some(&folder)), 1);
    }
    // Two folders use the property comparison.
    let folder2 = entry("abc", "<Folder>", 0, 1);
    let c = PackageEntryComparer::new("Name", SortOrder::Ascending);
    assert_eq!(c.compare(Some(&folder2), Some(&folder)), -1);
    assert_eq!(c.compare(Some(&folder), Some(&folder2)), 1);
}

#[test]
fn comparer_properties_and_descending() {
    let a = entry("alpha", ".gma", 10, 2);
    let b = entry("beta", ".vpk", 20, 30);
    let c = PackageEntryComparer::new("Name", SortOrder::Ascending);
    assert_eq!(c.compare(Some(&a), Some(&b)), -1);
    assert_eq!(c.compare(Some(&b), Some(&a)), 1);
    let c = PackageEntryComparer::new("Name", SortOrder::Descending);
    assert_eq!(c.compare(Some(&a), Some(&b)), 1);

    // Size/Count use ">= -> 1 else -1" (equal returns 1).
    let eq = entry("alpha2", ".gma", 10, 2);
    for prop in ["Size", "Count"] {
        let asc = PackageEntryComparer::new(prop, SortOrder::Ascending);
        assert_eq!(asc.compare(Some(&a), Some(&eq)), 1, "{} equal", prop);
        assert_eq!(asc.compare(Some(&a), Some(&b)), -1, "{} less", prop);
        assert_eq!(asc.compare(Some(&b), Some(&a)), 1, "{} greater", prop);
        let desc = PackageEntryComparer::new(prop, SortOrder::Descending);
        assert_eq!(desc.compare(Some(&a), Some(&eq)), -1, "{} desc equal", prop);
        assert_eq!(desc.compare(Some(&a), Some(&b)), 1, "{} desc", prop);
    }

    // Type, Extension, PackagePathFileName comparisons.
    let c = PackageEntryComparer::new("Type", SortOrder::Ascending);
    assert_eq!(c.compare(Some(&a), Some(&b)), -1);
    let c = PackageEntryComparer::new("Extension", SortOrder::Ascending);
    assert_eq!(c.compare(Some(&a), Some(&b)), -1);
    let c = PackageEntryComparer::new("PackagePathFileName", SortOrder::Ascending);
    assert_eq!(c.compare(Some(&a), Some(&b)), -1);

    // Unknown property leaves num = -1; Descending negates it to 1.
    let c = PackageEntryComparer::new("Unknown", SortOrder::Ascending);
    assert_eq!(c.compare(Some(&a), Some(&b)), -1);
    let c = PackageEntryComparer::new("Unknown", SortOrder::Descending);
    assert_eq!(c.compare(Some(&a), Some(&b)), 1);
    let c = PackageEntryComparer::new("Unknown", SortOrder::None);
    assert_eq!(c.compare(Some(&a), Some(&b)), -1);
}
