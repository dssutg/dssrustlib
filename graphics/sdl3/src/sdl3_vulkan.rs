use crate::*;

unsafe extern "C" {
    /// SDL C binding `SDL_Vulkan_LoadLibrary`.
    #[link_name = "SDL_Vulkan_LoadLibrary"]
    pub fn Vulkan_LoadLibrary(path: *const c_char) -> bool;
    /// SDL C binding `SDL_Vulkan_GetVkGetInstanceProcAddr`.
    #[link_name = "SDL_Vulkan_GetVkGetInstanceProcAddr"]
    pub fn Vulkan_GetVkGetInstanceProcAddr() -> FunctionPointer;
    /// SDL C binding `SDL_Vulkan_UnloadLibrary`.
    #[link_name = "SDL_Vulkan_UnloadLibrary"]
    pub fn Vulkan_UnloadLibrary();
    /// SDL C binding `SDL_Vulkan_GetInstanceExtensions`.
    #[link_name = "SDL_Vulkan_GetInstanceExtensions"]
    pub fn Vulkan_GetInstanceExtensions(count: *mut u32) -> *mut *const c_char;
    /// SDL C binding `SDL_Vulkan_CreateSurface`.
    #[link_name = "SDL_Vulkan_CreateSurface"]
    pub fn Vulkan_CreateSurface(
        window: *mut Window,
        instance: crate::vk::Instance,
        allocator: *mut crate::vk::AllocationCallbacks,
        surface: *mut crate::vk::SurfaceKHR,
    ) -> bool;
    /// SDL C binding `SDL_Vulkan_DestroySurface`.
    #[link_name = "SDL_Vulkan_DestroySurface"]
    pub fn Vulkan_DestroySurface(
        instance: crate::vk::Instance,
        surface: crate::vk::SurfaceKHR,
        allocator: *mut crate::vk::AllocationCallbacks,
    );
    /// SDL C binding `SDL_Vulkan_GetPresentationSupport`.
    #[link_name = "SDL_Vulkan_GetPresentationSupport"]
    pub fn Vulkan_GetPresentationSupport(
        instance: crate::vk::Instance,
        physicalDevice: crate::vk::PhysicalDevice,
        queueFamilyIndex: u32,
    ) -> bool;
}
