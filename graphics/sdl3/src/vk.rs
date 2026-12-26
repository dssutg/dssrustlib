//! Minimal Vulkan ABI definitions referenced by the SDL3 Vulkan bindings.

/// Vulkan dispatchable handle (opaque pointer).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Handle(pub *mut core::ffi::c_void);

/// Vulkan non-dispatchable handle (64-bit integer handle).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct NonDispatchableHandle(pub u64);

/// Vulkan `VkInstance` handle.
pub type Instance = Handle;

/// Vulkan `VkPhysicalDevice` handle.
pub type PhysicalDevice = Handle;

/// Vulkan `VkSurfaceKHR` handle.
pub type SurfaceKHR = NonDispatchableHandle;

/// Vulkan `VkSystemAllocationScope` enum value used by allocator callbacks.
pub type SystemAllocationScope = u32;

/// Vulkan `VkInternalAllocationType` enum value used by allocator callbacks.
pub type InternalAllocationType = u32;

/// Allocator callback for host memory allocation.
pub type ProcAllocationFunction = Option<
    unsafe extern "system" fn(
        pUserData: *mut core::ffi::c_void,
        size: usize,
        alignment: usize,
        allocationScope: SystemAllocationScope,
    ) -> *mut core::ffi::c_void,
>;

/// Allocator callback for host memory reallocation.
pub type ProcReallocationFunction = Option<
    unsafe extern "system" fn(
        pUserData: *mut core::ffi::c_void,
        pOriginal: *mut core::ffi::c_void,
        size: usize,
        alignment: usize,
        allocationScope: SystemAllocationScope,
    ) -> *mut core::ffi::c_void,
>;

/// Allocator callback for freeing host memory.
pub type ProcFreeFunction = Option<
    unsafe extern "system" fn(pUserData: *mut core::ffi::c_void, pMemory: *mut core::ffi::c_void),
>;

/// Allocator callback for internal allocation notifications.
pub type ProcInternalAllocationNotification = Option<
    unsafe extern "system" fn(
        pUserData: *mut core::ffi::c_void,
        size: usize,
        allocationType: InternalAllocationType,
        allocationScope: SystemAllocationScope,
    ),
>;

/// Allocator callback for internal free notifications.
pub type ProcInternalFreeNotification = Option<
    unsafe extern "system" fn(
        pUserData: *mut core::ffi::c_void,
        size: usize,
        allocationType: InternalAllocationType,
        allocationScope: SystemAllocationScope,
    ),
>;

/// Vulkan `VkAllocationCallbacks` callback table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationCallbacks {
    /// User data passed to the allocator callbacks.
    pub pUserData: *mut core::ffi::c_void,
    /// Allocation callback.
    pub pfnAllocation: ProcAllocationFunction,
    /// Reallocation callback.
    pub pfnReallocation: ProcReallocationFunction,
    /// Free callback.
    pub pfnFree: ProcFreeFunction,
    /// Internal allocation notification callback.
    pub pfnInternalAllocation: ProcInternalAllocationNotification,
    /// Internal free notification callback.
    pub pfnInternalFree: ProcInternalFreeNotification,
}
