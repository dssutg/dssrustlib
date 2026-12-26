//! Interaction with the command-line interface (`CLI`) of the system.
//! It reports terminal attachment, window size, environment-derived color capability, and installs an optional Ctrl+C-style termination handler.
//! Rust has no package init hook, so the same state is initialized lazily on first use and exposed through the accessor functions [`is_dumb`], [`color_enabled`], and [`color_depth`]. POSIX and Windows are both supported; other targets return `(0, 0, false)`.
#![allow(non_camel_case_types, non_upper_case_globals)]
#![allow(
    clippy::needless_return,
    clippy::question_mark,
    clippy::single_match,
    clippy::collapsible_match,
    clippy::collapsible_if,
    clippy::manual_ok_err,
    clippy::manual_map,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::manual_range_contains,
    clippy::manual_strip,
    clippy::needless_late_init,
    clippy::needless_lifetimes,
    clippy::ptr_arg,
    clippy::redundant_pattern_matching,
    clippy::comparison_to_empty,
    clippy::len_zero
)]
#![warn(missing_docs)]

use std::sync::OnceLock;

/// Describes the range of colors that a terminal is capable of supporting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color_Depth {
    /// No color support.
    None,
    /// 8 colors.
    Three_Bit,
    /// 16 colors.
    Four_Bit,
    /// 256 colors.
    Eight_Bit,
    /// 24-bit true color.
    True_Color,
}

/// Returns true if `f` is attached to a terminal.
/// This is normally true for `std::io::stdout()` and `std::io::stderr()` unless they are redirected to a file.
pub fn is_terminal<F: std::io::IsTerminal>(f: &F) -> bool {
    return f.is_terminal();
}

/// Returns the width (columns) and height (rows) of the current terminal window.
/// `ok` is false in case of an error or when the platform has no terminal-size query.
pub fn get_terminal_size() -> (i64, i64, bool) {
    #[cfg(unix)]
    {
        let mut ws = Winsize {
            row: 0,
            col: 0,
            xpixel: 0,
            ypixel: 0,
        };
        let result = unsafe { ioctl(1, TIOCGWINSZ, &mut ws as *mut Winsize) };
        if result == 0 {
            let width = ws.col as i64;
            let height = ws.row as i64;
            let ok = width > 0 && height > 0;
            return (width, height, ok);
        }
        return (0, 0, false);
    }
    #[cfg(windows)]
    {
        return windows_terminal_size();
    }
    #[cfg(not(any(unix, windows)))]
    {
        return (0, 0, false);
    }
}

#[cfg(windows)]
#[repr(C)]
struct Win_Coord {
    x: i16,
    y: i16,
}

#[cfg(windows)]
#[repr(C)]
struct Win_Small_Rect {
    left: i16,
    top: i16,
    right: i16,
    bottom: i16,
}

#[cfg(windows)]
#[repr(C)]
struct Win_Console_Screen_Buffer_Info {
    size: Win_Coord,
    cursor_position: Win_Coord,
    attributes: u16,
    window: Win_Small_Rect,
    maximum_window_size: Win_Coord,
}

#[cfg(windows)]
fn windows_terminal_size() -> (i64, i64, bool) {
    use std::ffi::c_void;

    const STD_OUTPUT_HANDLE: u32 = 0xFFFF_FFF5;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(n_std_handle: u32) -> *mut c_void;
        fn GetConsoleScreenBufferInfo(
            h_console_output: *mut c_void,
            lp_console_screen_buffer_info: *mut Win_Console_Screen_Buffer_Info,
        ) -> i32;
    }

    let handle = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    if handle.is_null() || handle == (-1isize as *mut c_void) {
        return (0, 0, false);
    }
    let mut info = Win_Console_Screen_Buffer_Info {
        size: Win_Coord { x: 0, y: 0 },
        cursor_position: Win_Coord { x: 0, y: 0 },
        attributes: 0,
        window: Win_Small_Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        maximum_window_size: Win_Coord { x: 0, y: 0 },
    };
    let result = unsafe { GetConsoleScreenBufferInfo(handle, &mut info) };
    if result == 0 {
        return (0, 0, false);
    }
    let width = (info.window.right - info.window.left + 1) as i64;
    let height = (info.window.bottom - info.window.top + 1) as i64;
    let ok = width > 0 && height > 0;
    return (width, height, ok);
}

/// Returns true if the terminal is dumb, i.e. cannot process ANSI control sequences.
pub fn is_dumb() -> bool {
    let state = terminal_state();
    return state.is_dumb;
}

/// Returns true if the terminal is accepting any form of colored text output.
pub fn color_enabled() -> bool {
    let state = terminal_state();
    return state.color_enabled;
}

/// Reports the color depth support as reported by the terminal at the start of the program.
pub fn color_depth() -> Color_Depth {
    let state = terminal_state();
    return state.color_depth;
}

