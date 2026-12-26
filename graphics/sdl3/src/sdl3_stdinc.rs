use crate::*;

/// SDL constant `SIZE_MAX`.
pub const SIZE_MAX: usize = usize::MAX;

///
pub type Sint8 = i8;

///
pub type Uint8 = u8;

///
pub type Sint16 = i16;

///
pub type Uint16 = u16;

///
pub type Sint32 = i32;

///
pub type Uint32 = u32;

///
pub type Sint64 = i64;

///
pub type Uint64 = u64;

/// SDL times are signed, 64-bit integers representing nanoseconds since the Unix epoch (Jan 1, 1970).
/// They can be converted between POSIX time_t values with SDL_NS_TO_SECONDS() and SDL_SECONDS_TO_NS(), and between Windows FILETIME values with SDL_TimeToWindows() and SDL_TimeFromWindows().
/// \since This macro is available since SDL 3.2.0.
/// \sa SDL_MAX_SINT64 \sa SDL_MIN_SINT64
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Time(pub i64);

/// 0x0.000002p0
pub const FLT_EPSILON: f32 = f32::EPSILON;

/// Callback type `malloc_func`.
pub type malloc_func = Option<unsafe extern "C" fn(size: usize) -> *mut c_void>;

/// Callback type `calloc_func`.
pub type calloc_func = Option<unsafe extern "C" fn(nmemb: usize, size: usize) -> *mut c_void>;

/// Callback type `realloc_func`.
pub type realloc_func = Option<unsafe extern "C" fn(mem: *mut c_void, size: usize) -> *mut c_void>;

/// Callback type `free_func`.
pub type free_func = Option<unsafe extern "C" fn(mem: *mut c_void)>;

/// SDL struct `Environment`.
#[repr(C)]
pub struct Environment {
    _private: [u8; 0],
}

/// Callback type `CompareCallback`.
pub type CompareCallback = Option<unsafe extern "C" fn(a: *mut c_void, b: *mut c_void) -> c_int>;

/// Callback type `CompareCallback_r`.
pub type CompareCallback_r =
    Option<unsafe extern "C" fn(userdata: *mut c_void, a: *mut c_void, b: *mut c_void) -> c_int>;

/// SDL struct `iconv_data_t`.
#[repr(C)]
pub struct iconv_data_t {
    _private: [u8; 0],
}

///
pub type iconv_t = *mut iconv_data_t;

/// Generic error. Check SDL_GetError()?
pub const ICONV_ERROR: usize = usize::MAX;

/// Output buffer was too small.
pub const ICONV_E2BIG: usize = usize::MAX - 1;

/// Invalid input sequence was encountered.
pub const ICONV_EILSEQ: usize = usize::MAX - 2;

/// Incomplete input sequence was encountered.
pub const ICONV_EINVAL: usize = usize::MAX - 3;

/// Callback type `FunctionPointer`.
pub type FunctionPointer = Option<unsafe extern "C" fn()>;

