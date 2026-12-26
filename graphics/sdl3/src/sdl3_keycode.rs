use crate::*;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Keycode(pub u32);

/// SDL constant `K_EXTENDED_MASK`.
pub const K_EXTENDED_MASK: u32 = 536870912;

/// SDL constant `K_SCANCODE_MASK`.
pub const K_SCANCODE_MASK: u32 = 1073741824;

/// 0
pub const K_UNKNOWN: u32 = 0;

/// '\r'
pub const K_RETURN: u32 = 13;

/// '\x1B'
pub const K_ESCAPE: u32 = 27;

/// '\b'
pub const K_BACKSPACE: u32 = 8;

/// '\t'
pub const K_TAB: u32 = 9;

/// ' '
pub const K_SPACE: u32 = 32;

/// '!'
pub const K_EXCLAIM: u32 = 33;

/// '"'
pub const K_DBLAPOSTROPHE: u32 = 34;

/// '#'
pub const K_HASH: u32 = 35;

/// '$'
pub const K_DOLLAR: u32 = 36;

/// '%'
pub const K_PERCENT: u32 = 37;

/// '&'
pub const K_AMPERSAND: u32 = 38;

/// '\''
pub const K_APOSTROPHE: u32 = 39;

/// '('
pub const K_LEFTPAREN: u32 = 40;

/// ')'
pub const K_RIGHTPAREN: u32 = 41;

/// '*'
pub const K_ASTERISK: u32 = 42;

/// '+'
pub const K_PLUS: u32 = 43;

/// ','
pub const K_COMMA: u32 = 44;

/// '-'
pub const K_MINUS: u32 = 45;

/// '.'
pub const K_PERIOD: u32 = 46;

/// '/'
pub const K_SLASH: u32 = 47;

/// '0'
pub const K_0: u32 = 48;

/// '1'
pub const K_1: u32 = 49;

/// '2'
pub const K_2: u32 = 50;

/// '3'
pub const K_3: u32 = 51;

/// '4'
pub const K_4: u32 = 52;

/// '5'
pub const K_5: u32 = 53;

/// '6'
pub const K_6: u32 = 54;

/// '7'
pub const K_7: u32 = 55;

/// '8'
pub const K_8: u32 = 56;

/// '9'
pub const K_9: u32 = 57;

/// ':'
pub const K_COLON: u32 = 58;

/// ';'
pub const K_SEMICOLON: u32 = 59;

/// '<'
pub const K_LESS: u32 = 60;

/// '='
pub const K_EQUALS: u32 = 61;

/// '>'
pub const K_GREATER: u32 = 62;

/// '?'
pub const K_QUESTION: u32 = 63;

/// '@'
pub const K_AT: u32 = 64;

/// '['
pub const K_LEFTBRACKET: u32 = 91;

/// '\\'
pub const K_BACKSLASH: u32 = 92;

/// ']'
pub const K_RIGHTBRACKET: u32 = 93;

/// '^'
pub const K_CARET: u32 = 94;

/// '_'
pub const K_UNDERSCORE: u32 = 95;

/// '`'
pub const K_GRAVE: u32 = 96;

/// 'a'
pub const K_A: u32 = 97;

/// 'b'
pub const K_B: u32 = 98;

/// 'c'
pub const K_C: u32 = 99;

/// 'd'
pub const K_D: u32 = 100;

/// 'e'
pub const K_E: u32 = 101;

/// 'f'
pub const K_F: u32 = 102;

/// 'g'
pub const K_G: u32 = 103;

/// 'h'
pub const K_H: u32 = 104;

/// 'i'
pub const K_I: u32 = 105;

/// 'j'
pub const K_J: u32 = 106;

/// 'k'
pub const K_K: u32 = 107;

/// 'l'
pub const K_L: u32 = 108;

/// 'm'
pub const K_M: u32 = 109;

/// 'n'
pub const K_N: u32 = 110;

/// 'o'
pub const K_O: u32 = 111;

/// 'p'
pub const K_P: u32 = 112;

/// 'q'
pub const K_Q: u32 = 113;

