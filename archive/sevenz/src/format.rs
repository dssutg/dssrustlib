//! Internal 7z stream descriptors and header parsing helpers.

use crate::common::{
    Error, Filter, Filters, General_Error, Method, Range, Read_Options, SevenZ_Error,
};
use crate::crypto::get_u32;
use crate::io::Stream;

/// The 7z signature bytes.
pub const SIGNATURE: [u8; 6] = [b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C];
/// Size of the signature and start header.
pub const SIGNATURE_HEADER_SIZE: i64 = 32;
/// Major 7z format version.
pub const VERSION_MAJOR: u8 = 0;
/// Minor 7z format version.
pub const VERSION_MINOR: u8 = 4;
/// Maximum coders in one folder.
pub const FOLDER_CODERS_MAX: i64 = 64;
/// Maximum input streams in one folder.
pub const FOLDER_STREAMS_MAX: i64 = 64;
/// Maximum inputs of a single coder.
pub const CODER_INPUTS_MAX: usize = 4;
/// Maximum coder ID byte length.
pub const CODER_ID_SIZE_MAX: i64 = 8;
/// Copy chunk used by decoder scratch buffers.
pub const COPY_CHUNK_SIZE: usize = 64 * 1024;
/// Buffer size of a filter stream.
pub const FILTER_BUFFER_SIZE: usize = 64 * 1024;
/// Difference between the Windows FILETIME epoch and the Unix epoch.
pub const NTFS_EPOCH_DELTA: i64 = 116_444_736_000_000_000;
/// Base coders' fixed memory estimate.
pub const CODER_MEMORY: u64 = 1 << 16;
/// bzip2 memory estimate.
pub const BZIP2_MEMORY: u64 = 4 * 5 * 900_000;
/// Deflate memory estimate.
pub const DEFLATE_MEMORY: u64 = 1 << 18;
/// Deflate64 memory estimate.
pub const DEFLATE64_MEMORY: u64 = 1 << 19;
/// Maximum consecutive zero-progress reads before `No_Progress`.
pub const ZERO_READS_MAX: u32 = 100;
/// Fixed LZMA probability table base size.
pub const LZMA_BASE_PROBS: u64 = 1984;
/// LZMA literal probability table size.
pub const LZMA_LITERAL_PROBS: u64 = 0x300;
/// Largest encoded AES properties buffer.
pub const AES_PROPERTIES_MAX: usize = 2 + 16 + 16;
/// Largest properties a writer coder stores.
pub const CODER_PROPERTIES_MAX: usize = 5;
/// Maximum coders a writer folder creates.
pub const WRITER_CODERS_MAX: usize = 4;
/// Number of BCJ2 packed streams.
pub const BCJ2_PACK_STREAMS: usize = 4;
/// Chunk size for copying packed streams.
pub const SFX_CHUNK_SIZE: i64 = 64 * 1024;
/// Minimum solid block limit.
pub const SOLID_SIZE_MIN: i64 = 1 << 24;
/// Maximum solid block limit.
pub const SOLID_SIZE_MAX: i64 = 1 << 32;
/// Maximum LZMA2 solid block limit.
pub const SOLID_SIZE_LZMA2_MAX: i64 = 1 << 34;
/// Minimum LZMA2 chunk size.
pub const LZMA2_CHUNK_MIN: i64 = 1 << 20;
/// Maximum LZMA2 chunk size.
pub const LZMA2_CHUNK_MAX: i64 = 1 << 28;

