//! List logic from Crowbar++ BindingListEx / PropertyComparer /
//! DuplicateKeyComparer / FolderAndFileListViewItemComparer.

use std::cmp::Ordering;

use crate::package_entry::SortOrder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListSortDirection {
    Ascending,
    Descending,
}

/// BindingListEx.Equals: null list is never equal; same length and
/// element-wise equality otherwise.
pub fn list_equals<T: PartialEq>(a: Option<&[T]>, b: Option<&[T]>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return false;
    };
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x == y)
}

/// DuplicateKeyComparer.Compare: equal keys compare as 1 (never 0) so
/// sorted structures keep duplicates.
pub fn duplicate_key_compare<T: Ord>(x: &T, y: &T) -> i32 {
    match x.cmp(y) {
        Ordering::Less => -1,
        Ordering::Greater => 1,
        Ordering::Equal => 1,
    }
}

/// PropertyComparer.CompareAscending with nullable property values.
pub fn compare_option_ascending<T: Ord>(x: Option<&T>, y: Option<&T>) -> i32 {
    match (x, y) {
        (None, None) => 0,
        (None, Some(_)) => -1,
        (Some(_), None) => 1,
        (Some(a), Some(b)) => match a.cmp(b) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        },
    }
}

/// PropertyComparer.Compare.
pub fn compare_option_property<T: Ord>(
    x: Option<&T>,
    y: Option<&T>,
    direction: ListSortDirection,
) -> i32 {
    let num = compare_option_ascending(x, y);
    if direction == ListSortDirection::Ascending {
        num
    } else {
        -num
    }
}

/// BindingListEx.FindInsertionIndex: upper-bound insertion index for
/// an ascending sorted list.
pub fn find_insertion_index<T, K: Ord, F: Fn(&T) -> K>(
    list: &[T],
    item: &T,
    key: F,
) -> usize {
    let item_key = key(item);
    list.partition_point(|x| key(x) <= item_key)
}

/// BindingListEx.InsertItemSorted.
pub fn insert_item_sorted<T, K: Ord, F: Fn(&T) -> K>(
    list: &mut Vec<T>,
    item: T,
    key: F,
) {
    let idx = find_insertion_index(list, &item, &key);
    list.insert(idx, item);
}

/// BindingListEx.ApplySortCore / Sort.
pub fn sort_by_key<T, K: Ord, F: Fn(&T) -> K>(
    list: &mut [T],
    key: F,
    direction: ListSortDirection,
) {
    list.sort_by(|a, b| {
        let o = key(a).cmp(&key(b));
        if direction == ListSortDirection::Ascending {
            o
        } else {
            o.reverse()
        }
    });
}

/// NodeSorter.Compare: nodes whose text starts with "<" sort after
/// normal nodes; two "<" nodes compare by text; normal nodes compare by
/// text (all ordinal/ASCII in tests).
pub fn compare_tree_node_text(x: &str, y: &str) -> i32 {
    let x_special = x.starts_with('<');
    let y_special = y.starts_with('<');
    if x_special && y_special {
        return match x.cmp(y) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        };
    }
    if x_special {
        return 1;
    }
    if y_special {
        return -1;
    }
    match x.cmp(y) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// FolderAndFileListViewItemComparer.Compare for ListViewItem
/// subitems represented as strings. Subitem 4 == "<Folder>" marks a
/// folder; column 1 compares sizes numerically (commas allowed) for
/// files; order 2 (SortOrder.Descending) negates non-folder results.
pub fn compare_folder_file_rows(
    x: &[String],
    y: &[String],
    column: usize,
    order: SortOrder,
) -> i32 {
    let x_folder = x.get(4).map(|s| s.as_str()) == Some("<Folder>");
    let y_folder = y.get(4).map(|s| s.as_str()) == Some("<Folder>");
    if x_folder && !y_folder {
        return -1;
    }
    if !x_folder && y_folder {
        return 1;
    }
    let x_text = x.get(column).map(|s| s.as_str()).unwrap_or("");
    let y_text = y.get(column).map(|s| s.as_str()).unwrap_or("");
    let mut num = if column == 1 && !x_folder {
        let parse_size = |s: &str| -> i64 {
            let cleaned: String = s.chars().filter(|c| c.is_ascii_digit() || *c == '-').collect();
            cleaned.parse::<i64>().unwrap_or(0)
        };
        if parse_size(x_text) >= parse_size(y_text) {
            1
        } else {
            -1
        }
    } else {
        match x_text.cmp(y_text) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        }
    };
    if order == SortOrder::Descending {
        num = -num;
    }
    num
}
