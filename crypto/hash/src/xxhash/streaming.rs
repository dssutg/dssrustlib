//! XXH3 streaming API, canonical representations, and secret generation.
//! External secrets are copied into an owned `Vec<u8>` in the state instead of borrowing the caller's slice.

use super::common::*;
use super::xxhash_3::*;
use super::xxhash_64::*;

fn active_secret(state: &XXH3_state) -> &[u8] {
    if state.external_secret.is_empty() {
        return &state.custom_secret;
    }
    return &state.external_secret;
}

/// Resets an XXH3 streaming state to the default secret and seed 0.
pub fn XXH3_128_reset(state: &mut XXH3_state) -> Error {
    XXH3_reset_internal(state, 0, &XXH3_kSecret, XXH3_kSecret.len());
    return Error::None;
}

/// Resets an XXH3 streaming state to the default secret and seed 0.
pub fn XXH3_64_reset(state: &mut XXH3_state) -> Error {
    return XXH3_128_reset(state);
}

/// Resets an XXH3 streaming state with a custom secret.
/// Returns [`Error::Error`] when `secret` is shorter than [`XXH3_SECRET_SIZE_MIN`].
pub fn XXH3_128_reset_with_secret(state: &mut XXH3_state, secret: &[u8]) -> Error {
    if secret.len() < XXH3_SECRET_SIZE_MIN {
        return Error::Error;
    }
    XXH3_reset_internal(state, 0, secret, secret.len());
    return Error::None;
}

/// Resets an XXH3 streaming state with a custom secret.
pub fn XXH3_64_reset_with_secret(state: &mut XXH3_state, secret: &[u8]) -> Error {
    return XXH3_128_reset_with_secret(state, secret);
}

/// Resets an XXH3 streaming state for a seeded message.
pub fn XXH3_128_reset_with_seed(state: &mut XXH3_state, seed: XXH64_hash) -> Error {
    if seed == 0 {
        return XXH3_128_reset(state);
    }
    if seed != state.seed {
        XXH3_init_custom_secret(&mut state.custom_secret, seed);
    }
    XXH3_reset_internal(state, seed, &[], XXH_SECRET_DEFAULT_SIZE);
    return Error::None;
}

/// Resets an XXH3 streaming state for a seeded message.
pub fn XXH3_64_reset_with_seed(state: &mut XXH3_state, seed: XXH64_hash) -> Error {
    return XXH3_128_reset_with_seed(state, seed);
}

/// Updates an XXH3 streaming state with `input`.
pub fn XXH3_update(state: &mut XXH3_state, input: &[u8]) -> Error {
    if state.external_secret.is_empty() {
        return xxh3_update_impl(
            &mut state.acc,
            &mut state.buffer,
            &mut state.buffered_size,
            &mut state.stripes_so_far,
            &mut state.total_length,
            state.stripes_per_block,
            state.secret_limit,
            &state.custom_secret,
            input,
        );
    }
    return xxh3_update_impl(
        &mut state.acc,
        &mut state.buffer,
        &mut state.buffered_size,
        &mut state.stripes_so_far,
        &mut state.total_length,
        state.stripes_per_block,
        state.secret_limit,
        &state.external_secret,
        input,
    );
}

/// Updates an XXH3 streaming state with `input` (64-bit streaming alias).
pub fn XXH3_64_update(state: &mut XXH3_state, input: &[u8]) -> Error {
    return XXH3_update(state, input);
}

/// Updates an XXH3 streaming state with `input` (128-bit streaming alias).
pub fn XXH3_128_update(state: &mut XXH3_state, input: &[u8]) -> Error {
    return XXH3_update(state, input);
}

