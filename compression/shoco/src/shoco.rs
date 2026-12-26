//! Core shoco model, validation, compression, and decompression routines.

use crate::model::DEFAULT_MODEL;

/// An error returned by the shoco routines.
/// Success is represented by `Ok` rather than a `None` variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The model is invalid, or a compressed code does not belong to it.
    Unknown_Compression_Method,
    /// The output buffer or output limit is too small.
    Output_Too_Short,
    /// The compressed input ended in the middle of a pack or sentinel.
    Stream_Too_Short,
}

/// One of a model's encodings: a run of characters packed into 1, 2 or 4 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shoco_Pack {
    /// The code's marker bits, ORed in before the characters.
    pub word: u32,
    /// Number of bytes the pack occupies in compressed output (1, 2 or 4).
    pub bytes_packed: i8,
    /// Number of characters the pack holds.
    pub bytes_unpacked: i8,
    /// Each character's bit offset in the code.
    pub offsets: [u16; 8],
    /// Each character's largest index, also used as its bit mask.
    pub masks: [i16; 8],
    /// The marker bits in a leading compressed byte that select this pack.
    pub header_mask: u8,
    /// The marker pattern for this pack.
    pub header: u8,
}

/// A shoco model: the characters it packs, which may follow which, and its encodings.
#[derive(Clone, Copy, Debug)]
pub struct Shoco_Model {
    /// The inclusive start of the character range `successors_reversed` covers.
    pub min_char: u8,
    /// The inclusive end of the character range `successors_reversed` covers.
    pub max_char: u8,
    /// Character bytes indexed by their model id.
    pub characters_by_id: &'static [u8],
    /// Maps a byte to its character id, or -1 for a byte the model does not pack.
    pub ids_by_character: [i16; 256],
    /// A successor's index for each pair of ids, or -1 when absent.
    pub successors_by_bigram: &'static [i8],
    /// The successors of each character from `min_char`.
    pub successors_reversed: &'static [u8],
    /// Number of entries in `characters_by_id`.
    pub character_count: u8,
    /// Number of entries per character in `successors_reversed`.
    pub successor_count: u8,
    /// The most successors one encoding holds.
    pub max_successor_n: i8,
    /// Packs tried from last to first when compressing.
    pub packs: &'static [Shoco_Pack],
}

/// Returns twice an input size, the most [compress_string] produces with the default model: bytes from 128 up take two bytes each.
pub fn compress_bound(uncompressed_size: isize) -> isize {
    return uncompressed_size * 2;
}

/// Returns the most bytes `compressed_size` bytes decompress to, at the best ratio of `model`'s packs.
pub fn decompress_bound(compressed_size: isize, model: &Shoco_Model) -> isize {
    // Best case compression is 2:1.
    let mut most: f64 = 0.0;
    let mut i: usize = 0;
    while i < model.packs.len() {
        let pack = &model.packs[i];
        if pack.bytes_packed != 0 {
            let val =
                (compressed_size as f64 / pack.bytes_packed as f64) * pack.bytes_unpacked as f64;
            if val > most {
                most = val;
            }
        }
        i += 1;
    }
    return most as isize;
}

/// Picks the pack that encodes a run of characters.
/// `indices` is the leading character's id followed by each successor's index. `n_consecutive` is how many entries of `indices` are valid; a pack holding more characters than that is skipped. Returns the index of the last pack in `model.packs` that fits each index under its mask, or -1.
pub fn find_best_encoding(indices: &[i16], n_consecutive: i8, model: &Shoco_Model) -> isize {
    let mut p: isize = model.packs.len() as isize;
    while p > 0 {
        let pack = &model.packs[(p - 1) as usize];
        if n_consecutive >= pack.bytes_unpacked && (pack.bytes_unpacked as usize) <= indices.len() {
            let mut have_index = true;
            let mut i: usize = 0;
            while i < pack.bytes_unpacked as usize {
                if indices[i] > pack.masks[i] {
                    have_index = false;
                    break;
                }
                i += 1;
            }
            if have_index {
                return p - 1;
            }
        }
        p -= 1;
    }
    return -1;
}

