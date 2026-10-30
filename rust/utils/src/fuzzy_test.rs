// Rust port of utils/fuzzy_test.odin: 1 test with the same name, inputs, and
// expected values as the Odin original. The Odin `Item` struct and the two
// `proc` callbacks (`identity`, `get_name`) map onto a local struct +
// closures. Odin `defer delete(...) / delete(all)` allocator-tracking
// assertions are not portable to Rust (ownership frees deterministically) and
// are dropped.

use crate::fuzzy::fuzzy_search;

#[test]
fn test_fuzzy_search() {
    #[derive(Clone, Debug, PartialEq)]
    struct Item {
        name: &'static str,
        id: i64,
    }

    let identity = |s: &str| s.to_string();
    let get_name = |it: &Item| it.name.to_string();

    let items = [
        Item {
            name: "Apple",
            id: 1,
        },
        Item {
            name: "Banana",
            id: 2,
        },
        Item {
            name: "Avocado",
            id: 3,
        },
        Item {
            name: "Cherry",
            id: 4,
        },
    ];

    // Empty query returns a clone of the whole array.
    let all = fuzzy_search("", &items, identity, get_name);
    assert!(
        all.len() == items.len(),
        "empty query: got {} items, want {}",
        all.len(),
        items.len()
    );

    // Exact substring match wins (identity clean is case-sensitive).
    let res = fuzzy_search("Apple", &items, identity, get_name);
    assert!(res.len() == 1 && res[0].name == "Apple", "got {:?}", res);

    // Fuzzy subsequence match.
    let res2 = fuzzy_search("vco", &items, identity, get_name);
    assert!(
        res2.len() == 1 && res2[0].name == "Avocado",
        "got {:?}",
        res2
    );

    // No matches.
    let res3 = fuzzy_search("zzz", &items, identity, get_name);
    assert!(res3.is_empty(), "got {:?}", res3);
}
