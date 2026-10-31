// Rust port of slice_test.rs: 7 tests with the same names, inputs,
// and expected values as the originals. The original `int` -> i64. The original
// `defer delete(...)` allocator-tracking assertions are not portable to Rust
// (ownership frees deterministically) and are dropped. The per-case `defer
// delete(orig)` becomes a per-iteration fresh `Vec` (dropped at scope end).

use crate::slice::{
    find_one_missing_int, join_slice_to_string, map_to_string_slice, move_in_slice,
    move_in_slice_circular, move_in_slice_to, remove_duplicates_from_slice, slice_get_elem_or_zero,
    squeeze_slice, trim_slice_to_max,
};

#[test]
fn test_get_slice_with_unique_elements() {
    let got = remove_duplicates_from_slice(&[3i64, 1, 3, 2, 1]);
    let want = [3i64, 1, 2];
    assert_eq!(got, want, "got {:?}, want {:?}", got, want);
}

#[test]
fn test_trim_slice_to_max() {
    let a = [1i64, 2, 3, 4, 5];
    let got = trim_slice_to_max(&a, 3);
    assert!(
        got.len() == 3 && got[0] == 1 && got[2] == 3,
        "got {:?}",
        got
    );

    let got2 = trim_slice_to_max(&a, 10);
    assert_eq!(got2.len(), 5, "got {:?}", got2);
}

#[test]
fn test_squeeze_slice() {
    struct Case {
        input: &'static [&'static str],
        want_len: usize,
        want_backing: &'static [&'static str],
    }
    let cases = [
        Case {
            input: &["", "", ""],
            want_len: 0,
            want_backing: &["", "", ""],
        },
        Case {
            input: &[],
            want_len: 0,
            want_backing: &[],
        },
        Case {
            input: &["", "", "a"],
            want_len: 1,
            want_backing: &["a", "", ""],
        },
        Case {
            input: &["", "a", "b"],
            want_len: 2,
            want_backing: &["a", "b", ""],
        },
        Case {
            input: &["a", "b", "c"],
            want_len: 3,
            want_backing: &["a", "b", "c"],
        },
        Case {
            input: &["a", "b", "b"],
            want_len: 3,
            want_backing: &["a", "b", "b"],
        },
        Case {
            input: &["a", "", "a"],
            want_len: 2,
            want_backing: &["a", "a", ""],
        },
        Case {
            input: &["a", "", "", "b", "c"],
            want_len: 3,
            want_backing: &["a", "b", "c", "", ""],
        },
    ];

    for tc in cases {
        let mut orig: Vec<String> = tc.input.iter().map(|s| s.to_string()).collect();
        let want_backing: Vec<String> = tc.want_backing.iter().map(|s| s.to_string()).collect();
        let del = String::new();
        let got = squeeze_slice(&mut orig, &del);
        assert!(
            got.len() == tc.want_len,
            "len(got) = {}, want {}",
            got.len(),
            tc.want_len
        );
        assert!(
            got == &want_backing[..tc.want_len],
            "orig = {:?}, want {:?}",
            got,
            &want_backing[..tc.want_len]
        );
    }
}

#[test]
fn test_slice_get_elem_or_zero() {
    let a = [10i64, 20, 30];
    assert_eq!(slice_get_elem_or_zero(&a, 1), 20, "in-range index");
    assert_eq!(slice_get_elem_or_zero(&a, -1), 0, "negative index -> zero");
    assert_eq!(
        slice_get_elem_or_zero(&a, 5),
        0,
        "out-of-range index -> zero"
    );
}

#[test]
fn test_map_slice_family() {
    let strs2 = map_to_string_slice(&[1i64, 2, 3]);
    assert!(
        strs2.len() == 3 && strs2[0] == "1" && strs2[2] == "3",
        "got {:?}",
        strs2
    );

    let joined = join_slice_to_string(&[1i64, 2, 3], ", ");
    assert_eq!(joined, "1, 2, 3", "got {:?}", joined);

    let joined_empty = join_slice_to_string(&[0i64; 0], ",");
    assert_eq!(joined_empty, "", "empty join");
}

#[test]
fn test_find_one_missing_int() {
    // Missing at second position.
    {
        let missing = find_one_missing_int(&[1, 3, 4, 5]);
        assert!(missing == Some(2), "got {:?}, want (2, true)", missing);
    }
    // Missing at second-to-last position.
    {
        let missing = find_one_missing_int(&[1, 2, 3, 5]);
        assert!(missing == Some(4), "got {:?}, want (4, true)", missing);
    }
    // Missing in middle.
    {
        let missing = find_one_missing_int(&[1, 2, 4, 5]);
        assert!(missing == Some(3), "got {:?}, want (3, true)", missing);
    }
    // Missing at start boundary.
    {
        let missing = find_one_missing_int(&[1, 3]);
        assert!(missing == Some(2), "got {:?}, want (2, true)", missing);
    }
    // Missing at end boundary.
    {
        let missing = find_one_missing_int(&[1, 2, 4]);
        assert!(missing == Some(3), "got {:?}, want (3, true)", missing);
    }
    // Single element - too short.
    {
        let missing = find_one_missing_int(&[1]);
        assert!(missing.is_none(), "single element should return ok=false");
    }
    // No missing element - complete sequence.
    {
        let missing = find_one_missing_int(&[1, 2, 3]);
        assert!(missing.is_none(), "no missing element must return ok=false");
    }
    // Complete consecutive sequence, no gap.
    {
        let missing = find_one_missing_int(&[2, 3, 4, 5]);
        assert!(missing.is_none(), "complete sequence must return ok=false");
    }
    // Large slice, missing in first half.
    {
        let n: i64 = 1000;
        let mut s = vec![0i64; (n - 1) as usize];
        let mut j: usize = 0;
        for i in 0..n {
            if i == 500 {
                continue;
            }
            s[j] = i;
            j += 1;
        }
        let missing = find_one_missing_int(&s);
        assert!(missing == Some(500), "got {:?}, want (500, true)", missing);
    }
    // Large slice, missing in second half.
    {
        let n: i64 = 1000;
        let mut s = vec![0i64; (n - 1) as usize];
        let mut j: usize = 0;
        for i in 0..n {
            if i == 700 {
                continue;
            }
            s[j] = i;
            j += 1;
        }
        let missing = find_one_missing_int(&s);
        assert!(missing == Some(700), "got {:?}, want (700, true)", missing);
    }
    // Negative start.
    {
        let missing = find_one_missing_int(&[-5, -4, -3, -1]);
        assert!(missing == Some(-2), "got {:?}, want (-2, true)", missing);
    }
}

#[test]
fn test_move_in_slice() {
    let mut a = [0i64, 1, 2, 3, 4];
    move_in_slice_to(&mut a, 4, 0);
    assert_eq!(a, [1, 2, 3, 4, 0], "move_in_slice_to: got {:?}", a);

    let mut b = [0i64, 1, 2, 3, 4];
    move_in_slice(&mut b, 0, 2);
    assert_eq!(b, [1, 2, 0, 3, 4], "move_in_slice: got {:?}", b);

    let mut c = [0i64, 1, 2, 3, 4];
    move_in_slice_circular(&mut c, 0, -1);
    assert_eq!(c, [1, 2, 3, 4, 0], "move_in_slice_circular: got {:?}", c);
}
