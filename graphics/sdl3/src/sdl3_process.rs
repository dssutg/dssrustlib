use crate::*;

/// SDL struct `Process`.
#[repr(C)]
pub struct Process {
    _private: [u8; 0],
}

/// SDL enum `ProcessIO`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ProcessIO {
    /// Enumerator `STDIO_INHERITED`.
    STDIO_INHERITED = 0,
    /// The I/O stream is inherited from the application.
    STDIO_NULL = 1,
    /// The I/O stream is ignored.
    STDIO_APP = 2,
    /// The I/O stream is connected to a new SDL_IOStream that the application can read or write
    STDIO_REDIRECT = 3,
}

/// SDL constant `PROP_PROCESS_CREATE_ARGS_POINTER`.
pub const PROP_PROCESS_CREATE_ARGS_POINTER: &str = "SDL.process.create.args";

/// SDL constant `PROP_PROCESS_CREATE_ENVIRONMENT_POINTER`.
pub const PROP_PROCESS_CREATE_ENVIRONMENT_POINTER: &str = "SDL.process.create.environment";

/// SDL constant `PROP_PROCESS_CREATE_WORKING_DIRECTORY_STRING`.
pub const PROP_PROCESS_CREATE_WORKING_DIRECTORY_STRING: &str =
    "SDL.process.create.working_directory";

/// SDL constant `PROP_PROCESS_CREATE_STDIN_NUMBER`.
pub const PROP_PROCESS_CREATE_STDIN_NUMBER: &str = "SDL.process.create.stdin_option";

/// SDL constant `PROP_PROCESS_CREATE_STDIN_POINTER`.
pub const PROP_PROCESS_CREATE_STDIN_POINTER: &str = "SDL.process.create.stdin_source";

/// SDL constant `PROP_PROCESS_CREATE_STDOUT_NUMBER`.
pub const PROP_PROCESS_CREATE_STDOUT_NUMBER: &str = "SDL.process.create.stdout_option";

/// SDL constant `PROP_PROCESS_CREATE_STDOUT_POINTER`.
pub const PROP_PROCESS_CREATE_STDOUT_POINTER: &str = "SDL.process.create.stdout_source";

/// SDL constant `PROP_PROCESS_CREATE_STDERR_NUMBER`.
pub const PROP_PROCESS_CREATE_STDERR_NUMBER: &str = "SDL.process.create.stderr_option";

/// SDL constant `PROP_PROCESS_CREATE_STDERR_POINTER`.
pub const PROP_PROCESS_CREATE_STDERR_POINTER: &str = "SDL.process.create.stderr_source";

/// SDL constant `PROP_PROCESS_CREATE_STDERR_TO_STDOUT_BOOLEAN`.
pub const PROP_PROCESS_CREATE_STDERR_TO_STDOUT_BOOLEAN: &str =
    "SDL.process.create.stderr_to_stdout";

/// SDL constant `PROP_PROCESS_CREATE_BACKGROUND_BOOLEAN`.
pub const PROP_PROCESS_CREATE_BACKGROUND_BOOLEAN: &str = "SDL.process.create.background";

/// SDL constant `PROP_PROCESS_CREATE_CMDLINE_STRING`.
pub const PROP_PROCESS_CREATE_CMDLINE_STRING: &str = "SDL.process.create.cmdline";

/// SDL constant `PROP_PROCESS_PID_NUMBER`.
pub const PROP_PROCESS_PID_NUMBER: &str = "SDL.process.pid";

/// SDL constant `PROP_PROCESS_STDIN_POINTER`.
pub const PROP_PROCESS_STDIN_POINTER: &str = "SDL.process.stdin";

/// SDL constant `PROP_PROCESS_STDOUT_POINTER`.
pub const PROP_PROCESS_STDOUT_POINTER: &str = "SDL.process.stdout";

/// SDL constant `PROP_PROCESS_STDERR_POINTER`.
pub const PROP_PROCESS_STDERR_POINTER: &str = "SDL.process.stderr";

/// SDL constant `PROP_PROCESS_BACKGROUND_BOOLEAN`.
pub const PROP_PROCESS_BACKGROUND_BOOLEAN: &str = "SDL.process.background";

unsafe extern "C" {
    /// SDL C binding `SDL_CreateProcess`.
    #[link_name = "SDL_CreateProcess"]
    pub fn CreateProcess(args: *mut *const c_char, pipe_stdio: bool) -> *mut Process;
    /// SDL C binding `SDL_CreateProcessWithProperties`.
    #[link_name = "SDL_CreateProcessWithProperties"]
    pub fn CreateProcessWithProperties(props: PropertiesID) -> *mut Process;
    /// SDL C binding `SDL_GetProcessProperties`.
    #[link_name = "SDL_GetProcessProperties"]
    pub fn GetProcessProperties(process: *mut Process) -> PropertiesID;
    /// SDL C binding `SDL_ReadProcess`.
    #[link_name = "SDL_ReadProcess"]
    pub fn ReadProcess(
        process: *mut Process,
        datasize: *mut usize,
        exitcode: *mut c_int,
    ) -> *mut c_void;
    /// SDL C binding `SDL_GetProcessInput`.
    #[link_name = "SDL_GetProcessInput"]
    pub fn GetProcessInput(process: *mut Process) -> *mut IOStream;
    /// SDL C binding `SDL_GetProcessOutput`.
    #[link_name = "SDL_GetProcessOutput"]
    pub fn GetProcessOutput(process: *mut Process) -> *mut IOStream;
    /// SDL C binding `SDL_KillProcess`.
    #[link_name = "SDL_KillProcess"]
    pub fn KillProcess(process: *mut Process, force: bool) -> bool;
    /// SDL C binding `SDL_WaitProcess`.
    #[link_name = "SDL_WaitProcess"]
    pub fn WaitProcess(process: *mut Process, block: bool, exitcode: *mut c_int) -> bool;
    /// SDL C binding `SDL_DestroyProcess`.
    #[link_name = "SDL_DestroyProcess"]
    pub fn DestroyProcess(process: *mut Process);
}