/// Seven-zip property identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Property_ID {
    /// End of a property list.
    End = 0x00,
    /// Header.
    Header = 0x01,
    /// Archive properties.
    Archive_Properties = 0x02,
    /// Additional streams.
    Additional_Streams = 0x03,
    /// Main streams.
    Main_Streams = 0x04,
    /// Files information.
    Files_Info = 0x05,
    /// Pack information.
    Pack_Info = 0x06,
    /// Unpack information.
    Unpack_Info = 0x07,
    /// Substreams information.
    Substreams_Info = 0x08,
    /// Size property.
    Size = 0x09,
    /// CRC property.
    CRC = 0x0A,
    /// Folder property.
    Folder = 0x0B,
    /// Coders unpack sizes.
    Coders_Unpack_Size = 0x0C,
    /// Number of unpack streams.
    Num_Unpack_Stream = 0x0D,
    /// Empty stream bitset.
    Empty_Stream = 0x0E,
    /// Empty file bitset.
    Empty_File = 0x0F,
    /// Anti-item bitset.
    Anti = 0x10,
    /// UTF-16LE file names.
    Name = 0x11,
    /// Creation time.
    Creation_Time = 0x12,
    /// Last access time.
    Access_Time = 0x13,
    /// Modification time.
    Modification_Time = 0x14,
    /// DOS attributes.
    Attributes = 0x15,
    /// Comment.
    Comment = 0x16,
    /// Encoded header.
    Encoded_Header = 0x17,
    /// Start position.
    Start_Position = 0x18,
    /// Dummy padding.
    Dummy = 0x19,
}

/// 7z coder method identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum Method_ID {
    /// Copy (store).
    Copy = 0x00,
    /// Delta filter.
    Delta = 0x03,
    /// x86 branch converter.
    X86 = 0x04,
    /// PowerPC branch converter.
    PPC = 0x05,
    /// IA-64 branch converter.
    IA64 = 0x06,
    /// ARM branch converter.
    ARM = 0x07,
    /// ARM Thumb branch converter.
    ARMT = 0x08,
    /// SPARC branch converter.
    SPARC = 0x09,
    /// ARM64 branch converter.
    ARM64 = 0x0A,
    /// RISC-V branch converter.
    RISCV = 0x0B,
    /// LZMA2.
    LZMA2 = 0x21,
    /// 16-bit swap filter.
    Swap2 = 0x02_03_02,
    /// 32-bit swap filter.
    Swap4 = 0x02_03_04,
    /// LZMA.
    LZMA = 0x03_01_01,
    /// x86 BCJ.
    BCJ_X86 = 0x03_03_01_03,
    /// x86 BCJ2.
    BCJ2 = 0x03_03_01_1B,
    /// PowerPC BCJ.
    BCJ_PPC = 0x03_03_02_05,
    /// IA-64 BCJ.
    BCJ_IA64 = 0x03_03_04_01,
    /// ARM BCJ.
    BCJ_ARM = 0x03_03_05_01,
    /// ARM Thumb BCJ.
    BCJ_ARMT = 0x03_03_07_01,
    /// SPARC BCJ.
    BCJ_SPARC = 0x03_03_08_05,
    /// PPMd.
    PPMd = 0x03_04_01,
    /// Deflate.
    Deflate = 0x04_01_08,
    /// Deflate64.
    Deflate64 = 0x04_01_09,
    /// bzip2.
    BZip2 = 0x04_02_02,
    /// AES-256.
    AES = 0x06_F1_07_01,
}

/// The kind of a decoded coder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Coder_Kind {
    /// An unrecognized coder.
    #[default]
    Unsupported,
    /// Copy coder.
    Copy,
    /// LZMA coder.
    LZMA,
    /// LZMA2 coder.
    LZMA2,
    /// PPMd coder.
    PPMd,
    /// Deflate coder.
    Deflate,
    /// Deflate64 coder.
    Deflate64,
    /// bzip2 coder.
    BZip2,
    /// A branch converter.
    Branch,
    /// Delta filter.
    Delta,
    /// Swap2 filter.
    Swap2,
    /// Swap4 filter.
    Swap4,
    /// BCJ2 filter.
    BCJ2,
    /// AES-256 coder.
    AES,
}

