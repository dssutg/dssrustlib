// Fuzzy string search.
//
// Port of `utils/fuzzy.odin`. The two `proc` callbacks map onto
// `Fn(&str) -> String` / `Fn(&T) -> String`; the returned slice is owned. As in
// the Odin source, items are ordered ascending by score by the inner
// `slice.sort_by` comparison (a.score < b.score), which the Odin comment
// describes as descending match quality.

// fuzzy_search performs a fuzzy search over array using provided helpers.
// - query: the search string.
// - array: slice of items to search.
// - clean_string: normalizes strings (e.g., lowercasing, removing diacritics).
// - get_item_name: returns the searchable name for each item.
// Returns a slice of matching items ordered by descending match quality.
// The returned slice must be deleted with delete() by the caller.
pub fn fuzzy_search<T: Clone>(
    query: &str,
    array: &[T],
    clean_string: impl Fn(&str) -> String,
    get_item_name: impl Fn(&T) -> String,
) -> Vec<T> {
    let clean_query = clean_string(query);

    if clean_query == "" {
        return array.to_vec();
    }

    // Scored_Item :: struct
    struct Scored_Item<T> {
        item: T,
        score: f64,
    }

    let lowest_score: f64 = -1.0;
    let highest_score: f64 = f64::INFINITY; // math.inf_f64(1)

    let mut results: Vec<Scored_Item<T>> = Vec::with_capacity(array.len());

    for item in array {
        let item_name = clean_string(&get_item_name(item));

        let mut score: f64;

        if item_name.contains(&clean_query) {
            // Give the highest score to the exact match.
            score = highest_score;
        } else {
            // Fuzzy match.
            let mut match_index: usize = 0;
            score = 0.0;

            for r in clean_query.chars() {
                // Look for rune in item_name starting at match_index.
                let idx = item_name[match_index..].find(r);
                match idx {
                    None => {
                        // If any character is not found, set the lowest score.
                        score = lowest_score;
                        break;
                    }
                    Some(idx) => {
                        // Actual index relative to full string.
                        let actual_idx = match_index + idx;
                        score += 1.0 - actual_idx as f64 / item_name.len() as f64;
                        match_index = actual_idx + 1;
                    }
                }
            }
        }

        if score != lowest_score {
            results.push(Scored_Item {
                item: item.clone(),
                score,
            });
        }
    }

    // Sort by descending score. Items with highest score remain at top.
    results.sort_unstable_by(|a, b| {
        a.score
            .partial_cmp(&b.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut out: Vec<T> = Vec::with_capacity(results.len());
    for r in results {
        out.push(r.item);
    }

    out
}
