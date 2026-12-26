// Included by writer.rs: header building and commit plumbing.

fn put_id(buf: &mut Vec<u8>, id: Property_ID) {
    buf.push(id as u8);
    return;
}

fn put_number(buf: &mut Vec<u8>, value: u64) {
    let mut first: u8 = 0;
    let mut mask: u8 = 0x80;
    let mut count: usize = 0;
    while count < 8 {
        if value < (1u64 << (7 * (count + 1))) {
            first |= (value >> (8 * count)) as u8;
            break;
        }
        first |= mask;
        mask >>= 1;
        count += 1;
    }
    buf.push(first);
    let mut k: usize = 0;
    while k < count {
        buf.push((value >> (8 * k)) as u8);
        k += 1;
    }
    return;
}

fn put_u16_vec(buf: &mut Vec<u8>, v: u16) {
    buf.push(v as u8);
    buf.push((v >> 8) as u8);
    return;
}

fn put_u32_vec(buf: &mut Vec<u8>, v: u32) {
    buf.push(v as u8);
    buf.push((v >> 8) as u8);
    buf.push((v >> 16) as u8);
    buf.push((v >> 24) as u8);
    return;
}

fn put_u64_vec(buf: &mut Vec<u8>, v: u64) {
    put_u32_vec(buf, v as u32);
    put_u32_vec(buf, (v >> 32) as u32);
    return;
}

fn put_empty_bits(buf: &mut Vec<u8>, files: &[Out_File], id: Property_ID) {
    let mut empty: usize = 0;
    let mut i: usize = 0;
    while i < files.len() {
        if !files[i].has_stream {
            empty += 1;
        }
        i += 1;
    }
    put_id(buf, id);
    put_number(buf, ((empty + 7) / 8) as u64);
    let mut bits: u8 = 0;
    let mut mask: u8 = 0x80;
    i = 0;
    while i < files.len() {
        if !files[i].has_stream {
            let set = if id == Property_ID::Anti {
                files[i].is_anti
            } else {
                !files[i].is_directory
            };
            if set {
                bits |= mask;
            }
            mask >>= 1;
            if mask == 0 {
                buf.push(bits);
                bits = 0;
                mask = 0x80;
            }
        }
        i += 1;
    }
    if mask != 0x80 {
        buf.push(bits);
    }
    return;
}

fn put_times(buf: &mut Vec<u8>, files: &[Out_File], id: Property_ID) {
    let mut defined: usize = 0;
    let mut i: usize = 0;
    while i < files.len() {
        if file_time(&files[i], id) != 0 {
            defined += 1;
        }
        i += 1;
    }
    if defined == 0 {
        return;
    }
    let vector = if defined == files.len() {
        0
    } else {
        (files.len() + 7) / 8
    };
    put_id(buf, id);
    put_number(buf, (8 * defined + vector + 2) as u64);
    if vector == 0 {
        buf.push(1);
    } else {
        buf.push(0);
        let mut bits: u8 = 0;
        let mut mask: u8 = 0x80;
        i = 0;
        while i < files.len() {
            if file_time(&files[i], id) != 0 {
                bits |= mask;
            }
            mask >>= 1;
            if mask == 0 {
                buf.push(bits);
                bits = 0;
                mask = 0x80;
            }
            i += 1;
        }
        if mask != 0x80 {
            buf.push(bits);
        }
    }
    buf.push(0);
    i = 0;
    while i < files.len() {
        let t = file_time(&files[i], id);
        if t != 0 {
            put_u64_vec(buf, t);
        }
        i += 1;
    }
    return;
}

