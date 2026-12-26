//! 7z archive writing, folder encoding and option resolution.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::common::{
    Compress_General_Error, Compress_Options, Entry_Data, Entry_Options, Entry_Type, Error,
    File_Info, Filter, Filter_Choice, General_Error, Io_Error, Method, Progress, Read_Options,
    SevenZ_Error, Solid_Order, Time, Writer_Options, AES_POWER_DEFAULT, AES_POWER_MAX, DOS_ARCHIVE,
    DOS_DIRECTORY, DOS_READ_ONLY, LINK_TARGET_MAX, TEMP_SUFFIX, UNIX_DIRECTORY,
    UNIX_PERMISSION_MASK, UNIX_REGULAR, UNIX_TYPE_MASK,
};
use crate::crypto::{
    aes_key, aes_properties, append_name, cbc_encrypt_packed, get_u16, get_u32, rand_bytes,
    zero_bytes, Key_Cache, AES_BLOCK_SIZE, AES_KEY_SIZE, AES_SALT_MAX,
};
use crate::deps::bzip2::common as bz_common;
use crate::deps::bzip2::compress as bz_compress;
use crate::deps::deflate::common as df_common;
use crate::deps::deflate::compress as df_compress;
use crate::deps::deflate::deflate as df_deflate;
use crate::deps::filters::bcj2 as flt_bcj2;
use crate::deps::filters::branch as flt_branch;
use crate::deps::filters::common as flt_common;
use crate::deps::filters::delta as flt_delta;
use crate::deps::filters::swap as flt_swap;
use crate::deps::hash::crc32;
use crate::deps::lzma::common as lz_common;
use crate::deps::lzma::compress as lz_compress;
use crate::deps::lzma::errors as lz_errors;
use crate::deps::lzma::io as lz_io;
use crate::deps::ppmd::common as pp_common;
use crate::deps::ppmd::encoder as pp_encoder;
use crate::folder::{
    bcj2_chunk, bzip2_codec_options, deflate_codec_options, folder_memory, lzma_codec_options,
    map_bzip2_error, map_deflate_error, map_filter_error, map_lzma_error, map_ppmd_error,
    ppmd_codec_options, to_isize,
};
use crate::format::{
    branch_arch, coder_kind, kind_method, Folder, Method_ID, Property_ID, Streams,
    BCJ2_PACK_STREAMS, CODER_PROPERTIES_MAX, FILTER_BUFFER_SIZE, LZMA2_CHUNK_MAX, LZMA2_CHUNK_MIN,
    SIGNATURE, SIGNATURE_HEADER_SIZE, SOLID_SIZE_LZMA2_MAX, SOLID_SIZE_MAX, SOLID_SIZE_MIN,
    WRITER_CODERS_MAX,
};
use crate::io::{write_full, Shared_Stream, Stream};
use crate::reader::{open_from_stream, Reader};
use crate::update::{
    clean_member_path_bytes, clean_member_path_string, entry_path_bytes, name_check, name_register,
    old_head, Update_Slot,
};

///
pub const ZERO_READS_MAX: u32 = 100;
/// The largest sniffed file head used for filter selection.
pub const SNIFF_SIZE: usize = 1 << 14;
/// Copy chunk size for writer reads and scratch.
pub const COPY_CHUNK_SIZE: usize = 64 * 1024;
/// Maximum number of solid/runtime settings.
pub const SFX_CHUNK_SIZE: i64 = 64 * 1024;
/// Minimum encoded header depth.
pub const HEADER_DEPTH_MAX: i32 = 4;
/// Raw key power marker.
pub const AES_POWER_RAW: i32 = 0x3F;
/// Size of a FILETIME epoch delta.
pub const NTFS_EPOCH_DELTA: i64 = 116_444_736_000_000_000;

/// The mode a writer was opened in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writer_Mode {
    /// Writing a new archive to a stream.
    Stream,
    /// Writing a new archive to a path via a temp file.
    Create_Path,
    /// Updating an archive on a stream in place.
    Update_Stream,
    /// Updating an archive at a path.
    Update_Path,
}

/// Resolved per-folder coder settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Coder_Setup {
    /// Compression method.
    pub method: Method,
    /// Clamped level.
    pub level: i32,
    /// LZMA options.
    pub lzma: lz_common::Options,
    /// PPMd properties.
    pub ppmd: pp_common::Properties,
    /// Whether LZMA options came explicitly from the caller.
    pub lzma_set: bool,
    /// Whether PPMd properties came explicitly from the caller.
    pub ppmd_set: bool,
    /// Chosen filter.
    pub filter: Filter_Choice,
    /// Delta distance.
    pub delta: i32,
}

impl Default for Coder_Setup {
    fn default() -> Self {
        return Coder_Setup {
            method: Method::LZMA2,
            level: lz_common::Level::Default as i32,
            lzma: lz_common::Options::default(),
            ppmd: pp_common::Properties::default(),
            lzma_set: false,
            ppmd_set: false,
            filter: Filter_Choice::None,
            delta: 0,
        };
    }
}

/// A picked filter and delta distance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filter_Pick {
    /// Filter choice.
    pub filter: Filter_Choice,
    /// Delta distance.
    pub delta: i32,
    /// Whether the filter was automatically chosen from the data.
    pub auto: bool,
}

/// A coder descriptor in a folder being written.
#[derive(Clone, Copy, Debug)]
pub struct Out_Coder {
    /// Method identifier.
    pub id: Method_ID,
    /// Number of input streams.
    pub in_streams: i64,
    /// Properties bytes.
    pub properties: [u8; CODER_PROPERTIES_MAX],
    /// Number of property bytes used.
    pub properties_size: usize,
    /// Unpacked size.
    pub unpack_size: i64,
}

impl Default for Out_Coder {
    fn default() -> Self {
        return Out_Coder {
            id: Method_ID::Copy,
            in_streams: 1,
            properties: [0u8; CODER_PROPERTIES_MAX],
            properties_size: 0,
            unpack_size: 0,
        };
    }
}

/// A folder descriptor being assembled or already written.
#[derive(Clone, Debug, Default)]
pub struct Out_Folder {
    /// Coders in this folder.
    pub coders: [Out_Coder; WRITER_CODERS_MAX],
    /// Number of coders used.
    pub coder_count: usize,
    /// Whether the folder uses BCJ2's four streams.
    pub bcj2: bool,
    /// Whether the folder is encrypted.
    pub encrypted: bool,
    /// Number of substreams in the folder.
    pub stream_count: i64,
}

/// Per-stream IV and plaintext sizes for an encrypted folder.
#[derive(Clone, Copy, Debug, Default)]
pub struct Out_Cipher {
    /// IVs for up to four packed streams.
    pub ivs: [[u8; AES_BLOCK_SIZE]; BCJ2_PACK_STREAMS],
    /// Plaintext lengths for each packed stream.
    pub unpack_sizes: [i64; BCJ2_PACK_STREAMS],
}

/// A member descriptor stored in the writer's file list.
#[derive(Clone, Debug, Default)]
pub struct Out_File {
    /// Uncompressed size.
    pub size: i64,
    /// Data CRC-32.
    pub crc: u32,
    /// Encoded attributes (DOS plus Unix extension).
    pub attributes: u32,
    /// Modification FILETIME.
    pub modification_time: u64,
    /// Creation FILETIME.
    pub creation_time: u64,
    /// Access FILETIME.
    pub access_time: u64,
    /// Whether the member has data.
    pub has_stream: bool,
    /// Whether the member is a directory.
    pub is_directory: bool,
    /// Whether the member is an anti-item.
    pub is_anti: bool,
    /// Whether attributes are omitted.
    pub no_attributes: bool,
    /// Whether CRC is omitted.
    pub no_crc: bool,
}

/// An open folder collecting data before compression.
#[derive(Clone, Debug)]
pub struct Open_Folder {
    /// Whether the folder is open.
    pub active: bool,
    /// Coder setup.
    pub setup: Coder_Setup,
    /// Folder descriptor.
    pub folder: Out_Folder,
    /// Solid block data limit.
    pub limit: i64,
    /// Number of files in the folder.
    pub files: i64,
    /// Uncompressed bytes so far.
    pub unpack: i64,
    /// Collected uncompressed bytes.
    pub data: Vec<u8>,
    /// Whether an alignment broke the solid block.
    pub broken: bool,
    /// Whether encrypted.
    pub encrypted: bool,
    /// AES key.
    pub key: [u8; AES_KEY_SIZE],
    /// Cipher metadata.
    pub ciphered: Out_Cipher,
    /// BCJ2 output bytes count.
    pub bcj2_in: i64,
}

impl Default for Open_Folder {
    fn default() -> Self {
        return Open_Folder {
            active: false,
            setup: Coder_Setup::default(),
            folder: Out_Folder::default(),
            limit: 0,
            files: 0,
            unpack: 0,
            data: Vec::new(),
            broken: false,
            encrypted: false,
            key: [0u8; AES_KEY_SIZE],
            ciphered: Out_Cipher::default(),
            bcj2_in: 0,
        };
    }
}

/// A source of bytes for one written member.
struct Source<'a> {
    data: Option<&'a [u8]>,
    reader: Option<&'a mut dyn Stream>,
    position: usize,
    eof: bool,
}