/// 'r'
pub const K_R: u32 = 114;

/// 's'
pub const K_S: u32 = 115;

/// 't'
pub const K_T: u32 = 116;

/// 'u'
pub const K_U: u32 = 117;

/// 'v'
pub const K_V: u32 = 118;

/// 'w'
pub const K_W: u32 = 119;

/// 'x'
pub const K_X: u32 = 120;

/// 'y'
pub const K_Y: u32 = 121;

/// 'z'
pub const K_Z: u32 = 122;

/// '{'
pub const K_LEFTBRACE: u32 = 123;

/// '|'
pub const K_PIPE: u32 = 124;

/// '}'
pub const K_RIGHTBRACE: u32 = 125;

/// '~'
pub const K_TILDE: u32 = 126;

/// '\x7F'
pub const K_DELETE: u32 = 127;

/// '\xB1'
pub const K_PLUSMINUS: u32 = 177;

/// SCANCODE_TO_KEYCODE(.CAPSLOCK)
pub const K_CAPSLOCK: u32 = 1073741881;

/// SCANCODE_TO_KEYCODE(.F1)
pub const K_F1: u32 = 1073741882;

/// SCANCODE_TO_KEYCODE(.F2)
pub const K_F2: u32 = 1073741883;

/// SCANCODE_TO_KEYCODE(.F3)
pub const K_F3: u32 = 1073741884;

/// SCANCODE_TO_KEYCODE(.F4)
pub const K_F4: u32 = 1073741885;

/// SCANCODE_TO_KEYCODE(.F5)
pub const K_F5: u32 = 1073741886;

/// SCANCODE_TO_KEYCODE(.F6)
pub const K_F6: u32 = 1073741887;

/// SCANCODE_TO_KEYCODE(.F7)
pub const K_F7: u32 = 1073741888;

/// SCANCODE_TO_KEYCODE(.F8)
pub const K_F8: u32 = 1073741889;

/// SCANCODE_TO_KEYCODE(.F9)
pub const K_F9: u32 = 1073741890;

/// SCANCODE_TO_KEYCODE(.F10)
pub const K_F10: u32 = 1073741891;

/// SCANCODE_TO_KEYCODE(.F11)
pub const K_F11: u32 = 1073741892;

/// SCANCODE_TO_KEYCODE(.F12)
pub const K_F12: u32 = 1073741893;

/// SCANCODE_TO_KEYCODE(.PRINTSCREEN)
pub const K_PRINTSCREEN: u32 = 1073741894;

/// SCANCODE_TO_KEYCODE(.SCROLLLOCK)
pub const K_SCROLLLOCK: u32 = 1073741895;

/// SCANCODE_TO_KEYCODE(.PAUSE)
pub const K_PAUSE: u32 = 1073741896;

/// SCANCODE_TO_KEYCODE(.INSERT)
pub const K_INSERT: u32 = 1073741897;

/// SCANCODE_TO_KEYCODE(.HOME)
pub const K_HOME: u32 = 1073741898;

/// SCANCODE_TO_KEYCODE(.PAGEUP)
pub const K_PAGEUP: u32 = 1073741899;

/// SCANCODE_TO_KEYCODE(.END)
pub const K_END: u32 = 1073741901;

/// SCANCODE_TO_KEYCODE(.PAGEDOWN)
pub const K_PAGEDOWN: u32 = 1073741902;

/// SCANCODE_TO_KEYCODE(.RIGHT)
pub const K_RIGHT: u32 = 1073741903;

/// SCANCODE_TO_KEYCODE(.LEFT)
pub const K_LEFT: u32 = 1073741904;

/// SCANCODE_TO_KEYCODE(.DOWN)
pub const K_DOWN: u32 = 1073741905;

/// SCANCODE_TO_KEYCODE(.UP)
pub const K_UP: u32 = 1073741906;

/// SCANCODE_TO_KEYCODE(.NUMLOCKCLEAR)
pub const K_NUMLOCKCLEAR: u32 = 1073741907;