fn file_time(file: &Out_File, id: Property_ID) -> u64 {
    match id {
        Property_ID::Creation_Time => return file.creation_time,
        Property_ID::Access_Time => return file.access_time,
        Property_ID::End
        | Property_ID::Header
        | Property_ID::Archive_Properties
        | Property_ID::Additional_Streams
        | Property_ID::Main_Streams
        | Property_ID::Files_Info
        | Property_ID::Pack_Info
        | Property_ID::Unpack_Info
        | Property_ID::Substreams_Info
        | Property_ID::Size
        | Property_ID::CRC
        | Property_ID::Folder
        | Property_ID::Coders_Unpack_Size
        | Property_ID::Num_Unpack_Stream
        | Property_ID::Empty_Stream
        | Property_ID::Empty_File
        | Property_ID::Anti
        | Property_ID::Name
        | Property_ID::Modification_Time
        | Property_ID::Attributes
        | Property_ID::Comment
        | Property_ID::Encoded_Header
        | Property_ID::Start_Position
        | Property_ID::Dummy => return file.modification_time,
    }
}

fn put_coder(buf: &mut Vec<u8>, method: Method_ID, in_streams: i64, properties: &[u8]) {
    let id = method as u64;
    let mut size: usize = 1;
    while size < 8 && (id >> (8 * size)) != 0 {
        size += 1;
    }
    let mut flags = size as u8;
    if in_streams != 1 {
        flags |= 0x10;
    }
    if !properties.is_empty() {
        flags |= 0x20;
    }
    buf.push(flags);
    let mut k: usize = 0;
    while k < size {
        buf.push((id >> (8 * (size - 1 - k))) as u8);
        k += 1;
    }
    if in_streams != 1 {
        put_number(buf, in_streams as u64);
        put_number(buf, 1);
    }
    if !properties.is_empty() {
        put_number(buf, properties.len() as u64);
        buf.extend_from_slice(properties);
    }
    return;
}

fn put_old_folder(buf: &mut Vec<u8>, s: &Streams, f: &Folder) {
    put_number(buf, f.coder_count as u64);
    let first_coder = f.first_coder as usize;
    let mut i: usize = 0;
    while i < f.coder_count as usize {
        let c = &s.coders[first_coder + i];
        put_coder(buf, method_from_u64(c.id), c.in_streams, &c.properties);
        i += 1;
    }
    let first_bind = f.first_bind as usize;
    i = 0;
    while i < f.bind_count as usize {
        let b = &s.bind_pairs[first_bind + i];
        put_number(buf, b.in_index as u64);
        put_number(buf, b.out_index as u64);
        i += 1;
    }
    if f.packed_count > 1 {
        let first_packed = f.first_packed as usize;
        i = 0;
        while i < f.packed_count as usize {
            put_number(buf, s.packed[first_packed + i] as u64);
            i += 1;
        }
    }
    return;
}

fn method_from_u64(id: u64) -> Method_ID {
    if id == Method_ID::Copy as u64 {
        return Method_ID::Copy;
    }
    if id == Method_ID::Delta as u64 {
        return Method_ID::Delta;
    }
    if id == Method_ID::X86 as u64 {
        return Method_ID::X86;
    }
    if id == Method_ID::PPC as u64 {
        return Method_ID::PPC;
    }
    if id == Method_ID::IA64 as u64 {
        return Method_ID::IA64;
    }
    if id == Method_ID::ARM as u64 {
        return Method_ID::ARM;
    }
    if id == Method_ID::ARMT as u64 {
        return Method_ID::ARMT;
    }
    if id == Method_ID::SPARC as u64 {
        return Method_ID::SPARC;
    }
    if id == Method_ID::ARM64 as u64 {
        return Method_ID::ARM64;
    }
    if id == Method_ID::RISCV as u64 {
        return Method_ID::RISCV;
    }
    if id == Method_ID::LZMA2 as u64 {
        return Method_ID::LZMA2;
    }
    if id == Method_ID::Swap2 as u64 {
        return Method_ID::Swap2;
    }
    if id == Method_ID::Swap4 as u64 {
        return Method_ID::Swap4;
    }
    if id == Method_ID::LZMA as u64 {
        return Method_ID::LZMA;
    }
    if id == Method_ID::BCJ_X86 as u64 {
        return Method_ID::BCJ_X86;
    }
    if id == Method_ID::BCJ2 as u64 {
        return Method_ID::BCJ2;
    }
    if id == Method_ID::BCJ_PPC as u64 {
        return Method_ID::BCJ_PPC;
    }
    if id == Method_ID::BCJ_IA64 as u64 {
        return Method_ID::BCJ_IA64;
    }
    if id == Method_ID::BCJ_ARM as u64 {
        return Method_ID::BCJ_ARM;
    }
    if id == Method_ID::BCJ_ARMT as u64 {
        return Method_ID::BCJ_ARMT;
    }
    if id == Method_ID::BCJ_SPARC as u64 {
        return Method_ID::BCJ_SPARC;
    }
    if id == Method_ID::PPMd as u64 {
        return Method_ID::PPMd;
    }
    if id == Method_ID::Deflate as u64 {
        return Method_ID::Deflate;
    }
    if id == Method_ID::Deflate64 as u64 {
        return Method_ID::Deflate64;
    }
    if id == Method_ID::BZip2 as u64 {
        return Method_ID::BZip2;
    }
    if id == Method_ID::AES as u64 {
        return Method_ID::AES;
    }
    return Method_ID::Copy;
}

