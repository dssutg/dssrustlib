// Rust port of semver_test.rs: 2 tests with the same names, inputs,
// and expected values as the originals. The original `int` -> i64.

use crate::semver::{compare_sem_ver, parse_sem_ver_string_for_sorting};

#[test]
fn test_compare_sem_ver() {
    let cases: [(&[i64], &[i64], i64); 6] = [
        (&[1, 2, 3], &[1, 2, 4], -1),
        (&[1, 2, 4], &[1, 2, 3], 1),
        (&[1, 2, 3], &[1, 2, 3], 0),
        (&[2], &[1, 9, 9], 1),
        (&[1], &[2], -1),
        (&[], &[0], 0),
    ];

    for (a, b, want) in cases {
        let got = compare_sem_ver(a, b);
        assert!(
            got == want,
            "compare_sem_ver({:?}, {:?}) = {}, want {}",
            a,
            b,
            got,
            want
        );
    }
}

#[test]
fn test_parse_sem_ver_string_for_sorting() {
    let cases: [(&str, &[i64]); 7] = [
        ("14", &[14]),
        ("14.3", &[14, 3]),
        ("14.3.1", &[14, 3, 1]),
        ("12beta1", &[12]),
        ("1_2", &[1, 2]),
        ("1.x.3", &[1, -1]),
        ("", &[0]),
    ];

    for (v, want) in cases {
        let got = parse_sem_ver_string_for_sorting(v);
        // The original: ok := len(got) == len(tc.want), then element-wise compare.
        let ok = got.len() == want.len() && (0..got.len()).all(|i| got[i] == want[i]);
        assert!(
            ok,
            "parse_sem_ver_string_for_sorting({:?}) = {:?}, want {:?}",
            v, got, want
        );
    }
}