/// SCANCODE_TO_KEYCODE(.KP_DIVIDE)
pub const K_KP_DIVIDE: u32 = 1073741908;

/// SCANCODE_TO_KEYCODE(.KP_MULTIPLY)
pub const K_KP_MULTIPLY: u32 = 1073741909;

/// SCANCODE_TO_KEYCODE(.KP_MINUS)
pub const K_KP_MINUS: u32 = 1073741910;

/// SCANCODE_TO_KEYCODE(.KP_PLUS)
pub const K_KP_PLUS: u32 = 1073741911;

/// SCANCODE_TO_KEYCODE(.KP_ENTER)
pub const K_KP_ENTER: u32 = 1073741912;

/// SCANCODE_TO_KEYCODE(.KP_1)
pub const K_KP_1: u32 = 1073741913;

/// SCANCODE_TO_KEYCODE(.KP_2)
pub const K_KP_2: u32 = 1073741914;

/// SCANCODE_TO_KEYCODE(.KP_3)
pub const K_KP_3: u32 = 1073741915;

/// SCANCODE_TO_KEYCODE(.KP_4)
pub const K_KP_4: u32 = 1073741916;

/// SCANCODE_TO_KEYCODE(.KP_5)
pub const K_KP_5: u32 = 1073741917;

/// SCANCODE_TO_KEYCODE(.KP_6)
pub const K_KP_6: u32 = 1073741918;

/// SCANCODE_TO_KEYCODE(.KP_7)
pub const K_KP_7: u32 = 1073741919;

/// SCANCODE_TO_KEYCODE(.KP_8)
pub const K_KP_8: u32 = 1073741920;

/// SCANCODE_TO_KEYCODE(.KP_9)
pub const K_KP_9: u32 = 1073741921;

/// SCANCODE_TO_KEYCODE(.KP_0)
pub const K_KP_0: u32 = 1073741922;

/// SCANCODE_TO_KEYCODE(.KP_PERIOD)
pub const K_KP_PERIOD: u32 = 1073741923;

/// SCANCODE_TO_KEYCODE(.APPLICATION)
pub const K_APPLICATION: u32 = 1073741925;

/// SCANCODE_TO_KEYCODE(.POWER)
pub const K_POWER: u32 = 1073741926;

/// SCANCODE_TO_KEYCODE(.KP_EQUALS)
pub const K_KP_EQUALS: u32 = 1073741927;

/// SCANCODE_TO_KEYCODE(.F13)
pub const K_F13: u32 = 1073741928;

/// SCANCODE_TO_KEYCODE(.F14)
pub const K_F14: u32 = 1073741929;

/// SCANCODE_TO_KEYCODE(.F15)
pub const K_F15: u32 = 1073741930;

/// SCANCODE_TO_KEYCODE(.F16)
pub const K_F16: u32 = 1073741931;

/// SCANCODE_TO_KEYCODE(.F17)
pub const K_F17: u32 = 1073741932;

/// SCANCODE_TO_KEYCODE(.F18)
pub const K_F18: u32 = 1073741933;

/// SCANCODE_TO_KEYCODE(.F19)
pub const K_F19: u32 = 1073741934;

/// SCANCODE_TO_KEYCODE(.F20)
pub const K_F20: u32 = 1073741935;

/// SCANCODE_TO_KEYCODE(.F21)
pub const K_F21: u32 = 1073741936;

/// SCANCODE_TO_KEYCODE(.F22)
pub const K_F22: u32 = 1073741937;

/// SCANCODE_TO_KEYCODE(.F23)
pub const K_F23: u32 = 1073741938;

/// SCANCODE_TO_KEYCODE(.F24)
pub const K_F24: u32 = 1073741939;

/// SCANCODE_TO_KEYCODE(.EXECUTE)
pub const K_EXECUTE: u32 = 1073741940;

/// SCANCODE_TO_KEYCODE(.HELP)
pub const K_HELP: u32 = 1073741941;

/// SCANCODE_TO_KEYCODE(.MENU)
pub const K_MENU: u32 = 1073741942;

/// SCANCODE_TO_KEYCODE(.SELECT)
pub const K_SELECT: u32 = 1073741943;