/// Wide character type used by the C library (16-bit Windows, 32-bit elsewhere).
#[cfg(windows)]
pub type wchar_t = u16;
/// Wide character type used by the C library (16-bit Windows, 32-bit elsewhere).
#[cfg(not(windows))]
pub type wchar_t = u32;
/// Builds a FourCC tag from four bytes.
pub fn FOURCC(A: u8, B: u8, C: u8, D: u8) -> u32 {
    return (A as u32) | ((B as u32) << 8) | ((C as u32) << 16) | ((D as u32) << 24);
}
/// Zero-initializes an interface header and records its size in `version`.
/// Callers should set the `version` field themselves.
/// # Safety `iface` must point to valid writable memory of size `size_of::<T>()`.
pub unsafe fn INIT_INTERFACE<T>(iface: *mut T) {
    std::ptr::write_bytes(iface as *mut u8, 0, core::mem::size_of::<T>());
    return;
}
/// Copies one value of type `T` from `src` to `dst` and returns `dst`.
/// # Safety `dst` and `src` must be valid and properly aligned, and must not overlap.
pub unsafe fn copyp<T: Copy>(dst: *mut T, src: *mut T) -> *mut T {
    std::ptr::copy_nonoverlapping(src, dst, 1);
    return dst;
}
/// Zero-fills one value of type `T`.
/// # Safety `x` must point to valid writable memory of `T`.
pub unsafe fn zerop<T>(x: *mut T) {
    std::ptr::write_bytes(x as *mut u8, 0, core::mem::size_of::<T>());
    return;
}
/// Zero-fills a slice of values.
/// # Safety `T` must be valid when all its bytes are zero (plain data).
pub unsafe fn zeroa<T>(x: &mut [T]) {
    std::ptr::write_bytes(x.as_mut_ptr() as *mut u8, 0, core::mem::size_of_val(x));
    return;
}
/// Converts a UTF-8 C string through the locale encoding and returns a malloc'd buffer.
/// # Safety `S` must be a valid NUL-terminated C string.
pub unsafe fn iconv_utf8_locale(S: *const c_char) -> *mut u8 {
    return iconv_string(c"".as_ptr(), c"UTF-8".as_ptr(), S, strlen(S) + 1);
}
/// Converts a UTF-8 C string to UCS-2.
/// # Safety `S` must be a valid NUL-terminated C string.
pub unsafe fn iconv_utf8_ucs2(S: *const c_char) -> *mut u16 {
    return iconv_string(c"UCS-2".as_ptr(), c"UTF-8".as_ptr(), S, strlen(S) + 1) as *mut u16;
}
/// Converts a UTF-8 C string to UCS-4.
/// # Safety `S` must be a valid NUL-terminated C string.
pub unsafe fn iconv_utf8_ucs4(S: *const c_char) -> *mut i32 {
    return iconv_string(c"UCS-4".as_ptr(), c"UTF-8".as_ptr(), S, strlen(S) + 1) as *mut i32;
}
/// Converts a native wide-character string to UTF-8.
/// # Safety `S` must be a valid NUL-terminated wide string.
pub unsafe fn iconv_wchar_utf8(S: *mut wchar_t) -> *mut u8 {
    let bytes = (wcslen(S) + 1) * core::mem::size_of::<wchar_t>();
    return iconv_string(
        c"UTF-8".as_ptr(),
        c"WCHAR_T".as_ptr(),
        S as *const c_char,
        bytes,
    );
}
/// Multiplies `a` and `b`, storing the result through `ret` when no overflow occurs.
/// # Safety `ret` must point to valid writable memory.
pub unsafe fn size_mul_check_overflow_ptr(a: usize, b: usize, ret: *mut usize) -> bool {
    if a != 0 && b > SIZE_MAX / a {
        return false;
    }
    *ret = a * b;
    return true;
}
/// Multiplies `a` and `b`, returning the wrapped product and whether it overflowed.
pub fn size_mul_check_overflow(a: usize, b: usize) -> (usize, bool) {
    return (a.wrapping_mul(b), !(a != 0 && b > SIZE_MAX / a));
}
/// Adds `a` and `b`, storing the result through `ret` when no overflow occurs.
/// # Safety `ret` must point to valid writable memory.
pub unsafe fn size_add_check_overflow_ptr(a: usize, b: usize, ret: *mut usize) -> bool {
    if b > SIZE_MAX - a {
        return false;
    }
    *ret = a + b;
    return true;
}
/// Adds `a` and `b`, returning the wrapped sum and whether it overflowed.
pub fn size_add_check_overflow(a: usize, b: usize) -> (usize, bool) {
    return (a.wrapping_add(b), !(b > SIZE_MAX - a));
}
/// Returns the absolute value of a signed integer or float.
pub fn abs<T: Copy + PartialOrd + Default + core::ops::Neg<Output = T>>(x: T) -> T {
    if x < T::default() {
        return -x;
    }
    return x;
}
/// Returns the lesser of two values.
pub fn min<T: PartialOrd + Copy>(a: T, b: T) -> T {
    if a < b {
        return a;
    }
    return b;
}
/// Returns the greater of two values.
pub fn max<T: PartialOrd + Copy>(a: T, b: T) -> T {
    if a > b {
        return a;
    }
    return b;
}
/// Clamps `value` to the inclusive range `[low, high]`.
pub fn clamp<T: PartialOrd + Copy>(value: T, low: T, high: T) -> T {
    if value < low {
        return low;
    }
    if value > high {
        return high;
    }
    return value;
}