/// Signal/Ctrl handler callback registered with [`set_termination_handler`].
/// Return `true` if the signal was handled (suppressing default termination), or `false` to fall through to the OS's default termination behavior.
pub type Termination_Handler = fn(user_data: usize) -> bool;

/// Sets a termination handler to handle Ctrl+C-like signals.
/// Set `handler` to `None` to remove the custom handler.
/// The given handler must be signal-safe and must not call [`set_termination_handler`].
/// Returns `false` on error or when a handler has already been set.
pub fn set_termination_handler(handler: Option<Termination_Handler>, user_data: usize) -> bool {
    #[cfg(unix)]
    {
        return set_posix_termination_handler(handler, user_data);
    }
    #[cfg(windows)]
    {
        return windows_termination_handler(handler, user_data);
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = handler;
        let _ = user_data;
        return false;
    }
}

struct Terminal_State {
    is_dumb: bool,
    color_enabled: bool,
    color_depth: Color_Depth,
}

static STATE: OnceLock<Terminal_State> = OnceLock::new();

fn terminal_state() -> &'static Terminal_State {
    match STATE.get() {
        Some(state) => return state,
        None => {}
    }
    let state = init_terminal_state();
    match STATE.set(state) {
        Ok(()) => {}
        Err(_) => {}
    }
    match STATE.get() {
        Some(state) => return state,
        None => panic!("terminal state was not initialized"),
    }
}

fn init_terminal_state() -> Terminal_State {
    let depth = get_environment_color();
    let dumb = get_is_dumb();
    let no_color = get_no_color();
    let mut enabled = false;
    if !no_color {
        enabled = match depth {
            Color_Depth::None => false,
            Color_Depth::Three_Bit => true,
            Color_Depth::Four_Bit => true,
            Color_Depth::Eight_Bit => true,
            Color_Depth::True_Color => true,
        };
    }
    return Terminal_State {
        is_dumb: dumb,
        color_enabled: enabled,
        color_depth: depth,
    };
}

// Reference documentation:
// - https://no-color.org/ - https://github.com/termstandard/colors - https://invisible-island.net/ncurses/terminfo.src.html

fn get_no_color() -> bool {
    match std::env::var("NO_COLOR") {
        Ok(value) => return !value.is_empty(),
        Err(_) => return false,
    }
}

fn get_is_dumb() -> bool {
    match std::env::var("TERM") {
        Ok(term) => return is_dumb_from_term(Some(term.as_str())),
        Err(_) => return is_dumb_from_term(None),
    }
}

fn get_environment_color() -> Color_Depth {
    let colorterm = match std::env::var("COLORTERM") {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    let term = match std::env::var("TERM") {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    let colorterm_ref = match &colorterm {
        Some(value) => Some(value.as_str()),
        None => None,
    };
    let term_ref = match &term {
        Some(value) => Some(value.as_str()),
        None => None,
    };
    return environment_color_from(colorterm_ref, term_ref);
}

fn environment_color_from(colorterm: Option<&str>, term: Option<&str>) -> Color_Depth {
    match colorterm {
        Some(value) => {
            if value == "truecolor" || value == "24bit" {
                return Color_Depth::True_Color;
            }
        }
        None => {}
    }

    match term {
        Some(value) => {
            if value.contains("-truecolor") {
                return Color_Depth::True_Color;
            }
            if value.contains("-256color") {
                return Color_Depth::Eight_Bit;
            }
            if value.contains("-16color") {
                return Color_Depth::Four_Bit;
            }
            if value == "ansi"
                || value == "konsole"
                || value == "putty"
                || value == "rxvt"
                || value == "rxvt-color"
                || value == "screen"
                || value == "st"
                || value == "tmux"
                || value == "vte"
                || value == "xterm"
                || value == "xterm-color"
            {
                return Color_Depth::Three_Bit;
            }
        }
        None => {}
    }

    return Color_Depth::None;
}

fn is_dumb_from_term(term: Option<&str>) -> bool {
    match term {
        Some(value) => return value == "dumb",
        None => return false,
    }
}

#[cfg(unix)]
#[repr(C)]
struct Winsize {
    row: u16,
    col: u16,
    xpixel: u16,
    ypixel: u16,
}

#[cfg(target_os = "linux")]
const TIOCGWINSZ: u64 = 0x5413;
#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
const TIOCGWINSZ: u64 = 0x4008_7468;

#[cfg(unix)]
extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
}

#[cfg(unix)]
mod posix_termination {
    use crate::Termination_Handler;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    const SIGHUP: i32 = 1;
    const SIGINT: i32 = 2;
    const SIGTERM: i32 = 15;
    const SIG_DFL: usize = 0;
    const SIG_IGN: usize = 1;
    const SIGNALS: [i32; 3] = [SIGINT, SIGTERM, SIGHUP];

    struct Registration {
        old_actions: [usize; 3],
        installed: [bool; 3],
    }

    static REGISTRATION: Mutex<Registration> = Mutex::new(Registration {
        old_actions: [0; 3],
        installed: [false; 3],
    });
    static HANDLER: AtomicUsize = AtomicUsize::new(0);
    static USER_DATA: AtomicUsize = AtomicUsize::new(0);
    static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

    extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
        fn raise(signum: i32) -> i32;
    }

    extern "C" fn signal_handler(sig: i32) {
        IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
        let address = HANDLER.load(Ordering::SeqCst);
        if address != 0 {
            let handler: Termination_Handler = unsafe { std::mem::transmute(address) };
            let data = USER_DATA.load(Ordering::Relaxed);
            if handler(data) {
                IN_FLIGHT.fetch_sub(1, Ordering::Release);
                return;
            }
            unsafe {
                signal(sig, SIG_DFL);
            }
        }
        IN_FLIGHT.fetch_sub(1, Ordering::Release);
        unsafe {
            signal(sig, SIG_DFL);
            raise(sig);
        }
    }

    fn restore_and_wait(registration: &mut Registration, count: usize) {
        let mut i: usize = 0;
        while i < count {
            if registration.installed[i] {
                unsafe {
                    signal(SIGNALS[i], registration.old_actions[i]);
                }
                registration.old_actions[i] = 0;
                registration.installed[i] = false;
            }
            i += 1;
        }
        HANDLER.store(0, Ordering::SeqCst);
        while IN_FLIGHT.load(Ordering::SeqCst) > 0 {
            std::hint::spin_loop();
        }
        return;
    }

    pub fn set_termination_handler(handler: Option<Termination_Handler>, user_data: usize) -> bool {
        let mut guard = match REGISTRATION.lock() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        };

        match handler {
            None => {
                if HANDLER.load(Ordering::Relaxed) != 0 {
                    restore_and_wait(&mut guard, SIGNALS.len());
                }
                return true;
            }
            Some(callback) => {
                if HANDLER.load(Ordering::Relaxed) != 0 {
                    return false;
                }
                USER_DATA.store(user_data, Ordering::Relaxed);
                HANDLER.store(callback as usize, Ordering::SeqCst);

                let mut i: usize = 0;
                while i < SIGNALS.len() {
                    let old = unsafe { signal(SIGNALS[i], signal_handler as *const () as usize) };
                    if old == usize::MAX {
                        restore_and_wait(&mut guard, i);
                        return false;
                    }
                    if old == SIG_IGN {
                        i += 1;
                        continue;
                    }
                    guard.old_actions[i] = old;
                    guard.installed[i] = true;
                    i += 1;
                }
                return true;
            }
        }
    }
}