/// SCANCODE_TO_KEYCODE(.STOP)
pub const K_STOP: u32 = 1073741944;

/// SCANCODE_TO_KEYCODE(.AGAIN)
pub const K_AGAIN: u32 = 1073741945;

/// SCANCODE_TO_KEYCODE(.UNDO)
pub const K_UNDO: u32 = 1073741946;

/// SCANCODE_TO_KEYCODE(.CUT)
pub const K_CUT: u32 = 1073741947;

/// SCANCODE_TO_KEYCODE(.COPY)
pub const K_COPY: u32 = 1073741948;

/// SCANCODE_TO_KEYCODE(.PASTE)
pub const K_PASTE: u32 = 1073741949;

/// SCANCODE_TO_KEYCODE(.FIND)
pub const K_FIND: u32 = 1073741950;

/// SCANCODE_TO_KEYCODE(.MUTE)
pub const K_MUTE: u32 = 1073741951;

/// SCANCODE_TO_KEYCODE(.VOLUMEUP)
pub const K_VOLUMEUP: u32 = 1073741952;

/// SCANCODE_TO_KEYCODE(.VOLUMEDOWN)
pub const K_VOLUMEDOWN: u32 = 1073741953;

/// SCANCODE_TO_KEYCODE(.KP_COMMA)
pub const K_KP_COMMA: u32 = 1073741957;

/// SCANCODE_TO_KEYCODE(.KP_EQUALSAS400)
pub const K_KP_EQUALSAS400: u32 = 1073741958;

/// SCANCODE_TO_KEYCODE(.ALTERASE)
pub const K_ALTERASE: u32 = 1073741977;

/// SCANCODE_TO_KEYCODE(.SYSREQ)
pub const K_SYSREQ: u32 = 1073741978;

/// SCANCODE_TO_KEYCODE(.CANCEL)
pub const K_CANCEL: u32 = 1073741979;

/// SCANCODE_TO_KEYCODE(.CLEAR)
pub const K_CLEAR: u32 = 1073741980;

/// SCANCODE_TO_KEYCODE(.PRIOR)
pub const K_PRIOR: u32 = 1073741981;

/// SCANCODE_TO_KEYCODE(.RETURN2)
pub const K_RETURN2: u32 = 1073741982;

/// SCANCODE_TO_KEYCODE(.SEPARATOR)
pub const K_SEPARATOR: u32 = 1073741983;

/// SCANCODE_TO_KEYCODE(.OUT)
pub const K_OUT: u32 = 1073741984;

/// SCANCODE_TO_KEYCODE(.OPER)
pub const K_OPER: u32 = 1073741985;

/// SCANCODE_TO_KEYCODE(.CLEARAGAIN)
pub const K_CLEARAGAIN: u32 = 1073741986;

/// SCANCODE_TO_KEYCODE(.CRSEL)
pub const K_CRSEL: u32 = 1073741987;

/// SCANCODE_TO_KEYCODE(.EXSEL)
pub const K_EXSEL: u32 = 1073741988;

/// SCANCODE_TO_KEYCODE(.FRONT)
pub const K_FRONT: u32 = 1073741989;

/// SCANCODE_TO_KEYCODE(.KP_00)
pub const K_KP_00: u32 = 1073742000;

/// SCANCODE_TO_KEYCODE(.KP_000)
pub const K_KP_000: u32 = 1073742001;

/// SCANCODE_TO_KEYCODE(.THOUSANDSSEPARATOR)
pub const K_THOUSANDSSEPARATOR: u32 = 1073742002;

/// SCANCODE_TO_KEYCODE(.DECIMALSEPARATOR)
pub const K_DECIMALSEPARATOR: u32 = 1073742003;

/// SCANCODE_TO_KEYCODE(.CURRENCYUNIT)
pub const K_CURRENCYUNIT: u32 = 1073742004;

/// SCANCODE_TO_KEYCODE(.CURRENCYSUBUNIT)
pub const K_CURRENCYSUBUNIT: u32 = 1073742005;

