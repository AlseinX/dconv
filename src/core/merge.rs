// Merge, rendering, and flattening logic

use crate::core::Entry;
use crate::core::Table;

/// Merge two tables with deduplication by value and weight
///
/// For each code in `new_table`:
/// - For each value in new entries:
///   - If value exists in existing: keep the one with higher weight (or first if equal)
///   - If value doesn't exist: append to existing entries
pub fn merge_tables(existing: &mut Table, new_table: &Table) {
    for (code, new_entries) in new_table.iter() {
        let existing_entries = existing.entry(code.clone()).or_insert_with(Vec::new);

        for new_entry in new_entries {
            // Look for matching value in existing entries
            let mut found = false;
            for existing_entry in existing_entries.iter_mut() {
                if existing_entry.value == new_entry.value {
                    // Duplicate value found - deduplicate by weight
                    match (existing_entry.weight, new_entry.weight) {
                        (Some(existing_w), Some(new_w)) if new_w > existing_w => {
                            // New entry has higher weight, replace it
                            *existing_entry = new_entry.clone();
                        }
                        (None, Some(_)) | (Some(0), Some(_)) => {
                            // Existing is unweighted or zero, new is weighted, replace
                            *existing_entry = new_entry.clone();
                        }
                        _ => {
                            // Keep existing (higher weight, or equal weights keep first)
                        }
                    }
                    found = true;
                    break;
                }
            }

            if !found {
                // Value doesn't exist in existing, append it
                existing_entries.push(new_entry.clone());
            }
        }
    }
}

/// Render entries by sorting by weight
///
/// Sorts entries so that:
/// - Weighted entries appear first (highest weight first)
/// - Unweighted entries appear last
/// - Entries with equal weight preserve their original order
pub fn render_entries(entries: &mut Vec<Entry>) {
    // Stable sort by weight (descending, treating None as lowest)
    entries.sort_by(|a, b| {
        match (a.weight, b.weight) {
            (Some(wa), Some(wb)) => wb.cmp(&wa), // Higher weight first
            (Some(_), None) => std::cmp::Ordering::Less,    // Weighted before unweighted
            (None, Some(_)) => std::cmp::Ordering::Greater, // Unweighted after weighted
            (None, None) => std::cmp::Ordering::Equal,     // Preserve order
        }
    });
}

/// Flatten entries for formats that don't support multiple values
///
/// For each entry, creates a separate code-value pair
/// Entries are already sorted by weight at this point
pub fn flatten_entries(entries: &[Entry]) -> Vec<(String, Option<u64>)> {
    entries
        .iter()
        .map(|entry| (entry.value.clone(), entry.weight))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_tables_new_code() {
        let mut existing = Table::new();
        existing.insert("a".to_string(), vec![Entry {
            value: "啊".to_string(),
            weight: Some(100),
        }]);

        let mut new = Table::new();
        new.insert("b".to_string(), vec![Entry {
            value: "吧".to_string(),
            weight: Some(50),
        }]);

        merge_tables(&mut existing, &new);

        assert_eq!(existing.len(), 2); // Both codes exist
        assert!(existing.contains_key("a"));
        assert!(existing.contains_key("b"));
    }

    #[test]
    fn test_merge_tables_duplicate_value_higher_weight() {
        let mut existing = Table::new();
        existing.insert("zhong".to_string(), vec![
            Entry { value: "中".to_string(), weight: Some(100) },
            Entry { value: "忠".to_string(), weight: Some(50) },
        ]);

        let mut new = Table::new();
        new.insert("zhong".to_string(), vec![Entry {
            value: "中".to_string(),
            weight: Some(200), // Higher weight
        }]);

        merge_tables(&mut existing, &new);

        let entries = existing.get("zhong").unwrap();
        assert_eq!(entries.len(), 2); // Still 2 entries
        assert_eq!(entries[0].weight, Some(200)); // First entry updated to higher weight
        assert_eq!(entries[1].weight, Some(50));
    }

    #[test]
    fn test_render_entries_sorting() {
        let mut entries = vec![
            Entry { value: "终".to_string(), weight: None },
            Entry { value: "中".to_string(), weight: Some(100) },
            Entry { value: "忠".to_string(), weight: Some(50) },
        ];

        render_entries(&mut entries);

        // Should be sorted: 100, 50, None
        assert_eq!(entries[0].weight, Some(100));
        assert_eq!(entries[1].weight, Some(50));
        assert_eq!(entries[2].weight, None);
    }

    #[test]
    fn test_flatten_entries() {
        let entries = vec![
            Entry { value: "中".to_string(), weight: Some(100) },
            Entry { value: "忠".to_string(), weight: Some(50) },
        ];

        let flattened = flatten_entries(&entries);

        assert_eq!(flattened.len(), 2);
        assert_eq!(flattened[0], ("中".to_string(), Some(100)));
        assert_eq!(flattened[1], ("忠".to_string(), Some(50)));
    }
}