/// Checks a model's table sizes and values.
/// Returns [`Error::Unknown_Compression_Method`] if a table's size or a value is out of range, or the model has no packs; otherwise returns `Ok(())`.
pub fn validate_model(model: &Shoco_Model) -> Result<(), Error> {
    if model.characters_by_id.len() != model.character_count as usize {
        return Err(Error::Unknown_Compression_Method);
    }

    let bigram_len = model.character_count as usize * model.character_count as usize;
    if model.successors_by_bigram.len() != bigram_len {
        return Err(Error::Unknown_Compression_Method);
    }

    if model.max_char < model.min_char {
        return Err(Error::Unknown_Compression_Method);
    }
    let reversed_len = model.successor_count as usize * (model.max_char - model.min_char) as usize;
    if model.successors_reversed.len() != reversed_len {
        return Err(Error::Unknown_Compression_Method);
    }

    if model.max_successor_n < 0 || model.max_successor_n as usize >= 8 {
        return Err(Error::Unknown_Compression_Method);
    }

    let mut i: usize = 0;
    while i < model.ids_by_character.len() {
        let id = model.ids_by_character[i];
        if id as isize >= model.character_count as isize {
            return Err(Error::Unknown_Compression_Method);
        }
        i += 1;
    }

    if model.packs.is_empty() {
        return Err(Error::Unknown_Compression_Method);
    }
    let mut p: usize = 0;
    while p < model.packs.len() {
        let pack = &model.packs[p];
        if pack.bytes_packed != 1 && pack.bytes_packed != 2 && pack.bytes_packed != 4 {
            return Err(Error::Unknown_Compression_Method);
        }
        if pack.bytes_unpacked < 1 || pack.bytes_unpacked > model.max_successor_n + 1 {
            return Err(Error::Unknown_Compression_Method);
        }
        p += 1;
    }
    return Ok(());
}

/// Decompresses into a caller-supplied buffer.
/// Returns the bytes written (also meaningful on error) and the result. The decompressed size never exceeds `output.len()`; `decompress_bound` gives a buffer size that always fits.
pub fn decompress_slice_to_output_buffer(
    input: &[u8],
    output: &mut [u8],
    model: &Shoco_Model,
) -> (usize, Result<(), Error>) {
    let mut inp: usize = 0;
    let inp_end: usize = input.len();
    let mut out: usize = 0;
    let out_end: usize = output.len();

    if let Err(err) = validate_model(model) {
        return (0, Err(err));
    }

    while inp < inp_end {
        let mut val: i8 = input[inp] as i8;
        let mut mark: isize = -1;

        // Count the leading 1 bits of the token without widening: shifting the signed byte left drops them one at a time.
        while val < 0 {
            val = val.wrapping_shl(1);
            mark += 1;
        }

        if mark >= model.packs.len() as isize {
            return (out, Err(Error::Unknown_Compression_Method));
        }

        if mark < 0 {
            if out >= out_end {
                return (out, Err(Error::Output_Too_Short));
            }

            // Ignore the sentinel value for non-ASCII chars.
            if input[inp] == 0x00 {
                inp += 1;
                if inp >= inp_end {
                    return (out, Err(Error::Stream_Too_Short));
                }
            }
            output[out] = input[inp];
            inp += 1;
            out += 1;
        } else {
            let pack = model.packs[mark as usize];

            if out + pack.bytes_unpacked as usize > out_end {
                return (out, Err(Error::Output_Too_Short));
            } else if inp + pack.bytes_packed as usize > inp_end {
                return (out, Err(Error::Stream_Too_Short));
            }

            let mut code: u32 = 0;
            let mut i: usize = 0;
            while i < pack.bytes_packed as usize {
                code |= (input[inp + i] as u32) << (24 - 8 * i as u32);
                i += 1;
            }

            // Unpack the leading character.
            let mut offset = pack.offsets[0];
            let mut mask = pack.masks[0];

            let char_id = (code >> offset as u32) & (mask as u32);
            if char_id >= model.characters_by_id.len() as u32 {
                return (out, Err(Error::Unknown_Compression_Method));
            }
            let mut last_chr = model.characters_by_id[char_id as usize];
            output[out] = last_chr;

            // Unpack the successor characters.
            let mut i: usize = 1;
            while i < pack.bytes_unpacked as usize {
                offset = pack.offsets[i];
                mask = pack.masks[i];

                let index_major =
                    last_chr.wrapping_sub(model.min_char) as u32 * model.successor_count as u32;
                let index_minor = (code >> offset as u32) & (mask as u32);

                let index = index_major + index_minor;
                if index >= model.successors_reversed.len() as u32 {
                    return (out, Err(Error::Unknown_Compression_Method));
                }
                last_chr = model.successors_reversed[index as usize];

                output[out + i] = last_chr;
                i += 1;
            }

            out += pack.bytes_unpacked as usize;
            inp += pack.bytes_packed as usize;
        }
    }

    return (out, Ok(()));
}

/// Decompresses into a newly allocated byte buffer.
/// Returns an empty buffer for empty `input`. The result has no path for an allocation failure in Rust; all other errors are those of [decompress_slice_to_output_buffer].
pub fn decompress_slice_to_string(input: &[u8], model: &Shoco_Model) -> Result<Vec<u8>, Error> {
    if let Err(err) = validate_model(model) {
        return Err(err);
    }
    if input.is_empty() {
        return Ok(Vec::new());
    }

    let max_output_size = decompress_bound(input.len() as isize, model);
    if max_output_size < 0 {
        return Err(Error::Output_Too_Short);
    }
    let mut buf = vec![0u8; max_output_size as usize];

    let (length, result) = decompress_slice_to_output_buffer(input, &mut buf, model);
    if let Err(err) = result {
        return Err(err);
    }
    buf.truncate(length);
    return Ok(buf);
}

