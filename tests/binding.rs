use crowbar_rs::binding::{
    compare_folder_file_rows, compare_option_property, compare_tree_node_text,
    duplicate_key_compare, find_insertion_index, insert_item_sorted, list_equals, sort_by_key,
    ListSortDirection,
};
use crowbar_rs::package_entry::SortOrder;

#[test]
fn list_equals_and_duplicate_key_comparer() {
    assert!(list_equals(Some(&[1, 2, 3]), Some(&[1, 2, 3])));
    assert!(!list_equals(Some(&[1, 2]), Some(&[1, 3])));
    assert!(!list_equals(Some(&[1]), Some(&[1, 2])));
    assert!(!list_equals(None, Some(&[1])));
    assert!(!list_equals(Some(&[1]), None));
    assert!(!list_equals::<i32>(None, None));

    assert_eq!(duplicate_key_compare(&1, &2), -1);
    assert_eq!(duplicate_key_compare(&2, &1), 1);
    assert_eq!(duplicate_key_compare(&5, &5), 1);
}

#[test]
fn property_comparer_and_sorted_insertion() {
    // Nullable property values: None == None -> 0, None < Some, Some > None.
    assert_eq!(
        compare_option_property::<i32>(None, None, ListSortDirection::Ascending),
        0
    );
    assert_eq!(
        compare_option_property(Some(&1), None, ListSortDirection::Ascending),
        1
    );
    assert_eq!(
        compare_option_property(None, Some(&1), ListSortDirection::Ascending),
        -1
    );
    assert_eq!(
        compare_option_property(Some(&1), Some(&2), ListSortDirection::Descending),
        1
    );
    assert_eq!(
        compare_option_property::<i32>(None, None, ListSortDirection::Descending),
        0
    );

    // Upper-bound sorted insertion keeps duplicates after existing ones.
    let mut list: Vec<(i32, &str)> = vec![];
    insert_item_sorted(&mut list, (2, "b"), |x| x.0);
    insert_item_sorted(&mut list, (1, "a"), |x| x.0);
    insert_item_sorted(&mut list, (2, "b2"), |x| x.0);
    insert_item_sorted(&mut list, (1, "a2"), |x| x.0);
    assert_eq!(
        list,
        vec![(1, "a"), (1, "a2"), (2, "b"), (2, "b2")]
    );
    assert_eq!(find_insertion_index(&list, &(2, "x"), |x| x.0), 4);
    assert_eq!(find_insertion_index(&list, &(1, "x"), |x| x.0), 2);
    assert_eq!(find_insertion_index::<(i32, &str), i32, _>(&[], &(0, "z"), |x| x.0), 0);

    sort_by_key(&mut list, |x| x.0, ListSortDirection::Descending);
    assert_eq!(list[0].0, 2);
    assert_eq!(list[3].0, 1);
}

#[test]
fn folder_and_file_list_view_comparer() {
    let folder = vec![
        "dir".to_string(),
        "1,000".to_string(),
        "".to_string(),
        "".to_string(),
        "<Folder>".to_string(),
    ];
    let file = vec![
        "a.gma".to_string(),
        "20".to_string(),
        "".to_string(),
        "".to_string(),
        ".gma".to_string(),
    ];
    let file2 = vec![
        "b.gma".to_string(),
        "1,500".to_string(),
        "".to_string(),
        "".to_string(),
        ".gma".to_string(),
    ];
    // Folders first in both directions.
    for order in [SortOrder::Ascending, SortOrder::Descending] {
        assert_eq!(compare_folder_file_rows(&folder, &file, 0, order), -1);
        assert_eq!(compare_folder_file_rows(&file, &folder, 0, order), 1);
    }
    // Name column string comparison + descending negation.
    assert_eq!(compare_folder_file_rows(&file, &file2, 0, SortOrder::Ascending), -1);
    assert_eq!(compare_folder_file_rows(&file, &file2, 0, SortOrder::Descending), 1);
    // Size column for files is numeric with thousands separators.
    assert_eq!(compare_folder_file_rows(&file, &file2, 1, SortOrder::Ascending), -1);
    assert_eq!(compare_folder_file_rows(&file2, &file, 1, SortOrder::Ascending), 1);
    // Equal sizes return 1; descending -1 (same >= quirk as the ++).
    let file_eq = vec![
        "c.gma".to_string(),
        "20".to_string(),
        "".to_string(),
        "".to_string(),
        ".gma".to_string(),
    ];
    assert_eq!(compare_folder_file_rows(&file, &file_eq, 1, SortOrder::Ascending), 1);
    assert_eq!(compare_folder_file_rows(&file, &file_eq, 1, SortOrder::Descending), -1);
    // Folder vs folder ignores numeric size parsing (string compare).
    let folder2 = vec![
        "dir2".to_string(),
        "20".to_string(),
        "".to_string(),
        "".to_string(),
        "<Folder>".to_string(),
    ];
    assert_eq!(compare_folder_file_rows(&folder, &folder2, 1, SortOrder::Ascending), -1);
}

#[test]
fn tree_node_sorter() {
    // Normal nodes compare by text.
    assert_eq!(compare_tree_node_text("alpha", "beta"), -1);
    assert_eq!(compare_tree_node_text("beta", "alpha"), 1);
    assert_eq!(compare_tree_node_text("same", "same"), 0);
    // Nodes starting with "<" sort after normal nodes.
    assert_eq!(compare_tree_node_text("<special>", "alpha"), 1);
    assert_eq!(compare_tree_node_text("alpha", "<special>"), -1);
    // Both "<": compare text normally.
    assert_eq!(compare_tree_node_text("<a>", "<b>"), -1);
    assert_eq!(compare_tree_node_text("<b>", "<a>"), 1);
    assert_eq!(compare_tree_node_text("<a>", "<a>"), 0);
}
