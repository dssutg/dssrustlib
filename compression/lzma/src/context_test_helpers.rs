use crate::errors::Io_Error;
use crate::io::{Context, Input_Stream, Seek_From};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lzma_Test_Format {
    Lzma,
    Raw,
    Lzma2,
}

pub struct Trickle_Reader {
    pub data: Vec<u8>,
    pub position: usize,
    pub chunk: usize,
    pub seekable: bool,
}

impl Input_Stream for Trickle_Reader {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        if self.position >= self.data.len() {
            return Err(Io_Error::EOF);
        }
        let mut count = self.chunk;
        if count > buf.len() {
            count = buf.len();
        }
        let left = self.data.len() - self.position;
        if count > left {
            count = left;
        }
        let mut i: usize = 0;
        while i < count {
            buf[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += count;
        return Ok(count);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        if !self.seekable {
            return Err(Io_Error::Unsupported);
        }
        let target: i64;
        match whence {
            Seek_From::Start => target = offset,
            Seek_From::Current => target = self.position as i64 + offset,
            Seek_From::End => target = self.data.len() as i64 + offset,
        }
        if target < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if target as usize > self.data.len() {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return Ok(target);
    }

    fn size(&mut self) -> Result<i64, Io_Error> {
        if !self.seekable {
            return Err(Io_Error::Unsupported);
        }
        return Ok(self.data.len() as i64);
    }
}

pub struct Slice_Stream {
    pub data: Vec<u8>,
    pub position: usize,
}

impl Input_Stream for Slice_Stream {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Io_Error> {
        if self.position >= self.data.len() {
            return Err(Io_Error::EOF);
        }
        let mut count = buf.len();
        let left = self.data.len() - self.position;
        if count > left {
            count = left;
        }
        let mut i: usize = 0;
        while i < count {
            buf[i] = self.data[self.position + i];
            i += 1;
        }
        self.position += count;
        return Ok(count);
    }

    fn seek(&mut self, offset: i64, whence: Seek_From) -> Result<i64, Io_Error> {
        let target: i64;
        match whence {
            Seek_From::Start => target = offset,
            Seek_From::Current => target = self.position as i64 + offset,
            Seek_From::End => target = self.data.len() as i64 + offset,
        }
        if target < 0 {
            return Err(Io_Error::Invalid_Offset);
        }
        if target as usize > self.data.len() {
            self.position = self.data.len();
        } else {
            self.position = target as usize;
        }
        return Ok(target);
    }

    fn size(&mut self) -> Result<i64, Io_Error> {
        return Ok(self.data.len() as i64);
    }
}

pub fn stream_test_context(kind: usize, data: &mut Vec<u8>) -> Context {
    match kind {
        0 => return Context::init_context_from_slice(data),
        1 => {
            let stream = Slice_Stream {
                data: data.clone(),
                position: 0,
            };
            return Context::init_context_from_stream(Box::new(stream));
        }
        2 => {
            let stream = Trickle_Reader {
                data: data.clone(),
                position: 0,
                chunk: 1,
                seekable: false,
            };
            return Context::init_context_from_stream(Box::new(stream));
        }
        _ => {
            let stream = Trickle_Reader {
                data: data.clone(),
                position: 0,
                chunk: 4097,
                seekable: true,
            };
            return Context::init_context_from_stream(Box::new(stream));
        }
    }
}

pub fn stream_test_context_trickle(data: &[u8], chunk: usize, seekable: bool) -> Context {
    let stream = Trickle_Reader {
        data: data.to_vec(),
        position: 0,
        chunk,
        seekable,
    };
    return Context::init_context_from_stream(Box::new(stream));
}

static TEST_RAND_STATE: AtomicU64 = AtomicU64::new(0x1234_5678_9ABC_DEF0);

pub fn test_rand_next() -> u32 {
    let mut state = TEST_RAND_STATE.load(Ordering::Relaxed);
    loop {
        let next = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        match TEST_RAND_STATE.compare_exchange(state, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return (next >> 32) as u32,
            Err(actual) => state = actual,
        }
    }
}

use crate::io::{Compress_Options, Progress, Progress_Handler};
use std::sync::{Arc, Mutex};

pub struct Progress_Log_State {
    pub calls: Vec<Progress>,
    pub cancel_at: usize,
}

pub struct Test_Progress_Log {
    pub state: Mutex<Progress_Log_State>,
}

impl Test_Progress_Log {
    pub fn new() -> Test_Progress_Log {
        return Test_Progress_Log {
            state: Mutex::new(Progress_Log_State {
                calls: Vec::new(),
                cancel_at: 0,
            }),
        };
    }

    pub fn clear(&self) {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        guard.calls.clear();
        return;
    }

    pub fn set_cancel_at(&self, value: usize) {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        guard.cancel_at = value;
        return;
    }

    pub fn call_count(&self) -> usize {
        let guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return 0,
        };
        return guard.calls.len();
    }

    pub fn calls(&self) -> Vec<Progress> {
        let guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return Vec::new(),
        };
        return guard.calls.clone();
    }
}

impl Progress_Handler for Test_Progress_Log {
    fn progress(&self, progress: &Progress) -> bool {
        let mut guard = match self.state.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        guard.calls.push(progress.clone());
        return guard.cancel_at > 0 && guard.calls.len() >= guard.cancel_at;
    }
}

pub fn progress_options(log: &Arc<Test_Progress_Log>, base: Compress_Options) -> Compress_Options {
    log.clear();
    let mut opts = base;
    let handler: Arc<dyn Progress_Handler> = log.clone();
    opts.progress = Some(handler);
    return opts;
}
