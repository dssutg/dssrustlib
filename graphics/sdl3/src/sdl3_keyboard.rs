use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct KeyboardID(pub u32);

/// SDL enum `TextInputType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum TextInputType {
    /// Enumerator `TEXT`.
    TEXT = 0,
    /// The input is text
    TEXT_NAME = 1,
    /// The input is a person's name
    TEXT_EMAIL = 2,
    /// The input is an e-mail address
    TEXT_USERNAME = 3,
    /// The input is a username
    TEXT_PASSWORD_HIDDEN = 4,
    /// The input is a secure password that is hidden
    TEXT_PASSWORD_VISIBLE = 5,
    /// The input is a secure password that is visible
    NUMBER = 6,
    /// The input is a number
    NUMBER_PASSWORD_HIDDEN = 7,
    /// The input is a secure PIN that is hidden
    NUMBER_PASSWORD_VISIBLE = 8,
}

/// SDL enum `Capitalization`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Capitalization {
    /// Enumerator `NONE`.
    NONE = 0,
    /// No auto-capitalization will be done
    SENTENCES = 1,
    /// The first letter of sentences will be capitalized
    WORDS = 2,
    /// The first letter of words will be capitalized
    LETTERS = 3,
}

/// SDL constant `PROP_TEXTINPUT_TYPE_NUMBER`.
pub const PROP_TEXTINPUT_TYPE_NUMBER: &str = "SDL.textinput.type";

/// SDL constant `PROP_TEXTINPUT_CAPITALIZATION_NUMBER`.
pub const PROP_TEXTINPUT_CAPITALIZATION_NUMBER: &str = "SDL.textinput.capitalization";

/// SDL constant `PROP_TEXTINPUT_AUTOCORRECT_BOOLEAN`.
pub const PROP_TEXTINPUT_AUTOCORRECT_BOOLEAN: &str = "SDL.textinput.autocorrect";

/// SDL constant `PROP_TEXTINPUT_MULTILINE_BOOLEAN`.
pub const PROP_TEXTINPUT_MULTILINE_BOOLEAN: &str = "SDL.textinput.multiline";

/// SDL constant `PROP_TEXTINPUT_ANDROID_INPUTTYPE_NUMBER`.
pub const PROP_TEXTINPUT_ANDROID_INPUTTYPE_NUMBER: &str = "SDL.textinput.android.inputtype";

unsafe extern "C" {
    /// SDL C binding `SDL_HasKeyboard`.
    #[link_name = "SDL_HasKeyboard"]
    pub fn HasKeyboard() -> bool;
    /// SDL C binding `SDL_GetKeyboards`.
    #[link_name = "SDL_GetKeyboards"]
    pub fn GetKeyboards(count: *mut c_int) -> *mut KeyboardID;
    /// SDL C binding `SDL_GetKeyboardNameForID`.
    #[link_name = "SDL_GetKeyboardNameForID"]
    pub fn GetKeyboardNameForID(instance_id: KeyboardID) -> *const c_char;
    /// SDL C binding `SDL_GetKeyboardFocus`.
    #[link_name = "SDL_GetKeyboardFocus"]
    pub fn GetKeyboardFocus() -> *mut Window;
    /// SDL C binding `SDL_GetKeyboardState`.
    #[link_name = "SDL_GetKeyboardState"]
    pub fn GetKeyboardState(numkeys: *mut c_int) -> *mut bool;
    /// SDL C binding `SDL_ResetKeyboard`.
    #[link_name = "SDL_ResetKeyboard"]
    pub fn ResetKeyboard();
    /// SDL C binding `SDL_GetModState`.
    #[link_name = "SDL_GetModState"]
    pub fn GetModState() -> Keymod;
    /// SDL C binding `SDL_SetModState`.
    #[link_name = "SDL_SetModState"]
    pub fn SetModState(modstate: Keymod);
    /// SDL C binding `SDL_GetKeyFromScancode`.
    #[link_name = "SDL_GetKeyFromScancode"]
    pub fn GetKeyFromScancode(scancode: Scancode, modstate: Keymod, key_event: bool) -> Keycode;
    /// SDL C binding `SDL_GetScancodeFromKey`.
    #[link_name = "SDL_GetScancodeFromKey"]
    pub fn GetScancodeFromKey(key: Keycode, modstate: *mut Keymod) -> Scancode;
    /// SDL C binding `SDL_SetScancodeName`.
    #[link_name = "SDL_SetScancodeName"]
    pub fn SetScancodeName(scancode: Scancode, name: *const c_char) -> bool;
    /// SDL C binding `SDL_GetScancodeName`.
    #[link_name = "SDL_GetScancodeName"]
    pub fn GetScancodeName(scancode: Scancode) -> *const c_char;
    /// SDL C binding `SDL_GetScancodeFromName`.
    #[link_name = "SDL_GetScancodeFromName"]
    pub fn GetScancodeFromName(name: *const c_char) -> Scancode;
    /// SDL C binding `SDL_GetKeyName`.
    #[link_name = "SDL_GetKeyName"]
    pub fn GetKeyName(key: Keycode) -> *const c_char;
    /// SDL C binding `SDL_GetKeyFromName`.
    #[link_name = "SDL_GetKeyFromName"]
    pub fn GetKeyFromName(name: *const c_char) -> Keycode;
    /// SDL C binding `SDL_StartTextInput`.
    #[link_name = "SDL_StartTextInput"]
    pub fn StartTextInput(window: *mut Window) -> bool;
    /// SDL C binding `SDL_StartTextInputWithProperties`.
    #[link_name = "SDL_StartTextInputWithProperties"]
    pub fn StartTextInputWithProperties(window: *mut Window, props: PropertiesID) -> bool;
    /// SDL C binding `SDL_TextInputActive`.
    #[link_name = "SDL_TextInputActive"]
    pub fn TextInputActive(window: *mut Window) -> bool;
    /// SDL C binding `SDL_StopTextInput`.
    #[link_name = "SDL_StopTextInput"]
    pub fn StopTextInput(window: *mut Window) -> bool;
    /// SDL C binding `SDL_ClearComposition`.
    #[link_name = "SDL_ClearComposition"]
    pub fn ClearComposition(window: *mut Window) -> bool;
    /// SDL C binding `SDL_SetTextInputArea`.
    #[link_name = "SDL_SetTextInputArea"]
    pub fn SetTextInputArea(window: *mut Window, rect: *mut Rect, cursor: c_int) -> bool;
    /// SDL C binding `SDL_GetTextInputArea`.
    #[link_name = "SDL_GetTextInputArea"]
    pub fn GetTextInputArea(window: *mut Window, rect: *mut Rect, cursor: *mut c_int) -> bool;
    /// SDL C binding `SDL_HasScreenKeyboardSupport`.
    #[link_name = "SDL_HasScreenKeyboardSupport"]
    pub fn HasScreenKeyboardSupport() -> bool;
    /// SDL C binding `SDL_ScreenKeyboardShown`.
    #[link_name = "SDL_ScreenKeyboardShown"]
    pub fn ScreenKeyboardShown(window: *mut Window) -> bool;
}
