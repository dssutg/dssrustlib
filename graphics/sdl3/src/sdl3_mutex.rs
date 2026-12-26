use crate::*;

/// SDL struct `Mutex`.
#[repr(C)]
pub struct Mutex {
    _private: [u8; 0],
}

/// SDL struct `RWLock`.
#[repr(C)]
pub struct RWLock {
    _private: [u8; 0],
}

/// SDL struct `Semaphore`.
#[repr(C)]
pub struct Semaphore {
    _private: [u8; 0],
}

/// SDL struct `Condition`.
#[repr(C)]
pub struct Condition {
    _private: [u8; 0],
}

/// SDL enum `InitStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum InitStatus {
    /// Enumerator `UNINITIALIZED`.
    UNINITIALIZED = 0,
    /// Enumerator `INITIALIZING`.
    INITIALIZING = 1,
    /// Enumerator `INITIALIZED`.
    INITIALIZED = 2,
    /// Enumerator `UNINITIALIZING`.
    UNINITIALIZING = 3,
}

/// SDL struct `InitState`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InitState {
    /// Field `status`.
    pub status: AtomicInt,
    /// Field `thread`.
    pub thread: ThreadID,
    /// Field `reserved`.
    pub reserved: *mut c_void,
}

unsafe extern "C" {
    /// SDL C binding `SDL_CreateMutex`.
    #[link_name = "SDL_CreateMutex"]
    pub fn CreateMutex() -> *mut Mutex;
    /// SDL C binding `SDL_LockMutex`.
    #[link_name = "SDL_LockMutex"]
    pub fn LockMutex(mutex: *mut Mutex);
    /// SDL C binding `SDL_TryLockMutex`.
    #[link_name = "SDL_TryLockMutex"]
    pub fn TryLockMutex(mutex: *mut Mutex) -> bool;
    /// SDL C binding `SDL_UnlockMutex`.
    #[link_name = "SDL_UnlockMutex"]
    pub fn UnlockMutex(mutex: *mut Mutex);
    /// SDL C binding `SDL_DestroyMutex`.
    #[link_name = "SDL_DestroyMutex"]
    pub fn DestroyMutex(mutex: *mut Mutex);
    /// SDL C binding `SDL_CreateRWLock`.
    #[link_name = "SDL_CreateRWLock"]
    pub fn CreateRWLock() -> *mut RWLock;
    /// SDL C binding `SDL_LockRWLockForReading`.
    #[link_name = "SDL_LockRWLockForReading"]
    pub fn LockRWLockForReading(rwlock: *mut RWLock);
    /// SDL C binding `SDL_LockRWLockForWriting`.
    #[link_name = "SDL_LockRWLockForWriting"]
    pub fn LockRWLockForWriting(rwlock: *mut RWLock);
    /// SDL C binding `SDL_TryLockRWLockForReading`.
    #[link_name = "SDL_TryLockRWLockForReading"]
    pub fn TryLockRWLockForReading(rwlock: *mut RWLock) -> bool;
    /// SDL C binding `SDL_TryLockRWLockForWriting`.
    #[link_name = "SDL_TryLockRWLockForWriting"]
    pub fn TryLockRWLockForWriting(rwlock: *mut RWLock) -> bool;
    /// SDL C binding `SDL_UnlockRWLock`.
    #[link_name = "SDL_UnlockRWLock"]
    pub fn UnlockRWLock(rwlock: *mut RWLock);
    /// SDL C binding `SDL_DestroyRWLock`.
    #[link_name = "SDL_DestroyRWLock"]
    pub fn DestroyRWLock(rwlock: *mut RWLock);
    /// SDL C binding `SDL_CreateSemaphore`.
    #[link_name = "SDL_CreateSemaphore"]
    pub fn CreateSemaphore(initial_value: u32) -> *mut Semaphore;
    /// SDL C binding `SDL_DestroySemaphore`.
    #[link_name = "SDL_DestroySemaphore"]
    pub fn DestroySemaphore(sem: *mut Semaphore);
    /// SDL C binding `SDL_GetSemaphoreValue`.
    #[link_name = "SDL_GetSemaphoreValue"]
    pub fn GetSemaphoreValue(sem: *mut Semaphore) -> u32;
    /// SDL C binding `SDL_SignalSemaphore`.
    #[link_name = "SDL_SignalSemaphore"]
    pub fn SignalSemaphore(sem: *mut Semaphore);
    /// SDL C binding `SDL_TryWaitSemaphore`.
    #[link_name = "SDL_TryWaitSemaphore"]
    pub fn TryWaitSemaphore(sem: *mut Semaphore) -> bool;
    /// SDL C binding `SDL_WaitSemaphore`.
    #[link_name = "SDL_WaitSemaphore"]
    pub fn WaitSemaphore(sem: *mut Semaphore);
    /// SDL C binding `SDL_WaitSemaphoreTimeout`.
    #[link_name = "SDL_WaitSemaphoreTimeout"]
    pub fn WaitSemaphoreTimeout(sem: *mut Semaphore, timeout_ms: i32);
    /// SDL C binding `SDL_CreateCondition`.
    #[link_name = "SDL_CreateCondition"]
    pub fn CreateCondition() -> *mut Condition;
    /// SDL C binding `SDL_DestroyCondition`.
    #[link_name = "SDL_DestroyCondition"]
    pub fn DestroyCondition(cond: *mut Condition);
    /// SDL C binding `SDL_SignalCondition`.
    #[link_name = "SDL_SignalCondition"]
    pub fn SignalCondition(cond: *mut Condition);
    /// SDL C binding `SDL_BroadcastCondition`.
    #[link_name = "SDL_BroadcastCondition"]
    pub fn BroadcastCondition(cond: *mut Condition);
    /// SDL C binding `SDL_WaitCondition`.
    #[link_name = "SDL_WaitCondition"]
    pub fn WaitCondition(cond: *mut Condition, mutex: *mut Mutex);
    /// SDL C binding `SDL_WaitConditionTimeout`.
    #[link_name = "SDL_WaitConditionTimeout"]
    pub fn WaitConditionTimeout(cond: *mut Condition, mutex: *mut Mutex, timeout_ms: i32) -> bool;
    /// SDL C binding `SDL_ShouldInit`.
    #[link_name = "SDL_ShouldInit"]
    pub fn ShouldInit(state: *mut InitState) -> bool;
    /// SDL C binding `SDL_ShouldQuit`.
    #[link_name = "SDL_ShouldQuit"]
    pub fn ShouldQuit(state: *mut InitState) -> bool;
    /// SDL C binding `SDL_SetInitialized`.
    #[link_name = "SDL_SetInitialized"]
    pub fn SetInitialized(state: *mut InitState, initialized: bool);
}
