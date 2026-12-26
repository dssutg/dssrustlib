//! Filesystem directory walking and solid-directory ordering for writes.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::common::{Entry_Type, Error, File_Info, Filter_Choice, Os_Error, Time};
use crate::writer::{filter_align_pub, filter_id_pub, pick_filter_pub, Filter_Pick, Writer};

/// A walked filesystem entry.
#[derive(Clone, Debug)]
pub struct Walked_Entry {
    /// Archive member path.
    pub name: String,
    /// Path on disk.
    pub fullpath: PathBuf,
    /// Entry kind.
    pub kind: Entry_Type,
    /// File size.
    pub size: i64,
    /// Unix permission bits.
    pub unix_mode: u32,
    /// Modification time.
    pub modification_time: Time,
    /// Creation time.
    pub creation_time: Time,
    /// Access time.
    pub access_time: Time,
    /// Symlink target.
    pub link_target: String,
}

/// A walked entry paired with its chosen solid filter.
#[derive(Clone, Debug)]
pub struct Solid_Entry {
    /// The walked entry.
    pub entry: Walked_Entry,
    /// Picked filter.
    pub pick: Filter_Pick,
    /// Whether it has data.
    pub stream: bool,
}

const SORT_EXTENSIONS: &[&str] = &[
    "7z", "xz", "lzma", "ace", "arc", "arj", "bz", "tbz", "bz2", "tbz2", "cab", "deb", "gz", "tgz",
    "ha", "lha", "lzh", "lzo", "lzx", "pak", "rar", "rpm", "sit", "zoo", "zip", "jar", "ear",
    "war", "msi", "3gp", "avi", "mov", "mpeg", "mpg", "mpe", "wmv", "aac", "ape", "fla", "flac",
    "la", "mp3", "m4a", "mp4", "ofr", "ogg", "pac", "ra", "rm", "rka", "shn", "swa", "tta", "wv",
    "wma", "wav", "swf", "chm", "hxi", "hxs", "gif", "jpeg", "jpg", "jp2", "png", "tiff", "bmp",
    "ico", "psd", "psp", "awg", "ps", "eps", "cgm", "dxf", "svg", "vrml", "wmf", "emf", "ai", "md",
    "cad", "dwg", "pps", "key", "sxi", "max", "3ds", "iso", "bin", "nrg", "mdf", "img", "pdi",
    "tar", "cpio", "xpi", "vfd", "vhd", "vud", "vmc", "vsv", "vmdk", "dsk", "nvram", "vmem",
    "vmsd", "vmsn", "vmss", "vmtm", "inl", "inc", "idl", "acf", "asa", "h", "hpp", "hxx", "c",
    "cpp", "cxx", "m", "mm", "go", "swift", "rc", "java", "cs", "rs", "pas", "bas", "vb", "cls",
    "ctl", "frm", "dlg", "def", "f77", "f", "f90", "f95", "asm", "s", "sql", "manifest", "dep",
    "mak", "clw", "csproj", "vcproj", "sln", "dsp", "dsw", "class", "bat", "cmd", "bash", "sh",
    "xml", "xsd", "xsl", "xslt", "hxk", "hxc", "htm", "html", "xhtml", "xht", "mht", "mhtml",
    "htw", "asp", "aspx", "css", "cgi", "jsp", "shtml", "awk", "sed", "hta", "js", "json", "php",
    "php3", "php4", "php5", "phptml", "pl", "pm", "py", "pyo", "rb", "tcl", "ts", "vbs", "text",
    "txt", "tex", "ans", "asc", "srt", "reg", "ini", "doc", "docx", "mcw", "dot", "rtf", "hlp",
    "xls", "xlr", "xlt", "xlw", "ppt", "pdf", "sxc", "sxd", "sxi", "sxg", "sxw", "stc", "sti",
    "stw", "stm", "odt", "ott", "odg", "otg", "odp", "otp", "ods", "ots", "odf", "abw", "afp",
    "cwk", "lwp", "wpd", "wps", "wpt", "wrf", "wri", "abf", "afm", "bdf", "fon", "mgf", "otf",
    "pcf", "pfa", "snf", "ttf", "dbf", "mdb", "nsf", "ntf", "wdb", "db", "fdb", "gdb", "exe",
    "dll", "ocx", "vbx", "sfx", "sys", "tlb", "awx", "com", "obj", "lib", "out", "o", "so", "pdb",
    "pch", "idb", "ncb", "opt",
];

