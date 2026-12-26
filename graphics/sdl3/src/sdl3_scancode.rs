use crate::*;

/// SDL enum `Scancode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Scancode {
    /// Enumerator `UNKNOWN`.
    UNKNOWN = 0,
    /// \name Usage page 0x07
    /// These values are from usage page 0x07 (USB keyboard page).
    A = 4,
    /// Enumerator `B`.
    B = 5,
    /// Enumerator `C`.
    C = 6,
    /// Enumerator `D`.
    D = 7,
    /// Enumerator `E`.
    E = 8,
    /// Enumerator `F`.
    F = 9,
    /// Enumerator `G`.
    G = 10,
    /// Enumerator `H`.
    H = 11,
    /// Enumerator `I`.
    I = 12,
    /// Enumerator `J`.
    J = 13,
    /// Enumerator `K`.
    K = 14,
    /// Enumerator `L`.
    L = 15,
    /// Enumerator `M`.
    M = 16,
    /// Enumerator `N`.
    N = 17,
    /// Enumerator `O`.
    O = 18,
    /// Enumerator `P`.
    P = 19,
    /// Enumerator `Q`.
    Q = 20,
    /// Enumerator `R`.
    R = 21,
    /// Enumerator `S`.
    S = 22,
    /// Enumerator `T`.
    T = 23,
    /// Enumerator `U`.
    U = 24,
    /// Enumerator `V`.
    V = 25,
    /// Enumerator `W`.
    W = 26,
    /// Enumerator `X`.
    X = 27,
    /// Enumerator `Y`.
    Y = 28,
    /// Enumerator `Z`.
    Z = 29,
    /// Enumerator `_1`.
    _1 = 30,
    /// Enumerator `_2`.
    _2 = 31,
    /// Enumerator `_3`.
    _3 = 32,
    /// Enumerator `_4`.
    _4 = 33,
    /// Enumerator `_5`.
    _5 = 34,
    /// Enumerator `_6`.
    _6 = 35,
    /// Enumerator `_7`.
    _7 = 36,
    /// Enumerator `_8`.
    _8 = 37,
    /// Enumerator `_9`.
    _9 = 38,
    /// Enumerator `_0`.
    _0 = 39,
    /// Enumerator `RETURN`.
    RETURN = 40,
    /// Enumerator `ESCAPE`.
    ESCAPE = 41,
    /// Enumerator `BACKSPACE`.
    BACKSPACE = 42,
    /// Enumerator `TAB`.
    TAB = 43,
    /// Enumerator `SPACE`.
    SPACE = 44,
    /// Enumerator `MINUS`.
    MINUS = 45,
    /// Enumerator `EQUALS`.
    EQUALS = 46,
    /// Enumerator `LEFTBRACKET`.
    LEFTBRACKET = 47,
    /// Enumerator `RIGHTBRACKET`.
    RIGHTBRACKET = 48,
    /// Located at the lower left of the return key on ISO keyboards and at the right end of the QWERTY row on ANSI keyboards. Produces REVERSE SOLIDUS (backslash) and VERTICAL LINE in a US layout, REVERSE SOLIDUS and VERTICAL LINE in a UK Mac layout, NUMBER SIGN and TILDE in a UK Windows layout, DOLLAR SIGN and POUND SIGN in a Swiss German layout, NUMBER SIGN and APOSTROPHE in a German layout, GRAVE ACCENT and POUND SIGN in a French Mac layout, and ASTERISK and MICRO SIGN in a French Windows layout.
    BACKSLASH = 49,
    /// ISO USB keyboards actually use this code instead of 49 for the same key, but all OSes I've seen treat the two codes identically. So, as an implementor, unless your keyboard generates both of those codes and your OS treats them differently, you should generate BACKSLASH instead of this code. As a user, you should not rely on this code because SDL will never generate it with most (all?) keyboards.
    NONUSHASH = 50,
    /// Enumerator `SEMICOLON`.
    SEMICOLON = 51,
    /// Enumerator `APOSTROPHE`.
    APOSTROPHE = 52,
    /// Located in the top left corner (on both ANSI and ISO keyboards). Produces GRAVE ACCENT and TILDE in a US Windows layout and in US and UK Mac layouts on ANSI keyboards, GRAVE ACCENT and NOT SIGN in a UK Windows layout, SECTION SIGN and PLUS-MINUS SIGN in US and UK Mac layouts on ISO keyboards, SECTION SIGN and DEGREE SIGN in a Swiss German layout (Mac: only on ISO keyboards), CIRCUMFLEX ACCENT and DEGREE SIGN in a German layout (Mac: only on ISO keyboards), SUPERSCRIPT TWO and TILDE in a French Windows layout, COMMERCIAL AT and NUMBER SIGN in a French Mac layout on ISO keyboards, and LESS-THAN SIGN and GREATER-THAN SIGN in a Swiss German, German, or French Mac layout on ANSI keyboards.
    GRAVE = 53,
    /// Enumerator `COMMA`.
    COMMA = 54,
    /// Enumerator `PERIOD`.
    PERIOD = 55,
    /// Enumerator `SLASH`.
    SLASH = 56,
    /// Enumerator `CAPSLOCK`.
    CAPSLOCK = 57,
    /// Enumerator `F1`.
    F1 = 58,
    /// Enumerator `F2`.
    F2 = 59,
    /// Enumerator `F3`.
    F3 = 60,
    /// Enumerator `F4`.
    F4 = 61,
    /// Enumerator `F5`.
    F5 = 62,
    /// Enumerator `F6`.
    F6 = 63,
    /// Enumerator `F7`.
    F7 = 64,
    /// Enumerator `F8`.
    F8 = 65,
    /// Enumerator `F9`.
    F9 = 66,
    /// Enumerator `F10`.
    F10 = 67,
    /// Enumerator `F11`.
    F11 = 68,
    /// Enumerator `F12`.
    F12 = 69,
    /// Enumerator `PRINTSCREEN`.
    PRINTSCREEN = 70,
    /// Enumerator `SCROLLLOCK`.
    SCROLLLOCK = 71,
    /// Enumerator `PAUSE`.
    PAUSE = 72,
    /// insert on PC, help on some Mac keyboards (but does send code 73, not 117)
    INSERT = 73,
    /// Enumerator `HOME`.
    HOME = 74,
    /// Enumerator `PAGEUP`.
    PAGEUP = 75,
    /// Enumerator `DELETE`.
    DELETE = 76,
    /// Enumerator `END`.
    END = 77,
    /// Enumerator `PAGEDOWN`.
    PAGEDOWN = 78,
    /// Enumerator `RIGHT`.
    RIGHT = 79,
    /// Enumerator `LEFT`.
    LEFT = 80,
    /// Enumerator `DOWN`.
    DOWN = 81,
    /// Enumerator `UP`.
    UP = 82,
    /// num lock on PC, clear on Mac keyboards
    NUMLOCKCLEAR = 83,
    /// Enumerator `KP_DIVIDE`.
    KP_DIVIDE = 84,
    /// Enumerator `KP_MULTIPLY`.
    KP_MULTIPLY = 85,
    /// Enumerator `KP_MINUS`.
    KP_MINUS = 86,
    /// Enumerator `KP_PLUS`.
    KP_PLUS = 87,
    /// Enumerator `KP_ENTER`.
    KP_ENTER = 88,
    /// Enumerator `KP_1`.
    KP_1 = 89,
    /// Enumerator `KP_2`.
    KP_2 = 90,
    /// Enumerator `KP_3`.
    KP_3 = 91,
    /// Enumerator `KP_4`.
    KP_4 = 92,
    /// Enumerator `KP_5`.
    KP_5 = 93,
    /// Enumerator `KP_6`.
    KP_6 = 94,
    /// Enumerator `KP_7`.
    KP_7 = 95,
    /// Enumerator `KP_8`.
    KP_8 = 96,
    /// Enumerator `KP_9`.
    KP_9 = 97,
    /// Enumerator `KP_0`.
    KP_0 = 98,
    /// Enumerator `KP_PERIOD`.
    KP_PERIOD = 99,
    /// This is the additional key that ISO keyboards have over ANSI ones, located between left shift and Y. Produces GRAVE ACCENT and TILDE in a US or UK Mac layout, REVERSE SOLIDUS (backslash) and VERTICAL LINE in a US or UK Windows layout, and LESS-THAN SIGN and GREATER-THAN SIGN in a Swiss German, German, or French layout.
    NONUSBACKSLASH = 100,
    /// windows contextual menu, compose
    APPLICATION = 101,
    /// The USB document says this is a status flag, not a physical key - but some Mac keyboards do have a power key.
    POWER = 102,
    /// Enumerator `KP_EQUALS`.
    KP_EQUALS = 103,
    /// Enumerator `F13`.
    F13 = 104,
    /// Enumerator `F14`.
    F14 = 105,
    /// Enumerator `F15`.
    F15 = 106,
    /// Enumerator `F16`.
    F16 = 107,
    /// Enumerator `F17`.
    F17 = 108,
    /// Enumerator `F18`.
    F18 = 109,
    /// Enumerator `F19`.
    F19 = 110,
    /// Enumerator `F20`.
    F20 = 111,
    /// Enumerator `F21`.
    F21 = 112,
    /// Enumerator `F22`.
    F22 = 113,
    /// Enumerator `F23`.
    F23 = 114,
    /// Enumerator `F24`.
    F24 = 115,
    /// Enumerator `EXECUTE`.
    EXECUTE = 116,
    /// AL Integrated Help Center
    HELP = 117,
    /// Menu (show menu)
    MENU = 118,
    /// Enumerator `SELECT`.
    SELECT = 119,
    /// AC Stop
    STOP = 120,
    /// AC Redo/Repeat
    AGAIN = 121,
    /// AC Undo
    UNDO = 122,
    /// AC Cut
    CUT = 123,
    /// AC Copy
    COPY = 124,
    /// AC Paste
    PASTE = 125,
    /// AC Find
    FIND = 126,
    /// Enumerator `MUTE`.
    MUTE = 127,
    /// Enumerator `VOLUMEUP`.
    VOLUMEUP = 128,
    /// Enumerator `VOLUMEDOWN`.
    VOLUMEDOWN = 129,
    /// not sure whether there's a reason to enable these
    /// LOCKINGCAPSLOCK = 130,
    /// LOCKINGNUMLOCK = 131,
    /// LOCKINGSCROLLLOCK = 132,
    KP_COMMA = 133,
    /// Enumerator `KP_EQUALSAS400`.
    KP_EQUALSAS400 = 134,
    /// used on Asian keyboards, see footnotes in USB doc
    INTERNATIONAL1 = 135,
    /// Enumerator `INTERNATIONAL2`.
    INTERNATIONAL2 = 136,
    /// Yen
    INTERNATIONAL3 = 137,
    /// Enumerator `INTERNATIONAL4`.
    INTERNATIONAL4 = 138,
    /// Enumerator `INTERNATIONAL5`.
    INTERNATIONAL5 = 139,
    /// Enumerator `INTERNATIONAL6`.
    INTERNATIONAL6 = 140,
    /// Enumerator `INTERNATIONAL7`.
    INTERNATIONAL7 = 141,
    /// Enumerator `INTERNATIONAL8`.
    INTERNATIONAL8 = 142,
    /// Enumerator `INTERNATIONAL9`.
    INTERNATIONAL9 = 143,
    /// Hangul/English toggle
    LANG1 = 144,
    /// Hanja conversion
    LANG2 = 145,
    /// Katakana
    LANG3 = 146,
    /// Hiragana
    LANG4 = 147,
    /// Zenkaku/Hankaku
    LANG5 = 148,
    /// reserved
    LANG6 = 149,
    /// reserved
    LANG7 = 150,
    /// reserved
    LANG8 = 151,
    /// reserved
    LANG9 = 152,
    /// Erase-Eaze
    ALTERASE = 153,
    /// Enumerator `SYSREQ`.
    SYSREQ = 154,
    /// AC Cancel
    CANCEL = 155,
    /// Enumerator `CLEAR`.
    CLEAR = 156,
    /// Enumerator `PRIOR`.
    PRIOR = 157,
    /// Enumerator `RETURN2`.
    RETURN2 = 158,
    /// Enumerator `SEPARATOR`.
    SEPARATOR = 159,
    /// Enumerator `OUT`.
    OUT = 160,
    /// Enumerator `OPER`.
    OPER = 161,
    /// Enumerator `CLEARAGAIN`.
    CLEARAGAIN = 162,
    /// Enumerator `CRSEL`.
    CRSEL = 163,
    /// Enumerator `EXSEL`.
    EXSEL = 164,
    /// Front (Sun keyboards)
    FRONT = 165,
    /// Enumerator `KP_00`.
    KP_00 = 176,
    /// Enumerator `KP_000`.
    KP_000 = 177,
    /// Enumerator `THOUSANDSSEPARATOR`.
    THOUSANDSSEPARATOR = 178,
    /// Enumerator `DECIMALSEPARATOR`.
    DECIMALSEPARATOR = 179,
    /// Enumerator `CURRENCYUNIT`.
    CURRENCYUNIT = 180,
    /// Enumerator `CURRENCYSUBUNIT`.
    CURRENCYSUBUNIT = 181,
    /// Enumerator `KP_LEFTPAREN`.
    KP_LEFTPAREN = 182,
    /// Enumerator `KP_RIGHTPAREN`.
    KP_RIGHTPAREN = 183,
    /// Enumerator `KP_LEFTBRACE`.
    KP_LEFTBRACE = 184,
    /// Enumerator `KP_RIGHTBRACE`.
    KP_RIGHTBRACE = 185,
    /// Enumerator `KP_TAB`.
    KP_TAB = 186,
    /// Enumerator `KP_BACKSPACE`.
    KP_BACKSPACE = 187,
    /// Enumerator `KP_A`.
    KP_A = 188,
    /// Enumerator `KP_B`.
    KP_B = 189,
    /// Enumerator `KP_C`.
    KP_C = 190,
    /// Enumerator `KP_D`.
    KP_D = 191,
    /// Enumerator `KP_E`.
    KP_E = 192,
    /// Enumerator `KP_F`.
    KP_F = 193,
    /// Enumerator `KP_XOR`.
    KP_XOR = 194,
    /// Enumerator `KP_POWER`.
    KP_POWER = 195,
    /// Enumerator `KP_PERCENT`.
    KP_PERCENT = 196,
    /// Enumerator `KP_LESS`.
    KP_LESS = 197,
    /// Enumerator `KP_GREATER`.
    KP_GREATER = 198,
    /// Enumerator `KP_AMPERSAND`.
    KP_AMPERSAND = 199,
    /// Enumerator `KP_DBLAMPERSAND`.
    KP_DBLAMPERSAND = 200,
    /// Enumerator `KP_VERTICALBAR`.
    KP_VERTICALBAR = 201,
    /// Enumerator `KP_DBLVERTICALBAR`.
    KP_DBLVERTICALBAR = 202,
    /// Enumerator `KP_COLON`.
    KP_COLON = 203,
    /// Enumerator `KP_HASH`.
    KP_HASH = 204,
    /// Enumerator `KP_SPACE`.
    KP_SPACE = 205,
    /// Enumerator `KP_AT`.
    KP_AT = 206,
    /// Enumerator `KP_EXCLAM`.
    KP_EXCLAM = 207,
    /// Enumerator `KP_MEMSTORE`.
    KP_MEMSTORE = 208,
    /// Enumerator `KP_MEMRECALL`.
    KP_MEMRECALL = 209,
    /// Enumerator `KP_MEMCLEAR`.
    KP_MEMCLEAR = 210,
    /// Enumerator `KP_MEMADD`.
    KP_MEMADD = 211,
    /// Enumerator `KP_MEMSUBTRACT`.
    KP_MEMSUBTRACT = 212,
    /// Enumerator `KP_MEMMULTIPLY`.
    KP_MEMMULTIPLY = 213,
    /// Enumerator `KP_MEMDIVIDE`.
    KP_MEMDIVIDE = 214,
    /// Enumerator `KP_PLUSMINUS`.
    KP_PLUSMINUS = 215,
    /// Enumerator `KP_CLEAR`.
    KP_CLEAR = 216,
    /// Enumerator `KP_CLEARENTRY`.
    KP_CLEARENTRY = 217,
    /// Enumerator `KP_BINARY`.
    KP_BINARY = 218,
    /// Enumerator `KP_OCTAL`.
    KP_OCTAL = 219,
    /// Enumerator `KP_DECIMAL`.
    KP_DECIMAL = 220,
    /// Enumerator `KP_HEXADECIMAL`.
    KP_HEXADECIMAL = 221,
    /// Enumerator `LCTRL`.
    LCTRL = 224,
    /// Enumerator `LSHIFT`.
    LSHIFT = 225,
    /// alt, option
    LALT = 226,
    /// windows, command (apple), meta
    LGUI = 227,
    /// Enumerator `RCTRL`.
    RCTRL = 228,
    /// Enumerator `RSHIFT`.
    RSHIFT = 229,
    /// alt gr, option
    RALT = 230,
    /// windows, command (apple), meta
    RGUI = 231,
    /// I'm not sure if this is really not covered by any of the above, but since there's a special SDL_KMOD_MODE for it I'm adding it here
    MODE = 257,
    /// Usage page 0x07
    /// \name Usage page 0x0C
    /// These values are mapped from usage page 0x0C (USB consumer page).
    /// There are way more keys in the spec than we can represent in the current scancode range, so pick the ones that commonly come up in real world usage.
    /// Sleep
    SLEEP = 258,
    /// Wake
    WAKE = 259,
    /// Channel Increment
    CHANNEL_INCREMENT = 260,
    /// Channel Decrement
    CHANNEL_DECREMENT = 261,
    /// Play
    MEDIA_PLAY = 262,
    /// Pause
    MEDIA_PAUSE = 263,
    /// Record
    MEDIA_RECORD = 264,
    /// Fast Forward
    MEDIA_FAST_FORWARD = 265,
    /// Rewind
    MEDIA_REWIND = 266,
    /// Next Track
    MEDIA_NEXT_TRACK = 267,
    /// Previous Track
    MEDIA_PREVIOUS_TRACK = 268,
    /// Stop
    MEDIA_STOP = 269,
    /// Eject
    MEDIA_EJECT = 270,
    /// Play / Pause
    MEDIA_PLAY_PAUSE = 271,
    /// Media Select
    MEDIA_SELECT = 272,
    /// AC New
    AC_NEW = 273,
    /// AC Open
    AC_OPEN = 274,
    /// AC Close
    AC_CLOSE = 275,
    /// AC Exit
    AC_EXIT = 276,
    /// AC Save
    AC_SAVE = 277,
    /// AC Print
    AC_PRINT = 278,
    /// AC Properties
    AC_PROPERTIES = 279,
    /// AC Search
    AC_SEARCH = 280,
    /// AC Home
    AC_HOME = 281,
    /// AC Back
    AC_BACK = 282,
    /// AC Forward
    AC_FORWARD = 283,
    /// AC Stop
    AC_STOP = 284,
    /// AC Refresh
    AC_REFRESH = 285,
    /// AC Bookmarks
    AC_BOOKMARKS = 286,
    /// Usage page 0x0C
    /// \name Mobile keys
    /// These are values that are often used on mobile phones.
    /// Usually situated below the display on phones and used as a multi-function feature key for selecting a software defined function shown on the bottom left of the display.
    SOFTLEFT = 287,
    /// Usually situated below the display on phones and used as a multi-function feature key for selecting a software defined function shown on the bottom right of the display.
    SOFTRIGHT = 288,
    /// Used for accepting phone calls.
    CALL = 289,
    /// Used for rejecting phone calls.
    ENDCALL = 290,
    /// Mobile keys
    /// Add any other keys here.
    /// 400-500 reserved for dynamic keycodes
    RESERVED = 400,
    ///
    UNNAMED_511 = 511,
}
