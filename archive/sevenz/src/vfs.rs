//! A small in-memory VFS view over a reader or writer.
//! Reader roots snapshot the archive into memory; writer roots buffer changes and flush them into the writer on [`crate::writer::commit`].

use std::cell::RefCell;
use std::rc::Rc;

use crate::common::{
    Entry_Data, Entry_Options, Entry_Type, Error, File_Info, General_Error, Io_Error, Read_Options,
    Time,
};
use crate::io::Seek_From;
use crate::reader::{
    extract_current_to_dynamic, iterate, iterator_create, iterator_destroy, iterator_error,
    read_link, Reader,
};
use crate::update::remove_entry;
use crate::writer::{write_entry_info, Writer, Writer_Mode};

/// A node in the virtual file tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vfs_Node {
    /// Entry kind.
    pub kind: Entry_Type,
    /// File bytes or symlink target bytes.
    pub data: Vec<u8>,
    /// Whether this node is explicitly represented in the archive.
    pub explicit: bool,
    /// Error from lazy extraction, if any.
    pub error: Option<Error>,
    /// Unix mode when known.
    pub unix_mode: u32,
    /// Modification time when known.
    pub modification_time: Time,
}

impl Default for Vfs_Node {
    fn default() -> Self {
        return Vfs_Node {
            kind: Entry_Type::Regular,
            data: Vec::new(),
            explicit: true,
            error: None,
            unix_mode: 0,
            modification_time: Time::ZERO,
        };
    }
}

/// Shared VFS state for a root and the file handles opened through it.
#[derive(Clone, Debug)]
pub struct Vfs_State {
    /// Whether the owning reader/writer has been closed or committed.
    pub closed: bool,
    /// Whether writes are allowed.
    pub writable: bool,
    /// Whether removal and rename are supported (path updates only).
    pub mutable_tree: bool,
    /// Current ordered tree entries, excluding the root.
    pub entries: Vec<(String, Vfs_Node)>,
    /// Snapshot at root creation or the last flush.
    pub base: Vec<(String, Vfs_Node)>,
}

impl Vfs_State {
    /// Creates an empty state.
    pub fn new(writable: bool, mutable_tree: bool) -> Vfs_State {
        return Vfs_State {
            closed: false,
            writable,
            mutable_tree,
            entries: Vec::new(),
            base: Vec::new(),
        };
    }

    fn index_of(&self, path: &str) -> i64 {
        let mut i: usize = 0;
        while i < self.entries.len() {
            if self.entries[i].0 == path {
                return i as i64;
            }
            i += 1;
        }
        return -1;
    }

    fn get(&self, path: &str) -> Option<&Vfs_Node> {
        let idx = self.index_of(path);
        if idx < 0 {
            return None;
        }
        return Some(&self.entries[idx as usize].1);
    }

    fn get_mut(&mut self, path: &str) -> Option<&mut Vfs_Node> {
        let idx = self.index_of(path);
        if idx < 0 {
            return None;
        }
        return Some(&mut self.entries[idx as usize].1);
    }

    fn ensure_parents(&mut self, path: &str) {
        let bytes = path.as_bytes();
        let mut i: usize = 0;
        while i < bytes.len() {
            if bytes[i] == b'/' {
                let parent = path[..i].to_string();
                if !parent.is_empty() && self.index_of(&parent) < 0 {
                    self.entries.push((
                        parent,
                        Vfs_Node {
                            kind: Entry_Type::Directory,
                            data: Vec::new(),
                            explicit: false,
                            error: None,
                            unix_mode: 0o755,
                            modification_time: Time::ZERO,
                        },
                    ));
                }
            }
            i += 1;
        }
        return;
    }

    fn insert(&mut self, path: &str, node: Vfs_Node) {
        self.ensure_parents(path);
        let idx = self.index_of(path);
        if idx >= 0 {
            self.entries[idx as usize].1 = node;
        } else {
            self.entries.push((path.to_string(), node));
        }
        return;
    }

    fn is_dir_path(&self, path: &str) -> bool {
        if path.is_empty() {
            return true;
        }
        let found = self.get(path);
        match found {
            Some(node) => return node.kind == Entry_Type::Directory,
            None => return false,
        }
    }