fn system_time_to_time(t: std::io::Result<std::time::SystemTime>) -> Time {
    match t {
        Ok(value) => match value.duration_since(UNIX_EPOCH) {
            Ok(d) => {
                return Time {
                    unix_ns: d.as_nanos() as i128,
                }
            }
            Err(_) => return Time::ZERO,
        },
        Err(_) => return Time::ZERO,
    }
}

#[cfg(unix)]
fn unix_mode_of(meta: &fs::Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt;
    return (meta.mode() & 0o7777) as u32;
}

#[cfg(windows)]
fn unix_mode_of(meta: &fs::Metadata) -> u32 {
    if meta.is_dir() {
        if meta.permissions().readonly() {
            return 0o555;
        }
        return 0o755;
    }
    if meta.permissions().readonly() {
        return 0o444;
    }
    return 0o644;
}

#[cfg(not(any(unix, windows)))]
fn unix_mode_of(_meta: &fs::Metadata) -> u32 {
    return 0;
}

fn read_entry(
    path: &Path,
    name: String,
    follow_error: Option<Os_Error>,
) -> Result<Option<Walked_Entry>, Error> {
    let meta = match fs::symlink_metadata(path) {
        Ok(value) => value,
        Err(err) => {
            if follow_error.is_some() {
                return Ok(None);
            }
            match err.kind() {
                std::io::ErrorKind::NotFound => return Err(Error::Os(Os_Error::Not_Exist)),
                std::io::ErrorKind::PermissionDenied => {
                    return Err(Error::Os(Os_Error::Permission_Denied))
                }
                _ => return Err(Error::Os(Os_Error::Other)),
            }
        }
    };
    let ft = meta.file_type();
    let kind: Entry_Type;
    let mut target = String::new();
    if ft.is_dir() {
        kind = Entry_Type::Directory;
    } else if ft.is_symlink() {
        kind = Entry_Type::Symlink;
        match fs::read_link(path) {
            Ok(value) => target = value.to_string_lossy().into_owned(),
            Err(_) => return Ok(None),
        }
    } else if ft.is_file() {
        kind = Entry_Type::Regular;
    } else {
        return Ok(None);
    }
    let mut entry = Walked_Entry {
        name,
        fullpath: path.to_path_buf(),
        kind,
        size: meta.len() as i64,
        unix_mode: unix_mode_of(&meta),
        modification_time: system_time_to_time(meta.modified()),
        creation_time: system_time_to_time(meta.created()),
        access_time: system_time_to_time(meta.accessed()),
        link_target: target,
    };
    if entry.kind == Entry_Type::Symlink {
        entry.size = 0;
    }
    return Ok(Some(entry));
}

fn walk_recursive(dir: &Path, prefix_name: &str, out: &mut Vec<Walked_Entry>) -> Result<(), Error> {
    let entries = match fs::read_dir(dir) {
        Ok(value) => value,
        Err(err) => match err.kind() {
            std::io::ErrorKind::NotFound => return Err(Error::Os(Os_Error::Not_Exist)),
            std::io::ErrorKind::PermissionDenied => {
                return Err(Error::Os(Os_Error::Permission_Denied))
            }
            _ => return Err(Error::Os(Os_Error::Other)),
        },
    };
    let mut names: Vec<String> = Vec::new();
    for item in entries {
        match item {
            Ok(de) => {
                let fname = de.file_name();
                names.push(fname.to_string_lossy().into_owned());
            }
            Err(_) => continue,
        }
    }
    let mut i: usize = 0;
    while i < names.len() {
        let child_path = dir.join(&names[i]);
        let mut name = String::new();
        if !prefix_name.is_empty() {
            name.push_str(prefix_name);
            name.push('/');
        }
        name.push_str(&names[i]);
        let entry_opt = match read_entry(&child_path, name.clone(), None) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match entry_opt {
            Some(entry) => {
                let is_dir = entry.kind == Entry_Type::Directory;
                out.push(entry);
                if is_dir {
                    match walk_recursive(&child_path, &name, out) {
                        Ok(_) => {}
                        Err(err) => return Err(err),
                    };
                }
            }
            None => {}
        }
        i += 1;
    }
    return Ok(());
}