fn put_folder(
    buf: &mut Vec<u8>,
    folder: &Out_Folder,
    cipher: Option<&Out_Cipher>,
    kdf_power: i32,
    salt: &[u8],
) {
    let packs: usize = if folder.bcj2 { BCJ2_PACK_STREAMS } else { 1 };
    let mut shift: u64 = 0;
    let mut count = folder.coder_count as u64;
    let mut properties = [0u8; 2 + AES_SALT_MAX + 16];
    if cipher.is_some() {
        shift = packs as u64;
        count += packs as u64;
        put_number(buf, count);
        let mut p: usize = 0;
        while p < packs {
            let iv = &cipher.unwrap().ivs[p];
            let n = aes_properties(&mut properties, kdf_power, salt, iv);
            put_coder(buf, Method_ID::AES, 1, &properties[..n]);
            p += 1;
        }
    } else {
        put_number(buf, count);
    }
    let mut i: usize = 0;
    while i < folder.coder_count {
        let c = &folder.coders[i];
        put_coder(buf, c.id, c.in_streams, &c.properties[..c.properties_size]);
        i += 1;
    }
    let mut packed: [u64; BCJ2_PACK_STREAMS] = [2, 6, 1, 0];
    if folder.bcj2 {
        let bonds: [[u64; 2]; 3] = [[5, 0], [4, 1], [3, 2]];
        let mut b: usize = 0;
        while b < 3 {
            put_number(buf, bonds[b][0] + shift);
            put_number(buf, bonds[b][1] + shift);
            b += 1;
        }
    } else {
        packed[0] = 0;
        if folder.coder_count == 2 {
            put_number(buf, 1 + shift);
            put_number(buf, 0 + shift);
        }
    }
    if cipher.is_some() {
        let mut p: usize = 0;
        while p < packs {
            put_number(buf, packed[p] + shift);
            put_number(buf, p as u64);
            packed[p] = p as u64;
            p += 1;
        }
    }
    if packs > 1 {
        let mut k: usize = 0;
        while k < packs {
            put_number(buf, packed[k]);
            k += 1;
        }
    }
    return;
}

fn put_unpack_sizes(buf: &mut Vec<u8>, folder: &Out_Folder, cipher: Option<&Out_Cipher>) {
    if cipher.is_some() {
        let packs: usize = if folder.bcj2 { BCJ2_PACK_STREAMS } else { 1 };
        let mut i: usize = 0;
        while i < packs {
            put_number(buf, cipher.unwrap().unpack_sizes[i] as u64);
            i += 1;
        }
    }
    let mut i: usize = 0;
    while i < folder.coder_count {
        put_number(buf, folder.coders[i].unpack_size as u64);
        i += 1;
    }
    return;
}

fn header_encrypted(sw: &Writer) -> bool {
    return !sw.password.is_empty() && !sw.options.unencrypted_header;
}