/// SCANCODE_TO_KEYCODE(.KP_LEFTPAREN)
pub const K_KP_LEFTPAREN: u32 = 1073742006;

/// SCANCODE_TO_KEYCODE(.KP_RIGHTPAREN)
pub const K_KP_RIGHTPAREN: u32 = 1073742007;

/// SCANCODE_TO_KEYCODE(.KP_LEFTBRACE)
pub const K_KP_LEFTBRACE: u32 = 1073742008;

/// SCANCODE_TO_KEYCODE(.KP_RIGHTBRACE)
pub const K_KP_RIGHTBRACE: u32 = 1073742009;

/// SCANCODE_TO_KEYCODE(.KP_TAB)
pub const K_KP_TAB: u32 = 1073742010;

/// SCANCODE_TO_KEYCODE(.KP_BACKSPACE)
pub const K_KP_BACKSPACE: u32 = 1073742011;

/// SCANCODE_TO_KEYCODE(.KP_A)
pub const K_KP_A: u32 = 1073742012;

/// SCANCODE_TO_KEYCODE(.KP_B)
pub const K_KP_B: u32 = 1073742013;

/// SCANCODE_TO_KEYCODE(.KP_C)
pub const K_KP_C: u32 = 1073742014;

/// SCANCODE_TO_KEYCODE(.KP_D)
pub const K_KP_D: u32 = 1073742015;

/// SCANCODE_TO_KEYCODE(.KP_E)
pub const K_KP_E: u32 = 1073742016;

/// SCANCODE_TO_KEYCODE(.KP_F)
pub const K_KP_F: u32 = 1073742017;

/// SCANCODE_TO_KEYCODE(.KP_XOR)
pub const K_KP_XOR: u32 = 1073742018;

/// SCANCODE_TO_KEYCODE(.KP_POWER)
pub const K_KP_POWER: u32 = 1073742019;

/// SCANCODE_TO_KEYCODE(.KP_PERCENT)
pub const K_KP_PERCENT: u32 = 1073742020;

/// SCANCODE_TO_KEYCODE(.KP_LESS)
pub const K_KP_LESS: u32 = 1073742021;

/// SCANCODE_TO_KEYCODE(.KP_GREATER)
pub const K_KP_GREATER: u32 = 1073742022;

/// SCANCODE_TO_KEYCODE(.KP_AMPERSAND)
pub const K_KP_AMPERSAND: u32 = 1073742023;

/// SCANCODE_TO_KEYCODE(.KP_DBLAMPERSAND)
pub const K_KP_DBLAMPERSAND: u32 = 1073742024;

/// SCANCODE_TO_KEYCODE(.KP_VERTICALBAR)
pub const K_KP_VERTICALBAR: u32 = 1073742025;

/// SCANCODE_TO_KEYCODE(.KP_DBLVERTICALBAR)
pub const K_KP_DBLVERTICALBAR: u32 = 1073742026;

/// SCANCODE_TO_KEYCODE(.KP_COLON)
pub const K_KP_COLON: u32 = 1073742027;

/// SCANCODE_TO_KEYCODE(.KP_HASH)
pub const K_KP_HASH: u32 = 1073742028;

/// SCANCODE_TO_KEYCODE(.KP_SPACE)
pub const K_KP_SPACE: u32 = 1073742029;

/// SCANCODE_TO_KEYCODE(.KP_AT)
pub const K_KP_AT: u32 = 1073742030;

/// SCANCODE_TO_KEYCODE(.KP_EXCLAM)
pub const K_KP_EXCLAM: u32 = 1073742031;

/// SCANCODE_TO_KEYCODE(.KP_MEMSTORE)
pub const K_KP_MEMSTORE: u32 = 1073742032;

/// SCANCODE_TO_KEYCODE(.KP_MEMRECALL)
pub const K_KP_MEMRECALL: u32 = 1073742033;

/// SCANCODE_TO_KEYCODE(.KP_MEMCLEAR)
pub const K_KP_MEMCLEAR: u32 = 1073742034;