#[cfg(unix)]
fn set_posix_termination_handler(handler: Option<Termination_Handler>, user_data: usize) -> bool {
    return posix_termination::set_termination_handler(handler, user_data);
}

#[cfg(windows)]
mod windows_termination {
    use crate::Termination_Handler;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    static REGISTRATION: Mutex<bool> = Mutex::new(false);
    static HANDLER: AtomicUsize = AtomicUsize::new(0);
    static USER_DATA: AtomicUsize = AtomicUsize::new(0);
    static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

    #[link(name = "kernel32")]
    extern "system" {
        fn SetConsoleCtrlHandler(
            handler: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }

    unsafe extern "system" fn console_handler(event: u32) -> i32 {
        let _ = event;
        IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
        let address = HANDLER.load(Ordering::SeqCst);
        let mut handled = false;
        if address != 0 {
            let handler: Termination_Handler = unsafe { std::mem::transmute(address) };
            let data = USER_DATA.load(Ordering::Relaxed);
            handled = handler(data);
        }
        IN_FLIGHT.fetch_sub(1, Ordering::Release);
        if handled {
            return 1;
        }
        return 0;
    }

    pub fn set_termination_handler(handler: Option<Termination_Handler>, user_data: usize) -> bool {
        let mut active = match REGISTRATION.lock() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        };
        match handler {
            None => {
                if !*active {
                    return true;
                }
                let ok = unsafe { SetConsoleCtrlHandler(Some(console_handler), 0) };
                if ok == 0 {
                    return false;
                }
                while IN_FLIGHT.load(Ordering::SeqCst) > 0 {
                    std::hint::spin_loop();
                }
                HANDLER.store(0, Ordering::SeqCst);
                *active = false;
                return true;
            }
            Some(callback) => {
                if *active {
                    return false;
                }
                USER_DATA.store(user_data, Ordering::Relaxed);
                HANDLER.store(callback as usize, Ordering::SeqCst);
                let ok = unsafe { SetConsoleCtrlHandler(Some(console_handler), 1) };
                if ok == 0 {
                    HANDLER.store(0, Ordering::SeqCst);
                    return false;
                }
                *active = true;
                return true;
            }
        }
    }
}

#[cfg(windows)]
fn windows_termination_handler(handler: Option<Termination_Handler>, user_data: usize) -> bool {
    return windows_termination::set_termination_handler(handler, user_data);
}

#[cfg(test)]
mod terminal_test;