fn build_header(sw: &mut Writer, files: &[Out_File], names: &[u8]) -> Result<(), Error> {
    let old = sw.old.streams.clone();
    let mut buf: Vec<u8> = Vec::new();
    let mut bound: usize = 256
        + 320 * sw.folders.len()
        + 240 * sw.ciphers.len()
        + 10 * sw.pack_sizes.len()
        + 52 * files.len()
        + names.len();
    let mut ki: usize = 0;
    while ki < sw.kept.len() {
        let index = sw.kept[ki] as usize;
        if index < old.folders.len() {
            let f = &old.folders[index];
            bound += 64
                + 20 * f.coder_count as usize
                + 20 * f.bind_count as usize
                + 20 * f.packed_count as usize;
            let mut ci: usize = 0;
            while ci < f.coder_count as usize {
                bound += old.coders[f.first_coder as usize + ci].properties.len();
                ci += 1;
            }
        }
        ki += 1;
    }
    buf.reserve(bound);
    put_id(&mut buf, Property_ID::Header);
    if !sw.kept.is_empty() || !sw.folders.is_empty() {
        let mut pack_count = sw.pack_sizes.len();
        let mut i: usize = 0;
        while i < sw.kept.len() {
            let index = sw.kept[i] as usize;
            if index < old.folders.len() {
                pack_count += old.folders[index].packed_count as usize;
            }
            i += 1;
        }
        put_id(&mut buf, Property_ID::Main_Streams);
        put_id(&mut buf, Property_ID::Pack_Info);
        put_number(&mut buf, sw.pack_pos as u64);
        put_number(&mut buf, pack_count as u64);
        put_id(&mut buf, Property_ID::Size);
        i = 0;
        while i < sw.kept.len() {
            let index = sw.kept[i] as usize;
            if index < old.folders.len() {
                let f = &old.folders[index];
                let mut k: usize = 0;
                while k < f.packed_count as usize {
                    let pos = f.first_pack as usize + k;
                    if pos < old.pack_sizes.len() {
                        put_number(&mut buf, old.pack_sizes[pos] as u64);
                    }
                    k += 1;
                }
            }
            i += 1;
        }
        i = 0;
        while i < sw.pack_sizes.len() {
            put_number(&mut buf, sw.pack_sizes[i] as u64);
            i += 1;
        }
        put_id(&mut buf, Property_ID::End);

        put_id(&mut buf, Property_ID::Unpack_Info);
        put_id(&mut buf, Property_ID::Folder);
        put_number(&mut buf, (sw.kept.len() + sw.folders.len()) as u64);
        buf.push(0);
        i = 0;
        while i < sw.kept.len() {
            let index = sw.kept[i] as usize;
            if index < old.folders.len() {
                put_old_folder(&mut buf, &old, &old.folders[index]);
            }
            i += 1;
        }
        let mut cipher_index: usize = 0;
        i = 0;
        while i < sw.folders.len() {
            let folder = &sw.folders[i];
            let mut cipher: Option<&Out_Cipher> = None;
            if folder.encrypted {
                if cipher_index < sw.ciphers.len() {
                    cipher = Some(&sw.ciphers[cipher_index]);
                }
                cipher_index += 1;
            }
            put_folder(&mut buf, folder, cipher, sw.kdf_power, &sw.salt);
            i += 1;
        }
        put_id(&mut buf, Property_ID::Coders_Unpack_Size);
        i = 0;
        while i < sw.kept.len() {
            let index = sw.kept[i] as usize;
            if index < old.folders.len() {
                let f = &old.folders[index];
                let mut k: usize = 0;
                while k < f.coder_count as usize {
                    put_number(
                        &mut buf,
                        old.coders[f.first_coder as usize + k].unpack_size as u64,
                    );
                    k += 1;
                }
            }
            i += 1;
        }
        cipher_index = 0;
        i = 0;
        while i < sw.folders.len() {
            let folder = &sw.folders[i];
            let mut cipher: Option<&Out_Cipher> = None;
            if folder.encrypted {
                if cipher_index < sw.ciphers.len() {
                    cipher = Some(&sw.ciphers[cipher_index]);
                }
                cipher_index += 1;
            }
            put_unpack_sizes(&mut buf, folder, cipher);
            i += 1;
        }
        put_id(&mut buf, Property_ID::End);

        put_id(&mut buf, Property_ID::Substreams_Info);
        let mut multiple = false;
        i = 0;
        while i < sw.kept.len() {
            let index = sw.kept[i] as usize;
            if index < old.folders.len() && old.folders[index].stream_count != 1 {
                multiple = true;
            }
            i += 1;
        }
        i = 0;
        while i < sw.folders.len() {
            if sw.folders[i].stream_count != 1 {
                multiple = true;
            }
            i += 1;
        }
        if multiple {
            put_id(&mut buf, Property_ID::Num_Unpack_Stream);
            i = 0;
            while i < sw.kept.len() {
                let index = sw.kept[i] as usize;
                if index < old.folders.len() {
                    put_number(&mut buf, old.folders[index].stream_count as u64);
                }
                i += 1;
            }
            i = 0;
            while i < sw.folders.len() {
                put_number(&mut buf, sw.folders[i].stream_count as u64);
                i += 1;
            }
            put_id(&mut buf, Property_ID::Size);
            let mut index: usize = 0;
            let total = sw.kept.len() + sw.folders.len();
            let mut k: usize = 0;
            while k < total {
                let count: i64;
                if k < sw.kept.len() {
                    let oi = sw.kept[k] as usize;
                    count = if oi < old.folders.len() {
                        old.folders[oi].stream_count
                    } else {
                        0
                    };
                } else {
                    count = sw.folders[k - sw.kept.len()].stream_count;
                }
                let mut j: i64 = 0;
                while j < count {
                    while index < files.len() && !files[index].has_stream {
                        index += 1;
                    }
                    if j + 1 < count && index < files.len() {
                        put_number(&mut buf, files[index].size as u64);
                    }
                    if index < files.len() {
                        index += 1;
                    }
                    j += 1;
                }
                k += 1;
            }
        }
        let mut streams_count: usize = 0;
        let mut digests: usize = 0;
        i = 0;
        while i < files.len() {
            if files[i].has_stream {
                streams_count += 1;
                if !files[i].no_crc {
                    digests += 1;
                }
            }
            i += 1;
        }
        if digests > 0 {
            put_id(&mut buf, Property_ID::CRC);
            if digests == streams_count {
                buf.push(1);
            } else {
                buf.push(0);
                let mut bits: u8 = 0;
                let mut mask: u8 = 0x80;
                i = 0;
                while i < files.len() {
                    if files[i].has_stream && !files[i].no_crc {
                        bits |= mask;
                    }
                    if files[i].has_stream {
                        mask >>= 1;
                        if mask == 0 {
                            buf.push(bits);
                            bits = 0;
                            mask = 0x80;
                        }
                    }
                    i += 1;
                }
                if mask != 0x80 {
                    buf.push(bits);
                }
            }
            i = 0;
            while i < files.len() {
                if files[i].has_stream && !files[i].no_crc {
                    put_u32_vec(&mut buf, files[i].crc);
                }
                i += 1;
            }
        }
        put_id(&mut buf, Property_ID::End);
        put_id(&mut buf, Property_ID::End);
    }

    put_id(&mut buf, Property_ID::Files_Info);
    put_number(&mut buf, files.len() as u64);
    let mut empty: usize = 0;
    let mut empty_files: usize = 0;
    let mut anti: usize = 0;
    let mut i: usize = 0;
    while i < files.len() {
        let f = &files[i];
        if !f.has_stream {
            empty += 1;
            if !f.is_directory {
                empty_files += 1;
            }
            if f.is_anti {
                anti += 1;
            }
        }
        i += 1;
    }
    if empty > 0 {
        put_id(&mut buf, Property_ID::Empty_Stream);
        put_number(&mut buf, ((files.len() + 7) / 8) as u64);
        let mut bits: u8 = 0;
        let mut mask: u8 = 0x80;
        i = 0;
        while i < files.len() {
            if !files[i].has_stream {
                bits |= mask;
            }
            mask >>= 1;
            if mask == 0 {
                buf.push(bits);
                bits = 0;
                mask = 0x80;
            }
            i += 1;
        }
        if mask != 0x80 {
            buf.push(bits);
        }
        if empty_files > 0 {
            put_empty_bits(&mut buf, files, Property_ID::Empty_File);
        }
        if anti > 0 {
            put_empty_bits(&mut buf, files, Property_ID::Anti);
        }
    }
    put_id(&mut buf, Property_ID::Name);
    put_number(&mut buf, (names.len() + 1) as u64);
    buf.push(0);
    buf.extend_from_slice(names);
    put_times(&mut buf, files, Property_ID::Creation_Time);
    put_times(&mut buf, files, Property_ID::Access_Time);
    put_times(&mut buf, files, Property_ID::Modification_Time);

    let mut attributes_count: usize = 0;
    i = 0;
    while i < files.len() {
        if !files[i].no_attributes {
            attributes_count += 1;
        }
        i += 1;
    }
    if attributes_count > 0 {
        let vector = if attributes_count == files.len() {
            0
        } else {
            (files.len() + 7) / 8
        };
        put_id(&mut buf, Property_ID::Attributes);
        put_number(&mut buf, (4 * attributes_count + vector + 2) as u64);
        if vector == 0 {
            buf.push(1);
        } else {
            buf.push(0);
            let mut bits: u8 = 0;
            let mut mask: u8 = 0x80;
            i = 0;
            while i < files.len() {
                if !files[i].no_attributes {
                    bits |= mask;
                }
                mask >>= 1;
                if mask == 0 {
                    buf.push(bits);
                    bits = 0;
                    mask = 0x80;
                }
                i += 1;
            }
            if mask != 0x80 {
                buf.push(bits);
            }
        }
        buf.push(0);
        i = 0;
        while i < files.len() {
            if !files[i].no_attributes {
                put_u32_vec(&mut buf, files[i].attributes);
            }
            i += 1;
        }
    }
    put_id(&mut buf, Property_ID::End);
    put_id(&mut buf, Property_ID::End);
    sw.header = buf;
    return Ok(());
}