/// SCANCODE_TO_KEYCODE(.KP_MEMADD)
pub const K_KP_MEMADD: u32 = 1073742035;

/// SCANCODE_TO_KEYCODE(.KP_MEMSUBTRACT)
pub const K_KP_MEMSUBTRACT: u32 = 1073742036;

/// SCANCODE_TO_KEYCODE(.KP_MEMMULTIPLY)
pub const K_KP_MEMMULTIPLY: u32 = 1073742037;

/// SCANCODE_TO_KEYCODE(.KP_MEMDIVIDE)
pub const K_KP_MEMDIVIDE: u32 = 1073742038;

/// SCANCODE_TO_KEYCODE(.KP_PLUSMINUS)
pub const K_KP_PLUSMINUS: u32 = 1073742039;

/// SCANCODE_TO_KEYCODE(.KP_CLEAR)
pub const K_KP_CLEAR: u32 = 1073742040;

/// SCANCODE_TO_KEYCODE(.KP_CLEARENTRY)
pub const K_KP_CLEARENTRY: u32 = 1073742041;

/// SCANCODE_TO_KEYCODE(.KP_BINARY)
pub const K_KP_BINARY: u32 = 1073742042;

/// SCANCODE_TO_KEYCODE(.KP_OCTAL)
pub const K_KP_OCTAL: u32 = 1073742043;

/// SCANCODE_TO_KEYCODE(.KP_DECIMAL)
pub const K_KP_DECIMAL: u32 = 1073742044;

/// SCANCODE_TO_KEYCODE(.KP_HEXADECIMAL)
pub const K_KP_HEXADECIMAL: u32 = 1073742045;

/// SCANCODE_TO_KEYCODE(.LCTRL)
pub const K_LCTRL: u32 = 1073742048;

/// SCANCODE_TO_KEYCODE(.LSHIFT)
pub const K_LSHIFT: u32 = 1073742049;

/// SCANCODE_TO_KEYCODE(.LALT)
pub const K_LALT: u32 = 1073742050;

/// SCANCODE_TO_KEYCODE(.LGUI)
pub const K_LGUI: u32 = 1073742051;

/// SCANCODE_TO_KEYCODE(.RCTRL)
pub const K_RCTRL: u32 = 1073742052;

/// SCANCODE_TO_KEYCODE(.RSHIFT)
pub const K_RSHIFT: u32 = 1073742053;

/// SCANCODE_TO_KEYCODE(.RALT)
pub const K_RALT: u32 = 1073742054;

/// SCANCODE_TO_KEYCODE(.RGUI)
pub const K_RGUI: u32 = 1073742055;

/// SCANCODE_TO_KEYCODE(.MODE)
pub const K_MODE: u32 = 1073742081;

/// SCANCODE_TO_KEYCODE(.SLEEP)
pub const K_SLEEP: u32 = 1073742082;

/// SCANCODE_TO_KEYCODE(.WAKE)
pub const K_WAKE: u32 = 1073742083;

/// SCANCODE_TO_KEYCODE(.CHANNEL_INCREMENT)
pub const K_CHANNEL_INCREMENT: u32 = 1073742084;

/// SCANCODE_TO_KEYCODE(.CHANNEL_DECREMENT)
pub const K_CHANNEL_DECREMENT: u32 = 1073742085;

/// SCANCODE_TO_KEYCODE(.MEDIA_PLAY)
pub const K_MEDIA_PLAY: u32 = 1073742086;

/// SCANCODE_TO_KEYCODE(.MEDIA_PAUSE)
pub const K_MEDIA_PAUSE: u32 = 1073742087;

/// SCANCODE_TO_KEYCODE(.MEDIA_RECORD)
pub const K_MEDIA_RECORD: u32 = 1073742088;

/// SCANCODE_TO_KEYCODE(.MEDIA_FAST_FORWARD)
pub const K_MEDIA_FAST_FORWARD: u32 = 1073742089;

/// SCANCODE_TO_KEYCODE(.MEDIA_REWIND)
pub const K_MEDIA_REWIND: u32 = 1073742090;

