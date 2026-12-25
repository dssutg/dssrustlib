//! Platform virtual-memory primitives.
//!
//! The arena reserves one large, inaccessible address range and then commits
//! pages from the front as the bump pointer advances. On POSIX this is
//! `mmap(PROT_NONE)` + `mprotect`, and on Windows it is `VirtualAlloc` with
//! `MEM_RESERVE` and `MEM_COMMIT`. There is deliberately no chunked/heap
//! fallback: every arena is backed by a real virtual reservation.

use std::io;
use std::ptr;

#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "dragonfly",
        target_os = "netbsd",
        target_os = "openbsd"
    ))
))]
compile_error!("arena supports POSIX platforms with mmap/mprotect and Windows");

#[cfg(not(any(unix, windows)))]
compile_error!("arena supports only POSIX platforms and Windows");

// ---------------------------------------------------------------------------
// POSIX
// ---------------------------------------------------------------------------

#[cfg(unix)]
mod imp {
    use super::*;
    use std::ffi::c_void;

    type CInt = i32;

    // off_t is 64-bit on all modern supported 64-bit targets and on the BSDs.
    // 32-bit Linux glibc's default off_t is 32-bit; passing a zero i64 still
    // places a zero low word in the argument slot on little-endian ABIs.
    type OffT = i64;

    #[cfg(any(target_os = "linux", target_os = "android"))]
    const MAP_ANONYMOUS: CInt = 0x20;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const MAP_NORESERVE: CInt = 0x4000;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    const MAP_NORESERVE: CInt = 0;
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "dragonfly",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    const MAP_ANONYMOUS: CInt = 0x1000;

    const PROT_NONE: CInt = 0;
    const PROT_READ: CInt = 1;
    const PROT_WRITE: CInt = 2;
    const MAP_PRIVATE: CInt = 0x02;
    const MAP_FAILED: *mut c_void = !0usize as *mut c_void;

    // `MADV_DONTNEED` has the same value on the supported Unix targets. It is
    // best-effort: releasing physical pages early is an optimization, while
    // mprotect(PROT_NONE) is what actually makes reset pages inaccessible.
    const MADV_DONTNEED: CInt = 4;

    extern "C" {
        fn getpagesize() -> CInt;
        fn mmap(
            addr: *mut c_void,
            length: usize,
            prot: CInt,
            flags: CInt,
            fd: CInt,
            offset: OffT,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, length: usize) -> CInt;
        fn mprotect(addr: *mut c_void, length: usize, prot: CInt) -> CInt;
        fn madvise(addr: *mut c_void, length: usize, advice: CInt) -> CInt;
    }

    pub fn page_size() -> io::Result<usize> {
        // SAFETY: getpagesize has no preconditions.
        let size = unsafe { getpagesize() };
        if size <= 0 {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "getpagesize returned an invalid page size",
            ));
        }
        Ok(size as usize)
    }

    pub unsafe fn reserve(size: usize) -> io::Result<*mut u8> {
        let ptr = mmap(
            ptr::null_mut(),
            size,
            PROT_NONE,
            MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE,
            -1,
            0 as OffT,
        );
        if ptr == MAP_FAILED {
            Err(io::Error::last_os_error())
        } else {
            Ok(ptr.cast::<u8>())
        }
    }

    pub unsafe fn commit(ptr: *mut u8, size: usize) -> io::Result<()> {
        if mprotect(ptr.cast::<c_void>(), size, PROT_READ | PROT_WRITE) == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    pub unsafe fn decommit(ptr: *mut u8, size: usize) -> io::Result<()> {
        // Discard backing pages first (best-effort), then make the range
        // inaccessible. If mprotect fails the pages are still committed and
        // writable, so the caller can safely fall back to rewinding.
        let _ = madvise(ptr.cast::<c_void>(), size, MADV_DONTNEED);
        if mprotect(ptr.cast::<c_void>(), size, PROT_NONE) == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    pub unsafe fn release(ptr: *mut u8, size: usize) {
        let _ = munmap(ptr.cast::<c_void>(), size);
    }
}

// ---------------------------------------------------------------------------
// Windows
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::c_void;

    type DWORD = u32;
    type SIZE_T = usize;
    type LPVOID = *mut c_void;

    const MEM_COMMIT: DWORD = 0x0000_1000;
    const MEM_RESERVE: DWORD = 0x0000_2000;
    const MEM_DECOMMIT: DWORD = 0x0000_4000;
    const MEM_RELEASE: DWORD = 0x0000_8000;
    const PAGE_NOACCESS: DWORD = 0x01;
    const PAGE_READWRITE: DWORD = 0x04;

    #[repr(C)]
    #[allow(dead_code)]
    struct SystemInfo {
        processor_architecture: u16,
        reserved: u16,
        page_size: u32,
        minimum_application_address: LPVOID,
        maximum_application_address: LPVOID,
        active_processor_mask: usize,
        number_of_processors: u32,
        processor_type: u32,
        allocation_granularity: u32,
        processor_level: u16,
        processor_revision: u16,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemInfo(info: *mut SystemInfo);
        fn VirtualAlloc(
            address: LPVOID,
            size: SIZE_T,
            allocation_type: DWORD,
            protect: DWORD,
        ) -> LPVOID;
        fn VirtualFree(address: LPVOID, size: SIZE_T, free_type: DWORD) -> i32;
    }

    pub fn page_size() -> io::Result<usize> {
        // SAFETY: GetSystemInfo initializes the structure it is given.
        let mut info = unsafe { std::mem::zeroed::<SystemInfo>() };
        unsafe { GetSystemInfo(&mut info) };
        if info.page_size == 0 {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "GetSystemInfo returned an invalid page size",
            ));
        }
        Ok(info.page_size as usize)
    }

    pub unsafe fn reserve(size: usize) -> io::Result<*mut u8> {
        let ptr = VirtualAlloc(ptr::null_mut(), size, MEM_RESERVE, PAGE_NOACCESS);
        if ptr.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(ptr.cast::<u8>())
        }
    }

    pub unsafe fn commit(ptr: *mut u8, size: usize) -> io::Result<()> {
        let result = VirtualAlloc(ptr.cast::<c_void>(), size, MEM_COMMIT, PAGE_READWRITE);
        if result.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub unsafe fn decommit(ptr: *mut u8, size: usize) -> io::Result<()> {
        if VirtualFree(ptr.cast::<c_void>(), size, MEM_DECOMMIT) != 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    pub unsafe fn release(ptr: *mut u8, _size: usize) {
        // MEM_RELEASE requires dwSize == 0 and releases the whole reservation.
        let _ = VirtualFree(ptr.cast::<c_void>(), 0, MEM_RELEASE);
    }
}

pub use imp::{commit, decommit, page_size, release, reserve};
