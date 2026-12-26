//! Output sizing, capacity growth and literal/match writers for the one-shot decoders.

use crate::pkzip_legacy_codec::common::{
    check_options, declared_size, memory_limit, output_grow_capacity, output_limit as option_limit,
    output_reservation, Context, Error, General_Error, Options,
};

/// Clears the output, validates options, bounds the expected output size and reserves the initial capacity. Returns the exact expected output size.
pub(crate) fn output_limit(
    z: &mut Context,
    expected_output_size: isize,
    options: &Options,
    expansion_max: usize,
    memory: usize,
) -> Result<usize, Error> {
    z.output.clear();
    match check_options(options) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let expected = declared_size(expected_output_size);
    if expected < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    if expected as usize > option_limit(options) {
        return Err(Error::General(General_Error::Output_Too_Short));
    }
    if expected == 0 {
        return Ok(0);
    }
    if memory > memory_limit(options) {
        return Err(Error::General(General_Error::Memory_Limit_Exceeded));
    }
    let input_size = z.input_size();
    let mut bound: isize = -1;
    if input_size >= 0 && input_size < isize::MAX / expansion_max as isize {
        bound = input_size * expansion_max as isize;
    }
    let reservation = output_reservation(expected, bound, input_size);
    if z.output.capacity() < reservation {
        z.output.reserve_exact(reservation);
    }
    return Ok(expected as usize);
}

/// Ensures `need` bytes fit in the output buffer without exceeding `limit`.
fn grow_output(z: &mut Context, need: usize, limit: usize) -> Result<(), Error> {
    if need <= z.output.capacity() {
        return Ok(());
    }
    let new_capacity = output_grow_capacity(z.output.capacity(), need, limit);
    if new_capacity < need {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    let additional = new_capacity - z.output.len();
    z.output.reserve_exact(additional);
    return Ok(());
}

/// Writes one literal byte.
pub(crate) fn out_literal(z: &mut Context, limit: usize, value: u8) -> Result<(), Error> {
    let at = z.output.len();
    if at >= limit {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    if at == z.output.capacity() {
        match grow_output(z, at + 1, limit) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    z.output.push(value);
    return Ok(());
}

/// Writes a slice of literal bytes.
pub(crate) fn out_bytes(z: &mut Context, limit: usize, data: &[u8]) -> Result<(), Error> {
    let at = z.output.len();
    if at + data.len() > limit {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    if at + data.len() > z.output.capacity() {
        match grow_output(z, at + data.len(), limit) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let mut i: usize = 0;
    while i < data.len() {
        z.output.push(data[i]);
        i += 1;
    }
    return Ok(());
}

/// Copies a match of `length` bytes from `distance` bytes back, padding with zeros for matches that reach before the start of the output.
pub(crate) fn out_match(
    z: &mut Context,
    limit: usize,
    distance: usize,
    length: usize,
) -> Result<(), Error> {
    let at = z.output.len();
    if at + length > limit {
        return Err(Error::General(General_Error::Size_Mismatch));
    }
    if at + length > z.output.capacity() {
        match grow_output(z, at + length, limit) {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
    }
    let from = at as isize - distance as isize;
    let mut i: usize = 0;
    while i < length {
        let src = from + i as isize;
        if src < 0 {
            z.output.push(0);
        } else {
            let value = z.output[src as usize];
            z.output.push(value);
        }
        i += 1;
    }
    return Ok(());
}
