//! Appending, replacing, removing and renaming members in existing archives.

use crate::common::{
    Compress_General_Error, Entry_Options, Entry_Type, Error, File_Info, Filter, Filter_Choice,
    General_Error, Io_Error, Method, Range, Read_Options, SevenZ_Error, Writer_Options,
    UPDATE_SAVED_MAX,
};
use crate::crypto::{get_u32, zero_bytes};
use crate::deps::hash::crc32;
use crate::folder::{decode_folder, store_read};
use crate::format::{Coder_Kind, Folder, Streams};
use crate::io::{Seek_From, Shared_Stream, Stream};
use crate::reader::{self, open_from_stream, Reader};
use crate::writer::{
    add_file, close_writer, emit, entry_name, flush, folder_close, method_id, seek,
    write_entry_core, writer_ready, writer_setup, Coder_Setup, Filter_Pick, Open_Folder, Out_Coder,
    Out_File, Writer, Writer_Mode,
};

/// One slot in the update name table.
#[derive(Clone, Debug, Default)]
pub struct Update_Slot {
    /// Cleaned new path as bytes.
    pub name: String,
    /// Raw new path bytes as stored in header names.
    pub raw_name: Vec<u8>,
    /// Old item index, or -1 for a new member.
    pub item: i64,
    /// Previous slot index with the same name, or -1.
    pub next: i64,
    /// Whether the old member was removed.
    pub removed: bool,
    /// Whether the old member was renamed.
    pub renamed: bool,
}

/// Strips a leading `./` and trailing `/` from path bytes.
pub fn clean_member_path_bytes(path: &[u8]) -> Vec<u8> {
    let mut start: usize = 0;
    while start + 1 < path.len() && path[start] == b'.' && path[start + 1] == b'/' {
        start += 2;
        while start < path.len() && path[start] == b'/' {
            start += 1;
        }
    }
    let mut end = path.len();
    while end > start + 1 && path[end - 1] == b'/' {
        end -= 1;
    }
    return path[start..end].to_vec();
}

/// Returns the cleaned path as a lossless-if-UTF-8 string.
pub fn clean_member_path_string(path: &str) -> String {
    let cleaned = clean_member_path_bytes(path.as_bytes());
    return String::from_utf8_lossy(&cleaned).into_owned();
}

/// Normalizes the writer's current member name.
pub fn entry_path_bytes(sw: &mut Writer, path: &[u8]) -> Result<(), Error> {
    return entry_name(sw, path);
}