    /// Returns the node at `path`, if any.
    pub fn node_at(&self, path: &str) -> Option<&Vfs_Node> {
        return self.get(path);
    }

    /// Counts nodes below `path`, including `path` itself when it is a node.
    pub fn count_below(&self, path: &str) -> usize {
        let prefix = if path.is_empty() {
            String::new()
        } else {
            let mut value = path.to_string();
            value.push('/');
            value
        };
        let mut n: usize = 0;
        let mut i: usize = 0;
        while i < self.entries.len() {
            let entry_path = &self.entries[i].0;
            if path.is_empty() || entry_path == path || entry_path.starts_with(&prefix) {
                n += 1;
            }
            i += 1;
        }
        return n;
    }
}

/// A borrowed handle to a VFS root or an opened member.
#[derive(Clone)]
pub struct Vfs_File {
    /// Shared tree state.
    pub state: Rc<RefCell<Vfs_State>>,
    /// Path within the root; empty for the root handle.
    pub path: String,
    /// Sequential position for `read`/`write`.
    pub position: i64,
    /// Last `read_at` offset, for the reader's forward-only rule.
    pub last_read_at: i64,
    /// Whether this handle allows writes.
    pub writable: bool,
    /// Whether this handle was closed.
    pub closed: bool,
    /// Whether this handle itself denotes a directory.
    pub is_directory: bool,
}

impl Vfs_File {
    fn normalize_path(&self, path: &str) -> Result<String, Io_Error> {
        if path.is_empty() || path == "." {
            if self.path.is_empty() {
                return Ok(String::new());
            }
            return Ok(self.path.clone());
        }
        if path.starts_with('/') {
            return Err(Io_Error::Permission_Denied);
        }
        let mut full = String::new();
        if !self.path.is_empty() {
            if self.is_directory {
                full.push_str(&self.path);
                if !full.ends_with('/') {
                    full.push('/');
                }
            } else {
                let bytes = self.path.as_bytes();
                let mut slash = bytes.len();
                while slash > 0 && bytes[slash - 1] != b'/' {
                    slash -= 1;
                }
                full.push_str(&self.path[..slash]);
            }
        }
        let mut start: usize = 0;
        let bytes = path.as_bytes();
        let end = bytes.len();
        while end > start {
            if bytes[start] == b'/' {
                start += 1;
                continue;
            }
            let mut next = start;
            while next < end && bytes[next] != b'/' {
                next += 1;
            }
            let part = &path[start..next];
            if part == "." {
                start = next;
                continue;
            }
            if part == ".." {
                return Err(Io_Error::Permission_Denied);
            }
            if !full.is_empty() && !full.ends_with('/') {
                full.push('/');
            }
            full.push_str(part);
            start = next;
        }
        while full.ends_with('/') && full.len() > 1 {
            full.pop();
        }
        return Ok(full);
    }

    fn check_open(&self) -> Result<(), Io_Error> {
        if self.closed {
            return Err(Io_Error::Closed);
        }
        let state = self.state.borrow();
        if state.closed {
            return Err(Io_Error::Closed);
        }
        return Ok(());
    }

    /// Returns whether the target is a directory.
    pub fn is_dir(&self) -> bool {
        if self.path.is_empty() {
            return true;
        }
        let state = self.state.borrow();
        if state.closed {
            return false;
        }
        return state.is_dir_path(&self.path);
    }

