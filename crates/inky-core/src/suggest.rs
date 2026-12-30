//! The nearest known name for one that is misspelled: "Did you mean ...?"

/// The candidate closest to `name`, when it is at most `limit` edits away.
/// The first of several that are equally close.
pub(crate) fn nearest<'a>(name: &str, candidates: &[&'a str], limit: usize) -> Option<&'a str> {
    candidates
        .iter()
        .map(|candidate| (edit_distance(name, candidate), *candidate))
        .filter(|(distance, _)| *distance <= limit)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

/// Levenshtein distance between two short names.
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let current = row[j + 1];
            row[j + 1] = (previous + usize::from(ca != cb))
                .min(row[j] + 1)
                .min(current + 1);
            previous = current;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_distance_counts_changed_added_and_removed_letters() {
        assert_eq!(edit_distance("button", "button"), 0);
        assert_eq!(edit_distance("buton", "button"), 1);
        assert_eq!(edit_distance("buttons", "button"), 1);
        assert_eq!(edit_distance("cutton", "button"), 1);
        assert_eq!(edit_distance("", "row"), 3);
    }

    #[test]
    fn the_nearest_name_is_within_the_limit() {
        let names = ["callout", "column", "container"];
        assert_eq!(nearest("calout", &names, 2), Some("callout"));
        assert_eq!(nearest("colum", &names, 1), Some("column"));
        assert_eq!(nearest("table", &names, 2), None);
    }

    #[test]
    fn the_first_of_two_equally_near_names_wins() {
        assert_eq!(nearest("rob", &["row", "rod"], 1), Some("row"));
    }
}