fn header_lzma_options() -> lz_common::Options {
    let mut options = lz_common::Options::default();
    options.lc = 3;
    options.lp = 0;
    options.pb = 2;
    options.dict_size = 1 << 20;
    options.nice_len = 273;
    options.match_finder = lz_common::Match_Finder_Kind::BT2;
    return options;
}

fn encode_header(sw: &mut Writer) -> Result<(), Error> {
    let original: Vec<u8> = sw.header.clone();
    let crc = crc32::crc32(&original, 0);
    let size = original.len();
    let pack_pos = sw.offset - sw.start - SIGNATURE_HEADER_SIZE;
    let mut folder = Out_Folder::default();
    folder.coder_count = 1;
    let main_index = 0usize;
    let data: Vec<u8>;
    if !sw.options.plain_header {
        let mut packed: Vec<u8> = Vec::new();
        let opts = lz_io::Compress_Options::default();
        let props = match lz_compress::compress_raw_to_dynamic(
            &mut packed,
            &original,
            header_lzma_options(),
            opts,
        ) {
            Ok(v) => v,
            Err(err) => return Err(map_lzma_error(err)),
        };
        let encoded = lz_common::encode_properties(props);
        folder.coders[main_index].id = Method_ID::LZMA;
        folder.coders[main_index].in_streams = 1;
        let mut i: usize = 0;
        while i < 5 {
            folder.coders[main_index].properties[i] = encoded[i];
            i += 1;
        }
        folder.coders[main_index].properties_size = 5;
        data = packed;
    } else {
        folder.coders[main_index].id = Method_ID::Copy;
        folder.coders[main_index].in_streams = 1;
        data = original.clone();
    }
    folder.coders[main_index].unpack_size = size as i64;
    let mut pack_size = data.len() as i64;
    let mut ciphered = Out_Cipher::default();
    let mut has_cipher = false;
    if header_encrypted(sw) {
        let password = sw.password.clone();
        let mut key = [0u8; AES_KEY_SIZE];
        match writer_key(sw, &password, &mut key) { Ok(_) => {}, Err(err) => return Err(err) };
        rand_bytes(&mut ciphered.ivs[0]);
        let mut iv = ciphered.ivs[0];
        let ciphertext = cbc_encrypt_packed(&key, &mut iv, &data);
        zero_bytes(&mut key);
        ciphered.unpack_sizes[0] = data.len() as i64;
        pack_size = ciphertext.len() as i64;
        folder.encrypted = true;
        has_cipher = true;
        match emit(sw, &ciphertext) { Ok(_) => {}, Err(err) => return Err(err) };
    } else {
        match emit(sw, &data) { Ok(_) => {}, Err(err) => return Err(err) };
    }
    let mut buf: Vec<u8> = Vec::new();
    buf.reserve(256);
    put_id(&mut buf, Property_ID::Encoded_Header);
    put_id(&mut buf, Property_ID::Pack_Info);
    put_number(&mut buf, pack_pos as u64);
    put_number(&mut buf, 1);
    put_id(&mut buf, Property_ID::Size);
    put_number(&mut buf, pack_size as u64);
    put_id(&mut buf, Property_ID::End);
    put_id(&mut buf, Property_ID::Unpack_Info);
    put_id(&mut buf, Property_ID::Folder);
    put_number(&mut buf, 1);
    buf.push(0);
    let cipher_ref = if has_cipher { Some(&ciphered) } else { None };
    put_folder(&mut buf, &folder, cipher_ref, sw.kdf_power, &sw.salt);
    put_id(&mut buf, Property_ID::Coders_Unpack_Size);
    put_unpack_sizes(&mut buf, &folder, cipher_ref);
    put_id(&mut buf, Property_ID::CRC);
    buf.push(1);
    put_u32_vec(&mut buf, crc);
    put_id(&mut buf, Property_ID::End);
    put_id(&mut buf, Property_ID::End);
    sw.header = buf;
    return Ok(());
}