    /// Opens `path` read-only relative to this handle.
    pub fn open(&self, path: &str) -> Result<Vfs_File, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let full = match self.normalize_path(path) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let state = self.state.borrow();
        let is_dir = state.is_dir_path(&full);
        let node = state.get(&full);
        if node.is_none() && !is_dir {
            return Err(Io_Error::EOF);
        }
        drop(state);
        return Ok(Vfs_File {
            state: Rc::clone(&self.state),
            path: full,
            position: 0,
            last_read_at: 0,
            writable: false,
            closed: false,
            is_directory: is_dir,
        });
    }

    /// Creates or truncates `path` relative to this handle for writing.
    pub fn open_create(&self, path: &str) -> Result<Vfs_File, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let full = match self.normalize_path(path) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        {
            let state = self.state.borrow();
            if !state.writable || !self.writable {
                return Err(Io_Error::Permission_Denied);
            }
        }
        {
            let mut state = self.state.borrow_mut();
            state.insert(
                &full,
                Vfs_Node {
                    kind: Entry_Type::Regular,
                    data: Vec::new(),
                    explicit: true,
                    error: None,
                    unix_mode: 0o644,
                    modification_time: Time::ZERO,
                },
            );
        }
        return Ok(Vfs_File {
            state: Rc::clone(&self.state),
            path: full,
            position: 0,
            last_read_at: 0,
            writable: true,
            closed: false,
            is_directory: false,
        });
    }

    /// Reads from the current position.
    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let pos = self.position;
        let n = match self.read_at(buf, pos) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.position += n as i64;
        return Ok(n);
    }

    /// Reads at an absolute offset; backward offsets return `Unsupported`.
    pub fn read_at(&mut self, buf: &mut [u8], offset: i64) -> Result<usize, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        if offset < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if offset < self.last_read_at {
            return Err(Io_Error::Unsupported);
        }
        if buf.is_empty() && offset > 0 {
            return Ok(0);
        }
        let state = self.state.borrow();
        if self.path.is_empty() || state.is_dir_path(&self.path) {
            return Err(Io_Error::Unsupported);
        }
        let node = match state.get(&self.path) {
            Some(value) => value,
            None => return Err(Io_Error::EOF),
        };
        match node.error {
            Some(err) => return Err(error_to_io(&err)),
            None => {}
        }
        if node.kind != Entry_Type::Regular {
            return Err(Io_Error::Unsupported);
        }
        if offset as usize >= node.data.len() {
            if buf.is_empty() && offset as usize == node.data.len() {
                return Ok(0);
            }
            return Err(Io_Error::EOF);
        }
        let start = offset as usize;
        let mut n = node.data.len() - start;
        if n > buf.len() {
            n = buf.len();
        }
        let mut i: usize = 0;
        while i < n {
            buf[i] = node.data[start + i];
            i += 1;
        }
        drop(state);
        self.last_read_at = offset + n as i64;
        return Ok(n);
    }

    /// Writes at the current position.
    pub fn write(&mut self, data: &[u8]) -> Result<usize, Io_Error> {
        let pos = self.position;
        let n = match self.write_at(data, pos) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        self.position += n as i64;
        return Ok(n);
    }

    /// Writes at an absolute offset.
    pub fn write_at(&mut self, data: &[u8], offset: i64) -> Result<usize, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        if offset < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        let mut state = self.state.borrow_mut();
        if !state.writable || !self.writable {
            return Err(Io_Error::Permission_Denied);
        }
        if self.path.is_empty() || state.is_dir_path(&self.path) {
            return Err(Io_Error::Unsupported);
        }
        let path = self.path.clone();
        let exists = state.get_mut(&path);
        let node = match exists {
            Some(value) => value,
            None => {
                state.insert(
                    &path,
                    Vfs_Node {
                        kind: Entry_Type::Regular,
                        data: Vec::new(),
                        explicit: true,
                        error: None,
                        unix_mode: 0o644,
                        modification_time: Time::ZERO,
                    },
                );
                match state.get_mut(&path) {
                    Some(value) => value,
                    None => return Err(Io_Error::Unknown),
                }
            }
        };
        if node.kind != Entry_Type::Regular {
            return Err(Io_Error::Unsupported);
        }
        let end = offset as usize + data.len();
        if end > node.data.len() {
            node.data.resize(end, 0);
        }
        let mut i: usize = 0;
        while i < data.len() {
            node.data[offset as usize + i] = data[i];
            i += 1;
        }
        return Ok(data.len());
    }

    /// Zeroes a byte range.
    pub fn zero_range(&mut self, offset: i64, length: i64) -> Result<(), Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        if offset < 0 || length < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        let mut state = self.state.borrow_mut();
        if !state.writable || !self.writable {
            return Err(Io_Error::Permission_Denied);
        }
        if self.path.is_empty() || state.is_dir_path(&self.path) {
            return Err(Io_Error::Unsupported);
        }
        let node = match state.get_mut(&self.path) {
            Some(value) => value,
            None => return Err(Io_Error::EOF),
        };
        if node.kind != Entry_Type::Regular {
            return Err(Io_Error::Unsupported);
        }
        let start = offset as usize;
        let end = start + length as usize;
        let mut i = start;
        while i < end {
            if i >= node.data.len() {
                break;
            }
            node.data[i] = 0;
            i += 1;
        }
        return Ok(());
    }

    /// Truncates or extends the file.
    pub fn truncate(&mut self, length: i64) -> Result<(), Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        if length < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        let mut state = self.state.borrow_mut();
        if !state.writable || !self.writable {
            return Err(Io_Error::Permission_Denied);
        }
        if self.path.is_empty() || state.is_dir_path(&self.path) {
            return Err(Io_Error::Unsupported);
        }
        let node = match state.get_mut(&self.path) {
            Some(value) => value,
            None => return Err(Io_Error::EOF),
        };
        if node.kind != Entry_Type::Regular {
            return Err(Io_Error::Unsupported);
        }
        node.data.resize(length as usize, 0);
        return Ok(());
    }

    /// Returns the file size.
    pub fn size(&self) -> Result<i64, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let state = self.state.borrow();
        if self.path.is_empty() || state.is_dir_path(&self.path) {
            return Ok(0);
        }
        let node = match state.get(&self.path) {
            Some(value) => value,
            None => return Err(Io_Error::EOF),
        };
        match node.error {
            Some(err) => return Err(error_to_io(&err)),
            None => {}
        }
        return Ok(node.data.len() as i64);
    }

    /// Seeks the handle.
    pub fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let size = match self.size() {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let target = match whence {
            Seek_From::Start => offset,
            Seek_From::Current => self.position + offset,
            Seek_From::End => size + offset,
        };
        if target < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        self.position = target;
        return Ok(target);
    }

    ///
    pub fn close(&mut self) -> Result<(), Io_Error> {
        if !self.path.is_empty() {
            self.closed = true;
        }
        return Ok(());
    }

    /// Returns metadata for a path relative to this handle.
    pub fn stat(&self, path: &str) -> Result<Vfs_Metadata, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let full = match self.normalize_path(path) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let state = self.state.borrow();
        if full.is_empty() {
            return Ok(Vfs_Metadata {
                name: String::from("sevenz"),
                path: String::from("/"),
                kind: Entry_Type::Directory,
                size: 0,
            });
        }
        if state.is_dir_path(&full) {
            return Ok(Vfs_Metadata {
                name: base_name(&full),
                path: full_with_slash(&full),
                kind: Entry_Type::Directory,
                size: 0,
            });
        }
        let node = match state.get(&full) {
            Some(value) => value,
            None => return Err(Io_Error::EOF),
        };
        match node.error {
            Some(err) => return Err(error_to_io(&err)),
            None => {}
        }
        return Ok(Vfs_Metadata {
            name: base_name(&full),
            path: full_with_slash(&full),
            kind: node.kind,
            size: node.data.len() as i64,
        });
    }

    /// Reads a whole file relative to this handle.
    pub fn read_entire_file(&self, path: &str) -> Result<Vec<u8>, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let full = match self.normalize_path(path) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let state = self.state.borrow();
        let node = match state.get(&full) {
            Some(value) => value,
            None => return Err(Io_Error::EOF),
        };
        match node.error {
            Some(err) => return Err(error_to_io(&err)),
            None => {}
        }
        if node.kind != Entry_Type::Regular {
            return Err(Io_Error::Unsupported);
        }
        return Ok(node.data.clone());
    }

    /// Writes a whole file, creating it if needed.
    pub fn write_entire_file(&self, path: &str, data: &[u8]) -> Result<(), Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let full = match self.normalize_path(path) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut state = self.state.borrow_mut();
        if !state.writable || !self.writable {
            return Err(Io_Error::Permission_Denied);
        }
        if full.is_empty() || state.is_dir_path(&full) {
            return Err(Io_Error::Unsupported);
        }
        state.insert(
            &full,
            Vfs_Node {
                kind: Entry_Type::Regular,
                data: data.to_vec(),
                explicit: true,
                error: None,
                unix_mode: 0o644,
                modification_time: Time::ZERO,
            },
        );
        return Ok(());
    }

    /// Creates a directory and its parents.
    pub fn make_directory_all(&self, path: &str) -> Result<(), Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let full = match self.normalize_path(path) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        if full.is_empty() {
            return Ok(());
        }
        let mut state = self.state.borrow_mut();
        if !state.writable || !self.writable {
            return Err(Io_Error::Permission_Denied);
        }
        if state.get(&full).is_some() && !state.is_dir_path(&full) {
            return Err(Io_Error::Unknown);
        }
        let bytes = full.as_bytes();
        let mut i: usize = 0;
        while i <= bytes.len() {
            if i == bytes.len() || bytes[i] == b'/' {
                let prefix = full[..i].to_string();
                if !prefix.is_empty() {
                    let existing = state.get(&prefix);
                    let mut create = false;
                    match existing {
                        None => create = true,
                        Some(node) => {
                            if node.kind == Entry_Type::Directory {
                                create = true;
                            }
                        }
                    }
                    if create && state.index_of(&prefix) < 0 {
                        state.insert(
                            &prefix,
                            Vfs_Node {
                                kind: Entry_Type::Directory,
                                data: Vec::new(),
                                explicit: true,
                                error: None,
                                unix_mode: 0o755,
                                modification_time: Time::ZERO,
                            },
                        );
                    } else if create {
                        let idx = state.index_of(&prefix) as usize;
                        if state.entries[idx].0 == full {
                            state.entries[idx].1.explicit = true;
                        }
                    }
                }
            }
            i += 1;
        }
        return Ok(());
    }

    /// Lists the direct child names of a directory in insertion order.
    pub fn read_dir_names(&self, path: &str) -> Result<Vec<String>, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let full = match self.normalize_path(path) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        {
            let state = self.state.borrow();
            if !full.is_empty() && !state.is_dir_path(&full) {
                return Err(Io_Error::Unsupported);
            }
        }
        let state = self.state.borrow();
        let mut names: Vec<String> = Vec::new();
        let mut prefix = String::new();
        if !full.is_empty() {
            prefix.push_str(&full);
            prefix.push('/');
        }
        let mut i: usize = 0;
        while i < state.entries.len() {
            let entry_path = &state.entries[i].0;
            if entry_path.starts_with(&prefix) {
                let rest = &entry_path[prefix.len()..];
                let mut slash: Option<usize> = None;
                let bytes = rest.as_bytes();
                let mut k: usize = 0;
                while k < bytes.len() {
                    if bytes[k] == b'/' {
                        slash = Some(k);
                        break;
                    }
                    k += 1;
                }
                let child = match slash {
                    Some(pos) => &rest[..pos],
                    None => rest,
                };
                if !child.is_empty() {
                    let mut exists = false;
                    let mut n: usize = 0;
                    while n < names.len() {
                        if names[n] == child {
                            exists = true;
                            break;
                        }
                        n += 1;
                    }
                    if !exists {
                        names.push(child.to_string());
                    }
                }
            }
            i += 1;
        }
        return Ok(names);
    }

    /// Removes a file or directory path from a writable tree.
    pub fn remove(&self, path: &str) -> Result<(), Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let full = match self.normalize_path(path) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut state = self.state.borrow_mut();
        if state.closed {
            return Err(Io_Error::Closed);
        }
        if !state.writable || !self.writable {
            return Err(Io_Error::Permission_Denied);
        }
        if !state.mutable_tree {
            return Err(Io_Error::Unsupported);
        }
        if full.is_empty() {
            return Err(Io_Error::Permission_Denied);
        }
        let idx = state.index_of(&full);
        if idx < 0 {
            return Err(Io_Error::EOF);
        }
        let is_dir = state.entries[idx as usize].1.kind == Entry_Type::Directory;
        if is_dir {
            let mut keep: Vec<(String, Vfs_Node)> = Vec::new();
            let mut prefix = full.clone();
            prefix.push('/');
            let mut i: usize = 0;
            while i < state.entries.len() {
                if state.entries[i].0 == full || state.entries[i].0.starts_with(&prefix) {
                    // Drop this node and its descendants.
                } else {
                    keep.push(state.entries[i].clone());
                }
                i += 1;
            }
            state.entries = keep;
        } else {
            state.entries.remove(idx as usize);
        }
        return Ok(());
    }

    /// Renames a file or directory path and its descendants.
    pub fn rename(&self, from: &str, to: &str) -> Result<(), Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let src = match self.normalize_path(from) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let dst = match self.normalize_path(to) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let mut state = self.state.borrow_mut();
        if state.closed {
            return Err(Io_Error::Closed);
        }
        if !state.writable || !self.writable {
            return Err(Io_Error::Permission_Denied);
        }
        if !state.mutable_tree {
            return Err(Io_Error::Unsupported);
        }
        if src.is_empty() || dst.is_empty() {
            return Err(Io_Error::Permission_Denied);
        }
        if state.index_of(&src) < 0 {
            return Err(Io_Error::EOF);
        }
        if state.index_of(&dst) >= 0 {
            return Err(Io_Error::Unknown);
        }
        let mut prefix = src.clone();
        prefix.push('/');
        let mut changed: Vec<(String, Vfs_Node)> = Vec::new();
        let mut i: usize = 0;
        while i < state.entries.len() {
            let entry_path = state.entries[i].0.clone();
            let node = state.entries[i].1.clone();
            if entry_path == src {
                changed.push((dst.clone(), node));
            } else if entry_path.starts_with(&prefix) {
                let rest = &entry_path[src.len()..];
                let mut new_path = dst.clone();
                new_path.push_str(rest);
                changed.push((new_path, node));
            } else {
                changed.push((entry_path, node));
            }
            i += 1;
        }
        state.entries = changed;
        state.ensure_parents(&dst);
        return Ok(());
    }

    /// Counts nodes below this handle.
    pub fn walk_count(&self) -> Result<usize, Io_Error> {
        match self.check_open() {
            Ok(()) => {}
            Err(err) => return Err(err),
        };
        let state = self.state.borrow();
        if self.path.is_empty() {
            return Ok(state.entries.len());
        }
        let mut prefix = self.path.clone();
        prefix.push('/');
        let mut n: usize = 0;
        let mut i: usize = 0;
        while i < state.entries.len() {
            let entry_path = &state.entries[i].0;
            if entry_path == &self.path || entry_path.starts_with(&prefix) {
                n += 1;
            }
            i += 1;
        }
        return Ok(n);
    }
}