/// One coder in a folder.
#[derive(Clone, Debug, Default)]
pub struct Coder {
    /// The method identifier.
    pub id: u64,
    /// The decoded coder kind.
    pub kind: Coder_Kind,
    /// Number of input streams.
    pub in_streams: i64,
    /// Index of the first input stream.
    pub first_in: i64,
    /// Coder properties.
    pub properties: Vec<u8>,
    /// Expected unpacked size.
    pub unpack_size: i64,
}

/// A binding from a folder input index to a coder output index.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bind_Pair {
    /// Input stream index.
    pub in_index: i64,
    /// Coder index producing the input.
    pub out_index: i64,
}

/// A folder (solid block) in the archive.
#[derive(Clone, Debug, Default)]
pub struct Folder {
    /// Index of the first coder.
    pub first_coder: i64,
    /// Number of coders.
    pub coder_count: i64,
    /// Index of the first bind pair.
    pub first_bind: i64,
    /// Number of bind pairs.
    pub bind_count: i64,
    /// Index of the first packed stream slot.
    pub first_packed: i64,
    /// Number of packed streams.
    pub packed_count: i64,
    /// Index of the first pack size in `Streams.pack_sizes`.
    pub first_pack: i64,
    /// Index of the coder whose output is the folder output.
    pub unpack_coder: i64,
    /// Total unpacked size.
    pub unpack_size: i64,
    /// Total packed size.
    pub pack_size: i64,
    /// Folder CRC-32, if stored.
    pub crc: Option<u32>,
    /// Number of substreams in the folder.
    pub stream_count: i64,
    /// The folder's main compression method.
    pub method: Method,
    /// The main method's raw coder ID.
    pub method_id: u64,
    /// Filters used by the folder.
    pub filters: Filters,
    /// Whether a folder is encrypted.
    pub encrypted: bool,
    /// Whether all coders and filters are supported.
    pub supported: bool,
}

/// All folders and their stream tables decoded from one header.
#[derive(Clone, Debug, Default)]
pub struct Streams {
    /// File offset of each packed stream.
    pub pack_offsets: Vec<i64>,
    /// Packed size of each packed stream.
    pub pack_sizes: Vec<i64>,
    /// All coders.
    pub coders: Vec<Coder>,
    /// All bind pairs.
    pub bind_pairs: Vec<Bind_Pair>,
    /// Packed input indices, one per packed stream.
    pub packed: Vec<i64>,
    /// Folders.
    pub folders: Vec<Folder>,
    /// Substream unpacked sizes.
    pub sub_sizes: Vec<i64>,
    /// Substream CRC-32 values.
    pub sub_crcs: Vec<Option<u32>>,
}

/// A lookup entry from cleaned path to member position.
#[derive(Clone, Debug, Default)]
pub struct Name_Index {
    /// The cleaned UTF-8 path.
    pub path: String,
    /// The cleaned path bytes.
    pub path_bytes: Vec<u8>,
    /// The member's index in `Reader.items`.
    pub position: i64,
}

/// Input storage: either an in-memory copy or a seekable stream.
pub struct Store {
    /// In-memory archive bytes.
    pub data: Vec<u8>,
    /// Stream backing the archive.
    pub stream: Option<crate::io::Shared_Stream>,
    /// Archive size in bytes.
    pub size: i64,
    /// Whether `data` holds the archive.
    pub memory: bool,
    /// Overlay patches from an update journal.
    pub patches: Vec<Range>,
}

impl Default for Store {
    fn default() -> Self {
        return Store {
            data: Vec::new(),
            stream: None,
            size: 0,
            memory: false,
            patches: Vec::new(),
        };
    }
}

/// A sequential parser over a byte slice.
#[derive(Clone, Debug, Default)]
pub struct Parser {
    /// The bytes being parsed.
    pub data: Vec<u8>,
    /// Current byte position.
    pub pos: usize,
}

