// Slice manipulation routines.
//
// Port of `utils/slice.odin`. Port adaptations:
// - Odin slices returning substrings/views map onto `&[T]` borrows; helpers
//   that allocate (`make`/`append` with `context.allocator`) return owned
//   `Vec`/`String`/`HashMap` values.
// - `intrinsics.type_is_comparable(T)` becomes `T: PartialEq (+ Hash where a
//   visited-map is used)`; `intrinsics.type_is_numeric(T)` becomes the
//   `crate::math::Num` trait.
// - `fmt.aprint`/`fmt.sbprint` element conversion maps onto `Display`.
// - The `(value, ok)` multi-returns map onto `Option`.

use crate::math::Num;
use std::collections::HashMap;
use std::collections::HashSet;

// trim_slice_to_max ensures that the given slice has at most n elements.
// If the slice length exceeds n, it returns a new slice that only
// contains the first n elements. Otherwise, it returns the original
// slice.
pub fn trim_slice_to_max<T>(s: &[T], n: i64) -> &[T] {
    &s[..n.min(s.len() as i64) as usize]
}

// squeeze_slice removes the provided del element from a slice.
// The underlying array is modified during the call. The rest of the underlying array
// is not filled with zero value. The complexity of this function is O(n).
pub fn squeeze_slice<'a, T: PartialEq>(v: &'a mut [T], del: &T) -> &'a [T] {
    let mut i: usize = 0;
    for e in 0..v.len() {
        if v[e] != *del {
            v.swap(i, e);
            i += 1;
        }
    }
    &v[..i]
}

// squeeze_slice_proc removes the elements for which del returns false, the
// same way squeeze_slice removes the elements equal to its del argument.
pub fn squeeze_slice_proc<'a, T>(v: &'a mut [T], del: impl Fn(&T) -> bool) -> &'a [T] {
    let mut i: usize = 0;
    for e in 0..v.len() {
        let keep = !del(&v[e]);
        if keep {
            v.swap(i, e);
            i += 1;
        }
    }
    &v[..i]
}

// slice_get_elem_or_zero returns the element at the slice index or
// zero value if the index is outside the slice boundaries.
pub fn slice_get_elem_or_zero<T: Default + Copy>(s: &[T], index: i64) -> T {
    if index < 0 || index >= s.len() as i64 {
        let zero = T::default();
        return zero;
    }
    s[index as usize]
}

// map_to_string_slice returns the new slice whose each element
// is converted to string as defined by to_string.
// The returned slice and each string inside must be deleted with delete().
pub fn map_to_string_slice<V: std::fmt::Display>(s: &[V]) -> Vec<String> {
    let mut result = Vec::with_capacity(s.len());
    for x in s {
        result.push(format!("{}", x));
    }
    result
}

// join_slice_to_string converts all the slice elements to strings as defined by fmt,
// and joins them with the delim.
// The returned string must be deleted with delete() by the caller.
pub fn join_slice_to_string<V: std::fmt::Display>(s: &[V], delim: &str) -> String {
    // Fast path for empty slice.
    if s.is_empty() {
        return String::from("");
    }

    let avg: usize = 16; // heuristic bytes per element
    let mut sb = String::with_capacity(avg * s.len() + delim.len() * (s.len() - 1));

    for (i, x) in s.iter().enumerate() {
        if i > 0 {
            sb.push_str(delim);
        }
        sb.push_str(&format!("{}", x));
    }

    sb
}