fn write_header(sw: &mut Writer) -> Result<[u8; 32], Error> {
    let files = sw.files.clone();
    let names = sw.names.clone();
    return write_header_parts(sw, &files, &names);
}

fn write_header_parts(sw: &mut Writer, files: &[Out_File], names: &[u8]) -> Result<[u8; 32], Error> {
    let mut next_offset: i64 = 0;
    let mut next_size: i64 = 0;
    let mut next_crc: u32 = 0;
    if !files.is_empty() {
        match build_header(sw, files, names) { Ok(_) => {}, Err(err) => return Err(err) };
        if !sw.options.plain_header || header_encrypted(sw) {
            match encode_header(sw) { Ok(_) => {}, Err(err) => return Err(err) };
        }
        next_offset = sw.offset - sw.start - SIGNATURE_HEADER_SIZE;
        next_size = sw.header.len() as i64;
        let header_bytes = sw.header.clone();
        next_crc = crc32::crc32(&header_bytes, 0);
        match emit(sw, &header_bytes) { Ok(_) => {}, Err(err) => return Err(err) };
    }
    return Ok(start_header(next_offset, next_size, next_crc));
}

fn start_header(next_offset: i64, next_size: i64, next_crc: u32) -> [u8; 32] {
    let mut h = [0u8; 32];
    let mut i: usize = 0;
    while i < SIGNATURE.len() {
        h[i] = SIGNATURE[i];
        i += 1;
    }
    h[6] = crate::format::VERSION_MAJOR;
    h[7] = crate::format::VERSION_MINOR;
    i = 0;
    while i < 8 {
        h[12 + i] = ((next_offset as u64) >> (8 * i)) as u8;
        h[20 + i] = ((next_size as u64) >> (8 * i)) as u8;
        i += 1;
    }
    i = 0;
    while i < 4 {
        h[28 + i] = (next_crc >> (8 * i)) as u8;
        i += 1;
    }
    let crc = crc32::crc32(&h[12..], 0);
    i = 0;
    while i < 4 {
        h[8 + i] = (crc >> (8 * i)) as u8;
        i += 1;
    }
    return h;
}