/// Metadata returned by [`Vfs_File::stat`].
#[derive(Clone, Debug, Default)]
pub struct Vfs_Metadata {
    /// Base name.
    pub name: String,
    /// Path within the root, with a leading slash.
    pub path: String,
    /// Entry kind.
    pub kind: Entry_Type,
    /// Size in bytes.
    pub size: i64,
}

fn base_name(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut start = bytes.len();
    while start > 0 && bytes[start - 1] != b'/' {
        start -= 1;
    }
    return path[start..].to_string();
}

fn full_with_slash(path: &str) -> String {
    let mut value = String::from("/");
    value.push_str(path);
    return value;
}

fn error_to_io(err: &Error) -> Io_Error {
    return crate::reader::map_io_error(err);
}

fn populate_reader(
    r: &Reader,
    options: &Read_Options,
    state: &Rc<RefCell<Vfs_State>>,
) -> Result<(), Error> {
    let mut entries: Vec<(String, Vfs_Node)> = Vec::new();
    let mut temp = Vfs_State::new(false, false);
    let mut it = iterator_create(r);
    loop {
        let next = iterate(&mut it);
        let entry = match next {
            Some(value) => value,
            None => break,
        };
        let fi = entry.0;
        let path = fi.path.clone();
        if path.is_empty() {
            continue;
        }
        let kind = fi.r#type;
        let mut node = Vfs_Node {
            kind,
            data: Vec::new(),
            explicit: true,
            error: None,
            unix_mode: fi.unix_mode,
            modification_time: fi.modification_time,
        };
        match kind {
            Entry_Type::Directory => {}
            Entry_Type::Symlink => match read_link(&mut it, options.clone()) {
                Ok(target) => {
                    node.data = target.as_bytes().to_vec();
                }
                Err(err) => {
                    node.error = Some(err);
                }
            },
            Entry_Type::Regular => {
                let mut data: Vec<u8> = Vec::new();
                match extract_current_to_dynamic(&mut it, &mut data, options.clone()) {
                    Ok(()) => {
                        node.data = data;
                    }
                    Err(err) => {
                        node.error = Some(err);
                    }
                }
            }
            Entry_Type::Hard_Link => {
                let mut data: Vec<u8> = Vec::new();
                match extract_current_to_dynamic(&mut it, &mut data, options.clone()) {
                    Ok(()) => {
                        node.data = data;
                    }
                    Err(err) => {
                        node.error = Some(err);
                    }
                }
            }
            Entry_Type::Named_Pipe
            | Entry_Type::Character_Device
            | Entry_Type::Block_Device
            | Entry_Type::Anti
            | Entry_Type::Unknown => {}
        }
        temp.insert(&path, node);
    }
    let it_pair = iterator_error(&it);
    let it_err = it_pair.1;
    iterator_destroy(&mut it);
    match it_err {
        Some(err) => {
            state.borrow_mut().entries = entries;
            return Err(err);
        }
        None => {}
    }
    entries = temp.entries;
    let mut guard = state.borrow_mut();
    guard.entries = entries.clone();
    guard.base = entries;
    guard.closed = false;
    return Ok(());
}

