use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct SpinLock(pub c_int);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct AtomicInt(pub c_int);

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct AtomicU32(pub u32);

/// Memory barrier releasing previous writes; alias for [`MemoryBarrierReleaseFunction`].
pub fn MemoryBarrierRelease() {
    unsafe {
        MemoryBarrierReleaseFunction();
    }
    return;
}
/// Memory barrier acquiring subsequent reads; alias for [`MemoryBarrierAcquireFunction`].
pub fn MemoryBarrierAcquire() {
    unsafe {
        MemoryBarrierAcquireFunction();
    }
    return;
}
/// PAUSE/yield hint for spin loops.
pub fn CPUPauseInstruction() {
    core::hint::spin_loop();
    return;
}

unsafe extern "C" {
    /// SDL C binding `SDL_TryLockSpinlock`.
    #[link_name = "SDL_TryLockSpinlock"]
    pub fn TryLockSpinlock(lock: *mut SpinLock) -> bool;
    /// SDL C binding `SDL_LockSpinlock`.
    #[link_name = "SDL_LockSpinlock"]
    pub fn LockSpinlock(lock: *mut SpinLock);
    /// SDL C binding `SDL_UnlockSpinlock`.
    #[link_name = "SDL_UnlockSpinlock"]
    pub fn UnlockSpinlock(lock: *mut SpinLock);
    /// SDL C binding `SDL_MemoryBarrierReleaseFunction`.
    #[link_name = "SDL_MemoryBarrierReleaseFunction"]
    pub fn MemoryBarrierReleaseFunction();
    /// SDL C binding `SDL_MemoryBarrierAcquireFunction`.
    #[link_name = "SDL_MemoryBarrierAcquireFunction"]
    pub fn MemoryBarrierAcquireFunction();
    /// SDL C binding `SDL_CompareAndSwapAtomicInt`.
    #[link_name = "SDL_CompareAndSwapAtomicInt"]
    pub fn CompareAndSwapAtomicInt(a: *mut AtomicInt, oldval: c_int, newval: c_int) -> bool;
    /// SDL C binding `SDL_SetAtomicInt`.
    #[link_name = "SDL_SetAtomicInt"]
    pub fn SetAtomicInt(a: *mut AtomicInt, v: c_int) -> c_int;
    /// SDL C binding `SDL_GetAtomicInt`.
    #[link_name = "SDL_GetAtomicInt"]
    pub fn GetAtomicInt(a: *mut AtomicInt) -> c_int;
    /// SDL C binding `SDL_AddAtomicInt`.
    #[link_name = "SDL_AddAtomicInt"]
    pub fn AddAtomicInt(a: *mut AtomicInt, v: c_int) -> c_int;
    /// SDL C binding `SDL_CompareAndSwapAtomicU32`.
    #[link_name = "SDL_CompareAndSwapAtomicU32"]
    pub fn CompareAndSwapAtomicU32(a: *mut AtomicU32, oldval: u32, newval: u32) -> bool;
    /// SDL C binding `SDL_SetAtomicU32`.
    #[link_name = "SDL_SetAtomicU32"]
    pub fn SetAtomicU32(a: *mut AtomicU32, v: u32) -> u32;
    /// SDL C binding `SDL_GetAtomicU32`.
    #[link_name = "SDL_GetAtomicU32"]
    pub fn GetAtomicU32(a: *mut AtomicU32) -> u32;
    /// SDL C binding `SDL_AddAtomicU32`.
    #[link_name = "SDL_AddAtomicU32"]
    pub fn AddAtomicU32(a: *mut AtomicU32) -> u32;
    /// SDL C binding `SDL_CompareAndSwapAtomicPointer`.
    #[link_name = "SDL_CompareAndSwapAtomicPointer"]
    pub fn CompareAndSwapAtomicPointer(
        a: *mut *mut c_void,
        oldval: *mut c_void,
        newval: *mut c_void,
    ) -> bool;
    /// SDL C binding `SDL_SetAtomicPointer`.
    #[link_name = "SDL_SetAtomicPointer"]
    pub fn SetAtomicPointer(a: *mut *mut c_void, v: *mut c_void) -> *mut c_void;
    /// SDL C binding `SDL_GetAtomicPointer`.
    #[link_name = "SDL_GetAtomicPointer"]
    pub fn GetAtomicPointer(a: *mut *mut c_void) -> *mut c_void;
}