///
pub fn walk_directory(dir: &str, prefix: &str, sorted: bool) -> Result<Vec<Walked_Entry>, Error> {
    let root = if Path::new(dir).is_absolute() {
        PathBuf::from(dir)
    } else {
        match std::env::current_dir() {
            Ok(cwd) => cwd.join(dir),
            Err(_) => PathBuf::from(dir),
        }
    };
    let base = prefix.trim_matches('/');
    let mut out: Vec<Walked_Entry> = Vec::new();
    if !base.is_empty() {
        let root_entry = match read_entry(&root, base.to_string(), None) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        match root_entry {
            Some(entry) => out.push(entry),
            None => {}
        }
    }
    match walk_recursive(&root, base, &mut out) {
        Ok(_) => {}
        Err(err) => return Err(err),
    };
    if sorted {
        let mut i: usize = 1;
        while i < out.len() {
            let mut j = i;
            while j > 0 {
                if out[j - 1].name.as_bytes() > out[j].name.as_bytes() {
                    out.swap(j - 1, j);
                } else {
                    break;
                }
                j -= 1;
            }
            i += 1;
        }
    }
    return Ok(out);
}

/// Converts a walked entry to public file metadata for writing.
pub fn walked_to_file_info(entry: &Walked_Entry) -> File_Info {
    let mut fi = File_Info::default();
    fi.path = entry.name.clone();
    fi.r#type = entry.kind;
    fi.size = entry.size;
    fi.unix_mode = entry.unix_mode;
    fi.modification_time = entry.modification_time;
    fi.creation_time = entry.creation_time;
    fi.access_time = entry.access_time;
    fi.link_target = entry.link_target.clone();
    return fi;
}

/// Reads a regular file's bytes, or returns `None` for other kinds.
pub fn open_walked_data(entry: &Walked_Entry) -> Result<Option<Vec<u8>>, Error> {
    if entry.kind != Entry_Type::Regular {
        return Ok(None);
    }
    let data = match fs::read(&entry.fullpath) {
        Ok(bytes) => bytes,
        Err(err) => match err.kind() {
            std::io::ErrorKind::NotFound => return Err(Error::Os(Os_Error::Not_Exist)),
            std::io::ErrorKind::PermissionDenied => {
                return Err(Error::Os(Os_Error::Permission_Denied))
            }
            _ => return Err(Error::Os(Os_Error::Other)),
        },
    };
    return Ok(Some(data));
}

/// Picks the solid filter for a walked entry.
pub fn group_walked(
    sw: &Writer,
    setup: &crate::writer::Coder_Setup,
    entry: &mut Solid_Entry,
) -> Result<(), Error> {
    match entry.entry.kind {
        Entry_Type::Symlink => {
            entry.stream = true;
            entry.pick = Filter_Pick {
                filter: Filter_Choice::None,
                delta: 0,
                auto: false,
            };
        }
        Entry_Type::Regular => {
            if entry.entry.size <= 0 {
                return Ok(());
            }
            entry.stream = true;
            let mut head: Vec<u8> = Vec::new();
            if setup.filter == Filter_Choice::Auto && setup.method != crate::common::Method::Store {
                let file = match fs::File::open(&entry.entry.fullpath) {
                    Ok(value) => value,
                    Err(err) => match err.kind() {
                        std::io::ErrorKind::NotFound => return Err(Error::Os(Os_Error::Not_Exist)),
                        std::io::ErrorKind::PermissionDenied => {
                            return Err(Error::Os(Os_Error::Permission_Denied))
                        }
                        _ => return Err(Error::Os(Os_Error::Other)),
                    },
                };
                let mut handle = file;
                let mut take = entry.entry.size;
                if take > 1 << 14 {
                    take = 1 << 14;
                }
                head.resize(take as usize, 0);
                use std::io::Read;
                let mut filled: usize = 0;
                while filled < head.len() {
                    match handle.read(&mut head[filled..]) {
                        Ok(0) => break,
                        Ok(n) => filled += n,
                        Err(_) => break,
                    }
                }
                head.truncate(filled);
            }
            entry.pick = pick_filter_pub(sw, setup, &head, entry.entry.size);
        }
        Entry_Type::Unknown
        | Entry_Type::Directory
        | Entry_Type::Hard_Link
        | Entry_Type::Named_Pipe
        | Entry_Type::Character_Device
        | Entry_Type::Block_Device
        | Entry_Type::Anti => {}
    }
    return Ok(());
}