/// SCANCODE_TO_KEYCODE(.MEDIA_NEXT_TRACK)
pub const K_MEDIA_NEXT_TRACK: u32 = 1073742091;

/// SCANCODE_TO_KEYCODE(.MEDIA_PREVIOUS_TRACK)
pub const K_MEDIA_PREVIOUS_TRACK: u32 = 1073742092;

/// SCANCODE_TO_KEYCODE(.MEDIA_STOP)
pub const K_MEDIA_STOP: u32 = 1073742093;

/// SCANCODE_TO_KEYCODE(.MEDIA_EJECT)
pub const K_MEDIA_EJECT: u32 = 1073742094;

/// SCANCODE_TO_KEYCODE(.MEDIA_PLAY_PAUSE)
pub const K_MEDIA_PLAY_PAUSE: u32 = 1073742095;

/// SCANCODE_TO_KEYCODE(.MEDIA_SELECT)
pub const K_MEDIA_SELECT: u32 = 1073742096;

/// SCANCODE_TO_KEYCODE(.AC_NEW)
pub const K_AC_NEW: u32 = 1073742097;

/// SCANCODE_TO_KEYCODE(.AC_OPEN)
pub const K_AC_OPEN: u32 = 1073742098;

/// SCANCODE_TO_KEYCODE(.AC_CLOSE)
pub const K_AC_CLOSE: u32 = 1073742099;

/// SCANCODE_TO_KEYCODE(.AC_EXIT)
pub const K_AC_EXIT: u32 = 1073742100;

/// SCANCODE_TO_KEYCODE(.AC_SAVE)
pub const K_AC_SAVE: u32 = 1073742101;

/// SCANCODE_TO_KEYCODE(.AC_PRINT)
pub const K_AC_PRINT: u32 = 1073742102;

/// SCANCODE_TO_KEYCODE(.AC_PROPERTIES)
pub const K_AC_PROPERTIES: u32 = 1073742103;

/// SCANCODE_TO_KEYCODE(.AC_SEARCH)
pub const K_AC_SEARCH: u32 = 1073742104;

/// SCANCODE_TO_KEYCODE(.AC_HOME)
pub const K_AC_HOME: u32 = 1073742105;

/// SCANCODE_TO_KEYCODE(.AC_BACK)
pub const K_AC_BACK: u32 = 1073742106;

/// SCANCODE_TO_KEYCODE(.AC_FORWARD)
pub const K_AC_FORWARD: u32 = 1073742107;

/// SCANCODE_TO_KEYCODE(.AC_STOP)
pub const K_AC_STOP: u32 = 1073742108;

/// SCANCODE_TO_KEYCODE(.AC_REFRESH)
pub const K_AC_REFRESH: u32 = 1073742109;

/// SCANCODE_TO_KEYCODE(.AC_BOOKMARKS)
pub const K_AC_BOOKMARKS: u32 = 1073742110;

/// SCANCODE_TO_KEYCODE(.SOFTLEFT)
pub const K_SOFTLEFT: u32 = 1073742111;

/// SCANCODE_TO_KEYCODE(.SOFTRIGHT)
pub const K_SOFTRIGHT: u32 = 1073742112;

/// SCANCODE_TO_KEYCODE(.CALL)
pub const K_CALL: u32 = 1073742113;

/// SCANCODE_TO_KEYCODE(.ENDCALL)
pub const K_ENDCALL: u32 = 1073742114;

/// Extended key Left Tab
pub const K_LEFT_TAB: u32 = 536870913;

/// Extended key Level 5 Shift
pub const K_LEVEL5_SHIFT: u32 = 536870914;

/// Extended key Multi-key Compose
pub const K_MULTI_KEY_COMPOSE: u32 = 536870915;

/// Extended key Left Meta
pub const K_LMETA: u32 = 536870916;

/// Extended key Right Meta
pub const K_RMETA: u32 = 536870917;

/// Extended key Left Hyper
pub const K_LHYPER: u32 = 536870918;

/// Extended key Right Hyper
pub const K_RHYPER: u32 = 536870919;

