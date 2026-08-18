package utils

import "core:fmt"
import "core:testing"

@(test)
test_fuzzy_search :: proc(t: ^testing.T) {
	Item :: struct {
		name: string,
		id:   int,
	}

	identity :: proc(s: string) -> string {
		return s
	}

	get_name :: proc(it: Item) -> string {
		return it.name
	}

	items := []Item{
		{"Apple", 1},
		{"Banana", 2},
		{"Avocado", 3},
		{"Cherry", 4},
	}

	// Empty query returns a clone of the whole array.
	all := fuzzy_search("", items, identity, get_name)
	defer delete(all)
	testing.expect(t, len(all) == len(items), fmt.tprintf("empty query: got %d items, want %d", len(all), len(items)))

	// Exact substring match wins (identity clean is case-sensitive).
	res := fuzzy_search("Apple", items, identity, get_name)
	defer delete(res)
	testing.expect(t, len(res) == 1 && res[0].name == "Apple", fmt.tprintf("got %v", res))

	// Fuzzy subsequence match.
	res2 := fuzzy_search("vco", items, identity, get_name)
	defer delete(res2)
	testing.expect(t, len(res2) == 1 && res2[0].name == "Avocado", fmt.tprintf("got %v", res2))

	// No matches.
	res3 := fuzzy_search("zzz", items, identity, get_name)
	defer delete(res3)
	testing.expect(t, len(res3) == 0, fmt.tprintf("got %v", res3))
}
