//! Token interning for the diff algorithms.
//! Interning gives every token of `a`, then `b`, a dense ID in order of first appearance. The algorithms then only ever compare `i32`s. An open-addressing hash table in the scratch buffer finds equal tokens; the algorithm reuses that space once interning is done.

use crate::scratch::Scratch;

/// An empty slot has `token == 0`. Otherwise `token - 1` indexes the first token seen with this value.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct Intern_Slot {
    token: i32,
    hash: u32,
}

/// One string's tokens, without a slice of them. `starts` holds where each token starts, then the string's length.
#[derive(Clone, Copy)]
pub(crate) struct Text_Tokens<'a> {
    pub(crate) text: &'a [u8],
    pub(crate) starts: &'a [i32],
}

/// The table is a power of two, at least twice the number of tokens, so it stays at most half full.
pub(crate) fn intern_table_len(tokens: isize) -> isize {
    let mut size: isize = 2;
    while size < 2 * tokens {
        size <<= 1;
    }
    return size;
}

/// Scratch bytes the interning table takes for `tokens` tokens.
pub(crate) fn intern_scratch_size(tokens: isize) -> isize {
    return Scratch::bytes::<Intern_Slot>(intern_table_len(tokens));
}

/// Number of tokens in a slice.
pub(crate) fn slice_tokens_len<T>(s: &[T]) -> isize {
    return s.len() as isize;
}

/// Number of tokens in a `Text_Tokens`.
pub(crate) fn text_tokens_len(s: &Text_Tokens<'_>) -> isize {
    return (s.starts.len() - 1) as isize;
}

/// Returns token `k` of a slice.
pub(crate) fn slice_token_at<T>(s: &[T], k: isize) -> &T {
    return &s[k as usize];
}

/// Returns token `k` of a `Text_Tokens`.
pub(crate) fn text_token_at<'a>(s: &Text_Tokens<'a>, k: isize) -> &'a [u8] {
    let lo = s.starts[k as usize] as usize;
    let hi = s.starts[(k + 1) as usize] as usize;
    return &s.text[lo..hi];
}

/// Returns token `k` of `a` followed by `b`, where `a` has `n` tokens.
fn slice_token<'a, T>(a: &'a [T], b: &'a [T], n: isize, k: isize) -> &'a T {
    if k < n {
        return slice_token_at(a, k);
    }
    return slice_token_at(b, k - n);
}

/// Returns token `k` of `a` followed by `b`, where `a` has `n` tokens.
fn text_token<'a>(a: &Text_Tokens<'a>, b: &Text_Tokens<'a>, n: isize, k: isize) -> &'a [u8] {
    if k < n {
        return text_token_at(a, k);
    }
    return text_token_at(b, k - n);
}

/// Fills `ids` with the ID of each token of `a`, then of `b`, and returns how many distinct IDs there are.
pub(crate) fn intern_slice<T, U>(
    a: &[T],
    b: &[T],
    equal: fn(&T, &T, &mut U) -> bool,
    hash: fn(&T, &mut U) -> u64,
    user_data: &mut U,
    ids: &mut [i32],
    table: &mut [Intern_Slot],
) -> isize {
    let mut i: usize = 0;
    while i < table.len() {
        table[i] = Intern_Slot::default();
        i += 1;
    }

    // Fibonacci hashing: the top bits of the product pick the slot.
    let len = table.len() as u64;
    let shift: u32 = 64 - len.trailing_zeros();
    let mask = (table.len() - 1) as isize;

    let n = slice_tokens_len(a);
    let total = n + slice_tokens_len(b);
    let mut id_count: isize = 0;
    let mut k: isize = 0;
    while k < total {
        let x = slice_token(a, b, n, k);
        let h = hash(x, user_data);
        let mut pos = ((h.wrapping_mul(0x9e3779b97f4a7c15)) >> shift) as isize;
        let tag = h as u32;

        loop {
            let slot = &mut table[pos as usize];
            if slot.token == 0 {
                slot.token = (k + 1) as i32;
                slot.hash = tag;
                ids[k as usize] = id_count as i32;
                id_count += 1;
                break;
            }

            if slot.hash == tag {
                let first = (slot.token - 1) as isize;
                let y = slice_token(a, b, n, first);
                if equal(x, y, user_data) {
                    ids[k as usize] = ids[first as usize];
                    break;
                }
            }
            pos = (pos + 1) & mask;
        }
        k += 1;
    }
    return id_count;
}

/// Fills `ids` with the ID of each token of `a`, then of `b`, using text tokens.
pub(crate) fn intern_text<U>(
    a: &Text_Tokens<'_>,
    b: &Text_Tokens<'_>,
    equal: fn(&[u8], &[u8], &mut U) -> bool,
    hash: fn(&[u8], &mut U) -> u64,
    user_data: &mut U,
    ids: &mut [i32],
    table: &mut [Intern_Slot],
) -> isize {
    let mut i: usize = 0;
    while i < table.len() {
        table[i] = Intern_Slot::default();
        i += 1;
    }

    let len = table.len() as u64;
    let shift: u32 = 64 - len.trailing_zeros();
    let mask = (table.len() - 1) as isize;

    let n = text_tokens_len(a);
    let total = n + text_tokens_len(b);
    let mut id_count: isize = 0;
    let mut k: isize = 0;
    while k < total {
        let x = text_token(a, b, n, k);
        let h = hash(x, user_data);
        let mut pos = ((h.wrapping_mul(0x9e3779b97f4a7c15)) >> shift) as isize;
        let tag = h as u32;

        loop {
            let slot = &mut table[pos as usize];
            if slot.token == 0 {
                slot.token = (k + 1) as i32;
                slot.hash = tag;
                ids[k as usize] = id_count as i32;
                id_count += 1;
                break;
            }

            if slot.hash == tag {
                let first = (slot.token - 1) as isize;
                let y = text_token(a, b, n, first);
                if equal(x, y, user_data) {
                    ids[k as usize] = ids[first as usize];
                    break;
                }
            }
            pos = (pos + 1) & mask;
        }
        k += 1;
    }
    return id_count;
}