///
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Keymod(pub u16);
impl Keymod {
    /// Returns the raw bit mask.
    pub const fn bits(self) -> u16 {
        return self.0;
    }
    /// Builds a flag set from a raw bit mask.
    pub const fn from_bits(bits: u16) -> Self {
        return Self(bits);
    }
}
impl core::ops::BitOr for Keymod {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        return Self(self.0 | rhs.0);
    }
}
impl core::ops::BitAnd for Keymod {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        return Self(self.0 & rhs.0);
    }
}
impl core::ops::BitXor for Keymod {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self {
        return Self(self.0 ^ rhs.0);
    }
}
impl core::ops::BitOrAssign for Keymod {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
        return;
    }
}
impl core::ops::BitAndAssign for Keymod {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
        return;
    }
}
impl core::ops::BitXorAssign for Keymod {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
        return;
    }
}
impl core::ops::Not for Keymod {
    type Output = Self;
    fn not(self) -> Self {
        return Self(!self.0);
    }
}

/// SDL enum `KeymodFlag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum KeymodFlag {
    /// the left Shift key is down.
    LSHIFT = 0,
    /// the right Shift key is down.
    RSHIFT = 1,
    /// the Level 5 Shift key is down.
    LEVEL5 = 2,
    /// the left Ctrl (Control) key is down.
    LCTRL = 6,
    /// the right Ctrl (Control) key is down.
    RCTRL = 7,
    /// the left Alt key is down.
    LALT = 8,
    /// the right Alt key is down.
    RALT = 9,
    /// the left GUI key (often the Windows key) is down.
    LGUI = 10,
    /// the right GUI key (often the Windows key) is down.
    RGUI = 11,
    /// the Num Lock key (may be located on an extended keypad) is down.
    NUM = 12,
    /// the Caps Lock key is down.
    CAPS = 13,
    /// the !AltGr key is down.
    MODE = 14,
    /// the Scroll Lock key is down.
    SCROLL = 15,
}

/// no modifier is applicable.
pub const KMOD_NONE: Keymod = Keymod(0);

/// the left Shift key is down.
pub const KMOD_LSHIFT: Keymod = Keymod(1);

/// the right Shift key is down.
pub const KMOD_RSHIFT: Keymod = Keymod(2);

/// the Level 5 Shift key is down.
pub const KMOD_LEVEL5: Keymod = Keymod(4);

/// the left Ctrl (Control) key is down.
pub const KMOD_LCTRL: Keymod = Keymod(64);

/// the right Ctrl (Control) key is down.
pub const KMOD_RCTRL: Keymod = Keymod(128);

/// the left Alt key is down.
pub const KMOD_LALT: Keymod = Keymod(256);

/// the right Alt key is down.
pub const KMOD_RALT: Keymod = Keymod(512);

/// the left GUI key (often the Windows key) is down.
pub const KMOD_LGUI: Keymod = Keymod(1024);

/// the right GUI key (often the Windows key) is down.
pub const KMOD_RGUI: Keymod = Keymod(2048);

/// the Num Lock key (may be located on an extended keypad) is down.
pub const KMOD_NUM: Keymod = Keymod(4096);

/// the Caps Lock key is down.
pub const KMOD_CAPS: Keymod = Keymod(8192);

/// the !AltGr key is down.
pub const KMOD_MODE: Keymod = Keymod(16384);

/// the Scroll Lock key is down.
pub const KMOD_SCROLL: Keymod = Keymod(32768);

/// Any Ctrl key is down.
pub const KMOD_CTRL: Keymod = Keymod(192);

/// Any Shift key is down.
pub const KMOD_SHIFT: Keymod = Keymod(3);

/// Any Alt key is down.
pub const KMOD_ALT: Keymod = Keymod(768);

/// Any GUI key is down.
pub const KMOD_GUI: Keymod = Keymod(3072);

/// Converts a physical scancode into the matching keycode.
pub fn SCANCODE_TO_KEYCODE(scancode: Scancode) -> Keycode {
    return Keycode((scancode as u32) | K_SCANCODE_MASK);
}