/// Classify a raw coder ID.
pub fn coder_kind(id: u64) -> Coder_Kind {
    let check: u64 = id;
    if check == Method_ID::Copy as u64 {
        return Coder_Kind::Copy;
    }
    if check == Method_ID::LZMA as u64 {
        return Coder_Kind::LZMA;
    }
    if check == Method_ID::LZMA2 as u64 {
        return Coder_Kind::LZMA2;
    }
    if check == Method_ID::PPMd as u64 {
        return Coder_Kind::PPMd;
    }
    if check == Method_ID::Deflate as u64 {
        return Coder_Kind::Deflate;
    }
    if check == Method_ID::Deflate64 as u64 {
        return Coder_Kind::Deflate64;
    }
    if check == Method_ID::BZip2 as u64 {
        return Coder_Kind::BZip2;
    }
    if check == Method_ID::Delta as u64 {
        return Coder_Kind::Delta;
    }
    if check == Method_ID::BCJ2 as u64 {
        return Coder_Kind::BCJ2;
    }
    if check == Method_ID::Swap2 as u64 {
        return Coder_Kind::Swap2;
    }
    if check == Method_ID::Swap4 as u64 {
        return Coder_Kind::Swap4;
    }
    if check == Method_ID::AES as u64 {
        return Coder_Kind::AES;
    }
    match id {
        x if x == Method_ID::X86 as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::BCJ_X86 as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::PPC as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::BCJ_PPC as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::IA64 as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::BCJ_IA64 as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::ARM as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::BCJ_ARM as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::ARMT as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::BCJ_ARMT as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::SPARC as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::BCJ_SPARC as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::ARM64 as u64 => return Coder_Kind::Branch,
        x if x == Method_ID::RISCV as u64 => return Coder_Kind::Branch,
        _ => return Coder_Kind::Unsupported,
    }
}

/// Map a coder ID to its branch architecture.
pub fn branch_arch(id: u64) -> crate::deps::filters::common::Branch_Arch {
    if id == Method_ID::PPC as u64 || id == Method_ID::BCJ_PPC as u64 {
        return crate::deps::filters::common::Branch_Arch::PowerPC;
    }
    if id == Method_ID::IA64 as u64 || id == Method_ID::BCJ_IA64 as u64 {
        return crate::deps::filters::common::Branch_Arch::IA64;
    }
    if id == Method_ID::ARM as u64 || id == Method_ID::BCJ_ARM as u64 {
        return crate::deps::filters::common::Branch_Arch::ARM;
    }
    if id == Method_ID::ARMT as u64 || id == Method_ID::BCJ_ARMT as u64 {
        return crate::deps::filters::common::Branch_Arch::ARM_Thumb;
    }
    if id == Method_ID::SPARC as u64 || id == Method_ID::BCJ_SPARC as u64 {
        return crate::deps::filters::common::Branch_Arch::SPARC;
    }
    if id == Method_ID::ARM64 as u64 {
        return crate::deps::filters::common::Branch_Arch::ARM64;
    }
    if id == Method_ID::RISCV as u64 {
        return crate::deps::filters::common::Branch_Arch::RISCV;
    }
    return crate::deps::filters::common::Branch_Arch::X86;
}

/// Map a branch coder ID to its public archive filter bit.
pub fn branch_filter(id: u64) -> Filter {
    let arch = branch_arch(id);
    match arch {
        crate::deps::filters::common::Branch_Arch::X86 => return Filter::BCJ_X86,
        crate::deps::filters::common::Branch_Arch::PowerPC => return Filter::BCJ_PPC,
        crate::deps::filters::common::Branch_Arch::IA64 => return Filter::BCJ_IA64,
        crate::deps::filters::common::Branch_Arch::ARM => return Filter::BCJ_ARM,
        crate::deps::filters::common::Branch_Arch::ARM_Thumb => return Filter::BCJ_ARMT,
        crate::deps::filters::common::Branch_Arch::SPARC => return Filter::BCJ_SPARC,
        crate::deps::filters::common::Branch_Arch::ARM64 => return Filter::BCJ_ARM64,
        crate::deps::filters::common::Branch_Arch::RISCV => return Filter::BCJ_RISCV,
    }
}