#[allow(clippy::too_many_arguments)]
fn xxh3_update_impl(
    acc: &mut [u64; 8],
    buffer: &mut [u8; XXH3_INTERNAL_BUFFER_SIZE],
    buffered_size: &mut u32,
    stripes_so_far: &mut usize,
    total_length: &mut u64,
    stripes_per_block: usize,
    secret_limit: usize,
    secret: &[u8],
    input: &[u8],
) -> Error {
    let length = input.len();
    if length == 0 {
        return Error::None;
    }

    *total_length = total_length.wrapping_add(length as u64);
    assert!(*buffered_size as usize <= XXH3_INTERNAL_BUFFER_SIZE);

    if *buffered_size as usize + length <= XXH3_INTERNAL_BUFFER_SIZE {
        let start = *buffered_size as usize;
        buffer[start..start + length].copy_from_slice(&input[..length]);
        *buffered_size = buffered_size.wrapping_add(length as u32);
        return Error::None;
    }

    let internal_stripes = XXH3_INTERNAL_BUFFER_SIZE / XXH_STRIPE_LEN;
    let mut offset = 0;

    if *buffered_size > 0 {
        let load_size = XXH3_INTERNAL_BUFFER_SIZE - (*buffered_size as usize);
        let start = *buffered_size as usize;
        buffer[start..start + load_size].copy_from_slice(&input[..load_size]);
        offset += load_size;

        let mut stripes = *stripes_so_far;
        XXH3_consume_stripes(
            acc,
            &mut stripes,
            stripes_per_block,
            buffer,
            internal_stripes,
            secret,
            secret_limit,
        );
        *stripes_so_far = stripes;
        *buffered_size = 0;
    }

    assert!(offset < input.len());

    if input.len() - offset > XXH3_INTERNAL_BUFFER_SIZE {
        let mut consumed = 0usize;
        while input.len() - offset - consumed > XXH3_INTERNAL_BUFFER_SIZE {
            let mut stripes = *stripes_so_far;
            XXH3_consume_stripes(
                acc,
                &mut stripes,
                stripes_per_block,
                &input[offset + consumed..],
                internal_stripes,
                secret,
                secret_limit,
            );
            *stripes_so_far = stripes;
            consumed += XXH3_INTERNAL_BUFFER_SIZE;
        }
        let copy_src_start = offset + consumed - XXH_STRIPE_LEN;
        let dst_start = XXH3_INTERNAL_BUFFER_SIZE - XXH_STRIPE_LEN;
        buffer[dst_start..dst_start + XXH_STRIPE_LEN]
            .copy_from_slice(&input[copy_src_start..copy_src_start + XXH_STRIPE_LEN]);
        offset += consumed;
    }

    let remaining = input.len() - offset;
    assert!(remaining > 0);
    buffer[..remaining].copy_from_slice(&input[offset..offset + remaining]);
    *buffered_size = remaining as u32;
    return Error::None;
}

/// Consumes `number_of_stripes` stripes from `input` into `acc`, scrambling when the secret block wraps around.
pub fn XXH3_consume_stripes(
    acc: &mut [u64],
    stripes_so_far: &mut usize,
    stripes_per_block: usize,
    input: &[u8],
    number_of_stripes: usize,
    secret: &[u8],
    secret_limit: usize,
) {
    assert!(number_of_stripes <= stripes_per_block);
    assert!(*stripes_so_far < stripes_per_block);

    if stripes_per_block - *stripes_so_far <= number_of_stripes {
        let stripes_to_end_of_block = stripes_per_block - *stripes_so_far;
        let stripes_after_block = number_of_stripes - stripes_to_end_of_block;

        XXH3_accumulate(
            acc,
            input,
            &secret[*stripes_so_far * XXH_SECRET_CONSUME_RATE..],
            stripes_to_end_of_block,
        );
        XXH3_scramble_accumulator(acc, &secret[secret_limit..]);
        XXH3_accumulate(
            acc,
            &input[stripes_to_end_of_block * XXH_STRIPE_LEN..],
            secret,
            stripes_after_block,
        );
        *stripes_so_far = stripes_after_block;
    } else {
        XXH3_accumulate(
            acc,
            input,
            &secret[*stripes_so_far * XXH_SECRET_CONSUME_RATE..],
            number_of_stripes,
        );
        *stripes_so_far += number_of_stripes;
    }
    return;
}

/// Finalizes the long-input accumulators into a local copy of `state.acc` without altering `state`.
pub fn XXH3_digest_long(acc: &mut [u64], state: &XXH3_state, secret: &[u8]) {
    assert!(acc.len() >= XXH_ACC_NB);
    acc[..XXH_ACC_NB].copy_from_slice(&state.acc[..XXH_ACC_NB]);

    let buffered = state.buffered_size as usize;
    if buffered >= XXH_STRIPE_LEN {
        let number_of_stripes = (buffered - 1) / XXH_STRIPE_LEN;
        let mut stripes_so_far = state.stripes_so_far;

        XXH3_consume_stripes(
            acc,
            &mut stripes_so_far,
            state.stripes_per_block,
            &state.buffer,
            number_of_stripes,
            secret,
            state.secret_limit,
        );

        XXH3_accumulate_512(
            acc,
            &state.buffer[buffered - XXH_STRIPE_LEN..],
            &secret[state.secret_limit - XXH_SECRET_LASTACC_START..],
        );
    } else {
        let mut last_stripe = [0u8; XXH_STRIPE_LEN];
        let catchup_size = XXH_STRIPE_LEN - buffered;
        assert!(buffered > 0);

        let saved_start = XXH3_INTERNAL_BUFFER_SIZE - catchup_size;
        last_stripe[..catchup_size]
            .copy_from_slice(&state.buffer[saved_start..saved_start + catchup_size]);
        last_stripe[catchup_size..catchup_size + buffered]
            .copy_from_slice(&state.buffer[..buffered]);
        XXH3_accumulate_512(
            acc,
            &last_stripe,
            &secret[state.secret_limit - XXH_SECRET_LASTACC_START..],
        );
    }
    return;
}

