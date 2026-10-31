// Merging numeric ranges.
//
// Port adaptation: the original's generic numeric range type (ordering
// constraint on the element type) maps onto a generic over `PartialOrd`
// (integral and floating point element types both satisfy it).

use crate::math::Integer;

// Num_Range represents a numeric interval [Start, End].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Num_Range<T: PartialOrd> {
    pub start: T, // always 1st field
    pub end: T,   // always 2nd field
}

// merge_num_ranges merges the provided ranges in-place (no allocations) and
// returns the merged, sorted slice with the same backing array.
pub fn merge_num_ranges<T: PartialOrd + Copy>(ranges: &mut [Num_Range<T>]) -> &mut [Num_Range<T>] {
    if ranges.is_empty() {
        return &mut ranges[..0];
    }

    // Sort by Start.
    ranges.sort_by(|a, b| {
        a.start
            .partial_cmp(&b.start)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut write: usize = 0; // write index for merged ranges (the Squeeze algorithm)
    for read in 0..ranges.len() {
        let cur = ranges[read];
        if write == 0 {
            ranges[write] = cur; // 1st element is always left as-is
            write += 1;
            continue;
        }
        let last = &mut ranges[write - 1];
        if last.end < cur.start {
            // non-overlapping: move cur into next write pos
            ranges[write] = cur;
            write += 1;
        } else if cur.end > last.end {
            // overlapping/adjacent: extend the end if needed
            last.end = cur.end;
        }
    }

    &mut ranges[..write] // merged prefix
}

// merge_nums_to_ranges merges the array of numbers to ranges.
// The returned slice is allocated with allocator, so the caller must delete it.
pub fn merge_nums_to_ranges<T: Integer>(v: &[T]) -> Vec<Num_Range<T>> {
    let n = v.len();
    if n == 0 {
        return Vec::new();
    }

    // Determine how many merges there are going to be
    // to preallocate the result array of ranges.
    let mut merged_cap: usize = 0;
    for i in 1..n {
        if v[i] != v[i - 1] + T::ONE {
            merged_cap += 1;
        }
    }
    merged_cap += 1; // account for the final append

    let mut merged: Vec<Num_Range<T>> = Vec::with_capacity(merged_cap);

    // Fill the merged array.
    let mut start = v[0];
    let mut end = start;
    for &val in &v[1..] {
        if val != end + T::ONE {
            // if differs, end the previous range
            merged.push(Num_Range { start, end });
            start = val;
        }
        end = val;
    }
    // final range
    merged.push(Num_Range { start, end });

    merged
}