// find_one_missing_int returns the missing integer in a sorted, unique ascending slice.
// Assumes exactly one element is missing from what would otherwise be a consecutive
// sequence. If no missing element is detected, returns ok=false.
pub fn find_one_missing_int(v: &[i64]) -> Option<i64> {
    if v.len() < 2 {
        return None;
    }
    // Check boundaries first.
    if v[1] - v[0] != 1 {
        return Some(v[0] + 1);
    }
    if v[v.len() - 1] - v[v.len() - 2] != 1 {
        return Some(v[v.len() - 2] + 1);
    }
    // Binary search: find the first index i where v[i] != v[0] + i.
    // The gap value is v[0] + i.
    let mut lo: usize = 0;
    let mut hi: usize = v.len() - 1;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if v[mid] == v[0] + mid as i64 {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    // lo is now the first index where the sequence deviates.
    if v[lo] == v[0] + lo as i64 {
        return None; // sequence is fully consecutive
    }
    Some(v[0] + lo as i64)
}

// move_in_slice_to moves slice s element at index src to dst.
// If src is out of range, this function is no-op.
// If dest <= 0, it is interpreted as 0, if more than slice length,
// it is interpreted as the last element index.
pub fn move_in_slice_to<T>(s: &mut [T], dst: i64, src: i64) {
    let n = s.len() as i64;
    if src < 0 || src >= n || n <= 1 {
        return; // index out of range or nothing to move
    }

    // Clamp the destination index.
    let mut d = dst;
    {
        if d < 0 {
            d = 0;
        } else if d >= n {
            d = n - 1;
        }
    }

    shift_slice(s, d, src);
}

// move_in_slice moves element at index src by offset positions within the slice s in-place.
// The destination index is clamped. Negative offset moves left, positive moves right.
pub fn move_in_slice<T>(s: &mut [T], src: i64, offset: i64) {
    let n = s.len() as i64;
    if src < 0 || src >= n || offset == 0 || n <= 1 {
        return; // index out of range or nothing to move
    }

    let off = offset % n; // reduce offset

    let mut dst = src + off; // find destination index

    // Clamp the destination index.
    {
        if dst < 0 {
            dst = 0;
        } else if dst >= n {
            dst = n - 1;
        }
    }

    shift_slice(s, dst, src);
}

// move_in_slice_circular moves element at index src by offset positions within the slice s in-place,
// wrapping around circularly. Negative offset moves left, positive moves right.
pub fn move_in_slice_circular<T>(s: &mut [T], src: i64, offset: i64) {
    let n = s.len() as i64;
    if src < 0 || src >= n || offset == 0 || n <= 1 {
        return; // index out of range or nothing to move
    }

    let off = offset % n; // reduce offset

    // Find the destination index.
    let dst = (src + off).rem_euclid(n);

    shift_slice(s, dst, src);
}

// shift_slice moves the slice element at src index to dst index.
// No safety checks are performed.
pub fn shift_slice<T>(s: &mut [T], dst: i64, src: i64) {
    if dst == src {
        return; // nothing to move
    }

    if dst < src {
        // move right to free the spot for the saved element
        // (s[src] is the saved element; the rotation parks it at dst)
        s[dst as usize..=src as usize].rotate_right(1);
    } else {
        // move left to free the spot for the saved element
        // (s[src] is the saved element; the rotation parks it at dst)
        s[src as usize..=dst as usize].rotate_left(1);
    }

    // put the saved element to the freed spot
}

// chunk_slice splits the provided slice into chunks of the given size.
// If chunk_size is not positive, an empty slice is returned.
// The returned slice and each chunk inside must be deleted with delete()
// by the caller.
pub fn chunk_slice<T: Clone>(s: &[T], chunk_size: i64) -> Vec<Vec<T>> {
    if chunk_size <= 0 {
        return Vec::new();
    }

    let chunk_count = (s.len() as i64 + chunk_size - 1) / chunk_size;
    let mut result: Vec<Vec<T>> = Vec::with_capacity(chunk_count as usize);

    for i in 0..chunk_count as usize {
        let low = i as i64 * chunk_size;
        let high = (low + chunk_size).min(s.len() as i64);

        result.push(s[low as usize..high as usize].to_vec());
    }

    result
}

// remove_duplicates_from_slice returns a slice containing only the
// unique elements from the provided slice. The order of the elements is preserved.
// The duplicate elements can be anywhere in the slice, i.e., not only consecutive.
// The returned array must be deleted with delete() by the caller.
pub fn remove_duplicates_from_slice<T: Clone + Eq + std::hash::Hash>(s: &[T]) -> Vec<T> {
    let mut unique: Vec<T> = Vec::with_capacity(s.len());

    let mut visited: HashSet<&T> = HashSet::with_capacity(s.len());

    for element in s {
        if !visited.contains(element) {
            visited.insert(element);
            unique.push(element.clone());
        }
    }

    unique
}

// get_string_slice_as_column_lines formats the provided strings into lines of
// column_count aligned columns separated by two spaces. Each line is prefixed
// with two spaces.
// The returned slice and each line inside must be deleted with delete()
// by the caller.
pub fn get_string_slice_as_column_lines(
    strings_arr: &[String],
    column_count: usize,
) -> Vec<String> {
    let mut column_widths: Vec<usize> = vec![0; column_count];

    let mut i: usize = 0;
    while i < strings_arr.len() {
        for j in 0..column_count {
            let idx = i + j;
            if idx < strings_arr.len() {
                column_widths[j] = column_widths[j].max(strings_arr[idx].len());
            }
        }
        i += column_count;
    }

    let mut lines: Vec<String> =
        Vec::with_capacity((strings_arr.len() + column_count - 1) / column_count);

    let mut i: usize = 0;
    while i < strings_arr.len() {
        let mut sb = String::with_capacity(16 * column_count);
        sb.push_str("  ");
        for j in 0..column_count {
            let idx = i + j;
            if idx < strings_arr.len() {
                let s = &strings_arr[idx];
                sb.push_str(s);
                for _ in 0..column_widths[j] - s.len() {
                    sb.push(' ');
                }
            }
            sb.push_str("  ");
        }
        lines.push(sb);
        i += column_count;
    }

    lines
}

// group_slice_by_property groups the slice elements by the value returned by
// get_property_value for each element. The order of elements inside each group
// preserves the order in which they appeared in the original slice.
// The returned map's keys and slices must be deleted with delete() by the
// caller.
pub fn group_slice_by_property<T: Clone>(
    s: &[T],
    get_property_value: impl Fn(&T) -> String,
) -> HashMap<String, Vec<T>> {
    let mut groups: HashMap<String, Vec<T>> = HashMap::new();

    for item in s {
        let value = get_property_value(item);
        if !groups.contains_key(&value) {
            groups.insert(value.clone(), Vec::new());
        }
        groups.get_mut(&value).unwrap().push(item.clone());
    }

    groups
}

// group_slice_by_property_unique maps the slice elements by the value returned
// by get_property_value for each element. If several elements share the same
// key, the last one wins.
// The returned map must be deleted with delete() by the caller.
pub fn group_slice_by_property_unique<T: Clone>(
    s: &[T],
    get_property_value: impl Fn(&T) -> String,
) -> HashMap<String, T> {
    let mut result: HashMap<String, T> = HashMap::with_capacity(s.len());

    for item in s {
        result.insert(get_property_value(item), item.clone());
    }

    result
}

// max_in_slice_mapped returns the maximum value produced by element_mapper
// together with the element and its index that produced it.
// If the slice is empty, ok is false.
pub fn max_in_slice_mapped<T: Clone>(
    s: &[T],
    element_mapper: impl Fn(&T, usize) -> f64,
) -> Option<(f64, T, usize)> {
    if s.is_empty() {
        return None;
    }

    let mut max = element_mapper(&s[0], 0);
    let mut max_element_index: usize = 0;

    for i in 1..s.len() {
        let element_value = element_mapper(&s[i], i);
        if element_value > max {
            max = element_value;
            max_element_index = i;
        }
    }

    Some((max, s[max_element_index].clone(), max_element_index))
}

// min_in_slice_mapped returns the minimum value produced by element_mapper
// together with the element and its index that produced it.
// If the slice is empty, ok is false.
pub fn min_in_slice_mapped<T: Clone>(
    s: &[T],
    element_mapper: impl Fn(&T, usize) -> f64,
) -> Option<(f64, T, usize)> {
    if s.is_empty() {
        return None;
    }

    let mut min = element_mapper(&s[0], 0);
    let mut min_element_index: usize = 0;

    for i in 1..s.len() {
        let element_value = element_mapper(&s[i], i);
        if element_value < min {
            min = element_value;
            min_element_index = i;
        }
    }

    Some((min, s[min_element_index].clone(), min_element_index))
}

// sum_slice returns the sum of all the elements of the provided slice.
// The sum of an empty slice is zero.
pub fn sum_slice<T: Num>(s: &[T]) -> T {
    let mut sum = T::ZERO;
    for element in s {
        sum = sum + *element;
    }
    sum
}

// average_slice returns the arithmetic mean of the provided slice.
// The average of an empty slice is zero.
pub fn average_slice<T: Num>(s: &[T]) -> f64 {
    if s.is_empty() {
        0.0
    } else {
        sum_slice(s).to_f64() / s.len() as f64
    }
}

// median_in_sorted_slice returns the median of the provided slice sorted in ascending order.
// The slice is not modified. If the slice is empty, zero is returned.
pub fn median_in_sorted_slice<T: Num>(s: &[T]) -> f64 {
    let n = s.len();
    if n == 0 {
        return 0.0;
    }
    let middle = n / 2;
    if n % 2 == 0 {
        return (s[middle - 1].to_f64() + s[middle].to_f64()) / 2.0;
    }
    s[middle].to_f64()
}

// mode_in_slice returns all the modes of the provided slice, i.e. the elements
// that appear most frequently. The returned slice preserves the order in which
// the modes first appeared in the original slice.
// If the slice is empty, an empty slice is returned.
// The returned slice must be deleted with delete() by the caller.
pub fn mode_in_slice<T: Clone + Eq + std::hash::Hash>(s: &[T]) -> Vec<T> {
    if s.is_empty() {
        return Vec::new();
    }

    let mut frequency_map: HashMap<&T, usize> = HashMap::with_capacity(s.len());

    for element in s {
        *frequency_map.entry(element).or_insert(0) += 1;
    }

    let mut max_frequency: usize = 0;
    for frequency in frequency_map.values() {
        if *frequency > max_frequency {
            max_frequency = *frequency;
        }
    }

    let mut modes: Vec<T> = Vec::with_capacity(4);
    let mut added: HashSet<&T> = HashSet::with_capacity(4);
    for element in s {
        if frequency_map[element] == max_frequency && !added.contains(element) {
            added.insert(element);
            modes.push(element.clone());
        }
    }

    modes
}

// sorted_slice returns a sorted clone of the provided slice.
// This sort is not guaranteed to be stable.
// The returned slice must be deleted with delete() by the caller.
pub fn sorted_slice<T: Ord + Clone>(data: &[T]) -> Vec<T> {
    let mut clone = data.to_vec();
    clone.sort_unstable();
    clone
}

// sorted_slice_stable returns a sorted clone of the provided slice.
// It maintains the relative order of elements with the same key.
// The returned slice must be deleted with delete() by the caller.
pub fn sorted_slice_stable<T: Ord + Clone>(data: &[T]) -> Vec<T> {
    let mut clone = data.to_vec();
    clone.sort();
    clone
}
