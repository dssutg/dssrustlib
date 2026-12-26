//! The filter is a simple distance-`d` delta coder: encoding subtracts the byte `d` positions earlier and decoding adds it back. The state carries the last `d` bytes across chunk boundaries, so the filter is reversible even when a stream is split arbitrarily.

use crate::deps::filters::common::{Delta_State, DELTA_DISTANCE_MAX, DELTA_DISTANCE_MIN};

/// Sets up a Delta filter's state.
/// Returns `false` when `distance` is outside `DELTA_DISTANCE_MIN..=DELTA_DISTANCE_MAX`.
pub fn delta_init(state: &mut Delta_State, distance: isize) -> bool {
    if distance < DELTA_DISTANCE_MIN || distance > DELTA_DISTANCE_MAX {
        return false;
    }
    state.distance = distance;
    let mut i: usize = 0;
    while i < state.history.len() {
        state.history[i] = 0;
        i += 1;
    }
    return true;
}

/// Replaces each byte with its difference from the byte `distance` earlier, in place. A state not set up with `delta_init` is left untouched.
pub fn delta_encode(state: &mut Delta_State, data: &mut [u8]) {
    let d = state.distance as usize;
    let n = data.len();
    if n == 0 || state.distance < DELTA_DISTANCE_MIN || state.distance > DELTA_DISTANCE_MAX {
        return;
    }
    if n < d {
        let mut original = [0u8; DELTA_DISTANCE_MAX as usize];
        let mut i: usize = 0;
        while i < n {
            original[i] = data[i];
            i += 1;
        }
        i = 0;
        while i < n {
            data[i] = data[i].wrapping_sub(state.history[i]);
            i += 1;
        }
        i = 0;
        while i < d - n {
            state.history[i] = state.history[i + n];
            i += 1;
        }
        i = 0;
        while i < n {
            state.history[d - n + i] = original[i];
            i += 1;
        }
        return;
    }
    let mut previous = [0u8; DELTA_DISTANCE_MAX as usize];
    let mut i: usize = 0;
    while i < d {
        previous[i] = state.history[i];
        i += 1;
    }
    i = 0;
    while i < d {
        state.history[i] = data[n - d + i];
        i += 1;
    }
    let mut i: isize = n as isize - 1;
    while i >= d as isize {
        let idx = i as usize;
        data[idx] = data[idx].wrapping_sub(data[idx - d]);
        i -= 1;
    }
    let mut j: usize = 0;
    while j < d {
        data[j] = data[j].wrapping_sub(previous[j]);
        j += 1;
    }
    return;
}

/// Undoes `delta_encode` in place. A state not set up with `delta_init` is left untouched.
pub fn delta_decode(state: &mut Delta_State, data: &mut [u8]) {
    let d = state.distance as usize;
    let n = data.len();
    if n == 0 || state.distance < DELTA_DISTANCE_MIN || state.distance > DELTA_DISTANCE_MAX {
        return;
    }
    if n < d {
        let mut i: usize = 0;
        while i < n {
            data[i] = data[i].wrapping_add(state.history[i]);
            i += 1;
        }
        i = 0;
        while i < d - n {
            state.history[i] = state.history[i + n];
            i += 1;
        }
        i = 0;
        while i < n {
            state.history[d - n + i] = data[i];
            i += 1;
        }
        return;
    }
    let mut i: usize = 0;
    while i < d {
        data[i] = data[i].wrapping_add(state.history[i]);
        i += 1;
    }
    let mut k = d;
    while k < n {
        data[k] = data[k].wrapping_add(data[k - d]);
        k += 1;
    }
    let mut j: usize = 0;
    while j < d {
        state.history[j] = data[n - d + j];
        j += 1;
    }
    return;
}