/// Map a coder kind to a public compression method.
pub fn kind_method(kind: Coder_Kind) -> Method {
    match kind {
        Coder_Kind::Copy => return Method::Store,
        Coder_Kind::LZMA => return Method::LZMA,
        Coder_Kind::LZMA2 => return Method::LZMA2,
        Coder_Kind::PPMd => return Method::PPMd_H,
        Coder_Kind::Deflate => return Method::Deflate,
        Coder_Kind::Deflate64 => return Method::Deflate64,
        Coder_Kind::BZip2 => return Method::BZip2,
        Coder_Kind::Unsupported
        | Coder_Kind::Branch
        | Coder_Kind::Delta
        | Coder_Kind::Swap2
        | Coder_Kind::Swap4
        | Coder_Kind::BCJ2
        | Coder_Kind::AES => return Method::Unknown,
    }
}

/// Reads one byte from a parser.
pub fn parse_u8(p: &mut Parser) -> Result<u8, Error> {
    if p.pos >= p.data.len() {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    let value = p.data[p.pos];
    p.pos += 1;
    return Ok(value);
}

/// Reads a 7z variable-length number from a parser.
pub fn parse_number(p: &mut Parser) -> Result<u64, Error> {
    let first = match parse_u8(p) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let mut mask: u8 = 0x80;
    let mut value: u64 = 0;
    let mut i: u32 = 0;
    while i < 8 {
        if first & mask == 0 {
            value |= ((first & (mask - 1)) as u64) << (8 * i);
            return Ok(value);
        }
        let b = match parse_u8(p) {
            Ok(v) => v,
            Err(e) => return Err(e),
        };
        value |= (b as u64) << (8 * i);
        mask >>= 1;
        i += 1;
    }
    return Ok(value);
}

/// Reads a byte if available, otherwise returns None.
pub fn try_u8(p: &mut Parser) -> Option<u8> {
    if p.pos >= p.data.len() {
        return None;
    }
    let value = p.data[p.pos];
    p.pos += 1;
    return Some(value);
}

/// Reads `count` bytes from a parser.
pub fn parse_bytes<'a>(p: &'a mut Parser, count: usize) -> Result<&'a [u8], Error> {
    if count > p.data.len() - p.pos {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    let start = p.pos;
    p.pos += count;
    return Ok(&p.data[start..start + count]);
}

/// Skips a length-prefixed property.
pub fn skip_property(p: &mut Parser) -> Result<(), Error> {
    let size = match parse_number(p) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    if size > (p.data.len() - p.pos) as u64 {
        return Err(Error::SevenZ(SevenZ_Error::Invalid_Header));
    }
    p.pos += size as usize;
    return Ok(());
}

/// Whether bit `i` (MSB first) is set in `bits`.
pub fn bit(bits: &[u8], i: usize) -> bool {
    let byte_index = i >> 3;
    if byte_index >= bits.len() {
        return false;
    }
    return bits[byte_index] & (0x80u8 >> (i & 7)) != 0;
}

/// Reads a little-endian u32 from `data`.
pub fn u32(data: &[u8], pos: usize) -> u32 {
    let mut value: u32 = 0;
    let mut i: usize = 0;
    while i < 4 {
        value |= (data[pos + i] as u32) << (8 * i);
        i += 1;
    }
    return value;
}

/// Reads a little-endian u64 from `data`.
pub fn u64(data: &[u8], pos: usize) -> u64 {
    let mut value: u64 = 0;
    let mut i: usize = 0;
    while i < 8 {
        value |= (data[pos + i] as u64) << (8 * i);
        i += 1;
    }
    return value;
}
