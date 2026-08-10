package utils

import "core:math"
import "core:slice"
import "core:strings"

// fuzzy_search performs a fuzzy search over array using provided helpers.
// - query: the search string.
// - array: slice of items to search.
// - clean_string: normalizes strings (e.g., lowercasing, removing diacritics).
// - get_item_name: returns the searchable name for each item.
// Returns a slice of matching items ordered by descending match quality.
// The returned slice must be deleted with delete() by the caller.
fuzzy_search :: proc(
	query: string,
	array: []$T,
	clean_string: proc(string) -> string,
	get_item_name: proc(T) -> string,
	allocator := context.allocator,
) -> []T {
	clean_query := clean_string(query)

	if clean_query == "" {
		return slice.clone(array, allocator)
	}

	Scored_Item :: struct {
		item:  T,
		score: f64,
	}

	results := make([dynamic]Scored_Item, 0, len(array), allocator)
	defer delete(results)

	lowest_score := -1.0
	highest_score := math.inf_f64(1)

	for item in array {
		item_name := clean_string(get_item_name(item))

		score: f64

		if strings.contains(item_name, clean_query) {
			// Give the highest score to the exact match.
			score = highest_score
		} else {
			// Fuzzy match.
			match_index := 0
			score = 0.0

			for r in clean_query {
				// Look for rune in item_name starting at match_index.
				idx := strings.index_rune(item_name[match_index:], r)
				if idx == -1 {
					// If any character is not found, set the lowest score.
					score = lowest_score
					break
				}
				// Actual index relative to full string.
				actual_idx := match_index + idx
				score += 1.0 - f64(actual_idx) / f64(len(item_name))
				match_index = actual_idx + 1
			}
		}

		if score != lowest_score {
			append(&results, Scored_Item{item = item, score = score})
		}
	}

	// Sort by descending score. Items with highest score remain at top.
	slice.sort_by_cmp(results[:], proc(a, b: Scored_Item) -> slice.Ordering {
		if a.score > b.score {
			return slice.Ordering.Less
		}
		if a.score < b.score {
			return slice.Ordering.Greater
		}
		return slice.Ordering.Equal
	})

	out := make([]T, len(results), allocator)
	for r, i in results {
		out[i] = r.item
	}

	return out
}