/// Exposes an open reader as a read-only VFS root.
pub fn reader_to_file(r: &Reader, options: Read_Options) -> Result<Vfs_File, Error> {
    if r.generation == 0 {
        return Err(Error::Io(Io_Error::Closed));
    }
    let cached = r.vfs.borrow().clone();
    let mut missing = false;
    let existing = match cached {
        Some(value) => value,
        None => {
            missing = true;
            Rc::new(RefCell::new(Vfs_State::new(false, false)))
        }
    };
    match populate_reader(r, &options, &existing) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if missing {
        r.vfs.borrow_mut().replace(Rc::clone(&existing));
    }
    return Ok(Vfs_File {
        state: existing,
        path: String::new(),
        position: 0,
        last_read_at: 0,
        writable: false,
        closed: false,
        is_directory: true,
    });
}

/// Exposes an active writer as a writable VFS root.
/// Changes are buffered in the tree and flushed into `sw` by [`crate::writer::commit`]; after commit the root and its handles are closed.
pub fn writer_to_file(sw: &mut Writer, options: Read_Options) -> Result<Vfs_File, Error> {
    match crate::writer::writer_ready(sw) {
        Ok(()) => {}
        Err(err) => return Err(err),
    }
    if let Some(existing) = sw.vfs.clone() {
        return Ok(Vfs_File {
            state: existing,
            path: String::new(),
            position: 0,
            last_read_at: 0,
            writable: true,
            closed: false,
            is_directory: true,
        });
    }
    let has_old = sw.mode == Writer_Mode::Update_Path || sw.mode == Writer_Mode::Update_Stream;
    let is_update_path = sw.mode == Writer_Mode::Update_Path;
    let state = Rc::new(RefCell::new(Vfs_State::new(true, is_update_path)));
    if has_old {
        let old_root = match reader_to_file(&sw.old, options) {
            Ok(value) => value,
            Err(err) => return Err(err),
        };
        let old_entries = {
            let guard = old_root.state.borrow();
            guard.entries.clone()
        };
        {
            let mut guard = state.borrow_mut();
            guard.entries = old_entries.clone();
            guard.base = old_entries;
        }
    }
    sw.vfs = Some(Rc::clone(&state));
    return Ok(Vfs_File {
        state,
        path: String::new(),
        position: 0,
        last_read_at: 0,
        writable: true,
        closed: false,
        is_directory: true,
    });
}

