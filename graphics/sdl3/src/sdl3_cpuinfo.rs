use crate::*;

/// SDL constant `CACHELINE_SIZE`.
pub const CACHELINE_SIZE: i32 = 128;

unsafe extern "C" {
    /// SDL C binding `SDL_GetNumLogicalCPUCores`.
    #[link_name = "SDL_GetNumLogicalCPUCores"]
    pub fn GetNumLogicalCPUCores() -> c_int;
    /// SDL C binding `SDL_GetCPUCacheLineSize`.
    #[link_name = "SDL_GetCPUCacheLineSize"]
    pub fn GetCPUCacheLineSize() -> c_int;
    /// SDL C binding `SDL_HasAltiVec`.
    #[link_name = "SDL_HasAltiVec"]
    pub fn HasAltiVec() -> bool;
    /// SDL C binding `SDL_HasMMX`.
    #[link_name = "SDL_HasMMX"]
    pub fn HasMMX() -> bool;
    /// SDL C binding `SDL_HasSSE`.
    #[link_name = "SDL_HasSSE"]
    pub fn HasSSE() -> bool;
    /// SDL C binding `SDL_HasSSE2`.
    #[link_name = "SDL_HasSSE2"]
    pub fn HasSSE2() -> bool;
    /// SDL C binding `SDL_HasSSE3`.
    #[link_name = "SDL_HasSSE3"]
    pub fn HasSSE3() -> bool;
    /// SDL C binding `SDL_HasSSE41`.
    #[link_name = "SDL_HasSSE41"]
    pub fn HasSSE41() -> bool;
    /// SDL C binding `SDL_HasSSE42`.
    #[link_name = "SDL_HasSSE42"]
    pub fn HasSSE42() -> bool;
    /// SDL C binding `SDL_HasAVX`.
    #[link_name = "SDL_HasAVX"]
    pub fn HasAVX() -> bool;
    /// SDL C binding `SDL_HasAVX2`.
    #[link_name = "SDL_HasAVX2"]
    pub fn HasAVX2() -> bool;
    /// SDL C binding `SDL_HasAVX512F`.
    #[link_name = "SDL_HasAVX512F"]
    pub fn HasAVX512F() -> bool;
    /// SDL C binding `SDL_HasARMSIMD`.
    #[link_name = "SDL_HasARMSIMD"]
    pub fn HasARMSIMD() -> bool;
    /// SDL C binding `SDL_HasNEON`.
    #[link_name = "SDL_HasNEON"]
    pub fn HasNEON() -> bool;
    /// SDL C binding `SDL_HasLSX`.
    #[link_name = "SDL_HasLSX"]
    pub fn HasLSX() -> bool;
    /// SDL C binding `SDL_HasLASX`.
    #[link_name = "SDL_HasLASX"]
    pub fn HasLASX() -> bool;
    /// SDL C binding `SDL_GetSystemRAM`.
    #[link_name = "SDL_GetSystemRAM"]
    pub fn GetSystemRAM() -> c_int;
    /// SDL C binding `SDL_GetSIMDAlignment`.
    #[link_name = "SDL_GetSIMDAlignment"]
    pub fn GetSIMDAlignment() -> usize;
    /// SDL C binding `SDL_GetSystemPageSize`.
    #[link_name = "SDL_GetSystemPageSize"]
    pub fn GetSystemPageSize() -> c_int;
}