/// Finalizes a streaming XXH3 state to a 64-bit hash without modifying it.
pub fn XXH3_64_digest(state: &XXH3_state) -> XXH64_hash {
    let secret = active_secret(state);
    if state.total_length > XXH3_MIDSIZE_MAX as u64 {
        let mut acc = [0u64; XXH_ACC_NB];
        XXH3_digest_long(&mut acc, state, secret);
        return XXH3_mergeAccs(
            &acc,
            &secret[XXH_SECRET_MERGEACCS_START..],
            state.total_length.wrapping_mul(XXH_PRIME64_1),
        );
    }

    let length = state.total_length as usize;
    if state.seed != 0 {
        return XXH3_64_with_seed(&state.buffer[..length], state.seed);
    }
    return XXH3_64_with_secret(
        &state.buffer[..length],
        &secret[..state.secret_limit + XXH_STRIPE_LEN],
    );
}

/// Finalizes a streaming XXH3 state to a 128-bit hash without modifying it.
pub fn XXH3_128_digest(state: &XXH3_state) -> XXH3_128_hash {
    let secret = active_secret(state);
    if state.total_length > XXH3_MIDSIZE_MAX as u64 {
        let mut acc = [0u64; XXH_ACC_NB];
        XXH3_digest_long(&mut acc, state, secret);

        assert!(state.secret_limit + XXH_STRIPE_LEN >= XXH_ACC_NB + XXH_SECRET_MERGEACCS_START);

        let low = XXH3_mergeAccs(
            &acc,
            &secret[XXH_SECRET_MERGEACCS_START..],
            state.total_length.wrapping_mul(XXH_PRIME64_1),
        );
        let high_offset = state.secret_limit + XXH_STRIPE_LEN - 64 - XXH_SECRET_MERGEACCS_START;
        let high = XXH3_mergeAccs(
            &acc,
            &secret[high_offset..],
            !(state.total_length.wrapping_mul(XXH_PRIME64_2)),
        );
        return ((high as u128) << 64) | (low as u128);
    }

    let length = state.total_length as usize;
    if state.seed != 0 {
        return XXH3_128_with_seed(&state.buffer[..length], state.seed);
    }
    return XXH3_128_with_secret(
        &state.buffer[..length],
        &secret[..state.secret_limit + XXH_STRIPE_LEN],
    );
}

/// Converts a 128-bit hash into its big-endian canonical 16-byte form.
pub fn XXH3_128_canonical_from_hash(hash: XXH128_hash_t) -> XXH128_canonical {
    let mut canonical = XXH128_canonical { digest: [0; 16] };
    let high = hash.high.to_be_bytes();
    let low = hash.low.to_be_bytes();
    canonical.digest[..8].copy_from_slice(&high);
    canonical.digest[8..].copy_from_slice(&low);
    return canonical;
}

/// Reads a 128-bit hash value from its big-endian canonical 16-byte form.
pub fn XXH3_128_hash_from_canonical(src: &XXH128_canonical) -> u128 {
    let mut high_bytes = [0u8; 8];
    let mut low_bytes = [0u8; 8];
    high_bytes.copy_from_slice(&src.digest[..8]);
    low_bytes.copy_from_slice(&src.digest[8..]);
    let high = u64::from_be_bytes(high_bytes);
    let low = u64::from_be_bytes(low_bytes);
    return ((high as u128) << 64) | (low as u128);
}

/// Initializes a freshly zeroed `XXH3_state` (sets its seed to zero).
pub fn XXH3_init_state(state: &mut XXH3_state) {
    state.seed = 0;
    return;
}