/// Marks a reader's VFS root closed when the reader closes.
pub fn close_reader_vfs(r: &mut Reader) {
    let cached = r.vfs.borrow().clone();
    match cached {
        Some(state) => {
            state.borrow_mut().closed = true;
        }
        None => {}
    }
    r.vfs.borrow_mut().take();
    return;
}

/// Marks a writer's VFS root closed when the writer commits or closes.
pub fn close_writer_vfs(sw: &mut Writer) {
    match &sw.vfs {
        Some(state) => {
            state.borrow_mut().closed = true;
        }
        None => {}
    }
    sw.vfs = None;
    return;
}

fn find_base_node<'a>(base: &'a [(String, Vfs_Node)], path: &str) -> Option<&'a Vfs_Node> {
    let mut i: usize = 0;
    while i < base.len() {
        if base[i].0 == path {
            return Some(&base[i].1);
        }
        i += 1;
    }
    return None;
}

fn find_current_node<'a>(current: &'a [(String, Vfs_Node)], path: &str) -> Option<&'a Vfs_Node> {
    let mut i: usize = 0;
    while i < current.len() {
        if current[i].0 == path {
            return Some(&current[i].1);
        }
        i += 1;
    }
    return None;
}

/// Flushes writer VFS changes into the writer before committing.
pub(crate) fn flush_writer(sw: &mut Writer) -> Result<(), Error> {
    let state_rc = match sw.vfs.clone() {
        Some(value) => value,
        None => return Ok(()),
    };
    let (base, current) = {
        let state = state_rc.borrow();
        (state.base.clone(), state.entries.clone())
    };
    let is_update = sw.mode == Writer_Mode::Update_Path || sw.mode == Writer_Mode::Update_Stream;
    let is_update_path = sw.mode == Writer_Mode::Update_Path;

    if is_update {
        let mut bi: usize = 0;
        while bi < base.len() {
            let path = base[bi].0.clone();
            let old = base[bi].1.clone();
            if !old.explicit {
                bi += 1;
                continue;
            }
            let found = find_current_node(&current, &path);
            let present = found.is_some();
            if !present {
                if !is_update_path {
                    return Err(Error::General(General_Error::Incompatible_Options));
                }
                match remove_entry(sw, &path) {
                    Ok(()) => {}
                    Err(err) => {
                        if err != Error::General(General_Error::Not_Found) {
                            return Err(err);
                        }
                    }
                }
            }
            bi += 1;
        }
    }

    let mut ci: usize = 0;
    while ci < current.len() {
        let path = current[ci].0.clone();
        let node = current[ci].1.clone();
        if !node.explicit {
            ci += 1;
            continue;
        }
        let found_base = find_base_node(&base, &path);
        let mut existed = false;
        let mut unchanged = false;
        match found_base {
            Some(old) => {
                if old.explicit {
                    existed = true;
                    if old.kind == node.kind && old.data == node.data {
                        unchanged = true;
                    }
                }
            }
            None => {}
        }
        if unchanged {
            ci += 1;
            continue;
        }
        if existed && !is_update_path {
            return Err(Error::General(General_Error::Incompatible_Options));
        }
        let mut fi = File_Info::default();
        fi.path = path.clone();
        fi.r#type = node.kind;
        fi.size = node.data.len() as i64;
        fi.unix_mode = node.unix_mode;
        fi.modification_time = node.modification_time;
        let mut options = Entry_Options::default();
        options.replace = existed && is_update_path;
        match node.kind {
            Entry_Type::Directory => match write_entry_info(sw, fi, Entry_Data::None, options) {
                Ok(()) => {}
                Err(err) => return Err(err),
            },
            Entry_Type::Symlink => {
                fi.link_target = match std::str::from_utf8(&node.data) {
                    Ok(text) => text.to_string(),
                    Err(_) => String::new(),
                };
                match write_entry_info(sw, fi, Entry_Data::None, options) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            }
            Entry_Type::Regular => {
                match write_entry_info(sw, fi, Entry_Data::Bytes(&node.data), options) {
                    Ok(()) => {}
                    Err(err) => return Err(err),
                }
            }
            Entry_Type::Hard_Link
            | Entry_Type::Named_Pipe
            | Entry_Type::Character_Device
            | Entry_Type::Block_Device
            | Entry_Type::Anti
            | Entry_Type::Unknown => {
                return Err(Error::General(General_Error::Unsupported_Entry));
            }
        }
        ci += 1;
    }

    let mut guard = state_rc.borrow_mut();
    guard.base = current;
    return Ok(());
}