fn group_key(pick: Filter_Pick) -> u64 {
    let id = if pick.filter == Filter_Choice::None {
        0u64
    } else {
        filter_id_pub(pick.filter) as u64
    };
    return (id << 16) | (filter_align_pub(pick) as u64);
}

fn extension_index(name: &str) -> (usize, String, String) {
    let bytes = name.as_bytes();
    let mut slash: i64 = -1;
    let mut i: usize = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' {
            slash = i as i64;
        }
        i += 1;
    }
    let base_start = if slash >= 0 { (slash + 1) as usize } else { 0 };
    let base = name[base_start..].to_string();
    let mut dot: i64 = -1;
    i = 0;
    while i < bytes.len() {
        if bytes[i] == b'.' {
            dot = i as i64;
        }
        i += 1;
    }
    if dot <= slash || dot < 0 {
        return (0, String::new(), base);
    }
    let ext = name[(dot + 1) as usize..].to_string();
    if ext.is_empty() {
        return (0, String::new(), base);
    }
    let mut k: usize = 0;
    while k < ext.len() {
        if ext.as_bytes()[k] >= 0x80 {
            return (0, String::new(), base);
        }
        k += 1;
    }
    let mut found: usize = SORT_EXTENSIONS.len() + 1;
    let mut idx: usize = 0;
    while idx < SORT_EXTENSIONS.len() {
        let known = SORT_EXTENSIONS[idx];
        if known.len() == ext.len() {
            let mut equal = true;
            let mut m: usize = 0;
            while m < ext.len() {
                let mut c = ext.as_bytes()[m];
                if c >= b'A' && c <= b'Z' {
                    c += b'a' - b'A';
                }
                if c != known.as_bytes()[m] {
                    equal = false;
                    break;
                }
                m += 1;
            }
            if equal {
                found = idx + 1;
                break;
            }
        }
        idx += 1;
    }
    return (found, ext, base);
}

fn less_by_group(a: &Solid_Entry, b: &Solid_Entry) -> bool {
    if a.stream != b.stream {
        return !a.stream;
    }
    if a.stream {
        let ka = group_key(a.pick);
        let kb = group_key(b.pick);
        if ka != kb {
            return ka < kb;
        }
    }
    return a.entry.name.as_bytes() < b.entry.name.as_bytes();
}

fn less_by_extension(a: &Solid_Entry, b: &Solid_Entry) -> bool {
    if a.stream != b.stream {
        return !a.stream;
    }
    if !a.stream {
        return a.entry.name.as_bytes() < b.entry.name.as_bytes();
    }
    let ka = group_key(a.pick);
    let kb = group_key(b.pick);
    if ka != kb {
        return ka < kb;
    }
    let ra = extension_index(&a.entry.name);
    let rb = extension_index(&b.entry.name);
    if ra.0 != rb.0 {
        return ra.0 < rb.0;
    }
    if ra.1.as_bytes() != rb.1.as_bytes() {
        return ra.1.as_bytes() < rb.1.as_bytes();
    }
    if ra.2.as_bytes() != rb.2.as_bytes() {
        return ra.2.as_bytes() < rb.2.as_bytes();
    }
    return a.entry.name.as_bytes() < b.entry.name.as_bytes();
}

/// Sorts solid entries by stream/filter group and name.
pub fn sort_by_group(entries: &mut Vec<Solid_Entry>) {
    let mut i: usize = 1;
    while i < entries.len() {
        let mut j = i;
        while j > 0 {
            if less_by_group(&entries[j - 1], &entries[j]) {
                break;
            }
            if less_by_group(&entries[j], &entries[j - 1]) {
                entries.swap(j - 1, j);
            } else {
                break;
            }
            j -= 1;
        }
        i += 1;
    }
    return;
}

/// Sorts solid entries by stream/filter group, extension and name.
pub fn sort_by_extension(entries: &mut Vec<Solid_Entry>) {
    let mut i: usize = 1;
    while i < entries.len() {
        let mut j = i;
        while j > 0 {
            if !less_by_extension(&entries[j], &entries[j - 1]) {
                break;
            }
            entries.swap(j - 1, j);
            j -= 1;
        }
        i += 1;
    }
    return;
}