unsafe extern "C" {
    /// SDL C binding `SDL_malloc`.
    #[link_name = "SDL_malloc"]
    pub fn malloc(size: usize) -> *mut c_void;
    /// SDL C binding `SDL_calloc`.
    #[link_name = "SDL_calloc"]
    pub fn calloc(nmemb: usize, size: usize) -> *mut c_void;
    /// SDL C binding `SDL_realloc`.
    #[link_name = "SDL_realloc"]
    pub fn realloc(mem: *mut c_void, size: usize) -> *mut c_void;
    /// SDL C binding `SDL_free`.
    #[link_name = "SDL_free"]
    pub fn free(mem: *mut c_void);
    /// SDL C binding `SDL_GetOriginalMemoryFunctions`.
    #[link_name = "SDL_GetOriginalMemoryFunctions"]
    pub fn GetOriginalMemoryFunctions(
        malloc_func: *mut malloc_func,
        calloc_func: *mut calloc_func,
        realloc_func: *mut realloc_func,
        free_func: *mut free_func,
    );
    /// SDL C binding `SDL_GetMemoryFunctions`.
    #[link_name = "SDL_GetMemoryFunctions"]
    pub fn GetMemoryFunctions(
        malloc_func: *mut malloc_func,
        calloc_func: *mut calloc_func,
        realloc_func: *mut realloc_func,
        free_func: *mut free_func,
    );
    /// SDL C binding `SDL_SetMemoryFunctions`.
    #[link_name = "SDL_SetMemoryFunctions"]
    pub fn SetMemoryFunctions(
        malloc_func: malloc_func,
        calloc_func: calloc_func,
        realloc_func: realloc_func,
        free_func: free_func,
    );
    /// SDL C binding `SDL_aligned_alloc`.
    #[link_name = "SDL_aligned_alloc"]
    pub fn aligned_alloc(alignment: usize, size: usize) -> *mut c_void;
    /// SDL C binding `SDL_aligned_free`.
    #[link_name = "SDL_aligned_free"]
    pub fn aligned_free(mem: *mut c_void);
    /// SDL C binding `SDL_GetNumAllocations`.
    #[link_name = "SDL_GetNumAllocations"]
    pub fn GetNumAllocations() -> c_int;
    /// SDL C binding `SDL_GetEnvironment`.
    #[link_name = "SDL_GetEnvironment"]
    pub fn GetEnvironment() -> *mut Environment;
    /// SDL C binding `SDL_CreateEnvironment`.
    #[link_name = "SDL_CreateEnvironment"]
    pub fn CreateEnvironment(populated: bool) -> *mut Environment;
    /// SDL C binding `SDL_GetEnvironmentVariable`.
    #[link_name = "SDL_GetEnvironmentVariable"]
    pub fn GetEnvironmentVariable(env: *mut Environment, name: *const c_char) -> *const c_char;
    /// SDL C binding `SDL_GetEnvironmentVariables`.
    #[link_name = "SDL_GetEnvironmentVariables"]
    pub fn GetEnvironmentVariables(env: *mut Environment) -> *mut *const c_char;
    /// SDL C binding `SDL_SetEnvironmentVariable`.
    #[link_name = "SDL_SetEnvironmentVariable"]
    pub fn SetEnvironmentVariable(
        env: *mut Environment,
        name: *const c_char,
        value: *const c_char,
        overwrite: bool,
    ) -> bool;
    /// SDL C binding `SDL_UnsetEnvironmentVariable`.
    #[link_name = "SDL_UnsetEnvironmentVariable"]
    pub fn UnsetEnvironmentVariable(env: *mut Environment, name: *const c_char) -> bool;
    /// SDL C binding `SDL_DestroyEnvironment`.
    #[link_name = "SDL_DestroyEnvironment"]
    pub fn DestroyEnvironment(env: *mut Environment);
    /// SDL C binding `SDL_getenv`.
    #[link_name = "SDL_getenv"]
    pub fn getenv(name: *const c_char) -> *const c_char;
    /// SDL C binding `SDL_getenv_unsafe`.
    #[link_name = "SDL_getenv_unsafe"]
    pub fn getenv_unsafe(name: *const c_char) -> *const c_char;
    /// SDL C binding `SDL_setenv_unsafe`.
    #[link_name = "SDL_setenv_unsafe"]
    pub fn setenv_unsafe(name: *const c_char, value: *const c_char, overwrite: i32) -> c_int;
    /// SDL C binding `SDL_unsetenv_unsafe`.
    #[link_name = "SDL_unsetenv_unsafe"]
    pub fn unsetenv_unsafe(name: *const c_char) -> c_int;
    /// SDL C binding `SDL_qsort`.
    #[link_name = "SDL_qsort"]
    pub fn qsort(base: *mut c_void, nmemb: usize, size: usize, compare: CompareCallback);
    /// SDL C binding `SDL_bsearch`.
    #[link_name = "SDL_bsearch"]
    pub fn bsearch(
        key: *mut c_void,
        base: *mut c_void,
        nmemb: usize,
        size: usize,
        compare: CompareCallback,
    ) -> *mut c_void;
    /// SDL C binding `SDL_qsort_r`.
    #[link_name = "SDL_qsort_r"]
    pub fn qsort_r(
        base: *mut c_void,
        nmemb: usize,
        size: usize,
        compare: CompareCallback_r,
        userdata: *mut c_void,
    );
    /// SDL C binding `SDL_bsearch_r`.
    #[link_name = "SDL_bsearch_r"]
    pub fn bsearch_r(
        key: *mut c_void,
        base: *mut c_void,
        nmemb: usize,
        size: usize,
        compare: CompareCallback_r,
        userdata: *mut c_void,
    ) -> *mut c_void;
    /// SDL C binding `SDL_isalpha`.
    #[link_name = "SDL_isalpha"]
    pub fn isalpha(x: i32) -> i32;
    /// SDL C binding `SDL_isalnum`.
    #[link_name = "SDL_isalnum"]
    pub fn isalnum(x: i32) -> i32;
    /// SDL C binding `SDL_isblank`.
    #[link_name = "SDL_isblank"]
    pub fn isblank(x: i32) -> i32;
    /// SDL C binding `SDL_iscntrl`.
    #[link_name = "SDL_iscntrl"]
    pub fn iscntrl(x: i32) -> i32;
    /// SDL C binding `SDL_isdigit`.
    #[link_name = "SDL_isdigit"]
    pub fn isdigit(x: i32) -> i32;
    /// SDL C binding `SDL_isxdigit`.
    #[link_name = "SDL_isxdigit"]
    pub fn isxdigit(x: i32) -> i32;
    /// SDL C binding `SDL_ispunct`.
    #[link_name = "SDL_ispunct"]
    pub fn ispunct(x: i32) -> i32;
    /// SDL C binding `SDL_isspace`.
    #[link_name = "SDL_isspace"]
    pub fn isspace(x: i32) -> i32;
    /// SDL C binding `SDL_isupper`.
    #[link_name = "SDL_isupper"]
    pub fn isupper(x: i32) -> i32;
    /// SDL C binding `SDL_islower`.
    #[link_name = "SDL_islower"]
    pub fn islower(x: i32) -> i32;
    /// SDL C binding `SDL_isprint`.
    #[link_name = "SDL_isprint"]
    pub fn isprint(x: i32) -> i32;
    /// SDL C binding `SDL_isgraph`.
    #[link_name = "SDL_isgraph"]
    pub fn isgraph(x: i32) -> i32;
    /// SDL C binding `SDL_toupper`.
    #[link_name = "SDL_toupper"]
    pub fn toupper(x: i32) -> i32;
    /// SDL C binding `SDL_tolower`.
    #[link_name = "SDL_tolower"]
    pub fn tolower(x: i32) -> i32;
    /// SDL C binding `SDL_crc16`.
    #[link_name = "SDL_crc16"]
    pub fn crc16(crc: u16, data: *mut c_void, len: usize) -> u16;
    /// SDL C binding `SDL_crc32`.
    #[link_name = "SDL_crc32"]
    pub fn crc32(crc: u32, data: *mut c_void, len: usize) -> u32;
    /// SDL C binding `SDL_murmur3_32`.
    #[link_name = "SDL_murmur3_32"]
    pub fn murmur3_32(data: *mut c_void, len: usize, seed: u32) -> u32;
    /// SDL C binding `SDL_memcpy`.
    #[link_name = "SDL_memcpy"]
    pub fn memcpy(dst: *mut c_void, src: *mut c_void, len: usize) -> *mut c_void;
    /// SDL C binding `SDL_memmove`.
    #[link_name = "SDL_memmove"]
    pub fn memmove(dst: *mut c_void, src: *mut c_void, len: usize) -> *mut c_void;
    /// SDL C binding `SDL_memset`.
    #[link_name = "SDL_memset"]
    pub fn memset(dst: *mut c_void, c: c_int, len: usize) -> *mut c_void;
    /// SDL C binding `SDL_memcmp`.
    #[link_name = "SDL_memcmp"]
    pub fn memcmp(s1: *mut c_void, s2: *mut c_void, len: c_int) -> c_int;
    /// SDL C binding `SDL_wcslen`.
    #[link_name = "SDL_wcslen"]
    pub fn wcslen(wstr: *mut wchar_t) -> usize;
    /// SDL C binding `SDL_wcsnlen`.
    #[link_name = "SDL_wcsnlen"]
    pub fn wcsnlen(wstr: *mut wchar_t, maxlen: usize) -> usize;
    /// SDL C binding `SDL_wcslcpy`.
    #[link_name = "SDL_wcslcpy"]
    pub fn wcslcpy(dst: *mut wchar_t, src: *mut wchar_t, maxlen: usize) -> usize;
    /// SDL C binding `SDL_wcslcat`.
    #[link_name = "SDL_wcslcat"]
    pub fn wcslcat(dst: *mut wchar_t, src: *mut wchar_t, maxlen: usize) -> usize;
    /// SDL C binding `SDL_wcsdup`.
    #[link_name = "SDL_wcsdup"]
    pub fn wcsdup(wstr: *mut wchar_t) -> *mut wchar_t;
    /// SDL C binding `SDL_wcsstr`.
    #[link_name = "SDL_wcsstr"]
    pub fn wcsstr(haystack: *mut wchar_t, needle: *mut wchar_t) -> *mut wchar_t;
    /// SDL C binding `SDL_wcsnstr`.
    #[link_name = "SDL_wcsnstr"]
    pub fn wcsnstr(haystack: *mut wchar_t, needle: *mut wchar_t, maxlen: usize) -> *mut wchar_t;
    /// SDL C binding `SDL_wcscmp`.
    #[link_name = "SDL_wcscmp"]
    pub fn wcscmp(str1: *mut wchar_t, str2: *mut wchar_t) -> c_int;
    /// SDL C binding `SDL_wcsncmp`.
    #[link_name = "SDL_wcsncmp"]
    pub fn wcsncmp(str1: *mut wchar_t, str2: *mut wchar_t, maxlen: usize) -> c_int;
    /// SDL C binding `SDL_wcscasecmp`.
    #[link_name = "SDL_wcscasecmp"]
    pub fn wcscasecmp(str1: *mut wchar_t, str2: *mut wchar_t) -> c_int;
    /// SDL C binding `SDL_wcsncasecmp`.
    #[link_name = "SDL_wcsncasecmp"]
    pub fn wcsncasecmp(str1: *mut wchar_t, str2: *mut wchar_t, maxlen: usize) -> c_int;
    /// SDL C binding `SDL_wcstol`.
    #[link_name = "SDL_wcstol"]
    pub fn wcstol(str: *mut wchar_t, endp: *mut *mut wchar_t, base: c_int) -> c_long;
    /// SDL C binding `SDL_strlen`.
    #[link_name = "SDL_strlen"]
    pub fn strlen(str: *const c_char) -> usize;
    /// SDL C binding `SDL_strnlen`.
    #[link_name = "SDL_strnlen"]
    pub fn strnlen(str: *const c_char, maxlen: usize) -> usize;
    /// SDL C binding `SDL_strlcpy`.
    #[link_name = "SDL_strlcpy"]
    pub fn strlcpy(dst: *mut u8, src: *const c_char, maxlen: usize) -> usize;
    /// SDL C binding `SDL_utf8strlcpy`.
    #[link_name = "SDL_utf8strlcpy"]
    pub fn utf8strlcpy(dst: *mut u8, src: *const c_char, dst_bytes: usize) -> usize;
    /// SDL C binding `SDL_strlcat`.
    #[link_name = "SDL_strlcat"]
    pub fn strlcat(dst: *mut u8, src: *const c_char, maxlen: usize) -> usize;
    /// SDL C binding `SDL_strdup`.
    #[link_name = "SDL_strdup"]
    pub fn strdup(str: *const c_char) -> *mut u8;
    /// SDL C binding `SDL_strndup`.
    #[link_name = "SDL_strndup"]
    pub fn strndup(str: *const c_char, maxlen: usize) -> *mut u8;
    /// SDL C binding `SDL_strrev`.
    #[link_name = "SDL_strrev"]
    pub fn strrev(str: *mut u8) -> *mut u8;
    /// SDL C binding `SDL_strupr`.
    #[link_name = "SDL_strupr"]
    pub fn strupr(str: *mut u8) -> *mut u8;
    /// SDL C binding `SDL_strlwr`.
    #[link_name = "SDL_strlwr"]
    pub fn strlwr(str: *mut u8) -> *mut u8;
    /// SDL C binding `SDL_strchr`.
    #[link_name = "SDL_strchr"]
    pub fn strchr(str: *const c_char, c: i32) -> *mut u8;
    /// SDL C binding `SDL_strrchr`.
    #[link_name = "SDL_strrchr"]
    pub fn strrchr(str: *const c_char, c: i32) -> *mut u8;
    /// SDL C binding `SDL_strstr`.
    #[link_name = "SDL_strstr"]
    pub fn strstr(haystack: *const c_char, needle: *const c_char) -> *mut u8;
    /// SDL C binding `SDL_strnstr`.
    #[link_name = "SDL_strnstr"]
    pub fn strnstr(haystack: *const c_char, needle: *const c_char, maxlen: usize) -> *mut u8;
    /// SDL C binding `SDL_strcasestr`.
    #[link_name = "SDL_strcasestr"]
    pub fn strcasestr(haystack: *const c_char, needle: *const c_char) -> *mut u8;
    /// SDL C binding `SDL_strtok_r`.
    #[link_name = "SDL_strtok_r"]
    pub fn strtok_r(str: *mut u8, delim: *const c_char, saveptr: *mut *mut u8) -> *mut u8;
    /// SDL C binding `SDL_utf8strlen`.
    #[link_name = "SDL_utf8strlen"]
    pub fn utf8strlen(str: *const c_char) -> usize;
    /// SDL C binding `SDL_utf8strnlen`.
    #[link_name = "SDL_utf8strnlen"]
    pub fn utf8strnlen(str: *const c_char, bytes: usize) -> usize;
    /// SDL C binding `SDL_itoa`.
    #[link_name = "SDL_itoa"]
    pub fn itoa(value: c_int, str: *mut u8, radix: c_int) -> *mut u8;
    /// SDL C binding `SDL_uitoa`.
    #[link_name = "SDL_uitoa"]
    pub fn uitoa(value: c_uint, str: *mut u8, radix: c_int) -> *mut u8;
    /// SDL C binding `SDL_ltoa`.
    #[link_name = "SDL_ltoa"]
    pub fn ltoa(value: c_long, str: *mut u8, radix: c_int) -> *mut u8;
    /// SDL C binding `SDL_ultoa`.
    #[link_name = "SDL_ultoa"]
    pub fn ultoa(value: c_ulong, str: *mut u8, radix: c_int) -> *mut u8;
    /// SDL C binding `SDL_lltoa`.
    #[link_name = "SDL_lltoa"]
    pub fn lltoa(value: c_longlong, str: *mut u8, radix: c_int) -> *mut u8;
    /// SDL C binding `SDL_ulltoa`.
    #[link_name = "SDL_ulltoa"]
    pub fn ulltoa(value: c_ulonglong, str: *mut u8, radix: c_int) -> *mut u8;
    /// SDL C binding `SDL_atoi`.
    #[link_name = "SDL_atoi"]
    pub fn atoi(str: *const c_char) -> c_int;
    /// SDL C binding `SDL_atof`.
    #[link_name = "SDL_atof"]
    pub fn atof(str: *const c_char) -> f64;
    /// SDL C binding `SDL_strtol`.
    #[link_name = "SDL_strtol"]
    pub fn strtol(str: *const c_char, endp: *mut *mut u8, base: c_int) -> c_long;
    /// SDL C binding `SDL_strtoul`.
    #[link_name = "SDL_strtoul"]
    pub fn strtoul(str: *const c_char, endp: *mut *mut u8, base: c_int) -> c_ulong;
    /// SDL C binding `SDL_strtoll`.
    #[link_name = "SDL_strtoll"]
    pub fn strtoll(str: *const c_char, endp: *mut *mut u8, base: c_int) -> c_longlong;
    /// SDL C binding `SDL_strtoull`.
    #[link_name = "SDL_strtoull"]
    pub fn strtoull(str: *const c_char, endp: *mut *mut u8, base: c_int) -> c_ulonglong;
    /// SDL C binding `SDL_strtod`.
    #[link_name = "SDL_strtod"]
    pub fn strtod(str: *const c_char, endp: *mut *mut u8) -> f64;
    /// SDL C binding `SDL_strcmp`.
    #[link_name = "SDL_strcmp"]
    pub fn strcmp(str1: *const c_char, str2: *const c_char) -> c_int;
    /// SDL C binding `SDL_strncmp`.
    #[link_name = "SDL_strncmp"]
    pub fn strncmp(str1: *const c_char, str2: *const c_char, maxlen: usize) -> c_int;
    /// SDL C binding `SDL_strcasecmp`.
    #[link_name = "SDL_strcasecmp"]
    pub fn strcasecmp(str1: *const c_char, str2: *const c_char) -> c_int;
    /// SDL C binding `SDL_strncasecmp`.
    #[link_name = "SDL_strncasecmp"]
    pub fn strncasecmp(str1: *const c_char, str2: *const c_char, maxlen: usize) -> c_int;
    /// SDL C binding `SDL_strpbrk`.
    #[link_name = "SDL_strpbrk"]
    pub fn strpbrk(str: *const c_char, breakset: *const c_char) -> *mut u8;
    /// SDL C binding `SDL_StepUTF8`.
    #[link_name = "SDL_StepUTF8"]
    pub fn StepUTF8(pstr: *mut *const c_char, pslen: *mut usize) -> u32;
    /// SDL C binding `SDL_StepBackUTF8`.
    #[link_name = "SDL_StepBackUTF8"]
    pub fn StepBackUTF8(start: *const c_char, pstr: *mut *const c_char) -> u32;
    /// SDL C binding `SDL_UCS4ToUTF8`.
    #[link_name = "SDL_UCS4ToUTF8"]
    pub fn UCS4ToUTF8(codepoint: i32, dst: *mut u8) -> *mut u8;
    /// SDL C binding `SDL_sscanf`.
    #[link_name = "SDL_sscanf"]
    pub fn sscanf(text: *const c_char, fmt: *const c_char, ...) -> c_int;
    /// SDL C binding `SDL_vsscanf`.
    #[link_name = "SDL_vsscanf"]
    pub fn vsscanf(text: *const c_char, fmt: *const c_char, ap: *mut c_void) -> c_int;
    /// SDL C binding `SDL_snprintf`.
    #[link_name = "SDL_snprintf"]
    pub fn snprintf(text: *mut u8, maxlen: usize, fmt: *const c_char, ...) -> c_int;
    /// SDL C binding `SDL_swprintf`.
    #[link_name = "SDL_swprintf"]
    pub fn swprintf(text: *mut wchar_t, maxlen: usize, fmt: *const c_char, ...) -> c_int;
    /// SDL C binding `SDL_vsnprintf`.
    #[link_name = "SDL_vsnprintf"]
    pub fn vsnprintf(text: *mut u8, maxlen: usize, fmt: *const c_char, ap: *mut c_void) -> c_int;
    /// SDL C binding `SDL_vswprintf`.
    #[link_name = "SDL_vswprintf"]
    pub fn vswprintf(
        text: *mut wchar_t,
        maxlen: usize,
        fmt: *const c_char,
        ap: *mut c_void,
    ) -> c_int;
    /// SDL C binding `SDL_asprintf`.
    #[link_name = "SDL_asprintf"]
    pub fn asprintf(strp: *mut *mut u8, fmt: *const c_char, ...) -> c_int;
    /// SDL C binding `SDL_vasprintf`.
    #[link_name = "SDL_vasprintf"]
    pub fn vasprintf(strp: *mut *mut u8, fmt: *const c_char, ap: *mut c_void) -> c_int;
    /// SDL C binding `SDL_srand`.
    #[link_name = "SDL_srand"]
    pub fn srand(seed: u64);
    /// SDL C binding `SDL_rand`.
    #[link_name = "SDL_rand"]
    pub fn rand(n: i32) -> i32;
    /// SDL C binding `SDL_randf`.
    #[link_name = "SDL_randf"]
    pub fn randf() -> f32;
    /// SDL C binding `SDL_rand_bits`.
    #[link_name = "SDL_rand_bits"]
    pub fn rand_bits() -> u32;
    /// SDL C binding `SDL_rand_r`.
    #[link_name = "SDL_rand_r"]
    pub fn rand_r(state: *mut u64, n: i32) -> i32;
    /// SDL C binding `SDL_randf_r`.
    #[link_name = "SDL_randf_r"]
    pub fn randf_r(state: *mut u64) -> f32;
    /// SDL C binding `SDL_rand_bits_r`.
    #[link_name = "SDL_rand_bits_r"]
    pub fn rand_bits_r(state: *mut u64) -> u32;
    /// SDL C binding `SDL_acos`.
    #[link_name = "SDL_acos"]
    pub fn acos(x: f64) -> f64;
    /// SDL C binding `SDL_acosf`.
    #[link_name = "SDL_acosf"]
    pub fn acosf(x: f32) -> f32;
    /// SDL C binding `SDL_asin`.
    #[link_name = "SDL_asin"]
    pub fn asin(x: f64) -> f64;
    /// SDL C binding `SDL_asinf`.
    #[link_name = "SDL_asinf"]
    pub fn asinf(x: f32) -> f32;
    /// SDL C binding `SDL_atan`.
    #[link_name = "SDL_atan"]
    pub fn atan(x: f64) -> f64;
    /// SDL C binding `SDL_atanf`.
    #[link_name = "SDL_atanf"]
    pub fn atanf(x: f32) -> f32;
    /// SDL C binding `SDL_atan2`.
    #[link_name = "SDL_atan2"]
    pub fn atan2(y: f64, x: f64) -> f64;
    /// SDL C binding `SDL_atan2f`.
    #[link_name = "SDL_atan2f"]
    pub fn atan2f(y: f32, x: f32) -> f32;
    /// SDL C binding `SDL_ceil`.
    #[link_name = "SDL_ceil"]
    pub fn ceil(x: f64) -> f64;
    /// SDL C binding `SDL_ceilf`.
    #[link_name = "SDL_ceilf"]
    pub fn ceilf(x: f32) -> f32;
    /// SDL C binding `SDL_copysign`.
    #[link_name = "SDL_copysign"]
    pub fn copysign(x: f64, y: f64) -> f64;
    /// SDL C binding `SDL_copysignf`.
    #[link_name = "SDL_copysignf"]
    pub fn copysignf(x: f32, y: f32) -> f32;
    /// SDL C binding `SDL_cos`.
    #[link_name = "SDL_cos"]
    pub fn cos(x: f64) -> f64;
    /// SDL C binding `SDL_cosf`.
    #[link_name = "SDL_cosf"]
    pub fn cosf(x: f32) -> f32;
    /// SDL C binding `SDL_exp`.
    #[link_name = "SDL_exp"]
    pub fn exp(x: f64) -> f64;
    /// SDL C binding `SDL_expf`.
    #[link_name = "SDL_expf"]
    pub fn expf(x: f32) -> f32;
    /// SDL C binding `SDL_fabs`.
    #[link_name = "SDL_fabs"]
    pub fn fabs(x: f64) -> f64;
    /// SDL C binding `SDL_fabsf`.
    #[link_name = "SDL_fabsf"]
    pub fn fabsf(x: f32) -> f32;
    /// SDL C binding `SDL_floor`.
    #[link_name = "SDL_floor"]
    pub fn floor(x: f64) -> f64;
    /// SDL C binding `SDL_floorf`.
    #[link_name = "SDL_floorf"]
    pub fn floorf(x: f32) -> f32;
    /// SDL C binding `SDL_trunc`.
    #[link_name = "SDL_trunc"]
    pub fn trunc(x: f64) -> f64;
    /// SDL C binding `SDL_truncf`.
    #[link_name = "SDL_truncf"]
    pub fn truncf(x: f32) -> f32;
    /// SDL C binding `SDL_fmod`.
    #[link_name = "SDL_fmod"]
    pub fn fmod(x: f64, y: f64) -> f64;
    /// SDL C binding `SDL_fmodf`.
    #[link_name = "SDL_fmodf"]
    pub fn fmodf(x: f32, y: f32) -> f32;
    /// SDL C binding `SDL_isinf`.
    #[link_name = "SDL_isinf"]
    pub fn isinf(x: f64) -> c_int;
    /// SDL C binding `SDL_isinff`.
    #[link_name = "SDL_isinff"]
    pub fn isinff(x: f32) -> c_int;
    /// SDL C binding `SDL_isnan`.
    #[link_name = "SDL_isnan"]
    pub fn isnan(x: f64) -> c_int;
    /// SDL C binding `SDL_isnanf`.
    #[link_name = "SDL_isnanf"]
    pub fn isnanf(x: f32) -> c_int;
    /// SDL C binding `SDL_log`.
    #[link_name = "SDL_log"]
    pub fn log(x: f64) -> f64;
    /// SDL C binding `SDL_logf`.
    #[link_name = "SDL_logf"]
    pub fn logf(x: f32) -> f32;
    /// SDL C binding `SDL_log10`.
    #[link_name = "SDL_log10"]
    pub fn log10(x: f64) -> f64;
    /// SDL C binding `SDL_log10f`.
    #[link_name = "SDL_log10f"]
    pub fn log10f(x: f32) -> f32;
    /// SDL C binding `SDL_modf`.
    #[link_name = "SDL_modf"]
    pub fn modf(x: f64, y: *mut f64) -> f64;
    /// SDL C binding `SDL_modff`.
    #[link_name = "SDL_modff"]
    pub fn modff(x: f32, y: *mut f32) -> f32;
    /// SDL C binding `SDL_pow`.
    #[link_name = "SDL_pow"]
    pub fn pow(x: f64, y: f64) -> f64;
    /// SDL C binding `SDL_powf`.
    #[link_name = "SDL_powf"]
    pub fn powf(x: f32, y: f32) -> f32;
    /// SDL C binding `SDL_round`.
    #[link_name = "SDL_round"]
    pub fn round(x: f64) -> f64;
    /// SDL C binding `SDL_roundf`.
    #[link_name = "SDL_roundf"]
    pub fn roundf(x: f32) -> f32;
    /// SDL C binding `SDL_lround`.
    #[link_name = "SDL_lround"]
    pub fn lround(x: f64) -> c_long;
    /// SDL C binding `SDL_lroundf`.
    #[link_name = "SDL_lroundf"]
    pub fn lroundf(x: f32) -> c_long;
    /// SDL C binding `SDL_scalbn`.
    #[link_name = "SDL_scalbn"]
    pub fn scalbn(x: f64, n: c_int) -> f64;
    /// SDL C binding `SDL_scalbnf`.
    #[link_name = "SDL_scalbnf"]
    pub fn scalbnf(x: f32, n: c_int) -> f32;
    /// SDL C binding `SDL_sin`.
    #[link_name = "SDL_sin"]
    pub fn sin(x: f64) -> f64;
    /// SDL C binding `SDL_sinf`.
    #[link_name = "SDL_sinf"]
    pub fn sinf(x: f32) -> f32;
    /// SDL C binding `SDL_sqrt`.
    #[link_name = "SDL_sqrt"]
    pub fn sqrt(x: f64) -> f64;
    /// SDL C binding `SDL_sqrtf`.
    #[link_name = "SDL_sqrtf"]
    pub fn sqrtf(x: f32) -> f32;
    /// SDL C binding `SDL_tan`.
    #[link_name = "SDL_tan"]
    pub fn tan(x: f64) -> f64;
    /// SDL C binding `SDL_tanf`.
    #[link_name = "SDL_tanf"]
    pub fn tanf(x: f32) -> f32;
    /// SDL C binding `SDL_iconv_open`.
    #[link_name = "SDL_iconv_open"]
    pub fn iconv_open(tocode: *const c_char) -> iconv_t;
    /// SDL C binding `SDL_iconv_close`.
    #[link_name = "SDL_iconv_close"]
    pub fn iconv_close(cd: iconv_t) -> c_int;
    /// SDL C binding `SDL_iconv`.
    #[link_name = "SDL_iconv"]
    pub fn iconv(
        cd: iconv_t,
        inbuf: *mut *const c_char,
        inbytesleft: *mut usize,
        outbuf: *mut *mut u8,
        outbytesleft: *mut usize,
    ) -> usize;
    /// SDL C binding `SDL_iconv_string`.
    #[link_name = "SDL_iconv_string"]
    pub fn iconv_string(
        tocode: *const c_char,
        fromcode: *const c_char,
        inbuf: *const c_char,
        inbytesleft: usize,
    ) -> *mut u8;
}