/// Finishes the archive header and publishes path writers.
pub fn commit(sw: &mut Writer) -> Result<(), Error> {
    if sw.committed {
        return Ok(());
    }
    match writer_ready(sw) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match crate::vfs::flush_writer(sw) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    let result = commit_inner(sw);
    match result {
        Ok(()) => {}
        Err(err) => {
            sw.err = Some(err);
            return Err(err);
        }
    }
    sw.committed = true;
    crate::vfs::close_writer_vfs(sw);
    return Ok(());
}

fn commit_inner(sw: &mut Writer) -> Result<(), Error> {
    match sw.mode {
        Writer_Mode::Stream => {
            match commit_archive(sw) { Ok(_) => {}, Err(err) => return Err(err) };
        }
        Writer_Mode::Create_Path => {
            match commit_archive(sw) { Ok(_) => {}, Err(err) => return Err(err) };
            match crate::disk::disk_publish(sw) { Ok(_) => {}, Err(err) => return Err(err) };
        }
        Writer_Mode::Update_Stream | Writer_Mode::Update_Path => {
            match crate::update::commit_update(sw) { Ok(_) => {}, Err(err) => return Err(err) };
        }
    }
    return Ok(());
}

fn commit_archive(sw: &mut Writer) -> Result<(), Error> {
    if sw.folder.active {
        match folder_close(sw) { Ok(_) => {}, Err(err) => return Err(err) };
    }
    let start = match write_header(sw) { Ok(value) => value, Err(err) => return Err(err) };
    let end = sw.offset;
    match seek(sw, sw.start) { Ok(_) => {}, Err(err) => return Err(err) };
    match emit(sw, &start) { Ok(_) => {}, Err(err) => return Err(err) };
    match seek(sw, end) { Ok(_) => {}, Err(err) => return Err(err) };
    match flush(sw) { Ok(_) => {}, Err(err) => return Err(err) };
    return Ok(());
}

