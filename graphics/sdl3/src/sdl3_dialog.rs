use crate::*;

/// SDL struct `DialogFileFilter`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogFileFilter {
    /// Field `name`.
    pub name: *const c_char,
    /// Field `pattern`.
    pub pattern: *const c_char,
}

/// SDL enum `FileDialogType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum FileDialogType {
    /// Enumerator `OPENFILE`.
    OPENFILE = 0,
    /// Enumerator `SAVEFILE`.
    SAVEFILE = 1,
    /// Enumerator `OPENFOLDER`.
    OPENFOLDER = 2,
}

/// Callback type `DialogFileCallback`.
pub type DialogFileCallback = Option<
    unsafe extern "C" fn(userdata: *mut c_void, filelist: *mut *const c_char, filter: c_int),
>;

/// SDL constant `PROP_FILE_DIALOG_FILTERS_POINTER`.
pub const PROP_FILE_DIALOG_FILTERS_POINTER: &str = "SDL.filedialog.filters";

/// SDL constant `PROP_FILE_DIALOG_NFILTERS_NUMBER`.
pub const PROP_FILE_DIALOG_NFILTERS_NUMBER: &str = "SDL.filedialog.nfilters";

/// SDL constant `PROP_FILE_DIALOG_WINDOW_POINTER`.
pub const PROP_FILE_DIALOG_WINDOW_POINTER: &str = "SDL.filedialog.window";

/// SDL constant `PROP_FILE_DIALOG_LOCATION_STRING`.
pub const PROP_FILE_DIALOG_LOCATION_STRING: &str = "SDL.filedialog.location";

/// SDL constant `PROP_FILE_DIALOG_MANY_BOOLEAN`.
pub const PROP_FILE_DIALOG_MANY_BOOLEAN: &str = "SDL.filedialog.many";

/// SDL constant `PROP_FILE_DIALOG_TITLE_STRING`.
pub const PROP_FILE_DIALOG_TITLE_STRING: &str = "SDL.filedialog.title";

/// SDL constant `PROP_FILE_DIALOG_ACCEPT_STRING`.
pub const PROP_FILE_DIALOG_ACCEPT_STRING: &str = "SDL.filedialog.accept";

/// SDL constant `PROP_FILE_DIALOG_CANCEL_STRING`.
pub const PROP_FILE_DIALOG_CANCEL_STRING: &str = "SDL.filedialog.cancel";

unsafe extern "C" {
    /// SDL C binding `SDL_ShowOpenFileDialog`.
    #[link_name = "SDL_ShowOpenFileDialog"]
    pub fn ShowOpenFileDialog(
        callback: DialogFileCallback,
        userdata: *mut c_void,
        window: *mut Window,
        filters: *mut DialogFileFilter,
        nfilters: c_int,
        default_location: *const c_char,
        allow_many: bool,
    );
    /// SDL C binding `SDL_ShowSaveFileDialog`.
    #[link_name = "SDL_ShowSaveFileDialog"]
    pub fn ShowSaveFileDialog(
        callback: DialogFileCallback,
        userdata: *mut c_void,
        window: *mut Window,
        filters: *mut DialogFileFilter,
        nfilters: c_int,
        default_location: *const c_char,
    );
    /// SDL C binding `SDL_ShowOpenFolderDialog`.
    #[link_name = "SDL_ShowOpenFolderDialog"]
    pub fn ShowOpenFolderDialog(
        callback: DialogFileCallback,
        userdata: *mut c_void,
        window: *mut Window,
        default_location: *const c_char,
        allow_many: bool,
    );
    /// SDL C binding `SDL_ShowFileDialogWithProperties`.
    #[link_name = "SDL_ShowFileDialogWithProperties"]
    pub fn ShowFileDialogWithProperties(
        r#type: FileDialogType,
        callback: DialogFileCallback,
        userdata: *mut c_void,
        props: PropertiesID,
    );
}