/// Checks whether a new name collides with an existing update member.
pub fn name_check(sw: &mut Writer, replace: bool) -> Result<(), Error> {
    if !is_update(sw) || sw.repacking {
        return Ok(());
    }
    let key = String::from_utf8_lossy(&clean_member_path_bytes(&sw.name)).into_owned();
    let found = sw.heads.get(&key).copied();
    if let Some(head) = found {
        if !replace {
            return Err(Error::General(General_Error::Exists));
        }
        if sw.mode != Writer_Mode::Update_Path {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
        if !all_old(sw, head) {
            return Err(Error::General(General_Error::Exists));
        }
    }
    return Ok(());
}

fn is_update(sw: &Writer) -> bool {
    return sw.mode == Writer_Mode::Update_Path || sw.mode == Writer_Mode::Update_Stream;
}

fn all_old(sw: &Writer, head: i64) -> bool {
    let mut i = head;
    while i >= 0 {
        let slot = &sw.slots[i as usize];
        if slot.item < 0 {
            return false;
        }
        i = slot.next;
    }
    return true;
}

/// Looks up the slot chain for an old member path.
pub fn old_head(sw: &Writer, want: &[u8]) -> Result<i64, Error> {
    let key = String::from_utf8_lossy(&clean_member_path_bytes(want)).into_owned();
    let head = match sw.heads.get(&key) {
        Some(value) => *value,
        None => return Err(Error::General(General_Error::Not_Found)),
    };
    if !all_old(sw, head) {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    return Ok(head);
}

pub(crate) fn slots_remove(sw: &mut Writer, name: &str, head: i64) {
    sw.heads.remove(name);
    let mut i = head;
    while i >= 0 {
        sw.slots[i as usize].removed = true;
        i = sw.slots[i as usize].next;
    }
    sw.modified = true;
    return;
}

fn slot_link(sw: &mut Writer, mut slot: Update_Slot) {
    let index = sw.slots.len() as i64;
    let found = sw.heads.get(&slot.name).copied();
    if let Some(head) = found {
        slot.next = head;
    }
    sw.slots.push(slot.clone());
    sw.heads.insert(slot.name, index);
    return;
}

/// Registers a newly added name in the update slot table.
pub fn name_register(sw: &mut Writer) -> Result<(), Error> {
    if !is_update(sw) || sw.repacking {
        return Ok(());
    }
    let raw = sw.name.clone();
    let name = String::from_utf8_lossy(&clean_member_path_bytes(&raw)).into_owned();
    let replaced = sw.heads.get(&name).copied();
    if let Some(head) = replaced {
        slots_remove(sw, &name, head);
    }
    slot_link(
        sw,
        Update_Slot {
            name,
            raw_name: raw,
            item: -1,
            next: -1,
            removed: false,
            renamed: false,
        },
    );
    return Ok(());
}

/// Removes all members with `path` at commit time.
pub fn remove_entry(sw: &mut Writer, path: &str) -> Result<(), Error> {
    match writer_ready(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if sw.mode != Writer_Mode::Update_Path {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let want = clean_member_path_bytes(path.as_bytes());
    let head = match old_head(sw, &want) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let key = String::from_utf8_lossy(&clean_member_path_bytes(&want)).into_owned();
    slots_remove(sw, &key, head);
    return Ok(());
}

/// Renames all members with `old_path` to `new_path` at commit time.
pub fn rename_entry(sw: &mut Writer, old_path: &str, new_path: &str) -> Result<(), Error> {
    match writer_ready(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if sw.mode != Writer_Mode::Update_Path {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    let want_bytes = clean_member_path_bytes(old_path.as_bytes());
    let want = String::from_utf8_lossy(&want_bytes).into_owned();
    let head = match old_head(sw, &want_bytes) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    match entry_name(sw, new_path.as_bytes()) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let target_bytes = clean_member_path_bytes(&sw.name);
    let target = String::from_utf8_lossy(&target_bytes).into_owned();
    if target == want {
        return Ok(());
    }
    if sw.heads.contains_key(&target) {
        return Err(Error::General(General_Error::Exists));
    }
    let mut k: i64 = head;
    while k >= 0 {
        let idx = k as usize;
        let slot = &mut sw.slots[idx];
        slot.raw_name = sw.name.clone();
        slot.name = String::from_utf8_lossy(&clean_member_path_bytes(&slot.raw_name)).into_owned();
        slot.renamed = true;
        k = slot.next;
    }
    let new_head_name = sw.slots[head as usize].name.clone();
    sw.heads.remove(&want);
    sw.heads.insert(new_head_name, head);
    sw.modified = true;
    return Ok(());
}

/// Adds an anti-item marker for `path`.
pub fn write_anti_item(sw: &mut Writer, path: &str, directory: bool) -> Result<(), Error> {
    match writer_ready(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match entry_name(sw, path.as_bytes()) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match name_check(sw, false) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    return add_file(
        sw,
        Out_File {
            is_anti: true,
            is_directory: directory,
            no_attributes: true,
            ..Out_File::default()
        },
    );
}

/// Begins the rollback journal or saved range snapshot before the first write.
pub fn journal_begin(sw: &mut Writer) -> Result<(), Error> {
    if !sw.guard || sw.journaled {
        return Ok(());
    }
    let mut ranges: Vec<Range> = Vec::new();
    let mut r0 = Range {
        offset: sw.start,
        data: vec![0u8; 32],
    };
    {
        let mut store = sw.old.store.borrow_mut();
        match store_read(&mut store, &mut r0.data, sw.start) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    ranges.push(r0);
    if sw.data_start < sw.old_length {
        let len = (sw.old_length - sw.data_start) as usize;
        let mut r1 = Range {
            offset: sw.data_start,
            data: vec![0u8; len],
        };
        let mut store = sw.old.store.borrow_mut();
        match store_read(&mut store, &mut r1.data, sw.data_start) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        ranges.push(r1);
    }
    if sw.mode == Writer_Mode::Update_Path {
        match crate::disk::disk_journal(sw, sw.old_length, sw.data_start, &ranges) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    sw.saved = ranges;
    sw.journaled = true;
    return Ok(());
}

/// Restores the archive to its pre-update state.
pub fn restore_original(sw: &mut Writer) -> Result<(), Error> {
    if !sw.journaled {
        return Ok(());
    }
    if sw.mode == Writer_Mode::Update_Path {
        let saved = sw.saved.clone();
        match crate::disk::disk_restore(sw, sw.old_length, &saved) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    } else {
        sw.guard = false;
        let saved = sw.saved.clone();
        let mut i: usize = 0;
        while i < saved.len() {
            let r = &saved[i];
            match seek(sw, r.offset) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
            match emit(sw, &r.data) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
            i += 1;
        }
        match flush(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    sw.journaled = false;
    return Ok(());
}

/// Starts appending to an existing archive stream.
pub fn update_from_stream(
    sw: &mut Writer,
    stream: Box<dyn Stream>,
    options: Writer_Options,
) -> Result<(), Error> {
    *sw = Writer::default();
    match crate::writer::check_writer_options(&options) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    sw.mode = Writer_Mode::Update_Stream;
    let shared = Shared_Stream::new(stream);
    let result = update_init(sw, shared, options);
    if result.is_err() {
        close_writer(sw);
    }
    return result;
}

/// Initializes an update writer sharing an existing archive stream.
pub fn update_init(
    sw: &mut Writer,
    shared: Shared_Stream,
    options: Writer_Options,
) -> Result<(), Error> {
    let mut read_options = options.options.clone();
    read_options.progress = None;
    let old_stream = shared.clone_handle();
    let old_result = open_from_stream_shared(
        &mut sw.old,
        shared.clone_handle(),
        read_options,
        Read_Options {
            password: options.password.clone(),
            max_key_derivations: 0,
        },
    );
    match old_result {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    match writer_setup(sw, shared, options) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    sw.options.no_sync = false;
    let packed: i64 = {
        let mut total: i64 = 0;
        let mut i: usize = 0;
        while i < sw.old.streams.pack_sizes.len() {
            total += sw.old.streams.pack_sizes[i];
            i += 1;
        }
        total
    };
    sw.start = sw.old.base;
    sw.old_length = sw.old.store.borrow().size;
    sw.end = sw.old_length;
    if packed > 0 && !sw.old.streams.pack_offsets.is_empty() {
        sw.pack_pos = sw.old.streams.pack_offsets[0] - sw.start - 32;
        sw.data_start = sw.old.streams.pack_offsets[0] + packed;
    } else {
        sw.pack_pos = sw.old_length - sw.start - 32;
        sw.data_start = sw.old_length;
    }
    if sw.mode == Writer_Mode::Update_Path && sw.old_length - sw.data_start > UPDATE_SAVED_MAX {
        sw.data_start = sw.old_length;
        sw.must_rewrite = true;
    }
    match seek(sw, sw.data_start) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let old_items_len = sw.old.items.len();
    let mut i: usize = 0;
    while i < old_items_len {
        let item = &sw.old.items[i];
        let name = clean_member_path_string(&item.path);
        slot_link(
            sw,
            Update_Slot {
                name,
                raw_name: Vec::new(),
                item: i as i64,
                next: -1,
                removed: false,
                renamed: false,
            },
        );
        i += 1;
    }
    sw.guard = true;
    sw.active = true;
    return Ok(());
}

fn open_from_stream_shared(
    old: &mut Reader,
    shared: Shared_Stream,
    _options: crate::common::Compress_Options,
    read_options: Read_Options,
) -> Result<(), Error> {
    let mut opts = crate::common::Compress_Options::default();
    opts.progress = None;
    return open_from_stream(old, Box::new(shared), opts, read_options);
}

/// Finishes an update archive.
pub fn commit_update(sw: &mut Writer) -> Result<(), Error> {
    if sw.folder.active {
        match folder_close(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    if sw.files.is_empty() && !sw.modified {
        match restore_original(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    } else if sw.modified || sw.must_rewrite {
        match commit_rewrite(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    } else {
        match commit_in_place(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    crate::disk::disk_close(sw);
    return Ok(());
}

fn commit_in_place(sw: &mut Writer) -> Result<(), Error> {
    match journal_begin(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    sw.kept.clear();
    let mut i: usize = 0;
    while i < sw.old.streams.folders.len() {
        sw.kept.push(i as i64);
        i += 1;
    }
    let mut files: Vec<Out_File> = Vec::new();
    let mut names: Vec<u8> = Vec::new();
    match update_files(sw, &mut files, &mut names, true) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let start = match crate::writer::write_header_parts_pub(sw, &files, &names) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let end = sw.offset;
    match flush(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if sw.mode == Writer_Mode::Update_Path {
        match crate::disk::disk_truncate(sw, end) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        sw.end = end;
    }
    match seek(sw, sw.start) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match emit(sw, &start) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match seek(sw, end) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match flush(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if sw.mode == Writer_Mode::Update_Path {
        match crate::disk::disk_settle(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    sw.journaled = false;
    return Ok(());
}

fn commit_rewrite(sw: &mut Writer) -> Result<(), Error> {
    let old_streams = sw.old.streams.clone();
    let old_items_len = sw.old.items.len();
    let mut survivors = vec![0i32; old_streams.folders.len()];
    let listen_len = if sw.slots.len() < old_items_len {
        sw.slots.len()
    } else {
        old_items_len
    };
    let mut si: usize = 0;
    while si < listen_len {
        let slot = &sw.slots[si];
        if !slot.removed && slot.item >= 0 {
            let item = sw.old.items[slot.item as usize].clone();
            if item.has_stream && item.folder >= 0 {
                survivors[item.folder as usize] += 1;
            }
        }
        si += 1;
    }
    sw.kept.clear();
    let mut fi: usize = 0;
    while fi < old_streams.folders.len() {
        if survivors[fi] > 0 && survivors[fi] as i64 == old_streams.folders[fi].stream_count {
            sw.kept.push(fi as i64);
        }
        fi += 1;
    }
    fi = 0;
    while fi < old_streams.folders.len() {
        if survivors[fi] > 0 && (survivors[fi] as i64) < old_streams.folders[fi].stream_count {
            match repack(sw, fi) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
        }
        fi += 1;
    }
    if sw.folder.active {
        match folder_close(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    let data_end = sw.offset;
    let original = match sw.stream.clone() {
        Some(value) => value,
        None => return Err(Error::Io(Io_Error::Unsupported)),
    };
    let rewritten = match crate::disk::disk_rewrite(sw) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    sw.stream = Some(rewritten);
    sw.guard = false;
    sw.offset = 0;
    sw.end = 0;
    sw.pack_pos = 0;
    let chunk = vec![0u8; 64 * 1024];
    match copy_out(sw, &original, 0, sw.start, &chunk) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let placeholder = [0u8; 32];
    match emit(sw, &placeholder) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let mut ki: usize = 0;
    while ki < sw.kept.len() {
        let index = sw.kept[ki] as usize;
        let f = &old_streams.folders[index];
        let first_pack = f.first_pack as usize;
        let offset = old_streams.pack_offsets[first_pack];
        match copy_out(sw, &original, offset, f.pack_size, &chunk) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        ki += 1;
    }
    if data_end > sw.data_start {
        match copy_out(
            sw,
            &original,
            sw.data_start,
            data_end - sw.data_start,
            &chunk,
        ) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    let mut files: Vec<Out_File> = Vec::new();
    let mut names: Vec<u8> = Vec::new();
    match update_files(sw, &mut files, &mut names, false) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let start = match crate::writer::write_header_parts_pub(sw, &files, &names) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let end = sw.offset;
    match seek(sw, sw.start) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match emit(sw, &start) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match seek(sw, end) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match flush(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match restore_original(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    return crate::disk::disk_publish(sw);
}

fn copy_out(
    sw: &mut Writer,
    src: &Shared_Stream,
    from: i64,
    count: i64,
    chunk: &[u8],
) -> Result<(), Error> {
    let mut done: i64 = 0;
    let mut source = src.clone_handle();
    while done < count {
        let mut n = count - done;
        if n > chunk.len() as i64 {
            n = chunk.len() as i64;
        }
        let mut buf = vec![0u8; n as usize];
        match crate::io::read_full_at(&mut source, &mut buf, from + done) {
            Ok(()) => {}
            Err(err) => return Err(Error::Io(err)),
        }
        match emit(sw, &buf) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        done += n;
    }
    return Ok(());
}

fn old_file(item: &crate::common::Entry) -> Out_File {
    let mut file = Out_File::default();
    file.size = item.size;
    match item.crc {
        Some(crc) => {
            file.crc = crc;
            file.no_crc = false;
        }
        None => {
            file.crc = 0;
            file.no_crc = true;
        }
    }
    match item.attributes {
        Some(attributes) => {
            file.attributes = attributes;
            file.no_attributes = false;
        }
        None => {
            file.attributes = 0;
            file.no_attributes = true;
        }
    }
    if let Some(value) = item.modification_time {
        file.modification_time = value;
    }
    if let Some(value) = item.creation_time {
        file.creation_time = value;
    }
    if let Some(value) = item.access_time {
        file.access_time = value;
    }
    file.has_stream = item.has_stream;
    file.is_directory = item.is_directory;
    file.is_anti = item.is_anti;
    return file;
}

fn update_files(
    sw: &mut Writer,
    files: &mut Vec<Out_File>,
    names: &mut Vec<u8>,
    all_old: bool,
) -> Result<(), Error> {
    let old_items = sw.old.items.clone();
    let folder_count = sw.old.streams.folders.len();
    let mut kept = vec![false; folder_count];
    let mut ki: usize = 0;
    while ki < sw.kept.len() {
        let idx = sw.kept[ki] as usize;
        if idx < folder_count {
            kept[idx] = true;
        }
        ki += 1;
    }
    let limit = if sw.slots.len() < old_items.len() {
        sw.slots.len()
    } else {
        old_items.len()
    };
    let mut si: usize = 0;
    while si < limit {
        let slot = sw.slots[si].clone();
        if slot.removed {
            si += 1;
            continue;
        }
        let item = &old_items[slot.item as usize];
        if !all_old && item.has_stream && !kept[item.folder as usize] {
            si += 1;
            continue;
        }
        files.push(old_file(item));
        if slot.renamed {
            crate::crypto::append_name(names, &slot.raw_name);
        } else {
            names.extend_from_slice(&item.raw_path);
            names.push(0);
            names.push(0);
        }
        si += 1;
    }
    let mut fi: usize = 0;
    while fi < sw.files.len() {
        files.push(sw.files[fi].clone());
        fi += 1;
    }
    names.extend_from_slice(&sw.names);
    return Ok(());
}

fn folder_entry(sw: &Writer, f: &Folder) -> (Entry_Options, Filter_Pick, bool) {
    let s = &sw.old.streams;
    let first_coder = f.first_coder as usize;
    let coder_count = f.coder_count as usize;
    let first_bind = f.first_bind as usize;
    let bind_count = f.bind_count as usize;
    let mut entry = Entry_Options::default();
    if f.encrypted {
        entry.password = Some(sw.password.clone());
    } else {
        entry.password = Some(String::new());
    }
    let mut main_index: i64 = -1;
    let mut index = f.unpack_coder;
    let mut steps: usize = 0;
    while steps < coder_count {
        if index < 0 || index >= coder_count as i64 {
            break;
        }
        let c = &s.coders[first_coder + index as usize];
        match c.kind {
            Coder_Kind::Copy
            | Coder_Kind::LZMA
            | Coder_Kind::LZMA2
            | Coder_Kind::PPMd
            | Coder_Kind::Deflate
            | Coder_Kind::Deflate64
            | Coder_Kind::BZip2 => {
                main_index = index;
                break;
            }
            Coder_Kind::Branch
            | Coder_Kind::Delta
            | Coder_Kind::Swap2
            | Coder_Kind::Swap4
            | Coder_Kind::BCJ2
            | Coder_Kind::AES
            | Coder_Kind::Unsupported => {}
        }
        let mut next: i64 = -1;
        let mut b: usize = 0;
        while b < bind_count {
            if s.bind_pairs[first_bind + b].in_index == c.first_in {
                next = s.bind_pairs[first_bind + b].out_index;
                break;
            }
            b += 1;
        }
        if next < 0 {
            break;
        }
        index = next;
        steps += 1;
    }
    if main_index < 0 || f.filters.count() > 1 {
        return (entry, Filter_Pick::default(), false);
    }
    let main = &s.coders[first_coder + main_index as usize];
    let props = &main.properties;
    match main.kind {
        Coder_Kind::Copy => {
            entry.method = Method::Store;
        }
        Coder_Kind::LZMA => {
            if props.len() < 5 || props[0] >= 9 * 5 * 5 {
                return (entry, Filter_Pick::default(), false);
            }
            let mut options =
                crate::deps::lzma::common::level_options(crate::deps::lzma::common::Level::Default);
            options.lc = props[0] % 9;
            options.lp = (props[0] / 9) % 5;
            options.pb = props[0] / 45;
            options.dict_size = max_u32(
                get_u32(&props[1..], 0),
                crate::deps::lzma::common::DICT_SIZE_MIN,
            );
            entry.method = Method::LZMA;
            entry.lzma = Some(options);
        }
        Coder_Kind::LZMA2 => {
            if props.len() < 1 || props[0] > 40 {
                return (entry, Filter_Pick::default(), false);
            }
            let mut options =
                crate::deps::lzma::common::level_options(crate::deps::lzma::common::Level::Default);
            options.lc = 3;
            options.lp = 0;
            options.pb = 2;
            let dict = if props[0] == 40 {
                u32::MAX
            } else {
                (2 | (props[0] & 1) as u32) << (props[0] as u32 / 2 + 11)
            };
            options.dict_size = max_u32(dict, crate::deps::lzma::common::DICT_SIZE_MIN);
            entry.method = Method::LZMA2;
            entry.lzma = Some(options);
        }
        Coder_Kind::PPMd => {
            if props.len() < 5 {
                return (entry, Filter_Pick::default(), false);
            }
            let mut properties = crate::deps::ppmd::common::level_properties(
                crate::deps::ppmd::common::Variant::H,
                crate::deps::ppmd::common::Level::Default,
                -1,
            );
            properties.order = props[0];
            properties.mem_size = get_u32(&props[1..], 0);
            entry.method = Method::PPMd_H;
            entry.ppmd = Some(properties);
        }
        Coder_Kind::BZip2 => {
            entry.method = Method::BZip2;
        }
        Coder_Kind::Deflate => {
            entry.method = Method::Deflate;
        }
        Coder_Kind::Deflate64 => {
            entry.method = Method::Deflate64;
        }
        Coder_Kind::Branch
        | Coder_Kind::Delta
        | Coder_Kind::Swap2
        | Coder_Kind::Swap4
        | Coder_Kind::BCJ2
        | Coder_Kind::AES
        | Coder_Kind::Unsupported => {
            return (entry, Filter_Pick::default(), false);
        }
    }
    let mut pick = Filter_Pick {
        filter: Filter_Choice::None,
        delta: 0,
        auto: false,
    };
    let filter_list = [
        Filter::Delta,
        Filter::BCJ_X86,
        Filter::BCJ_PPC,
        Filter::BCJ_IA64,
        Filter::BCJ_ARM,
        Filter::BCJ_ARMT,
        Filter::BCJ_SPARC,
        Filter::BCJ_ARM64,
        Filter::BCJ_RISCV,
        Filter::BCJ2,
        Filter::Swap2,
        Filter::Swap4,
    ];
    let mut fi: usize = 0;
    while fi < filter_list.len() {
        let flt = filter_list[fi];
        if f.filters.contains(flt) {
            match flt {
                Filter::Delta => {
                    pick.filter = Filter_Choice::Delta;
                    pick.delta = 1;
                    let mut c: usize = 0;
                    while c < coder_count {
                        let coder = &s.coders[first_coder + c];
                        if coder.kind == Coder_Kind::Delta && coder.properties.len() > 0 {
                            pick.delta = coder.properties[0] as i32 + 1;
                        }
                        c += 1;
                    }
                }
                Filter::BCJ_X86 => pick.filter = Filter_Choice::BCJ_X86,
                Filter::BCJ_PPC => pick.filter = Filter_Choice::BCJ_PPC,
                Filter::BCJ_IA64 => pick.filter = Filter_Choice::BCJ_IA64,
                Filter::BCJ_ARM => pick.filter = Filter_Choice::BCJ_ARM,
                Filter::BCJ_ARMT => pick.filter = Filter_Choice::BCJ_ARMT,
                Filter::BCJ_SPARC => pick.filter = Filter_Choice::BCJ_SPARC,
                Filter::BCJ_ARM64 => pick.filter = Filter_Choice::BCJ_ARM64,
                Filter::BCJ_RISCV => pick.filter = Filter_Choice::BCJ_RISCV,
                Filter::BCJ2 => pick.filter = Filter_Choice::BCJ2,
                Filter::Swap2 => pick.filter = Filter_Choice::Swap2,
                Filter::Swap4 => pick.filter = Filter_Choice::Swap4,
            }
        }
        fi += 1;
    }
    entry.filter = pick.filter;
    entry.delta_distance = pick.delta;
    return (entry, pick, true);
}

fn max_u32(a: u32, b: u32) -> u32 {
    if a > b {
        return a;
    }
    return b;
}

fn repack(sw: &mut Writer, index: usize) -> Result<(), Error> {
    let old_streams = sw.old.streams.clone();
    let f = old_streams.folders[index].clone();
    let entry_result = folder_entry(sw, &f);
    let entry = entry_result.0;
    let pick = entry_result.1;
    let own = entry_result.2;
    if sw.folder.active {
        match folder_close(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    let saved_options = sw.options.clone();
    sw.options.solid = true;
    sw.options.solid_size = i64::MAX;
    sw.options.solid_files = 0;
    sw.repacking = true;
    let decode_result = {
        let old = &sw.old;
        let mut store = old.store.borrow_mut();
        let mut keys = old.keys.borrow_mut();
        let opts = old.options.clone();
        decode_folder(
            &mut store,
            &old.streams,
            index,
            &opts,
            &mut keys,
            &old.password,
        )
    };
    if let Some(err) = decode_result.err {
        sw.options = saved_options;
        sw.repacking = false;
        return Err(err);
    }
    let decoded_data = decode_result.data;
    let old_items_len = sw.old.items.len();
    let listen_len = if sw.slots.len() < old_items_len {
        sw.slots.len()
    } else {
        old_items_len
    };
    let mut si: usize = 0;
    while si < listen_len {
        let slot = sw.slots[si].clone();
        if slot.removed || slot.item < 0 {
            si += 1;
            continue;
        }
        let item = sw.old.items[slot.item as usize].clone();
        if !item.has_stream || item.folder != index as i64 {
            si += 1;
            continue;
        }
        let mut fi = crate::reader::entry_info_pub(&sw.old, slot.item as usize);
        if slot.renamed {
            fi.path = String::from_utf8_lossy(&slot.raw_name).into_owned();
            fi.raw_path = slot.raw_name.clone();
        }
        let start = item.folder_offset;
        let end = start + item.size;
        let mut member_data: Vec<u8> = Vec::new();
        if start < decoded_data.len() as i64 {
            let mut stop = end;
            if stop > decoded_data.len() as i64 {
                stop = decoded_data.len() as i64;
            }
            if stop > start {
                member_data.extend_from_slice(&decoded_data[start as usize..stop as usize]);
            }
        }
        let result: Result<(), Error>;
        if fi.r#type == Entry_Type::Symlink {
            fi.link_target = String::from_utf8_lossy(&member_data).into_owned();
            result = write_entry_core(
                sw,
                fi,
                crate::common::Entry_Data::None,
                entry.clone(),
                if own { Some(pick) } else { None },
            );
        } else {
            fi.r#type = Entry_Type::Regular;
            result = write_entry_core(
                sw,
                fi,
                crate::common::Entry_Data::Bytes(&member_data),
                entry.clone(),
                if own { Some(pick) } else { None },
            );
        }
        match result {
            Ok(()) => {}
            Err(err) => {
                sw.options = saved_options;
                sw.repacking = false;
                return Err(err);
            }
        }
        let last = sw.files.len() - 1;
        let meta = old_file(&item);
        sw.files[last].attributes = meta.attributes;
        sw.files[last].no_attributes = meta.no_attributes;
        sw.files[last].modification_time = meta.modification_time;
        sw.files[last].creation_time = meta.creation_time;
        sw.files[last].access_time = meta.access_time;
        si += 1;
    }
    if sw.folder.active {
        match folder_close(sw) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    sw.options = saved_options;
    sw.repacking = false;
    return Ok(());
}

/// Opens an existing archive at a path to update in place.
pub fn update_from_path(sw: &mut Writer, path: &str, options: Writer_Options) -> Result<(), Error> {
    *sw = Writer::default();
    match crate::writer::check_writer_options(&options) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    sw.mode = Writer_Mode::Update_Path;
    let shared = match crate::disk::disk_update(sw, path) {
        Ok(value) => value,
        Err(err) => {
            close_writer(sw);
            return Err(err);
        }
    };
    let result = update_init(sw, shared, options);
    if result.is_err() {
        close_writer(sw);
    }
    return result;
}