/// Closes a writer, rolling back an uncommitted update and removing temp files.
pub fn close_writer(sw: &mut Writer) {
    crate::vfs::close_writer_vfs(sw);
    if sw.active && !sw.committed {
        let _ = crate::update::restore_original(sw);
    }
    crate::disk::disk_close(sw);
    if sw.mode == Writer_Mode::Update_Path || sw.mode == Writer_Mode::Update_Stream {
        crate::reader::close_reader(&mut sw.old);
    }
    folder_destroy(sw);
    zero_bytes(&mut sw.password.as_bytes().to_vec());
    zero_bytes(&mut sw.salt);
    sw.keys.destroy();
    sw.pack_sizes.clear();
    sw.folders.clear();
    sw.files.clear();
    sw.names.clear();
    sw.name.clear();
    sw.header.clear();
    sw.head.clear();
    sw.chunk.clear();
    sw.ciphers.clear();
    sw.saved.clear();
    sw.kept.clear();
    sw.slots.clear();
    sw.heads.clear();
    sw.stream = None;
    sw.disk = None;
    sw.active = false;
    sw.password.clear();
    sw.err = None;
    return;
}


/// Exposes header writing with explicit file/name tables to updates.
pub(crate) fn write_header_parts_pub(
    sw: &mut Writer,
    files: &[Out_File],
    names: &[u8],
) -> Result<[u8; 32], Error> {
    return write_header_parts(sw, files, names);
}


/// Starts a new archive at a path in its temp sidecar.
pub fn create_from_path(
    sw: &mut Writer,
    path: &str,
    options: Writer_Options,
) -> Result<(), Error> {
    *sw = Writer::default();
    match crate::writer::check_writer_options(&options) { Ok(_) => {}, Err(err) => return Err(err) };
    sw.mode = Writer_Mode::Create_Path;
    let shared = match crate::disk::disk_create(sw, path, options.no_sync) {
        Ok(value) => value,
        Err(err) => {
            close_writer(sw);
            return Err(err);
        }
    };
    let result = writer_init(sw, shared, options);
    if result.is_err() {
        close_writer(sw);
    }
    return result;
}
