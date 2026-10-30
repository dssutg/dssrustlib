// Rust port of utils/natural_cmp_test.odin: 2 tests with the same names,
// inputs, and expected values as the Odin originals.

use crate::natural_cmp::natural_cmp;

#[test]
fn test_natural_cmp_sort() {
    let want = [
        "a1", "a2", "a9", "a10", "a11", "a23", "a143", "b1", "b2", "b9", "b10", "b11", "b23",
        "b143",
    ];

    let mut v = vec![
        "a143", "b10", "a2", "b2", "a10", "a1", "b23", "a23", "b1", "a9", "a11", "b9", "b11",
        "b143",
    ];
    // Odin: slice.sort_by(v, proc(a, b: string) -> bool { natural_cmp(a, b) < 0 }).
    v.sort_by(|a, b| natural_cmp(a, b).cmp(&0));

    assert!(v.len() == want.len(), "unexpected result length");
    for i in 0..v.len() {
        assert!(v[i] == want[i], "v[{}] = {:?}, want {:?}", i, v[i], want[i]);
    }
}

#[test]
fn test_natural_cmp_direct() {
    let cases: [(&str, &str, i64); 11] = [
        ("file2", "file10", -1),
        ("file10", "file2", 1),
        ("file2", "file2", 0),
        ("000", "00", 1),
        ("00", "000", -1),
        ("1", "a", -1),
        ("a", "1", 1),
        ("abc", "abd", -1),
        ("", "a", -1),
        ("a", "", 1),
        ("", "", 0),
    ];

    for (a, b, want) in cases {
        let got = natural_cmp(a, b);
        assert!(
            got == want,
            "natural_cmp({:?}, {:?}) = {}, want {}",
            a,
            b,
            got,
            want
        );
    }
}
