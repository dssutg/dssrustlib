use crate::*;

/// Possible outcomes from a triggered assertion.
/// When an enabled assertion triggers, it may call the assertion handler (possibly one provided by the app via SDL_SetAssertionHandler), which will return one of these values, possibly after asking the user.
/// Then SDL will respond based on this outcome (loop around to retry the condition, try to break in a debugger, kill the program, or ignore the problem).
/// \since This enum is available since SDL 3.2.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum AssertState {
    /// Enumerator `RETRY`.
    RETRY = 0,
    /// Retry the assert immediately.
    BREAK = 1,
    /// Make the debugger trigger a breakpoint.
    ABORT = 2,
    /// Terminate the program.
    IGNORE = 3,
    /// Ignore the assert.
    ALWAYS_IGNORE = 4,
}

/// Information about an assertion failure.
/// This structure is filled in with information about a triggered assertion, used by the assertion handler, then added to the assertion report. This is returned as a linked list from SDL_GetAssertionReport().
/// \since This struct is available since SDL 3.2.0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssertData {
    /// true if app should always continue when assertion is triggered.
    pub always_ignore: bool,
    /// Number of times this assertion has been triggered.
    pub trigger_count: c_uint,
    /// A string of this assert's test code.
    pub condition: *const c_char,
    /// The source file where this assert lives.
    pub filename: *const c_char,
    /// The line in `filename` where this assert lives.
    pub linenum: c_int,
    /// The name of the function where this assert lives.
    pub function: *const c_char,
    /// next item in the linked list.
    pub next: *mut AssertData,
}

/// Callback type `AssertionHandler`.
pub type AssertionHandler =
    Option<unsafe extern "C" fn(data: *mut AssertData, userdata: *mut c_void) -> AssertState>;

///
pub fn disabled_assert(condition: bool) {
    let _ = condition;
    return;
}
/// Checks an assertion, forwarding failures to `SDL_ReportAssertion`.
/// This helper calls into SDL3 when `condition` is false.
#[track_caller]
pub fn enabled_assert(condition: bool) {
    if condition {
        return;
    }
    let loc = core::panic::Location::caller();
    let condition_text: &'static [u8] = b"condition\0";
    let function_text: &'static [u8] = b"enabled_assert\0";
    let filename_text: &'static [u8] = b"unknown\0";
    let mut data = AssertData {
        always_ignore: false,
        trigger_count: 0,
        condition: condition_text.as_ptr() as *const c_char,
        filename: filename_text.as_ptr() as *const c_char,
        linenum: loc.line() as c_int,
        function: function_text.as_ptr() as *const c_char,
        next: core::ptr::null_mut(),
    };
    loop {
        let state = unsafe {
            ReportAssertion(
                &mut data,
                function_text.as_ptr() as *const c_char,
                filename_text.as_ptr() as *const c_char,
                loc.line() as c_int,
            )
        };
        if state == AssertState::RETRY {
            continue;
        }
        if state == AssertState::BREAK {
            AssertBreakpoint();
        }
        break;
    }
    return;
}
///
#[track_caller]
pub fn assert(condition: bool) {
    enabled_assert(condition);
    return;
}
///
#[track_caller]
pub fn assert_release(condition: bool) {
    enabled_assert(condition);
    return;
}
///
#[track_caller]
pub fn assert_always(condition: bool) {
    enabled_assert(condition);
    return;
}
/// Triggers a debugger breakpoint/trap.
#[cfg(target_arch = "x86_64")]
pub fn TriggerBreakpoint() {
    unsafe {
        core::arch::asm!("int3");
    }
    return;
}
/// Triggers a debugger breakpoint/trap.
#[cfg(not(target_arch = "x86_64"))]
pub fn TriggerBreakpoint() {
    std::process::abort();
}
/// Alias for [`TriggerBreakpoint`].
pub fn AssertBreakpoint() {
    TriggerBreakpoint();
    return;
}

unsafe extern "C" {
    /// SDL C binding `SDL_ReportAssertion`.
    #[link_name = "SDL_ReportAssertion"]
    pub fn ReportAssertion(
        data: *mut AssertData,
        func: *const c_char,
        file: *const c_char,
        line: c_int,
    ) -> AssertState;
    /// SDL C binding `SDL_SetAssertionHandler`.
    #[link_name = "SDL_SetAssertionHandler"]
    pub fn SetAssertionHandler(handler: AssertionHandler, userdata: *mut c_void);
    /// SDL C binding `SDL_GetDefaultAssertionHandler`.
    #[link_name = "SDL_GetDefaultAssertionHandler"]
    pub fn GetDefaultAssertionHandler() -> AssertionHandler;
    /// SDL C binding `SDL_GetAssertionReport`.
    #[link_name = "SDL_GetAssertionReport"]
    pub fn GetAssertionReport() -> AssertData;
    /// SDL C binding `SDL_ResetAssertionReport`.
    #[link_name = "SDL_ResetAssertionReport"]
    pub fn ResetAssertionReport();
}