/// Creates a new initialized XXH3 streaming state.
pub fn XXH3_create_state() -> (XXH3_state, Error) {
    let mut state = XXH3_state {
        acc: [0; 8],
        custom_secret: [0; XXH_SECRET_DEFAULT_SIZE],
        buffer: [0; XXH3_INTERNAL_BUFFER_SIZE],
        buffered_size: 0,
        reserved32: 0,
        stripes_so_far: 0,
        total_length: 0,
        stripes_per_block: 0,
        secret_limit: 0,
        seed: 0,
        reserved64: 0,
        external_secret: Vec::new(),
    };
    XXH3_init_state(&mut state);
    let _ = XXH3_128_reset(&mut state);
    return (state, Error::None);
}

/// Destroys an XXH3 streaming state.
pub fn XXH3_destroy_state(_state: &mut XXH3_state) -> Error {
    return Error::None;
}

/// Copies `src` over `dest`, including the owned external secret bytes.
pub fn XXH3_copy_state(dest: &mut XXH3_state, src: &XXH3_state) {
    *dest = src.clone();
    return;
}

/// Reinitializes an XXH3 state with a seed and secret description.
/// Clears the streaming progress fields (`buffered_size` through `total_length`), restores the eight accumulator seeds, records the active secret, and derives `secret_limit` / `stripes_per_block`. The external secret is copied into an owned vector rather than stored as a borrowed slice.
pub fn XXH3_reset_internal(
    state: &mut XXH3_state,
    seed: XXH64_hash,
    secret: &[u8],
    secret_size: usize,
) {
    assert!(secret_size >= XXH3_SECRET_SIZE_MIN);

    state.acc = XXH3_INIT_ACC;
    state.buffered_size = 0;
    state.reserved32 = 0;
    state.stripes_so_far = 0;
    state.total_length = 0;
    state.seed = seed;
    state.external_secret = secret.to_vec();
    state.secret_limit = secret_size - XXH_STRIPE_LEN;
    state.stripes_per_block = state.secret_limit / XXH_SECRET_CONSUME_RATE;
    return;
}

/// Generates an XXH3 secret buffer from a custom seed (or copies `kSecret` when `custom_seed` is empty).
/// The custom seed bytes are truncated or repeated to fill twelve little- endian 64-bit seed words; a 128-bit canonical hash of the seed seeds a chain of 128-bit hashes producing twelve 16-byte secret segments.
pub fn XXH3_generate_secret(secret_buffer: &mut [u8], custom_seed: &[u8]) {
    let secret_length = secret_buffer.len();
    assert!(secret_length >= XXH3_SECRET_SIZE_MIN);
    assert!(secret_length >= XXH_SECRET_DEFAULT_SIZE);

    if custom_seed.is_empty() {
        secret_buffer[..XXH_SECRET_DEFAULT_SIZE]
            .copy_from_slice(&XXH3_kSecret[..XXH_SECRET_DEFAULT_SIZE]);
        return;
    }

    let custom_seed_size = custom_seed.len();
    let segment_size = 16usize;
    let number_of_segments = XXH_SECRET_DEFAULT_SIZE / segment_size;
    assert!(number_of_segments == 12);
    assert!(segment_size * number_of_segments == XXH_SECRET_DEFAULT_SIZE);

    let mut seeds = [0u8; 96];
    let mut to_fill = custom_seed_size;
    if to_fill > seeds.len() {
        to_fill = seeds.len();
    }
    seeds[..to_fill].copy_from_slice(&custom_seed[..to_fill]);
    let mut filled = to_fill;
    while filled < seeds.len() {
        let mut chunk = filled;
        let space = seeds.len() - filled;
        if chunk > space {
            chunk = space;
        }
        seeds.copy_within(0..chunk, filled);
        filled += chunk;
    }

    let custom_hash = XXH3_128_default(custom_seed);
    let scrambler = XXH3_128_canonical_from_hash(h128_from_u128(custom_hash));
    secret_buffer[..16].copy_from_slice(&scrambler.digest);

    for segment_number in 1..number_of_segments {
        let segment_start = segment_number * segment_size;
        let mut seed_bytes = [0u8; 8];
        let seed_start = segment_number * 8;
        seed_bytes.copy_from_slice(&seeds[seed_start..seed_start + 8]);
        let this_seed = u64::from_le_bytes(seed_bytes).wrapping_add(segment_number as u64);
        let segment_hash = XXH3_128_with_seed(&scrambler.digest, this_seed);
        let segment = XXH3_128_canonical_from_hash(h128_from_u128(segment_hash));
        secret_buffer[segment_start..segment_start + 16].copy_from_slice(&segment.digest);
    }
    return;
}