/// Compresses a byte slice into a caller-supplied buffer.
/// Returns the bytes written (also meaningful on error) and the result. `compress_bound(input.len())` gives a buffer size that always fits.
pub fn compress_string_to_buffer(
    input: &[u8],
    output: &mut [u8],
    model: &Shoco_Model,
) -> (usize, Result<(), Error>) {
    let mut inp: usize = 0;
    let inp_end: usize = input.len();
    let mut out: usize = 0;
    let out_end: usize = output.len();

    if let Err(err) = validate_model(model) {
        return (0, Err(err));
    }

    let indices_len = model.max_successor_n as usize + 1;
    let mut indices: Vec<i16> = vec![0; indices_len];

    let mut last_resort = false;

    'encode: while inp < inp_end {
        if last_resort {
            last_resort = false;

            if input[inp] & 0x80 == 0x80 {
                // Non-ASCII case: prefix a zero sentinel byte.
                if out + 2 > out_end {
                    return (out, Err(Error::Output_Too_Short));
                }
                output[out] = 0x00;
                out += 1;
            } else {
                // An ASCII byte.
                if out + 1 > out_end {
                    return (out, Err(Error::Output_Too_Short));
                }
            }
            output[out] = input[inp];
            out += 1;
            inp += 1;
            continue 'encode;
        }

        // Find the longest string of known successors.
        indices[0] = model.ids_by_character[input[inp] as usize];
        let mut last_chr_index = indices[0];

        if last_chr_index < 0 {
            last_resort = true;
            continue 'encode;
        }

        let rest = inp_end - inp;
        let mut n_consecutive: i8 = 1;
        while n_consecutive <= model.max_successor_n {
            if rest > 0 && n_consecutive as usize == rest {
                break;
            }

            let current_index =
                model.ids_by_character[input[inp + n_consecutive as usize] as usize];
            if current_index < 0 {
                break;
            }

            let bigram_index =
                last_chr_index as usize * model.character_count as usize + current_index as usize;
            let successor_index = model.successors_by_bigram[bigram_index];
            if successor_index < 0 {
                break;
            }

            indices[n_consecutive as usize] = successor_index as i16;
            last_chr_index = current_index;
            n_consecutive += 1;
        }

        if n_consecutive < 2 {
            last_resort = true;
            continue 'encode;
        }

        let pack_n = find_best_encoding(&indices, n_consecutive, model);
        if pack_n >= 0 {
            let pack = model.packs[pack_n as usize];
            if out + pack.bytes_packed as usize > out_end {
                return (out, Err(Error::Output_Too_Short));
            }

            let mut code: u32 = pack.word;
            let mut i: usize = 0;
            while i < pack.bytes_unpacked as usize {
                code |= (indices[i] as u32) << pack.offsets[i] as u32;
                i += 1;
            }

            // The code is assembled most-significant byte first; writing the big-endian representation avoids any endianness branch.
            let packed = code.to_be_bytes();
            let mut b: usize = 0;
            while b < pack.bytes_packed as usize {
                output[out + b] = packed[b];
                b += 1;
            }

            out += pack.bytes_packed as usize;
            inp += pack.bytes_unpacked as usize;
        } else {
            last_resort = true;
            continue 'encode;
        }
    }
    return (out, Ok(()));
}

/// Compresses a byte slice into a newly allocated byte buffer.
/// Returns an empty buffer for empty `input` after validating `model`. An allocation failure cannot be reported in Rust, so the remaining errors are those of [compress_string_to_buffer].
pub fn compress_string(input: &[u8], model: &Shoco_Model) -> Result<Vec<u8>, Error> {
    if let Err(err) = validate_model(model) {
        return Err(err);
    }
    if input.is_empty() {
        return Ok(Vec::new());
    }

    let max_output_size = compress_bound(input.len() as isize);
    if max_output_size < 0 {
        return Err(Error::Output_Too_Short);
    }
    let mut buf = vec![0u8; max_output_size as usize];

    let (length, result) = compress_string_to_buffer(input, &mut buf, model);
    if let Err(err) = result {
        return Err(err);
    }
    buf.truncate(length);
    return Ok(buf);
}

/// Convenience wrapper returning the default model for callers that want an explicitly typed reference.
pub fn default_model() -> &'static Shoco_Model {
    return &DEFAULT_MODEL;
}