impl<'a> Source<'a> {
    fn memory(data: &'a [u8]) -> Source<'a> {
        return Source {
            data: Some(data),
            reader: None,
            position: 0,
            eof: false,
        };
    }

    fn stream(reader: &'a mut dyn Stream) -> Source<'a> {
        return Source {
            data: None,
            reader: Some(reader),
            position: 0,
            eof: false,
        };
    }
}

/// A writer creating or updating a 7z archive.
pub struct Writer {
    /// Writer options.
    pub options: Writer_Options,
    /// Output stream.
    pub stream: Option<Shared_Stream>,
    /// Archive start offset in the stream.
    pub start: i64,
    /// Current write offset.
    pub offset: i64,
    /// High-water offset.
    pub end: i64,
    /// Packed sizes of folders written so far.
    pub pack_sizes: Vec<i64>,
    /// Folders written so far.
    pub folders: Vec<Out_Folder>,
    /// Files written so far.
    pub files: Vec<Out_File>,
    /// Encoded UTF-16LE names of files.
    pub names: Vec<u8>,
    /// Current cleaned member name bytes.
    pub name: Vec<u8>,
    /// Header bytes.
    pub header: Vec<u8>,
    /// Scratch read head.
    pub head: Vec<u8>,
    /// Scratch read chunk.
    pub chunk: Vec<u8>,
    /// Current open folder.
    pub folder: Open_Folder,
    /// Writer password.
    pub password: String,
    /// Derivation power.
    pub kdf_power: i32,
    /// Archive salt.
    pub salt: [u8; AES_SALT_MAX],
    /// Whether the salt was generated.
    pub salted: bool,
    /// Writer key cache.
    pub keys: Key_Cache,
    /// Per-folder ciphers.
    pub ciphers: Vec<Out_Cipher>,
    /// Total logical bytes added.
    pub archive_in: i64,
    /// Sticky error.
    pub err: Option<Error>,
    /// Whether commit has run.
    pub committed: bool,
    /// Whether the writer is active.
    pub active: bool,
    /// Writer mode.
    pub mode: Writer_Mode,
    /// Pack position relative to the archive start for header building.
    pub pack_pos: i64,
    /// Old archive reader for updates.
    pub old: Reader,
    /// Old archive length.
    pub old_length: i64,
    /// Offset where appended update data started.
    pub data_start: i64,
    /// Saved ranges for rollback.
    pub saved: Vec<crate::common::Range>,
    /// Folder indices kept unchanged during a rewrite.
    pub kept: Vec<i64>,
    /// Update slot table.
    pub slots: Vec<Update_Slot>,
    /// Map from cleaned path to first slot index.
    pub heads: HashMap<String, i64>,
    /// Whether writing must be journaled.
    pub guard: bool,
    /// Whether a journal or saved ranges exist.
    pub journaled: bool,
    /// Whether entries changed for rewrite.
    pub modified: bool,
    /// Whether an update must rewrite rather than append.
    pub must_rewrite: bool,
    /// Whether repacking a solid folder.
    pub repacking: bool,
    /// Path-backed disk state for path creates/updates.
    pub disk: Option<crate::disk::Disk>,
    /// Optional VFS root state exposed by `writer_to_file`.
    pub vfs: Option<Rc<RefCell<crate::vfs::Vfs_State>>>,
}

impl Default for Writer {
    fn default() -> Self {
        return Writer {
            options: Writer_Options::default(),
            stream: None,
            start: 0,
            offset: 0,
            end: 0,
            pack_sizes: Vec::new(),
            folders: Vec::new(),
            files: Vec::new(),
            names: Vec::new(),
            name: Vec::new(),
            header: Vec::new(),
            head: Vec::new(),
            chunk: Vec::new(),
            folder: Open_Folder::default(),
            password: String::new(),
            kdf_power: AES_POWER_DEFAULT,
            salt: [0u8; AES_SALT_MAX],
            salted: false,
            keys: Key_Cache::default(),
            ciphers: Vec::new(),
            archive_in: 0,
            err: None,
            committed: false,
            active: false,
            mode: Writer_Mode::Stream,
            pack_pos: 0,
            old: Reader::default(),
            old_length: 0,
            data_start: 0,
            saved: Vec::new(),
            kept: Vec::new(),
            slots: Vec::new(),
            heads: HashMap::new(),
            guard: false,
            journaled: false,
            modified: false,
            must_rewrite: false,
            repacking: false,
            disk: None,
            vfs: None,
        };
    }
}

fn fail(err: Error) -> Result<(), Error> {
    return Err(err);
}

/// Checks writer options before opening a writer.
pub fn check_writer_options(options: &Writer_Options) -> Result<(), Error> {
    let o = &options.options;
    if o.progress_interval < 0 || o.max_memory < 0 || o.max_output_size < 0 || o.chunk_size < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    if options.solid_size < 0 || options.solid_files < 0 {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    if options.kdf_power < 0 || options.kdf_power > AES_POWER_MAX {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    match check_password(&options.password, options.deterministic) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let _ = match resolve(options, &Entry_Options::default()) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    return Ok(());
}

/// Validates a password against deterministic mode.
pub fn check_password(password: &str, deterministic: bool) -> Result<(), Error> {
    if password.is_empty() {
        return Ok(());
    }
    if deterministic {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    return Ok(());
}

/// Resolves an entry's password against the writer's default.
pub fn entry_password(
    entry: &Option<String>,
    default_password: &str,
    deterministic: bool,
) -> Result<String, Error> {
    let result = match entry {
        Some(value) => value.clone(),
        None => default_password.to_string(),
    };
    match check_password(&result, deterministic) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    return Ok(result);
}

/// Starts a new archive on an owned stream.
pub fn create_from_stream(
    sw: &mut Writer,
    stream: Box<dyn Stream>,
    options: Writer_Options,
) -> Result<(), Error> {
    *sw = Writer::default();
    match check_writer_options(&options) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    sw.mode = Writer_Mode::Stream;
    let shared = Shared_Stream::new(stream);
    let result = writer_init(sw, shared, options);
    if result.is_err() {
        close_writer(sw);
    }
    return result;
}

/// Initializes writer state on an already-created stream.
pub fn writer_setup(
    sw: &mut Writer,
    stream: Shared_Stream,
    options: Writer_Options,
) -> Result<(), Error> {
    sw.options = options.clone();
    sw.options.password = String::new();
    sw.kdf_power = if options.kdf_power != 0 {
        options.kdf_power
    } else {
        AES_POWER_DEFAULT
    };
    sw.password = options.password.clone();
    sw.keys = Key_Cache::new(0);
    sw.kept.clear();
    sw.slots.clear();
    sw.heads.clear();
    sw.pack_sizes.clear();
    sw.folders.clear();
    sw.files.clear();
    sw.names.clear();
    sw.name.clear();
    sw.header.clear();
    sw.ciphers.clear();
    sw.saved.clear();
    sw.archive_in = 0;
    sw.err = None;
    sw.committed = false;
    // Check that the stream can seek; writes are attempted on emit.
    let mut shared = stream;
    let position = match shared.seek(0, crate::io::Seek_From::Current) {
        Ok(value) => value,
        Err(_) => return Err(Error::General(General_Error::Not_Seekable)),
    };
    if position < 0 {
        return Err(Error::General(General_Error::Not_Seekable));
    }
    sw.stream = Some(shared);
    sw.start = position;
    sw.offset = position;
    sw.end = position;
    return Ok(());
}

fn writer_init(
    sw: &mut Writer,
    stream: Shared_Stream,
    options: Writer_Options,
) -> Result<(), Error> {
    match writer_setup(sw, stream, options) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let mut placeholder = [0u8; 32];
    let mut i: usize = 0;
    while i < SIGNATURE.len() {
        placeholder[i] = SIGNATURE[i];
        i += 1;
    }
    placeholder[6] = crate::format::VERSION_MAJOR;
    placeholder[7] = crate::format::VERSION_MINOR;
    match emit(sw, &placeholder) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    sw.active = true;
    return Ok(());
}

/// Returns whether a writer is active and committed state allows writing.
pub fn writer_ready(sw: &Writer) -> Result<(), Error> {
    if !sw.active || sw.committed {
        return Err(Error::Io(Io_Error::Closed));
    }
    if let Some(err) = sw.err {
        return Err(err);
    }
    return Ok(());
}

fn method_default_level(method: Method) -> i32 {
    match method {
        Method::LZMA | Method::LZMA2 => return lz_common::Level::Default as i32,
        Method::PPMd_H => return pp_common::Level::Default as i32,
        Method::BZip2 => return bz_compress::Level::Default.0,
        Method::Deflate | Method::Deflate64 => return df_common::Deflate_Level::Default as i32,
        Method::Unknown
        | Method::Store
        | Method::Shrink
        | Method::Reduce
        | Method::Implode
        | Method::XZ
        | Method::PPMd_I
        | Method::LZ4
        | Method::Lzip => return 0,
    }
}

/// Resolves default writer options and per-entry overrides.
fn lzma_level_from_i32(level: i32) -> lz_common::Level {
    match level {
        0 => return lz_common::Level::Level_0,
        1 => return lz_common::Level::Level_1,
        2 => return lz_common::Level::Level_2,
        3 => return lz_common::Level::Level_3,
        4 => return lz_common::Level::Level_4,
        5 => return lz_common::Level::Level_5,
        6 => return lz_common::Level::Level_6,
        7 => return lz_common::Level::Level_7,
        8 => return lz_common::Level::Level_8,
        _ => return lz_common::Level::Level_9,
    };
}

/// Resolves default writer options and per-entry overrides.
pub fn resolve(defaults: &Writer_Options, entry: &Entry_Options) -> Result<Coder_Setup, Error> {
    let chosen = if defaults.method != Method::Unknown {
        defaults.method
    } else {
        Method::LZMA2
    };
    let wanted = if entry.method != Method::Unknown {
        entry.method
    } else {
        chosen
    };
    let inherit = wanted == chosen;
    let mut requested = entry.level;
    if requested.is_none() && inherit {
        requested = defaults.level;
    }
    let mut setup = Coder_Setup::default();
    setup.method = wanted;
    match wanted {
        Method::Store => {}
        Method::LZMA | Method::LZMA2 => {
            let raw_level = match requested {
                Some(v) => v,
                None => method_default_level(wanted),
            };
            let mut level = raw_level;
            if level < 0 {
                level = 0;
            }
            if level > 9 {
                level = 9;
            }
            setup.level = level;
            if entry.lzma.is_some() {
                setup.lzma = entry.lzma.unwrap();
                setup.lzma_set = true;
            } else if entry.level.is_none() && inherit && defaults.lzma.is_some() {
                setup.lzma = defaults.lzma.unwrap();
                setup.lzma_set = true;
            } else {
                setup.lzma = lz_common::level_options(lzma_level_from_i32(level));
            }
            setup.lzma.end_marker = false;
            let l = setup.lzma;
            if l.lc > lz_common::LC_MAX
                || l.lp > lz_common::LP_MAX
                || l.pb > lz_common::PB_MAX
                || !match_finder_valid(l.match_finder)
            {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            if wanted == Method::LZMA2
                && l.lc as u32 + l.lp as u32 > lz_common::LZMA2_LCLP_MAX as u32
            {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
        }
        Method::PPMd_H => {
            let raw_level = match requested {
                Some(v) => v,
                None => method_default_level(wanted),
            };
            let mut level = raw_level;
            if level < 0 {
                level = 0;
            }
            if level > 9 {
                level = 9;
            }
            setup.level = level;
            if entry.ppmd.is_some() {
                setup.ppmd = entry.ppmd.unwrap();
                setup.ppmd_set = true;
            } else if entry.level.is_none() && inherit && defaults.ppmd.is_some() {
                setup.ppmd = defaults.ppmd.unwrap();
                setup.ppmd_set = true;
            } else {
                setup.ppmd = pp_common::level_properties(
                    pp_common::Variant::H,
                    pp_common::Level::from_i32(level).unwrap(),
                    -1,
                );
            }
            if setup.ppmd.variant != pp_common::Variant::H {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            if pp_common::encode_properties_7z(setup.ppmd).is_err() {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
        }
        Method::BZip2 => {
            let raw_level = match requested {
                Some(v) => v,
                None => method_default_level(wanted),
            };
            let mut level = raw_level;
            if level < 1 {
                level = 1;
            }
            if level > 9 {
                level = 9;
            }
            setup.level = level;
        }
        Method::Deflate | Method::Deflate64 => {
            let raw_level = match requested {
                Some(v) => v,
                None => method_default_level(wanted),
            };
            let mut level = raw_level;
            if level < 0 {
                level = 0;
            }
            if level > 10 {
                level = 10;
            }
            setup.level = level;
        }
        Method::Unknown
        | Method::Shrink
        | Method::Reduce
        | Method::Implode
        | Method::XZ
        | Method::PPMd_I
        | Method::LZ4
        | Method::Lzip => return Err(Error::General(General_Error::Unsupported_Method)),
    }
    setup.filter = defaults.filter;
    setup.delta = defaults.delta_distance;
    if entry.filter != Filter_Choice::Auto {
        setup.filter = entry.filter;
        setup.delta = entry.delta_distance;
    }
    if (setup.filter as u8) > (Filter_Choice::Swap4 as u8)
        || setup.delta < 0
        || setup.delta > flt_common::DELTA_DISTANCE_MAX as i32
    {
        return Err(Error::General(General_Error::Incompatible_Options));
    }
    return Ok(setup);
}

fn match_finder_valid(kind: lz_common::Match_Finder_Kind) -> bool {
    return match kind {
        lz_common::Match_Finder_Kind::HC4
        | lz_common::Match_Finder_Kind::HC5
        | lz_common::Match_Finder_Kind::BT2
        | lz_common::Match_Finder_Kind::BT3
        | lz_common::Match_Finder_Kind::BT4
        | lz_common::Match_Finder_Kind::BT5 => true,
        lz_common::Match_Finder_Kind::Invalid => false,
    };
}

/// The LZMA settings 7-Zip uses for a level.
pub fn lzma_options_7zip(level: i32) -> lz_common::Options {
    let mut l = level;
    if l < 0 {
        l = 0;
    }
    if l > 9 {
        l = 9;
    }
    let mut options = lz_common::Options::default();
    options.lc = 3;
    options.lp = 0;
    options.pb = 2;
    if l <= 4 {
        options.dict_size = 1u32 << ((2 * l + 16) as u32);
    } else if l <= 5 {
        options.dict_size = 1u32 << ((l + 20) as u32);
    } else {
        options.dict_size = 1u32 << 26u32;
    }
    options.fast = l < 5;
    options.match_finder = if l < 5 {
        lz_common::Match_Finder_Kind::HC5
    } else {
        lz_common::Match_Finder_Kind::BT4
    };
    options.nice_len = if l < 7 { 32 } else { 64 };
    options.depth = ((16 + options.nice_len / 2) >> (if options.fast { 1 } else { 0 })) as u32;
    return options;
}

/// Writes a member described by a `File_Info`.
pub fn write_entry_info(
    sw: &mut Writer,
    fi: File_Info,
    data: Entry_Data<'_>,
    options: Entry_Options,
) -> Result<(), Error> {
    return write_entry_core(sw, fi, data, options, None);
}

/// Writes a named regular file from bytes with default metadata.
pub fn write_entry_named(
    sw: &mut Writer,
    name: &str,
    data: &[u8],
    options: Entry_Options,
) -> Result<(), Error> {
    let mut fi = File_Info::default();
    fi.path = name.to_string();
    fi.r#type = Entry_Type::Regular;
    fi.size = data.len() as i64;
    let now_sec: i64;
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => now_sec = duration.as_secs() as i64,
        Err(_) => now_sec = 0,
    }
    fi.modification_time = Time::unix(now_sec, 0);
    return write_entry_info(sw, fi, Entry_Data::Bytes(data), options);
}

pub(crate) fn write_entry_core(
    sw: &mut Writer,
    fi: File_Info,
    data: Entry_Data<'_>,
    options: Entry_Options,
    preset: Option<Filter_Pick>,
) -> Result<(), Error> {
    match writer_ready(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let mut kind = fi.r#type;
    if kind == Entry_Type::Unknown {
        kind = Entry_Type::Regular;
    }
    match kind {
        Entry_Type::Regular | Entry_Type::Directory | Entry_Type::Symlink => {}
        Entry_Type::Unknown
        | Entry_Type::Hard_Link
        | Entry_Type::Named_Pipe
        | Entry_Type::Character_Device
        | Entry_Type::Block_Device
        | Entry_Type::Anti => return Err(Error::General(General_Error::Unsupported_Entry)),
    }
    let setup = match resolve(&sw.options, &options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let password = match entry_password(&options.password, &sw.password, sw.options.deterministic) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let path_bytes: Vec<u8>;
    if !fi.raw_path.is_empty() && fi.path.is_empty() {
        path_bytes = fi.raw_path.clone();
    } else {
        path_bytes = fi.path.as_bytes().to_vec();
    }
    match entry_path_bytes(sw, &path_bytes) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    match name_check(sw, options.replace) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };

    let mut file = Out_File::default();
    file.is_directory = kind == Entry_Type::Directory;
    file.attributes = attributes(&fi, kind);
    if !sw.options.deterministic {
        file.modification_time = filetime(fi.modification_time);
        if sw.options.creation_time {
            file.creation_time = filetime(fi.creation_time);
        }
        if sw.options.access_time {
            file.access_time = filetime(fi.access_time);
        }
    }

    let mut expected: i64;
    let mut source_data: Vec<u8> = Vec::new();
    let mut source_reader: Option<&mut dyn Stream> = None;
    match data {
        Entry_Data::Bytes(bytes) => {
            if kind != Entry_Type::Regular && !bytes.is_empty() {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            source_data.extend_from_slice(bytes);
            expected = bytes.len() as i64;
        }
        Entry_Data::Reader(reader) => {
            if kind != Entry_Type::Regular {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            source_reader = Some(reader);
            expected = fi.size;
            if expected < 0 {
                expected = -1;
                if let Some(reader_ref) = source_reader.as_mut() {
                    match reader_ref.size() {
                        Ok(size) => {
                            if size >= 0 {
                                expected = size;
                            }
                        }
                        Err(_) => {}
                    }
                }
            }
        }
        Entry_Data::None => {
            expected = 0;
        }
    }
    if kind == Entry_Type::Symlink {
        if fi.link_target.is_empty() {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
        if fi.link_target.len() > LINK_TARGET_MAX {
            return Err(Error::General(General_Error::Limit_Exceeded));
        }
        source_data = fi.link_target.as_bytes().to_vec();
        source_reader = None;
        expected = fi.link_target.len() as i64;
    }
    if kind == Entry_Type::Directory {
        match add_file(sw, file) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        let index = sw.files.len() - 1;
        match entry_done(sw, index, 0, 0, 0, sw.archive_in) {
            Ok(()) => {}
            Err(err) => {
                sw.err = Some(err);
                return Err(err);
            }
        }
        return Ok(());
    }

    // Build the byte source after any symlink override.
    let mut owned_source = Source::memory(&source_data);
    if source_reader.is_some() {
        owned_source = Source::stream(source_reader.take().unwrap());
    }
    let head = match read_head(sw, &mut owned_source) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if head.is_empty() {
        if expected > 0 {
            return Err(Error::SevenZ(SevenZ_Error::Size_Mismatch));
        }
        match add_file(sw, file) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        let index = sw.files.len() - 1;
        match entry_done(sw, index, 0, 0, 0, sw.archive_in) {
            Ok(()) => {}
            Err(err) => {
                sw.err = Some(err);
                return Err(err);
            }
        }
        return Ok(());
    }
    if expected == 0 || (expected > 0 && head.len() as i64 > expected) {
        return Err(Error::SevenZ(SevenZ_Error::Size_Mismatch));
    }

    let pick: Filter_Pick;
    if kind == Entry_Type::Symlink {
        pick = Filter_Pick {
            filter: Filter_Choice::None,
            delta: 0,
            auto: false,
        };
    } else if preset.is_some() {
        pick = preset.unwrap();
    } else {
        pick = pick_filter(sw, &setup, &head, expected);
    }
    let mut setup = setup;
    apply_pick(&mut setup, pick);
    if setup.filter == Filter_Choice::BCJ2 && expected > bcj2_cap(sw) {
        return Err(Error::compress(
            Compress_General_Error::Memory_Limit_Exceeded,
        ));
    }

    let mut key = [0u8; AES_KEY_SIZE];
    let keyed = !password.is_empty();
    if keyed {
        match writer_key(sw, &password, &mut key) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    if sw.folder.active
        && !folder_accepts(sw, &setup, expected, if keyed { Some(&key) } else { None })
    {
        match folder_close(sw) {
            Ok(()) => {}
            Err(err) => {
                zero_bytes(&mut key);
                sw.err = Some(err);
                return Err(err);
            }
        }
    }
    let fresh = !sw.folder.active;
    let out_start = sw.offset;
    let files_len = sw.files.len();
    if fresh {
        match folder_open(sw, &setup, expected, if keyed { Some(&key) } else { None }) {
            Ok(()) => {}
            Err(err) => {
                zero_bytes(&mut key);
                if sw.offset == out_start && sw.files.len() == files_len {
                    folder_destroy(sw);
                }
                return Err(err);
            }
        }
    }
    let mut feed_err: Option<Error> = None;
    match folder_feed(sw, &mut owned_source, &head, expected, &mut file, out_start) {
        Ok(()) => {}
        Err(err) => feed_err = Some(err),
    }
    if feed_err.is_none() {
        match add_file(sw, file) {
            Ok(()) => {}
            Err(err) => feed_err = Some(err),
        }
    }
    if feed_err.is_none()
        && (!sw.options.solid || sw.folder.unpack >= sw.folder.limit || sw.folder.broken)
    {
        match folder_close(sw) {
            Ok(()) => {}
            Err(err) => feed_err = Some(err),
        }
    }
    if feed_err.is_none() {
        let index = sw.files.len() - 1;
        let size = sw.files[index].size;
        let bytes_out = sw.offset - out_start;
        let archive_in = sw.archive_in;
        match entry_done(sw, index, size, size, bytes_out, archive_in) {
            Ok(()) => {}
            Err(err) => feed_err = Some(err),
        }
    }
    zero_bytes(&mut key);
    if let Some(err) = feed_err {
        let streamed_store = setup.method == Method::Store && setup.filter == Filter_Choice::None;
        if fresh && sw.offset == out_start && sw.files.len() == files_len && !streamed_store {
            folder_destroy(sw);
        } else {
            sw.err = Some(err);
        }
        return Err(err);
    }
    return Ok(());
}

/// Appends a member to the file table, registering its name for updates.
pub fn add_file(sw: &mut Writer, file: Out_File) -> Result<(), Error> {
    match name_register(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let mark = sw.names.len();
    let name_copy = sw.name.clone();
    append_name(&mut sw.names, &name_copy);
    sw.files.push(file);
    sw.archive_in += sw.files[sw.files.len() - 1].size;
    let _ = mark;
    return Ok(());
}

/// Entry-name normalization for writing.
pub fn entry_name(sw: &mut Writer, path: &[u8]) -> Result<(), Error> {
    sw.name.clear();
    sw.name.extend_from_slice(path);
    // On Unix paths keep backslashes; strip leading '/' and './' segments.
    let mut start: usize = 0;
    while start < sw.name.len() {
        if sw.name[start] == b'/' {
            start += 1;
        } else if sw.name[start] == b'.' && start + 1 < sw.name.len() && sw.name[start + 1] == b'/'
        {
            start += 2;
        } else {
            break;
        }
    }
    let mut stop = sw.name.len();
    while stop > start && sw.name[stop - 1] == b'/' {
        stop -= 1;
    }
    let cleaned = sw.name[start..stop].to_vec();
    if cleaned.is_empty() || cleaned == b"." {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Name));
    }
    let mut i: usize = 0;
    while i < cleaned.len() {
        if cleaned[i] == 0 {
            return Err(Error::SevenZ(SevenZ_Error::Invalid_Name));
        }
        i += 1;
    }
    // Reject any path component equal to "..".
    let mut part_start: usize = 0;
    while part_start <= cleaned.len() {
        let mut part_end = part_start;
        while part_end < cleaned.len() && cleaned[part_end] != b'/' {
            part_end += 1;
        }
        if part_end - part_start == 2
            && cleaned[part_start] == b'.'
            && cleaned[part_start + 1] == b'.'
        {
            return Err(Error::General(General_Error::Unsafe_Path));
        }
        if part_end == cleaned.len() {
            break;
        }
        part_start = part_end + 1;
    }
    sw.name = cleaned;
    return Ok(());
}

fn chunk_size(sw: &mut Writer) -> usize {
    if sw.chunk.is_empty() {
        sw.chunk.resize(COPY_CHUNK_SIZE, 0);
    }
    return sw.chunk.len();
}

fn read_head(sw: &mut Writer, source: &mut Source<'_>) -> Result<Vec<u8>, Error> {
    if source.data.is_some() {
        let data = source.data.unwrap();
        let n = if data.len() < SNIFF_SIZE {
            data.len()
        } else {
            SNIFF_SIZE
        };
        source.position = n;
        return Ok(data[..n].to_vec());
    }
    if sw.head.is_empty() {
        sw.head = vec![0u8; SNIFF_SIZE];
    }
    let mut n: usize = 0;
    let mut zeros: u32 = 0;
    while n < sw.head.len() {
        let reader = match source.reader.as_mut() {
            Some(value) => value,
            None => break,
        };
        match reader.read(&mut sw.head[n..]) {
            Ok(got) => {
                n += got;
                if got > 0 {
                    zeros = 0;
                } else {
                    zeros += 1;
                    if zeros > ZERO_READS_MAX {
                        return Err(Error::Io(Io_Error::No_Progress));
                    }
                }
            }
            Err(Io_Error::EOF) => {
                source.eof = true;
                break;
            }
            Err(err) => return Err(Error::Io(err)),
        }
    }
    return Ok(sw.head[..n].to_vec());
}

fn source_next(source: &mut Source<'_>, buf: &mut [u8]) -> Result<usize, Error> {
    if source.data.is_some() {
        let data = source.data.unwrap();
        if source.position >= data.len() {
            return Err(Error::Io(Io_Error::EOF));
        }
        let mut n = data.len() - source.position;
        if n > buf.len() {
            n = buf.len();
        }
        let mut i: usize = 0;
        while i < n {
            buf[i] = data[source.position + i];
            i += 1;
        }
        source.position += n;
        return Ok(n);
    }
    if source.eof {
        return Err(Error::Io(Io_Error::EOF));
    }
    let mut zeros: u32 = 0;
    loop {
        let reader = match source.reader.as_mut() {
            Some(value) => value,
            None => return Err(Error::Io(Io_Error::EOF)),
        };
        match reader.read(buf) {
            Ok(n) => {
                if n > 0 {
                    return Ok(n);
                }
                zeros += 1;
                if zeros > ZERO_READS_MAX {
                    return Err(Error::Io(Io_Error::No_Progress));
                }
            }
            Err(Io_Error::EOF) => {
                source.eof = true;
                return Err(Error::Io(Io_Error::EOF));
            }
            Err(err) => return Err(Error::Io(err)),
        }
    }
}

fn filter_align(pick: Filter_Pick) -> i32 {
    match pick.filter {
        Filter_Choice::Delta => return pick.delta,
        Filter_Choice::BCJ_IA64 => return 16,
        Filter_Choice::BCJ_ARM64
        | Filter_Choice::BCJ_ARM
        | Filter_Choice::BCJ_PPC
        | Filter_Choice::BCJ_SPARC => return 4,
        Filter_Choice::BCJ_ARMT | Filter_Choice::BCJ_RISCV => return 2,
        Filter_Choice::BCJ_X86 | Filter_Choice::BCJ2 => return 1,
        Filter_Choice::Auto | Filter_Choice::None | Filter_Choice::Swap2 | Filter_Choice::Swap4 => {
            return 0
        }
    }
}

fn filter_id(filter: Filter_Choice) -> Method_ID {
    match filter {
        Filter_Choice::Delta => return Method_ID::Delta,
        Filter_Choice::BCJ_X86 => return Method_ID::BCJ_X86,
        Filter_Choice::BCJ_PPC => return Method_ID::BCJ_PPC,
        Filter_Choice::BCJ_IA64 => return Method_ID::BCJ_IA64,
        Filter_Choice::BCJ_ARM => return Method_ID::BCJ_ARM,
        Filter_Choice::BCJ_ARMT => return Method_ID::BCJ_ARMT,
        Filter_Choice::BCJ_SPARC => return Method_ID::BCJ_SPARC,
        Filter_Choice::BCJ_ARM64 => return Method_ID::ARM64,
        Filter_Choice::BCJ_RISCV => return Method_ID::RISCV,
        Filter_Choice::BCJ2 => return Method_ID::BCJ2,
        Filter_Choice::Swap2 => return Method_ID::Swap2,
        Filter_Choice::Swap4 => return Method_ID::Swap4,
        Filter_Choice::Auto | Filter_Choice::None => return Method_ID::Copy,
    }
}

pub(crate) fn method_id(method: Method) -> Method_ID {
    match method {
        Method::LZMA2 => return Method_ID::LZMA2,
        Method::LZMA => return Method_ID::LZMA,
        Method::PPMd_H => return Method_ID::PPMd,
        Method::BZip2 => return Method_ID::BZip2,
        Method::Deflate => return Method_ID::Deflate,
        Method::Deflate64 => return Method_ID::Deflate64,
        Method::Unknown
        | Method::Store
        | Method::Shrink
        | Method::Reduce
        | Method::Implode
        | Method::XZ
        | Method::PPMd_I
        | Method::LZ4
        | Method::Lzip => return Method_ID::Copy,
    }
}

fn choice_arch(filter: Filter_Choice) -> flt_common::Branch_Arch {
    match filter {
        Filter_Choice::BCJ_PPC => return flt_common::Branch_Arch::PowerPC,
        Filter_Choice::BCJ_IA64 => return flt_common::Branch_Arch::IA64,
        Filter_Choice::BCJ_ARM => return flt_common::Branch_Arch::ARM,
        Filter_Choice::BCJ_ARMT => return flt_common::Branch_Arch::ARM_Thumb,
        Filter_Choice::BCJ_SPARC => return flt_common::Branch_Arch::SPARC,
        Filter_Choice::BCJ_ARM64 => return flt_common::Branch_Arch::ARM64,
        Filter_Choice::BCJ_RISCV => return flt_common::Branch_Arch::RISCV,
        Filter_Choice::Auto
        | Filter_Choice::None
        | Filter_Choice::Delta
        | Filter_Choice::BCJ_X86
        | Filter_Choice::BCJ2
        | Filter_Choice::Swap2
        | Filter_Choice::Swap4 => return flt_common::Branch_Arch::X86,
    }
}

fn bcj2_cap(sw: &Writer) -> i64 {
    return crate::folder::memory_limit(&sw.options.options) as i64 / 4;
}

fn solid_limit(sw: &Writer, setup: &Coder_Setup) -> i64 {
    if !sw.options.solid {
        return 0;
    }
    let mut dict: i64 = 0;
    match setup.method {
        Method::LZMA | Method::LZMA2 => dict = setup.lzma.dict_size as i64,
        Method::PPMd_H => dict = setup.ppmd.mem_size as i64,
        Method::Deflate => dict = 1 << 15,
        Method::Deflate64 => dict = 1 << 16,
        Method::BZip2 => dict = setup.level as i64 * 100_000,
        Method::Unknown
        | Method::Store
        | Method::Shrink
        | Method::Reduce
        | Method::Implode
        | Method::XZ
        | Method::PPMd_I
        | Method::LZ4
        | Method::Lzip => {}
    }
    let mut limit: i64;
    if sw.options.solid_size > 0 {
        limit = sw.options.solid_size;
    } else if setup.method == Method::Store {
        return 0;
    } else if setup.method == Method::LZMA2 {
        let mut chunk = dict << 2;
        if chunk < LZMA2_CHUNK_MIN {
            chunk = LZMA2_CHUNK_MIN;
        }
        if chunk > LZMA2_CHUNK_MAX {
            chunk = LZMA2_CHUNK_MAX;
        }
        if chunk < dict {
            chunk = dict;
        }
        chunk = (chunk + LZMA2_CHUNK_MIN - 1) & !(LZMA2_CHUNK_MIN - 1);
        let mut v = chunk << 6;
        if v > SOLID_SIZE_LZMA2_MAX {
            v = SOLID_SIZE_LZMA2_MAX;
        }
        limit = if v < SOLID_SIZE_MIN {
            SOLID_SIZE_MIN
        } else {
            v
        };
    } else {
        let mut v = dict << 7;
        if v > SOLID_SIZE_MAX {
            v = SOLID_SIZE_MAX;
        }
        limit = if v < SOLID_SIZE_MIN {
            SOLID_SIZE_MIN
        } else {
            v
        };
    }
    if setup.filter == Filter_Choice::BCJ2 {
        let cap = bcj2_cap(sw);
        if limit > cap {
            limit = cap;
        }
    }
    return limit;
}

fn folder_accepts(
    sw: &Writer,
    setup: &Coder_Setup,
    expected: i64,
    key: Option<&[u8; AES_KEY_SIZE]>,
) -> bool {
    let f = &sw.folder;
    if f.setup != *setup || f.broken {
        return false;
    }
    match key {
        Some(k) => {
            if !f.encrypted || &f.key != k {
                return false;
            }
        }
        None => {
            if f.encrypted {
                return false;
            }
        }
    }
    if sw.options.solid_files > 0 && f.files >= sw.options.solid_files as i64 {
        return false;
    }
    if expected >= 0 && f.unpack + expected > f.limit {
        return false;
    }
    return true;
}

fn pick_filter(sw: &Writer, setup: &Coder_Setup, head: &[u8], size: i64) -> Filter_Pick {
    match setup.filter {
        Filter_Choice::Auto => {
            if setup.method == Method::Store {
                return Filter_Pick {
                    filter: Filter_Choice::None,
                    delta: 0,
                    auto: false,
                };
            }
            let mut pick = sniff(head);
            if pick.filter == Filter_Choice::None {
                return pick;
            }
            pick.auto = true;
            let align = filter_align(pick);
            if pick.filter != Filter_Choice::Delta
                && align > 1
                && size >= 0
                && size % align as i64 != 0
            {
                return Filter_Pick {
                    filter: Filter_Choice::None,
                    delta: 0,
                    auto: false,
                };
            }
            if pick.filter == Filter_Choice::BCJ_X86
                && setup.level >= method_default_level(setup.method)
                && size >= 0
                && size <= bcj2_cap(sw)
            {
                pick.filter = Filter_Choice::BCJ2;
            }
            return pick;
        }
        Filter_Choice::Delta => {
            let mut delta = setup.delta;
            if delta < 1 {
                delta = 1;
            }
            return Filter_Pick {
                filter: Filter_Choice::Delta,
                delta,
                auto: false,
            };
        }
        other => {
            return Filter_Pick {
                filter: other,
                delta: 0,
                auto: false,
            }
        }
    }
}

fn apply_pick(setup: &mut Coder_Setup, pick: Filter_Pick) {
    setup.filter = pick.filter;
    setup.delta = if pick.filter == Filter_Choice::Delta {
        pick.delta
    } else {
        0
    };
    if !pick.auto
        || setup.lzma_set
        || (setup.method != Method::LZMA && setup.method != Method::LZMA2)
    {
        return;
    }
    let align = filter_align(pick);
    let mut bits: i32 = 0;
    if align & 1 != 0 {
        bits = 0;
    } else if align & 2 != 0 {
        bits = 1;
    } else if align & 4 != 0 {
        bits = 2;
    } else if align & 8 != 0 {
        bits = 3;
    } else if align & 16 != 0 {
        bits = 4;
    }
    if bits == 0 {
        return;
    }
    if bits > 2 || pick.filter == Filter_Choice::Delta {
        setup.lzma.pb = bits as u8;
    }
    if bits < 3 {
        setup.lzma.lc = (3 - bits) as u8;
    } else {
        setup.lzma.lc = 0;
    }
    setup.lzma.lp = bits as u8;
    return;
}

/// Computes the writer's encoded attributes for a member.
pub fn attributes(fi: &File_Info, kind: Entry_Type) -> u32 {
    let mut mode = fi.unix_mode;
    if mode == 0 {
        if fi.dos_attributes != 0 {
            let mut dos = fi.dos_attributes;
            if kind == Entry_Type::Directory {
                dos |= DOS_DIRECTORY;
            }
            mode = crate::reader::unix_mode_from_dos_pub(dos);
        } else if kind == Entry_Type::Directory {
            mode = 0o755;
        } else if kind == Entry_Type::Symlink {
            mode = 0o777;
        } else {
            mode = 0o644;
        }
    }
    mode = (mode & 0o7777) | crate::reader::unix_type_bits_pub(kind);
    let mut dos = fi.dos_attributes & 0x7FFF;
    if dos == 0 {
        dos = crate::reader::dos_attributes_from_unix_pub(mode, kind);
    }
    if kind == Entry_Type::Directory {
        dos |= DOS_DIRECTORY;
    } else {
        dos &= !DOS_DIRECTORY;
    }
    return dos | crate::common::UNIX_EXTENSION | (mode << 16);
}

/// Converts a public time to Windows FILETIME units.
pub fn filetime(t: Time) -> u64 {
    if t == Time::ZERO {
        return 0;
    }
    let ticks = t.unix_ns / 100i128 + NTFS_EPOCH_DELTA as i128;
    if ticks <= 0 || ticks > u64::MAX as i128 {
        return 0;
    }
    return ticks as u64;
}

fn folder_open(
    sw: &mut Writer,
    setup: &Coder_Setup,
    expected: i64,
    key: Option<&[u8; AES_KEY_SIZE]>,
) -> Result<(), Error> {
    match crate::update::journal_begin(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    sw.folder = Open_Folder::default();
    let limit = solid_limit(sw, setup);
    let f = &mut sw.folder;
    f.setup = setup.clone();
    f.limit = limit;
    let size = if !sw.options.solid { expected } else { -1 };
    if key.is_some() {
        f.encrypted = true;
        f.key = key.unwrap().clone();
        f.folder.encrypted = true;
    }
    let check_setup = setup.clone();
    if setup.filter == Filter_Choice::BCJ2 {
        f.folder.bcj2 = true;
        f.folder.coder_count = 4;
        f.folder.coders[0] = Out_Coder {
            id: Method_ID::LZMA,
            in_streams: 1,
            ..Out_Coder::default()
        };
        f.folder.coders[1] = Out_Coder {
            id: Method_ID::LZMA,
            in_streams: 1,
            ..Out_Coder::default()
        };
        f.folder.coders[2] = Out_Coder {
            id: method_id(setup.method),
            in_streams: 1,
            ..Out_Coder::default()
        };
        f.folder.coders[3] = Out_Coder {
            id: Method_ID::BCJ2,
            in_streams: 4,
            ..Out_Coder::default()
        };
        let mut main_setup = setup.clone();
        if size >= 0 && main_setup.lzma.dict_size as i64 > size {
            let mut d = if size < lz_common::DICT_SIZE_MIN as i64 {
                lz_common::DICT_SIZE_MIN as i64
            } else {
                size
            };
            if d > u32::MAX as i64 {
                d = u32::MAX as i64;
            }
            main_setup.lzma.dict_size = d as u32;
        }
        let check_result = check_encoder_memory(sw, &main_setup, size);
        match check_result {
            Ok(()) => {}
            Err(err) => return Err(err),
        }
        sw.folder.active = true;
        return Ok(());
    }
    f.folder.coder_count = 1;
    let main = &mut f.folder.coders[0];
    main.id = method_id(setup.method);
    main.in_streams = 1;
    if setup.filter != Filter_Choice::None {
        f.folder.coder_count = 2;
        let filter = &mut f.folder.coders[1];
        filter.id = filter_id(setup.filter);
        filter.in_streams = 1;
        if setup.filter == Filter_Choice::Delta {
            filter.properties[0] = (setup.delta - 1) as u8;
            filter.properties_size = 1;
        }
    }
    let check_result = check_encoder_memory(sw, setup, size);
    match check_result {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    sw.folder.active = true;
    return Ok(());
}

fn check_encoder_memory(sw: &Writer, setup: &Coder_Setup, size: i64) -> Result<(), Error> {
    let options = &sw.options.options;
    match setup.method {
        Method::LZMA => {
            let mut out: Vec<u8> = Vec::new();
            let lz_opts = lzma_options_from_comp(options);
            match lz_compress::compress_raw_to_dynamic(&mut out, &[], setup.lzma, lz_opts) {
                Ok(_) => {}
                Err(err) => return Err(map_lzma_error(err)),
            }
        }
        Method::LZMA2 => {
            let mut out: Vec<u8> = Vec::new();
            let lz_opts = lzma_options_from_comp(options);
            match lz_compress::compress_lzma2_to_dynamic(&mut out, &[], setup.lzma, lz_opts) {
                Ok(_) => {}
                Err(err) => return Err(map_lzma_error(err)),
            }
        }
        Method::PPMd_H => {
            let props = if !setup.ppmd_set && size >= 0 {
                pp_common::level_properties(
                    pp_common::Variant::H,
                    pp_common::Level::from_i32(setup.level).unwrap(),
                    if size > isize::MAX as i64 {
                        isize::MAX
                    } else {
                        size as isize
                    },
                )
            } else {
                setup.ppmd
            };
            let cap = crate::folder::memory_limit(options);
            if props.mem_size as u64 > cap {
                return Err(Error::compress(
                    Compress_General_Error::Memory_Limit_Exceeded,
                ));
            }
        }
        Method::BZip2 => {
            let cap = crate::folder::memory_limit(options);
            if bz_compress::BZIP2_STATE_SIZE as u64 > cap {
                return Err(Error::compress(
                    Compress_General_Error::Memory_Limit_Exceeded,
                ));
            }
        }
        Method::Unknown
        | Method::Store
        | Method::Shrink
        | Method::Reduce
        | Method::Implode
        | Method::Deflate
        | Method::Deflate64
        | Method::XZ
        | Method::PPMd_I
        | Method::LZ4
        | Method::Lzip => {}
    }
    return Ok(());
}

fn lzma_options_from_comp(options: &Compress_Options) -> lz_io::Compress_Options {
    let mut out = lz_io::Compress_Options::default();
    out.max_output_size = options.max_output_size;
    out.max_memory = options.max_memory;
    out.chunk_size = options.chunk_size;
    out.buffer = None;
    out.progress = None;
    out.progress_interval = options.progress_interval;
    return out;
}

fn folder_feed(
    sw: &mut Writer,
    source: &mut Source<'_>,
    head: &[u8],
    expected: i64,
    file: &mut Out_File,
    out_start: i64,
) -> Result<(), Error> {
    let interval = if sw.options.options.progress_interval > 0 {
        sw.options.options.progress_interval
    } else {
        1 << 20
    };
    let mut crc = crc32::crc32(head, 0);
    let mut total: i64 = head.len() as i64;
    let mut reported: i64 = 0;
    match folder_write_data(sw, head) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let csize = chunk_size(sw);
    let mut buf = vec![0u8; csize];
    loop {
        if total - reported >= interval {
            let files_index = sw.files.len() as i64;
            match progress_report(
                sw,
                files_index,
                total,
                expected,
                sw.offset - out_start,
                sw.archive_in + total,
            ) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
            reported = total;
        }
        match source_next(source, &mut buf) {
            Ok(n) => {
                if n > 0 {
                    crc = crc32::crc32(&buf[..n], crc);
                    total += n as i64;
                    if expected >= 0 && total > expected {
                        return Err(Error::SevenZ(SevenZ_Error::Size_Mismatch));
                    }
                    match folder_write_data(sw, &buf[..n]) {
                        Ok(_) => {}
                        Err(err) => return Err(err),
                    };
                }
            }
            Err(err) => {
                if err.is_eof() {
                    break;
                }
                return Err(err);
            }
        }
    }
    if expected >= 0 && total != expected {
        return Err(Error::SevenZ(SevenZ_Error::Size_Mismatch));
    }
    sw.folder.unpack += total;
    sw.folder.files += 1;
    sw.folder.folder.stream_count += 1;
    let align = filter_align(Filter_Pick {
        filter: sw.folder.setup.filter,
        delta: sw.folder.setup.delta,
        auto: false,
    });
    if sw.folder.setup.filter != Filter_Choice::Delta && align > 1 && total % align as i64 != 0 {
        sw.folder.broken = true;
    }
    file.size = total;
    file.crc = crc;
    file.has_stream = true;
    return Ok(());
}

fn folder_write_data(sw: &mut Writer, data: &[u8]) -> Result<(), Error> {
    if sw.folder.folder.bcj2 {
        if sw.folder.bcj2_in + data.len() as i64 > bcj2_cap(sw) {
            return Err(Error::compress(
                Compress_General_Error::Memory_Limit_Exceeded,
            ));
        }
        sw.folder.bcj2_in += data.len() as i64;
    }
    sw.folder.data.extend_from_slice(data);
    return Ok(());
}

fn progress_report(
    sw: &mut Writer,
    index: i64,
    bytes_in: i64,
    total_in: i64,
    bytes_out: i64,
    archive_in: i64,
) -> Result<(), Error> {
    let options = &sw.options.options;
    let sink_opt = match options.progress.as_ref() {
        Some(value) => value.clone(),
        None => return Ok(()),
    };
    let member: String;
    match std::str::from_utf8(&sw.name) {
        Ok(text) => member = text.to_string(),
        Err(_) => member = String::from_utf8_lossy(&sw.name).into_owned(),
    }
    let report = Progress {
        bytes_in,
        bytes_out,
        total_in,
        total_out: -1,
        member,
        member_index: index,
        member_count: -1,
        archive_in,
        archive_total_in: -1,
    };
    let cancelled = {
        let mut sink = sink_opt.borrow_mut();
        sink.progress(&report)
    };
    if cancelled {
        let err = Error::compress(Compress_General_Error::Canceled);
        sw.err = Some(err);
        return Err(err);
    }
    return Ok(());
}

fn entry_done(
    sw: &mut Writer,
    index: usize,
    bytes_in: i64,
    total_in: i64,
    bytes_out: i64,
    archive_in: i64,
) -> Result<(), Error> {
    let _ = index;
    return progress_report(
        sw,
        sw.files.len() as i64 - 1,
        bytes_in,
        total_in,
        bytes_out,
        archive_in,
    );
}

fn writer_key(sw: &mut Writer, password: &str, key: &mut [u8; AES_KEY_SIZE]) -> Result<(), Error> {
    if !sw.salted {
        rand_bytes(&mut sw.salt[..]);
        sw.salted = true;
    }
    let derived = match aes_key(&mut sw.keys, password.as_bytes(), sw.kdf_power, &sw.salt) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    *key = derived;
    return Ok(());
}

pub(crate) fn folder_close(sw: &mut Writer) -> Result<(), Error> {
    if !sw.folder.active {
        return Ok(());
    }
    let result = folder_encode_and_emit(sw);
    folder_destroy(sw);
    return result;
}

fn folder_encode_and_emit(sw: &mut Writer) -> Result<(), Error> {
    let setup = sw.folder.setup.clone();
    let data = sw.folder.data.clone();
    let key = sw.folder.key;
    let encrypted = sw.folder.encrypted;

    if setup.filter == Filter_Choice::BCJ2 {
        let mut streams = flt_common::Bcj2_Streams::default();
        match flt_bcj2::bcj2_encode(
            &mut streams,
            &data,
            flt_common::BCJ2_RELAT_LIMIT_DEFAULT,
            -1,
        ) {
            Ok(()) => {}
            Err(err) => return Err(map_filter_error(err)),
        }
        let mut main_setup = setup.clone();
        let main_hint = if !sw.options.solid {
            sw.folder.unpack
        } else {
            -1
        };
        if main_hint >= 0 && main_setup.lzma.dict_size as i64 > main_hint {
            let mut d = if main_hint < lz_common::DICT_SIZE_MIN as i64 {
                lz_common::DICT_SIZE_MIN as i64
            } else {
                main_hint
            };
            if d > u32::MAX as i64 {
                d = u32::MAX as i64;
            }
            main_setup.lzma.dict_size = d as u32;
        }
        let main_pack = match encode_method(sw, &main_setup, &streams.main, main_hint) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let jump_props = [0u8; CODER_PROPERTIES_MAX];
        let call_props = [0u8; CODER_PROPERTIES_MAX];
        let jump_pack = match encode_bcj2_lzma(&streams.jump) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let call_pack = match encode_bcj2_lzma(&streams.call) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };

        let mut folder = sw.folder.folder.clone();
        folder.coders[0].properties = jump_pack.0;
        folder.coders[0].properties_size = 5;
        folder.coders[1].properties = call_pack.0;
        folder.coders[1].properties_size = 5;
        folder.coders[2].properties = main_pack.0;
        folder.coders[2].properties_size = main_pack.1;
        folder.coders[0].unpack_size = streams.jump.len() as i64;
        folder.coders[1].unpack_size = streams.call.len() as i64;
        folder.coders[2].unpack_size = streams.main.len() as i64;
        folder.coders[3].unpack_size = sw.folder.unpack;
        let packs: [Vec<u8>; 4] = [main_pack.2, streams.rc.clone(), call_pack.1, jump_pack.1];
        let mut ciphered = Out_Cipher::default();
        let mut i: usize = 0;
        while i < packs.len() {
            match emit_pack(sw, &packs[i], i, encrypted, &key, &mut ciphered) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
            i += 1;
        }
        let _ = jump_props;
        let _ = call_props;
        sw.folders.push(folder);
        if encrypted {
            sw.ciphers.push(ciphered);
        }
        return Ok(());
    }

    let mut encoded_data = data;
    if setup.filter != Filter_Choice::None {
        match apply_filter_encode(&mut encoded_data, setup.filter, setup.delta) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
    }
    let mut folder = sw.folder.folder.clone();
    let hint = if !sw.options.solid {
        sw.folder.unpack
    } else {
        -1
    };
    let main_pack = match encode_method(sw, &setup, &encoded_data, hint) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let mut cp: usize = 0;
    while cp < main_pack.1 {
        folder.coders[0].properties[cp] = main_pack.0[cp];
        cp += 1;
    }
    folder.coders[0].properties_size = main_pack.1;
    folder.coders[0].unpack_size = sw.folder.unpack;
    if folder.coder_count == 2 {
        folder.coders[1].unpack_size = sw.folder.unpack;
    }
    let mut ciphered = Out_Cipher::default();
    match emit_pack(sw, &main_pack.2, 0, encrypted, &key, &mut ciphered) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    sw.folders.push(folder);
    if encrypted {
        sw.ciphers.push(ciphered);
    }
    return Ok(());
}

fn encode_bcj2_lzma(data: &[u8]) -> Result<([u8; CODER_PROPERTIES_MAX], Vec<u8>), Error> {
    let mut lz = lz_common::Options::default();
    lz.lc = 0;
    lz.lp = 2;
    lz.pb = 2;
    lz.dict_size = 1 << 20;
    lz.nice_len = 128;
    lz.match_finder = lz_common::Match_Finder_Kind::BT4;
    lz.fast = false;
    let mut out: Vec<u8> = Vec::new();
    let opts = lz_io::Compress_Options::default();
    let props = match lz_compress::compress_raw_to_dynamic(&mut out, data, lz, opts) {
        Ok(v) => v,
        Err(err) => return Err(map_lzma_error(err)),
    };
    let encoded = lz_common::encode_properties(props);
    let mut result = [0u8; CODER_PROPERTIES_MAX];
    let mut i: usize = 0;
    while i < 5 && i < result.len() {
        result[i] = encoded[i];
        i += 1;
    }
    return Ok((result, out));
}

/// Encodes one main method stream, returning `(properties, properties length, bytes)`.
fn encode_method(
    sw: &Writer,
    setup: &Coder_Setup,
    input: &[u8],
    hint: i64,
) -> Result<([u8; CODER_PROPERTIES_MAX], usize, Vec<u8>), Error> {
    let mut props = [0u8; CODER_PROPERTIES_MAX];
    let mut props_len: usize = 0;
    let mut out: Vec<u8> = Vec::new();
    match setup.method {
        Method::Store => {
            out.extend_from_slice(input);
        }
        Method::LZMA => {
            let lz_opts = lzma_options_from_comp(&sw.options.options);
            let p = match lz_compress::compress_raw_to_dynamic(&mut out, input, setup.lzma, lz_opts)
            {
                Ok(v) => v,
                Err(err) => return Err(map_lzma_error(err)),
            };
            let encoded = lz_common::encode_properties(p);
            props[..5].copy_from_slice(&encoded);
            props_len = 5;
        }
        Method::LZMA2 => {
            let lz_opts = lzma_options_from_comp(&sw.options.options);
            let p = match lz_compress::compress_lzma2_to_dynamic(
                &mut out, input, setup.lzma, lz_opts,
            ) {
                Ok(v) => v,
                Err(err) => return Err(map_lzma_error(err)),
            };
            props[0] = lz_common::lzma2_dict_prop(p.dict_size);
            props_len = 1;
        }
        Method::PPMd_H => {
            let mut pp_props = setup.ppmd;
            if !setup.ppmd_set && hint >= 0 {
                let hint_clamped = if hint > isize::MAX as i64 {
                    isize::MAX
                } else {
                    hint as isize
                };
                pp_props = pp_common::level_properties(
                    pp_common::Variant::H,
                    pp_common::Level::from_i32(setup.level).unwrap(),
                    hint_clamped,
                );
            }
            let encoded = match pp_common::encode_properties_7z(pp_props) {
                Ok(v) => v,
                Err(err) => return Err(map_ppmd_error(err)),
            };
            props[..5].copy_from_slice(&encoded);
            props_len = 5;
            let opts = pp_opts_for_write(&sw.options.options);
            match pp_encoder::compress_to_dynamic(&mut out, input, pp_props, false, opts) {
                Ok(()) => {}
                Err(err) => return Err(map_ppmd_error(err)),
            }
        }
        Method::BZip2 => {
            let level = bz_compress::Level(setup.level);
            let opts = bz_opts_for_write(&sw.options.options);
            match bz_compress::compress_to_dynamic(&mut out, input, level, opts) {
                Ok(()) => {}
                Err(err) => return Err(map_bzip2_error(err)),
            }
        }
        Method::Deflate | Method::Deflate64 => {
            let level = match df_common::deflate_level_from_i32(setup.level) {
                v => v,
            };
            let opts = df_opts_for_write(&sw.options.options);
            let result = if setup.method == Method::Deflate64 {
                df_deflate::compress_raw64(
                    &mut out,
                    input,
                    level,
                    opts,
                    df_common::Strategy::Default,
                )
            } else {
                df_deflate::compress_raw(&mut out, input, level, opts, df_common::Strategy::Default)
            };
            match result {
                Ok(()) => {}
                Err(err) => return Err(map_deflate_error(err)),
            }
        }
        Method::Unknown
        | Method::Shrink
        | Method::Reduce
        | Method::Implode
        | Method::XZ
        | Method::PPMd_I
        | Method::LZ4
        | Method::Lzip => return Err(Error::General(General_Error::Unsupported_Method)),
    }
    return Ok((props, props_len, out));
}

fn pp_opts_for_write(options: &Compress_Options) -> pp_common::Options<'static> {
    let mut out = pp_common::Options::default();
    out.max_output_size = options.max_output_size as isize;
    out.max_memory = options.max_memory as isize;
    out.chunk_size = options.chunk_size as isize;
    out.progress = None;
    out.progress_interval = options.progress_interval as isize;
    return out;
}

fn bz_opts_for_write(options: &Compress_Options) -> bz_common::Options<'static> {
    let mut out = bz_common::Options::default();
    out.max_output_size = options.max_output_size as isize;
    out.max_memory = options.max_memory as isize;
    out.chunk_size = options.chunk_size as isize;
    out.progress = None;
    out.progress_interval = options.progress_interval as isize;
    return out;
}

fn df_opts_for_write(options: &Compress_Options) -> df_compress::Options<'static> {
    let mut out = df_compress::Options::default();
    out.max_output_size = options.max_output_size as isize;
    out.max_memory = options.max_memory as isize;
    out.chunk_size = options.chunk_size as isize;
    out.progress = None;
    out.progress_interval = options.progress_interval as isize;
    return out;
}

fn apply_filter_encode(data: &mut Vec<u8>, filter: Filter_Choice, delta: i32) -> Result<(), Error> {
    match filter {
        Filter_Choice::Delta => {
            let mut state = flt_common::Delta_State::default();
            if !flt_delta::delta_init(&mut state, delta as isize) {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            flt_delta::delta_encode(&mut state, data);
        }
        Filter_Choice::Swap2 => {
            let _ = flt_swap::swap2(data);
        }
        Filter_Choice::Swap4 => {
            let _ = flt_swap::swap4(data);
        }
        Filter_Choice::BCJ_X86
        | Filter_Choice::BCJ_PPC
        | Filter_Choice::BCJ_IA64
        | Filter_Choice::BCJ_ARM
        | Filter_Choice::BCJ_ARMT
        | Filter_Choice::BCJ_SPARC
        | Filter_Choice::BCJ_ARM64
        | Filter_Choice::BCJ_RISCV => {
            let arch = choice_arch(filter);
            let mut state = flt_common::Branch_State::default();
            if !flt_branch::branch_init(&mut state, arch, 0) {
                return Err(Error::General(General_Error::Incompatible_Options));
            }
            let _ = flt_branch::branch_encode(&mut state, data);
        }
        Filter_Choice::Auto | Filter_Choice::None => {}
        Filter_Choice::BCJ2 => {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
    }
    return Ok(());
}

fn emit_pack(
    sw: &mut Writer,
    plain: &[u8],
    stream_index: usize,
    encrypted: bool,
    key: &[u8; AES_KEY_SIZE],
    ciphered: &mut Out_Cipher,
) -> Result<(), Error> {
    if encrypted {
        rand_bytes(&mut ciphered.ivs[stream_index]);
        let mut iv = ciphered.ivs[stream_index];
        let ciphertext = cbc_encrypt_packed(key, &mut iv, plain);
        ciphered.unpack_sizes[stream_index] = plain.len() as i64;
        let len = ciphertext.len() as i64;
        match emit(sw, &ciphertext) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        sw.pack_sizes.push(len);
    } else {
        let len = plain.len() as i64;
        match emit(sw, plain) {
            Ok(_) => {}
            Err(err) => return Err(err),
        };
        sw.pack_sizes.push(len);
    }
    return Ok(());
}

fn folder_destroy(sw: &mut Writer) {
    zero_bytes(&mut sw.folder.key);
    sw.folder = Open_Folder::default();
    return;
}

/// Writes bytes at the current stream offset.
pub fn emit(sw: &mut Writer, data: &[u8]) -> Result<(), Error> {
    match crate::update::journal_begin(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let stream = match sw.stream.as_mut() {
        Some(value) => value,
        None => return Err(Error::Io(Io_Error::Unsupported)),
    };
    match write_full(stream, data) {
        Ok(n) => {
            sw.offset += n as i64;
            if sw.offset > sw.end {
                sw.end = sw.offset;
            }
        }
        Err(err) => return Err(Error::Io(err)),
    }
    return Ok(());
}

/// Seeks the output stream to an absolute offset.
pub fn seek(sw: &mut Writer, offset: i64) -> Result<(), Error> {
    let stream = match sw.stream.as_mut() {
        Some(value) => value,
        None => return Err(Error::Io(Io_Error::Unsupported)),
    };
    match stream.seek(offset, crate::io::Seek_From::Start) {
        Ok(_) => {}
        Err(err) => return Err(Error::Io(err)),
    }
    sw.offset = offset;
    return Ok(());
}

/// Flushes the output stream unless `no_sync` is set.
pub fn flush(sw: &mut Writer) -> Result<(), Error> {
    if sw.options.no_sync {
        return Ok(());
    }
    let stream = match sw.stream.as_mut() {
        Some(value) => value,
        None => return Err(Error::Io(Io_Error::Unsupported)),
    };
    match stream.flush() {
        Ok(()) => return Ok(()),
        Err(Io_Error::Unsupported) => return Ok(()),
        Err(err) => return Err(Error::Io(err)),
    }
}

fn sniff(b: &[u8]) -> Filter_Pick {
    match sniff_pe(b) {
        Some(filter) => {
            return Filter_Pick {
                filter,
                delta: 0,
                auto: false,
            }
        }
        None => {}
    }
    match sniff_elf(b) {
        Some(filter) => {
            return Filter_Pick {
                filter,
                delta: 0,
                auto: false,
            }
        }
        None => {}
    }
    match sniff_macho(b) {
        Some(filter) => {
            return Filter_Pick {
                filter,
                delta: 0,
                auto: false,
            }
        }
        None => {}
    }
    match sniff_wav(b) {
        Some(delta) => {
            return Filter_Pick {
                filter: Filter_Choice::Delta,
                delta,
                auto: false,
            }
        }
        None => {}
    }
    return Filter_Pick {
        filter: Filter_Choice::None,
        delta: 0,
        auto: false,
    };
}

fn get16(b: &[u8], pos: usize, be: bool) -> u16 {
    if be {
        return ((b[pos] as u16) << 8) | b[pos + 1] as u16;
    }
    return b[pos] as u16 | ((b[pos + 1] as u16) << 8);
}

fn get32(b: &[u8], pos: usize, be: bool) -> u32 {
    if be {
        return ((b[pos] as u32) << 24)
            | ((b[pos + 1] as u32) << 16)
            | ((b[pos + 2] as u32) << 8)
            | b[pos + 3] as u32;
    }
    return b[pos] as u32
        | ((b[pos + 1] as u32) << 8)
        | ((b[pos + 2] as u32) << 16)
        | ((b[pos + 3] as u32) << 24);
}

fn sniff_pe(b: &[u8]) -> Option<Filter_Choice> {
    if b.len() < 512 || get16(b, 0, false) != 0x5A4D {
        return None;
    }
    let pe_offset = get32(b, 0x3C, false) as usize;
    if pe_offset >= 0x1000 || pe_offset + 512 > b.len() || pe_offset & 7 != 0 {
        return None;
    }
    if get32(b, pe_offset, false) != 0x00004550 {
        return None;
    }
    let mut p = pe_offset + 4;
    let machine = get16(b, p, false);
    let mut filter: Filter_Choice;
    match machine {
        0x014C | 0x8664 => filter = Filter_Choice::BCJ_X86,
        0xAA64 => filter = Filter_Choice::BCJ_ARM64,
        0x01C0 | 0x01C2 => filter = Filter_Choice::BCJ_ARM,
        0x01C4 => filter = Filter_Choice::BCJ_ARMT,
        0x5032 | 0x5064 => filter = Filter_Choice::BCJ_RISCV,
        0x0200 => filter = Filter_Choice::BCJ_IA64,
        _ => return None,
    }
    let sections = get16(b, p + 2, false) as usize;
    let optional = get16(b, p + 16, false) as usize;
    if optional > 1 << 10 {
        return None;
    }
    p += 20;
    let magic = get16(b, p, false);
    if magic != 0x10B && magic != 0x20B {
        return None;
    }
    if p + optional <= b.len() && sections <= 64 && machine == 0x8664 {
        p += optional;
        let mut i: usize = 0;
        while i < sections {
            if p + 40 > b.len() {
                break;
            }
            if &b[p..p + 8] == b".a64xrm\0" {
                filter = Filter_Choice::BCJ_ARM64;
                break;
            }
            p += 40;
            i += 1;
        }
    }
    return Some(filter);
}

fn sniff_elf(b: &[u8]) -> Option<Filter_Choice> {
    if b.len() < 512 || b[6] != 1 || get32(b, 0, false) != 0x464C457F {
        return None;
    }
    if b[4] != 1 && b[4] != 2 {
        return None;
    }
    let be = match b[5] {
        1 => false,
        2 => true,
        _ => return None,
    };
    let machine = get16(b, 0x12, be);
    let filter: Filter_Choice;
    match machine {
        3 | 6 | 62 => filter = Filter_Choice::BCJ_X86,
        2 | 18 | 43 => filter = Filter_Choice::BCJ_SPARC,
        20 | 21 => {
            if !be {
                return None;
            }
            filter = Filter_Choice::BCJ_PPC;
        }
        40 => {
            if be {
                return None;
            }
            filter = Filter_Choice::BCJ_ARM;
        }
        183 => {
            if be {
                return None;
            }
            filter = Filter_Choice::BCJ_ARM64;
        }
        243 => {
            if be {
                return None;
            }
            filter = Filter_Choice::BCJ_RISCV;
        }
        _ => return None,
    }
    return Some(filter);
}

fn sniff_macho(b: &[u8]) -> Option<Filter_Choice> {
    if b.len() < 512 {
        return None;
    }
    let be = match get32(b, 0, false) {
        0xCEFAEDFE | 0xCFFAEDFE => true,
        0xFEEDFACE | 0xFEEDFACF => false,
        _ => return None,
    };
    let filter: Filter_Choice;
    match get32(b, 4, be) {
        7 | 0x0100_0007 => filter = Filter_Choice::BCJ_X86,
        12 => {
            if be {
                return None;
            }
            filter = Filter_Choice::BCJ_ARM;
        }
        14 => {
            if !be {
                return None;
            }
            filter = Filter_Choice::BCJ_SPARC;
        }
        18 | 0x0100_0012 => {
            if !be {
                return None;
            }
            filter = Filter_Choice::BCJ_PPC;
        }
        0x0100_000C => {
            if be {
                return None;
            }
            filter = Filter_Choice::BCJ_ARM64;
        }
        _ => return None,
    }
    if get32(b, 0x14, be) > 1 << 24 || get32(b, 0x10, be) > 1 << 18 {
        return None;
    }
    return Some(filter);
}

fn sniff_wav(b: &[u8]) -> Option<i32> {
    if b.len() < 0x2C {
        return None;
    }
    if get32(b, 0, false) != 0x46464952
        || get32(b, 8, false) != 0x45564157
        || get32(b, 0xC, false) != 0x20746D66
    {
        return None;
    }
    let mut size = get32(b, 0x10, false);
    if size < 0x10 || size > 0x12 || get16(b, 0x14, false) != 1 {
        return None;
    }
    let channels = get16(b, 0x16, false) as u32;
    let bits = get16(b, 0x22, false) as u32;
    if bits & 7 != 0 {
        return None;
    }
    let distance = channels * (bits >> 3);
    if distance == 0 || distance > 256 {
        return None;
    }
    let mut pos: u64 = 0x14 + size as u64;
    let mut i: usize = 0;
    while i < 10 {
        if pos + 8 > b.len() as u64 {
            return None;
        }
        let at = pos as usize;
        size = get32(b, at + 4, false);
        if get32(b, at, false) == 0x61746164 {
            return Some(distance as i32);
        }
        if size > 1 << 16 {
            return None;
        }
        pos += size as u64 + 8;
        i += 1;
    }
    return None;
}

/// Writes a directory tree into the archive.
pub fn write_directory(
    sw: &mut Writer,
    dir: &str,
    prefix: &str,
    options: Entry_Options,
) -> Result<(), Error> {
    match writer_ready(sw) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    let setup = match resolve(&sw.options, &options) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let _ = match entry_password(&options.password, &sw.password, sw.options.deterministic) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    let entries = match crate::fs::walk_directory(
        dir,
        prefix,
        sw.options.deterministic || sw.options.solid,
    ) {
        Ok(value) => value,
        Err(err) => return Err(err),
    };
    if sw.options.solid {
        let mut solid: Vec<crate::fs::Solid_Entry> = Vec::new();
        let mut i: usize = 0;
        while i < entries.len() {
            let mut se = crate::fs::Solid_Entry {
                entry: entries[i].clone(),
                pick: Filter_Pick::default(),
                stream: false,
            };
            match crate::fs::group_walked(sw, &setup, &mut se) {
                Ok(_) => {}
                Err(err) => return Err(err),
            };
            solid.push(se);
            i += 1;
        }
        if sw.options.solid_order == Solid_Order::Extension {
            crate::fs::sort_by_extension(&mut solid);
        } else {
            crate::fs::sort_by_group(&mut solid);
        }
        i = 0;
        while i < solid.len() {
            let se = &solid[i];
            let pick = if se.stream { Some(se.pick) } else { None };
            let info = crate::fs::walked_to_file_info(&se.entry);
            let data = match crate::fs::open_walked_data(&se.entry) {
                Ok(value) => value,
                Err(err) => return Err(err),
            };
            match data {
                Some(bytes) => match write_entry_core(
                    sw,
                    info,
                    Entry_Data::Bytes(&bytes),
                    options.clone(),
                    pick,
                ) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                },
                None => match write_entry_core(sw, info, Entry_Data::None, options.clone(), pick) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                },
            }
            i += 1;
        }
        return Ok(());
    }
    let mut i: usize = 0;
    while i < entries.len() {
        let info = crate::fs::walked_to_file_info(&entries[i]);
        let data = match crate::fs::open_walked_data(&entries[i]) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match data {
            Some(bytes) => {
                match write_entry_core(sw, info, Entry_Data::Bytes(&bytes), options.clone(), None) {
                    Ok(value) => value,
                    Err(err) => return Err(err),
                }
            }
            None => match write_entry_core(sw, info, Entry_Data::None, options.clone(), None) {
                Ok(value) => value,
                Err(err) => return Err(err),
            },
        }
        i += 1;
    }
    return Ok(());
}

// Header and commit helpers are defined in header.rs / update.rs.
include!("writer_header.rs");

pub(crate) fn pick_filter_pub(
    sw: &Writer,
    setup: &Coder_Setup,
    head: &[u8],
    size: i64,
) -> Filter_Pick {
    return pick_filter(sw, setup, head, size);
}

pub(crate) fn filter_id_pub(filter: Filter_Choice) -> Method_ID {
    return filter_id(filter);
}

pub(crate) fn filter_align_pub(pick: Filter_Pick) -> i32 {
    return filter_align(pick);
}
