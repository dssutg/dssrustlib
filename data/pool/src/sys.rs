//! Private platform virtual-memory primitives for the pool's backing arena.
//! Only the operations the pool arena needs are kept: page size, reserve, commit and release.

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
compile_error!("pool supports POSIX platforms with mmap/mprotect and Windows");

#[cfg(not(any(unix, windows)))]
compile_error!("pool supports only POSIX platforms and Windows");

// --------------------------------------------------------------------------- POSIX ---------------------------------------------------------------------------

#[cfg(unix)]
mod imp {
    use super::*;
    use std::ffi::c_void;

    type CInt = i32;

    // off_t is 64-bit on all modern supported 64-bit targets and on the BSDs. 32-bit Linux glibc's default off_t is 32-bit; passing a zero i64 still places a zero low word in the argument slot on little-endian ABIs.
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
    }

    /// Returns the operating system page size.
    pub fn page_size() -> io::Result<usize> {
        // SAFETY: getpagesize has no preconditions.
        let size = unsafe { getpagesize() };
        if size <= 0 {
            return Err(io::Error::other(
                "getpagesize returned an invalid page size",
            ));
        }
        return Ok(size as usize);
    }

    /// Reserves `size` bytes of inaccessible, uncommitted virtual address space.
    /// # Safety
    /// `size` must be non-zero and page-aligned.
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
            return Err(io::Error::last_os_error());
        }
        return Ok(ptr.cast::<u8>());
    }

    /// Commits `size` bytes previously reserved by [`reserve`].
    /// # Safety
    /// The range must lie inside a live reservation owned by the caller.
    pub unsafe fn commit(ptr: *mut u8, size: usize) -> io::Result<()> {
        if mprotect(ptr.cast::<c_void>(), size, PROT_READ | PROT_WRITE) == 0 {
            return Ok(());
        }
        return Err(io::Error::last_os_error());
    }

    /// Releases a reservation previously returned by [`reserve`].
    /// # Safety
    /// `ptr`/`size` must describe a live reservation that is not used again.
    pub unsafe fn release(ptr: *mut u8, size: usize) {
        let _ = munmap(ptr.cast::<c_void>(), size);
        return;
    }
}

// --------------------------------------------------------------------------- Windows ---------------------------------------------------------------------------

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::c_void;

    type DWORD = u32;
    type SIZE_T = usize;
    type LPVOID = *mut c_void;

    const MEM_COMMIT: DWORD = 0x0000_1000;
    const MEM_RESERVE: DWORD = 0x0000_2000;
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

    /// Returns the operating system page size.
    pub fn page_size() -> io::Result<usize> {
        // SAFETY: GetSystemInfo initializes the structure it is given.
        let mut info = unsafe { std::mem::zeroed::<SystemInfo>() };
        unsafe { GetSystemInfo(&mut info) };
        if info.page_size == 0 {
            return Err(io::Error::other(
                "GetSystemInfo returned an invalid page size",
            ));
        }
        return Ok(info.page_size as usize);
    }

    /// Reserves `size` bytes of inaccessible, uncommitted virtual address space.
    /// # Safety
    /// `size` must be non-zero.
    pub unsafe fn reserve(size: usize) -> io::Result<*mut u8> {
        let ptr = VirtualAlloc(ptr::null_mut(), size, MEM_RESERVE, PAGE_NOACCESS);
        if ptr.is_null() {
            return Err(io::Error::last_os_error());
        }
        return Ok(ptr.cast::<u8>());
    }

    /// Commits `size` bytes previously reserved by [`reserve`].
    /// # Safety
    /// The range must lie inside a live reservation owned by the caller.
    pub unsafe fn commit(ptr: *mut u8, size: usize) -> io::Result<()> {
        let result = VirtualAlloc(ptr.cast::<c_void>(), size, MEM_COMMIT, PAGE_READWRITE);
        if result.is_null() {
            return Err(io::Error::last_os_error());
        }
        return Ok(());
    }

    /// Releases a reservation previously returned by [`reserve`].
    /// # Safety
    /// `ptr` must be a live reservation base that is not used again.
    pub unsafe fn release(ptr: *mut u8, _size: usize) {
        // MEM_RELEASE requires dwSize == 0 and releases the whole reservation.
        let _ = VirtualFree(ptr.cast::<c_void>(), 0, MEM_RELEASE);
        return;
    }
}

pub use imp::{commit, page_size, release, reserve};
