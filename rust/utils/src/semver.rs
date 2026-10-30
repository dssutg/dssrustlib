// Manipulate semantic versions.
//
// Port of `utils/semver.odin`. The `strings.fields_proc` split-into-fields
// step (splitting around each run of characters for which the predicate
// returns true) is mirrored by `split_fields_by_pred` below; `[]int` maps to
// `Vec<i64>` (Odin `int` is 64-bit on the supported platforms). The
// `strconv.parse_int` call resolves to the `parse_i64_of_base` ported in
// `conv`.

use crate::conv::parse_i64_of_base;

// compare_sem_ver compares two semantic version slices component by component.
// Returns -1 if a < b (older), 1 if a > b (newer), 0 if equal. Missing
// components are treated as zero.
pub fn compare_sem_ver(a: &[i64], b: &[i64]) -> i64 {
    let (la, lb) = (a.len(), b.len());
    let n = lb.max(la);

    for i in 0..n {
        let (mut va, mut vb) = (0i64, 0i64);

        if i < la {
            va = a[i];
        }
        if i < lb {
            vb = b[i];
        }

        if va != vb {
            return if va < vb { -1 } else { 1 };
        }
    }

    0
}

// parse_sem_ver_string_for_sorting parses a version string like "14", "14.3",
// or "12beta1" into a slice of ints for numeric components. Non-numeric suffixes
// are ignored. Non-parsable components are treated as -1 so they sort lower.
// The returned slice must be deleted with delete() by the caller.
pub fn parse_sem_ver_string_for_sorting(v: &str) -> Vec<i64> {
    if v == "" {
        let mut out = Vec::with_capacity(1);
        out.push(0);
        return out;
    }

    // Split by '.' or '_'.
    let parts = split_fields_by_pred(v, |r| r == '.' || r == '_');

    let mut out: Vec<i64> = Vec::with_capacity(parts.len());
    'parts: for p in parts {
        // Trim to leading digits only.
        let mut trimmed = p;
        for (i, r) in p.char_indices() {
            if r < '0' || r > '9' {
                trimmed = &p[..i];
                break;
            }
        }
        if trimmed == "" {
            // Invalid prefix: append -1 to signal parse error and stop.
            out.push(-1);
            break 'parts;
        }
        let (n, ok) = parse_i64_of_base(trimmed, 10);
        if ok {
            out.push(n);
        } else {
            out.push(-1);
            break 'parts;
        }
    }

    if out.is_empty() {
        out.push(0);
    }
    out
}

// core:strings.fields_proc splits `s` around each run of characters for which
// the predicate returns true; the runs between them are the fields.
fn split_fields_by_pred(s: &str, splitting: impl Fn(char) -> bool) -> Vec<&str> {
    let mut out = Vec::new();
    let mut last = 0;
    for (i, r) in s.char_indices() {
        if splitting(r) {
            if last < i {
                out.push(&s[last..i]);
            }
            last = i + r.len_utf8();
        }
    }
    if last < s.len() {
        out.push(&s[last..]);
    }
    out
}
