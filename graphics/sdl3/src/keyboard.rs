#![allow(missing_docs)]
//! Safe keyboard types: scancodes, keycodes and modifier flags.

use crate::error::get_error;
use crate::event::Event;
use std::fmt;

/// A physical keyboard scancode.
#[repr(i32)]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum Scancode {
    Unknown = 0,
    A = 4,
    B = 5,
    C = 6,
    D = 7,
    E = 8,
    F = 9,
    G = 10,
    H = 11,
    I = 12,
    J = 13,
    K = 14,
    L = 15,
    M = 16,
    N = 17,
    O = 18,
    P = 19,
    Q = 20,
    R = 21,
    S = 22,
    T = 23,
    U = 24,
    V = 25,
    W = 26,
    X = 27,
    Y = 28,
    Z = 29,
    _1 = 30,
    _2 = 31,
    _3 = 32,
    _4 = 33,
    _5 = 34,
    _6 = 35,
    _7 = 36,
    _8 = 37,
    _9 = 38,
    _0 = 39,
    Return = 40,
    Escape = 41,
    Backspace = 42,
    Tab = 43,
    Space = 44,
    Minus = 45,
    Equals = 46,
    LeftBracket = 47,
    RightBracket = 48,
    Backslash = 49,
    NonUsHash = 50,
    Semicolon = 51,
    Apostrophe = 52,
    Grave = 53,
    Comma = 54,
    Period = 55,
    Slash = 56,
    CapsLock = 57,
    F1 = 58,
    F2 = 59,
    F3 = 60,
    F4 = 61,
    F5 = 62,
    F6 = 63,
    F7 = 64,
    F8 = 65,
    F9 = 66,
    F10 = 67,
    F11 = 68,
    F12 = 69,
    PrintScreen = 70,
    ScrollLock = 71,
    Pause = 72,
    Insert = 73,
    Home = 74,
    PageUp = 75,
    Delete = 76,
    End = 77,
    PageDown = 78,
    Right = 79,
    Left = 80,
    Down = 81,
    Up = 82,
    NumLockClear = 83,
    KpDivide = 84,
    KpMultiply = 85,
    KpMinus = 86,
    KpPlus = 87,
    KpEnter = 88,
    Kp1 = 89,
    Kp2 = 90,
    Kp3 = 91,
    Kp4 = 92,
    Kp5 = 93,
    Kp6 = 94,
    Kp7 = 95,
    Kp8 = 96,
    Kp9 = 97,
    Kp0 = 98,
    KpPeriod = 99,
    NonUsBackslash = 100,
    Application = 101,
    Power = 102,
    KpEquals = 103,
    F13 = 104,
    F14 = 105,
    F15 = 106,
    F16 = 107,
    F17 = 108,
    F18 = 109,
    F19 = 110,
    F20 = 111,
    F21 = 112,
    F22 = 113,
    F23 = 114,
    F24 = 115,
    Execute = 116,
    Help = 117,
    Menu = 118,
    Select = 119,
    Stop = 120,
    Again = 121,
    Undo = 122,
    Cut = 123,
    Copy = 124,
    Paste = 125,
    Find = 126,
    Mute = 127,
    VolumeUp = 128,
    VolumeDown = 129,
    KpComma = 133,
    KpEqualsAs400 = 134,
    International1 = 135,
    International2 = 136,
    International3 = 137,
    International4 = 138,
    International5 = 139,
    International6 = 140,
    International7 = 141,
    International8 = 142,
    International9 = 143,
    Lang1 = 144,
    Lang2 = 145,
    Lang3 = 146,
    Lang4 = 147,
    Lang5 = 148,
    Lang6 = 149,
    Lang7 = 150,
    Lang8 = 151,
    Lang9 = 152,
    AltErase = 153,
    SysReq = 154,
    Cancel = 155,
    Clear = 156,
    Prior = 157,
    Return2 = 158,
    Separator = 159,
    Out = 160,
    Oper = 161,
    ClearAgain = 162,
    CrSel = 163,
    ExSel = 164,
    Kp00 = 176,
    Kp000 = 177,
    ThousandsSeparator = 178,
    DecimalSeparator = 179,
    CurrencyUnit = 180,
    CurrencySubunit = 181,
    KpLeftParen = 182,
    KpRightParen = 183,
    KpLeftBrace = 184,
    KpRightBrace = 185,
    KpTab = 186,
    KpBackspace = 187,
    KpA = 188,
    KpB = 189,
    KpC = 190,
    KpD = 191,
    KpE = 192,
    KpF = 193,
    KpXor = 194,
    KpPower = 195,
    KpPercent = 196,
    KpLess = 197,
    KpGreater = 198,
    KpAmpersand = 199,
    KpDblAmpersand = 200,
    KpVerticalBar = 201,
    KpDblVerticalBar = 202,
    KpColon = 203,
    KpHash = 204,
    KpSpace = 205,
    KpAt = 206,
    KpExclam = 207,
    KpMemStore = 208,
    KpMemRecall = 209,
    KpMemClear = 210,
    KpMemAdd = 211,
    KpMemSubtract = 212,
    KpMemMultiply = 213,
    KpMemDivide = 214,
    KpPlusMinus = 215,
    KpClear = 216,
    KpClearEntry = 217,
    KpBinary = 218,
    KpOctal = 219,
    KpDecimal = 220,
    KpHexadecimal = 221,
    LCtrl = 224,
    LShift = 225,
    LAlt = 226,
    LGui = 227,
    RCtrl = 228,
    RShift = 229,
    RAlt = 230,
    RGui = 231,
    Mode = 257,
    Sleep = 258,
    Wake = 259,
    ChannelIncrement = 260,
    ChannelDecrement = 261,
    MediaPlay = 262,
    MediaPause = 263,
    MediaRecord = 264,
    MediaFastForward = 265,
    MediaRewind = 266,
    MediaNextTrack = 267,
    MediaPreviousTrack = 268,
    MediaStop = 269,
    MediaEject = 270,
    MediaPlayPause = 271,
    MediaSelect = 272,
    AcNew = 273,
    AcOpen = 274,
    AcClose = 275,
    AcExit = 276,
    AcSave = 277,
    AcPrint = 278,
    AcProperties = 279,
    AcSearch = 280,
    AcHome = 281,
    AcBack = 282,
    AcForward = 283,
    AcStop = 284,
    AcRefresh = 285,
    AcBookmarks = 286,
    SoftLeft = 287,
    SoftRight = 288,
    Call = 289,
    EndCall = 290,
    Reserved = 400,
    Count = 512,
}

impl Scancode {
    /// Converts a raw integer scancode into a typed scancode.
    pub const fn from_i32(n: i32) -> Option<Scancode> {
        return match n {
            0 => Some(Scancode::Unknown),
            4 => Some(Scancode::A),
            5 => Some(Scancode::B),
            6 => Some(Scancode::C),
            7 => Some(Scancode::D),
            8 => Some(Scancode::E),
            9 => Some(Scancode::F),
            10 => Some(Scancode::G),
            11 => Some(Scancode::H),
            12 => Some(Scancode::I),
            13 => Some(Scancode::J),
            14 => Some(Scancode::K),
            15 => Some(Scancode::L),
            16 => Some(Scancode::M),
            17 => Some(Scancode::N),
            18 => Some(Scancode::O),
            19 => Some(Scancode::P),
            20 => Some(Scancode::Q),
            21 => Some(Scancode::R),
            22 => Some(Scancode::S),
            23 => Some(Scancode::T),
            24 => Some(Scancode::U),
            25 => Some(Scancode::V),
            26 => Some(Scancode::W),
            27 => Some(Scancode::X),
            28 => Some(Scancode::Y),
            29 => Some(Scancode::Z),
            30 => Some(Scancode::_1),
            31 => Some(Scancode::_2),
            32 => Some(Scancode::_3),
            33 => Some(Scancode::_4),
            34 => Some(Scancode::_5),
            35 => Some(Scancode::_6),
            36 => Some(Scancode::_7),
            37 => Some(Scancode::_8),
            38 => Some(Scancode::_9),
            39 => Some(Scancode::_0),
            40 => Some(Scancode::Return),
            41 => Some(Scancode::Escape),
            42 => Some(Scancode::Backspace),
            43 => Some(Scancode::Tab),
            44 => Some(Scancode::Space),
            45 => Some(Scancode::Minus),
            46 => Some(Scancode::Equals),
            47 => Some(Scancode::LeftBracket),
            48 => Some(Scancode::RightBracket),
            49 => Some(Scancode::Backslash),
            50 => Some(Scancode::NonUsHash),
            51 => Some(Scancode::Semicolon),
            52 => Some(Scancode::Apostrophe),
            53 => Some(Scancode::Grave),
            54 => Some(Scancode::Comma),
            55 => Some(Scancode::Period),
            56 => Some(Scancode::Slash),
            57 => Some(Scancode::CapsLock),
            58 => Some(Scancode::F1),
            59 => Some(Scancode::F2),
            60 => Some(Scancode::F3),
            61 => Some(Scancode::F4),
            62 => Some(Scancode::F5),
            63 => Some(Scancode::F6),
            64 => Some(Scancode::F7),
            65 => Some(Scancode::F8),
            66 => Some(Scancode::F9),
            67 => Some(Scancode::F10),
            68 => Some(Scancode::F11),
            69 => Some(Scancode::F12),
            70 => Some(Scancode::PrintScreen),
            71 => Some(Scancode::ScrollLock),
            72 => Some(Scancode::Pause),
            73 => Some(Scancode::Insert),
            74 => Some(Scancode::Home),
            75 => Some(Scancode::PageUp),
            76 => Some(Scancode::Delete),
            77 => Some(Scancode::End),
            78 => Some(Scancode::PageDown),
            79 => Some(Scancode::Right),
            80 => Some(Scancode::Left),
            81 => Some(Scancode::Down),
            82 => Some(Scancode::Up),
            83 => Some(Scancode::NumLockClear),
            84 => Some(Scancode::KpDivide),
            85 => Some(Scancode::KpMultiply),
            86 => Some(Scancode::KpMinus),
            87 => Some(Scancode::KpPlus),
            88 => Some(Scancode::KpEnter),
            89 => Some(Scancode::Kp1),
            90 => Some(Scancode::Kp2),
            91 => Some(Scancode::Kp3),
            92 => Some(Scancode::Kp4),
            93 => Some(Scancode::Kp5),
            94 => Some(Scancode::Kp6),
            95 => Some(Scancode::Kp7),
            96 => Some(Scancode::Kp8),
            97 => Some(Scancode::Kp9),
            98 => Some(Scancode::Kp0),
            99 => Some(Scancode::KpPeriod),
            100 => Some(Scancode::NonUsBackslash),
            101 => Some(Scancode::Application),
            102 => Some(Scancode::Power),
            103 => Some(Scancode::KpEquals),
            104 => Some(Scancode::F13),
            105 => Some(Scancode::F14),
            106 => Some(Scancode::F15),
            107 => Some(Scancode::F16),
            108 => Some(Scancode::F17),
            109 => Some(Scancode::F18),
            110 => Some(Scancode::F19),
            111 => Some(Scancode::F20),
            112 => Some(Scancode::F21),
            113 => Some(Scancode::F22),
            114 => Some(Scancode::F23),
            115 => Some(Scancode::F24),
            116 => Some(Scancode::Execute),
            117 => Some(Scancode::Help),
            118 => Some(Scancode::Menu),
            119 => Some(Scancode::Select),
            120 => Some(Scancode::Stop),
            121 => Some(Scancode::Again),
            122 => Some(Scancode::Undo),
            123 => Some(Scancode::Cut),
            124 => Some(Scancode::Copy),
            125 => Some(Scancode::Paste),
            126 => Some(Scancode::Find),
            127 => Some(Scancode::Mute),
            128 => Some(Scancode::VolumeUp),
            129 => Some(Scancode::VolumeDown),
            133 => Some(Scancode::KpComma),
            134 => Some(Scancode::KpEqualsAs400),
            135 => Some(Scancode::International1),
            136 => Some(Scancode::International2),
            137 => Some(Scancode::International3),
            138 => Some(Scancode::International4),
            139 => Some(Scancode::International5),
            140 => Some(Scancode::International6),
            141 => Some(Scancode::International7),
            142 => Some(Scancode::International8),
            143 => Some(Scancode::International9),
            144 => Some(Scancode::Lang1),
            145 => Some(Scancode::Lang2),
            146 => Some(Scancode::Lang3),
            147 => Some(Scancode::Lang4),
            148 => Some(Scancode::Lang5),
            149 => Some(Scancode::Lang6),
            150 => Some(Scancode::Lang7),
            151 => Some(Scancode::Lang8),
            152 => Some(Scancode::Lang9),
            153 => Some(Scancode::AltErase),
            154 => Some(Scancode::SysReq),
            155 => Some(Scancode::Cancel),
            156 => Some(Scancode::Clear),
            157 => Some(Scancode::Prior),
            158 => Some(Scancode::Return2),
            159 => Some(Scancode::Separator),
            160 => Some(Scancode::Out),
            161 => Some(Scancode::Oper),
            162 => Some(Scancode::ClearAgain),
            163 => Some(Scancode::CrSel),
            164 => Some(Scancode::ExSel),
            176 => Some(Scancode::Kp00),
            177 => Some(Scancode::Kp000),
            178 => Some(Scancode::ThousandsSeparator),
            179 => Some(Scancode::DecimalSeparator),
            180 => Some(Scancode::CurrencyUnit),
            181 => Some(Scancode::CurrencySubunit),
            182 => Some(Scancode::KpLeftParen),
            183 => Some(Scancode::KpRightParen),
            184 => Some(Scancode::KpLeftBrace),
            185 => Some(Scancode::KpRightBrace),
            186 => Some(Scancode::KpTab),
            187 => Some(Scancode::KpBackspace),
            188 => Some(Scancode::KpA),
            189 => Some(Scancode::KpB),
            190 => Some(Scancode::KpC),
            191 => Some(Scancode::KpD),
            192 => Some(Scancode::KpE),
            193 => Some(Scancode::KpF),
            194 => Some(Scancode::KpXor),
            195 => Some(Scancode::KpPower),
            196 => Some(Scancode::KpPercent),
            197 => Some(Scancode::KpLess),
            198 => Some(Scancode::KpGreater),
            199 => Some(Scancode::KpAmpersand),
            200 => Some(Scancode::KpDblAmpersand),
            201 => Some(Scancode::KpVerticalBar),
            202 => Some(Scancode::KpDblVerticalBar),
            203 => Some(Scancode::KpColon),
            204 => Some(Scancode::KpHash),
            205 => Some(Scancode::KpSpace),
            206 => Some(Scancode::KpAt),
            207 => Some(Scancode::KpExclam),
            208 => Some(Scancode::KpMemStore),
            209 => Some(Scancode::KpMemRecall),
            210 => Some(Scancode::KpMemClear),
            211 => Some(Scancode::KpMemAdd),
            212 => Some(Scancode::KpMemSubtract),
            213 => Some(Scancode::KpMemMultiply),
            214 => Some(Scancode::KpMemDivide),
            215 => Some(Scancode::KpPlusMinus),
            216 => Some(Scancode::KpClear),
            217 => Some(Scancode::KpClearEntry),
            218 => Some(Scancode::KpBinary),
            219 => Some(Scancode::KpOctal),
            220 => Some(Scancode::KpDecimal),
            221 => Some(Scancode::KpHexadecimal),
            224 => Some(Scancode::LCtrl),
            225 => Some(Scancode::LShift),
            226 => Some(Scancode::LAlt),
            227 => Some(Scancode::LGui),
            228 => Some(Scancode::RCtrl),
            229 => Some(Scancode::RShift),
            230 => Some(Scancode::RAlt),
            231 => Some(Scancode::RGui),
            257 => Some(Scancode::Mode),
            258 => Some(Scancode::Sleep),
            259 => Some(Scancode::Wake),
            260 => Some(Scancode::ChannelIncrement),
            261 => Some(Scancode::ChannelDecrement),
            262 => Some(Scancode::MediaPlay),
            263 => Some(Scancode::MediaPause),
            264 => Some(Scancode::MediaRecord),
            265 => Some(Scancode::MediaFastForward),
            266 => Some(Scancode::MediaRewind),
            267 => Some(Scancode::MediaNextTrack),
            268 => Some(Scancode::MediaPreviousTrack),
            269 => Some(Scancode::MediaStop),
            270 => Some(Scancode::MediaEject),
            271 => Some(Scancode::MediaPlayPause),
            272 => Some(Scancode::MediaSelect),
            273 => Some(Scancode::AcNew),
            274 => Some(Scancode::AcOpen),
            275 => Some(Scancode::AcClose),
            276 => Some(Scancode::AcExit),
            277 => Some(Scancode::AcSave),
            278 => Some(Scancode::AcPrint),
            279 => Some(Scancode::AcProperties),
            280 => Some(Scancode::AcSearch),
            281 => Some(Scancode::AcHome),
            282 => Some(Scancode::AcBack),
            283 => Some(Scancode::AcForward),
            284 => Some(Scancode::AcStop),
            285 => Some(Scancode::AcRefresh),
            286 => Some(Scancode::AcBookmarks),
            287 => Some(Scancode::SoftLeft),
            288 => Some(Scancode::SoftRight),
            289 => Some(Scancode::Call),
            290 => Some(Scancode::EndCall),
            400 => Some(Scancode::Reserved),
            512 => Some(Scancode::Count),
            _ => None,
        };
    }

    /// Converts the scancode into its raw integer value.
    pub const fn to_i32(self) -> i32 {
        return self as i32;
    }

    /// Converts the scancode into the raw binding type.
    pub const fn into_raw(self) -> crate::sdl3_scancode::Scancode {
        if let Scancode::Count = self {
            return crate::sdl3_scancode::Scancode::UNNAMED_511;
        }
        return unsafe { core::mem::transmute(self as i32) };
    }

    /// Returns the SDL scancode name.
    pub fn name(self) -> &'static str {
        return match self {
            Scancode::Unknown => "Unknown",
            Scancode::A => "A",
            Scancode::B => "B",
            Scancode::C => "C",
            Scancode::D => "D",
            Scancode::E => "E",
            Scancode::F => "F",
            Scancode::G => "G",
            Scancode::H => "H",
            Scancode::I => "I",
            Scancode::J => "J",
            Scancode::K => "K",
            Scancode::L => "L",
            Scancode::M => "M",
            Scancode::N => "N",
            Scancode::O => "O",
            Scancode::P => "P",
            Scancode::Q => "Q",
            Scancode::R => "R",
            Scancode::S => "S",
            Scancode::T => "T",
            Scancode::U => "U",
            Scancode::V => "V",
            Scancode::W => "W",
            Scancode::X => "X",
            Scancode::Y => "Y",
            Scancode::Z => "Z",
            Scancode::_1 => "1",
            Scancode::_2 => "2",
            Scancode::_3 => "3",
            Scancode::_4 => "4",
            Scancode::_5 => "5",
            Scancode::_6 => "6",
            Scancode::_7 => "7",
            Scancode::_8 => "8",
            Scancode::_9 => "9",
            Scancode::_0 => "0",
            Scancode::Return => "Return",
            Scancode::Escape => "Escape",
            Scancode::Backspace => "Backspace",
            Scancode::Tab => "Tab",
            Scancode::Space => "Space",
            Scancode::Minus => "Minus",
            Scancode::Equals => "Equals",
            Scancode::LeftBracket => "LeftBracket",
            Scancode::RightBracket => "RightBracket",
            Scancode::Backslash => "Backslash",
            Scancode::NonUsHash => "NonUsHash",
            Scancode::Semicolon => "Semicolon",
            Scancode::Apostrophe => "Apostrophe",
            Scancode::Grave => "Grave",
            Scancode::Comma => "Comma",
            Scancode::Period => "Period",
            Scancode::Slash => "Slash",
            Scancode::CapsLock => "CapsLock",
            Scancode::F1 => "F1",
            Scancode::F2 => "F2",
            Scancode::F3 => "F3",
            Scancode::F4 => "F4",
            Scancode::F5 => "F5",
            Scancode::F6 => "F6",
            Scancode::F7 => "F7",
            Scancode::F8 => "F8",
            Scancode::F9 => "F9",
            Scancode::F10 => "F10",
            Scancode::F11 => "F11",
            Scancode::F12 => "F12",
            Scancode::PrintScreen => "PrintScreen",
            Scancode::ScrollLock => "ScrollLock",
            Scancode::Pause => "Pause",
            Scancode::Insert => "Insert",
            Scancode::Home => "Home",
            Scancode::PageUp => "PageUp",
            Scancode::Delete => "Delete",
            Scancode::End => "End",
            Scancode::PageDown => "PageDown",
            Scancode::Right => "Right",
            Scancode::Left => "Left",
            Scancode::Down => "Down",
            Scancode::Up => "Up",
            Scancode::NumLockClear => "NumLockClear",
            Scancode::KpDivide => "KpDivide",
            Scancode::KpMultiply => "KpMultiply",
            Scancode::KpMinus => "KpMinus",
            Scancode::KpPlus => "KpPlus",
            Scancode::KpEnter => "KpEnter",
            Scancode::Kp1 => "Kp1",
            Scancode::Kp2 => "Kp2",
            Scancode::Kp3 => "Kp3",
            Scancode::Kp4 => "Kp4",
            Scancode::Kp5 => "Kp5",
            Scancode::Kp6 => "Kp6",
            Scancode::Kp7 => "Kp7",
            Scancode::Kp8 => "Kp8",
            Scancode::Kp9 => "Kp9",
            Scancode::Kp0 => "Kp0",
            Scancode::KpPeriod => "KpPeriod",
            Scancode::NonUsBackslash => "NonUsBackslash",
            Scancode::Application => "Application",
            Scancode::Power => "Power",
            Scancode::KpEquals => "KpEquals",
            Scancode::F13 => "F13",
            Scancode::F14 => "F14",
            Scancode::F15 => "F15",
            Scancode::F16 => "F16",
            Scancode::F17 => "F17",
            Scancode::F18 => "F18",
            Scancode::F19 => "F19",
            Scancode::F20 => "F20",
            Scancode::F21 => "F21",
            Scancode::F22 => "F22",
            Scancode::F23 => "F23",
            Scancode::F24 => "F24",
            Scancode::Execute => "Execute",
            Scancode::Help => "Help",
            Scancode::Menu => "Menu",
            Scancode::Select => "Select",
            Scancode::Stop => "Stop",
            Scancode::Again => "Again",
            Scancode::Undo => "Undo",
            Scancode::Cut => "Cut",
            Scancode::Copy => "Copy",
            Scancode::Paste => "Paste",
            Scancode::Find => "Find",
            Scancode::Mute => "Mute",
            Scancode::VolumeUp => "VolumeUp",
            Scancode::VolumeDown => "VolumeDown",
            Scancode::KpComma => "KpComma",
            Scancode::KpEqualsAs400 => "KpEqualsAs400",
            Scancode::International1 => "International1",
            Scancode::International2 => "International2",
            Scancode::International3 => "International3",
            Scancode::International4 => "International4",
            Scancode::International5 => "International5",
            Scancode::International6 => "International6",
            Scancode::International7 => "International7",
            Scancode::International8 => "International8",
            Scancode::International9 => "International9",
            Scancode::Lang1 => "Lang1",
            Scancode::Lang2 => "Lang2",
            Scancode::Lang3 => "Lang3",
            Scancode::Lang4 => "Lang4",
            Scancode::Lang5 => "Lang5",
            Scancode::Lang6 => "Lang6",
            Scancode::Lang7 => "Lang7",
            Scancode::Lang8 => "Lang8",
            Scancode::Lang9 => "Lang9",
            Scancode::AltErase => "AltErase",
            Scancode::SysReq => "SysReq",
            Scancode::Cancel => "Cancel",
            Scancode::Clear => "Clear",
            Scancode::Prior => "Prior",
            Scancode::Return2 => "Return2",
            Scancode::Separator => "Separator",
            Scancode::Out => "Out",
            Scancode::Oper => "Oper",
            Scancode::ClearAgain => "ClearAgain",
            Scancode::CrSel => "CrSel",
            Scancode::ExSel => "ExSel",
            Scancode::Kp00 => "Kp00",
            Scancode::Kp000 => "Kp000",
            Scancode::ThousandsSeparator => "ThousandsSeparator",
            Scancode::DecimalSeparator => "DecimalSeparator",
            Scancode::CurrencyUnit => "CurrencyUnit",
            Scancode::CurrencySubunit => "CurrencySubunit",
            Scancode::KpLeftParen => "KpLeftParen",
            Scancode::KpRightParen => "KpRightParen",
            Scancode::KpLeftBrace => "KpLeftBrace",
            Scancode::KpRightBrace => "KpRightBrace",
            Scancode::KpTab => "KpTab",
            Scancode::KpBackspace => "KpBackspace",
            Scancode::KpA => "KpA",
            Scancode::KpB => "KpB",
            Scancode::KpC => "KpC",
            Scancode::KpD => "KpD",
            Scancode::KpE => "KpE",
            Scancode::KpF => "KpF",
            Scancode::KpXor => "KpXor",
            Scancode::KpPower => "KpPower",
            Scancode::KpPercent => "KpPercent",
            Scancode::KpLess => "KpLess",
            Scancode::KpGreater => "KpGreater",
            Scancode::KpAmpersand => "KpAmpersand",
            Scancode::KpDblAmpersand => "KpDblAmpersand",
            Scancode::KpVerticalBar => "KpVerticalBar",
            Scancode::KpDblVerticalBar => "KpDblVerticalBar",
            Scancode::KpColon => "KpColon",
            Scancode::KpHash => "KpHash",
            Scancode::KpSpace => "KpSpace",
            Scancode::KpAt => "KpAt",
            Scancode::KpExclam => "KpExclam",
            Scancode::KpMemStore => "KpMemStore",
            Scancode::KpMemRecall => "KpMemRecall",
            Scancode::KpMemClear => "KpMemClear",
            Scancode::KpMemAdd => "KpMemAdd",
            Scancode::KpMemSubtract => "KpMemSubtract",
            Scancode::KpMemMultiply => "KpMemMultiply",
            Scancode::KpMemDivide => "KpMemDivide",
            Scancode::KpPlusMinus => "KpPlusMinus",
            Scancode::KpClear => "KpClear",
            Scancode::KpClearEntry => "KpClearEntry",
            Scancode::KpBinary => "KpBinary",
            Scancode::KpOctal => "KpOctal",
            Scancode::KpDecimal => "KpDecimal",
            Scancode::KpHexadecimal => "KpHexadecimal",
            Scancode::LCtrl => "LCtrl",
            Scancode::LShift => "LShift",
            Scancode::LAlt => "LAlt",
            Scancode::LGui => "LGui",
            Scancode::RCtrl => "RCtrl",
            Scancode::RShift => "RShift",
            Scancode::RAlt => "RAlt",
            Scancode::RGui => "RGui",
            Scancode::Mode => "Mode",
            Scancode::Sleep => "Sleep",
            Scancode::Wake => "Wake",
            Scancode::ChannelIncrement => "ChannelIncrement",
            Scancode::ChannelDecrement => "ChannelDecrement",
            Scancode::MediaPlay => "MediaPlay",
            Scancode::MediaPause => "MediaPause",
            Scancode::MediaRecord => "MediaRecord",
            Scancode::MediaFastForward => "MediaFastForward",
            Scancode::MediaRewind => "MediaRewind",
            Scancode::MediaNextTrack => "MediaNextTrack",
            Scancode::MediaPreviousTrack => "MediaPreviousTrack",
            Scancode::MediaStop => "MediaStop",
            Scancode::MediaEject => "MediaEject",
            Scancode::MediaPlayPause => "MediaPlayPause",
            Scancode::MediaSelect => "MediaSelect",
            Scancode::AcNew => "AcNew",
            Scancode::AcOpen => "AcOpen",
            Scancode::AcClose => "AcClose",
            Scancode::AcExit => "AcExit",
            Scancode::AcSave => "AcSave",
            Scancode::AcPrint => "AcPrint",
            Scancode::AcProperties => "AcProperties",
            Scancode::AcSearch => "AcSearch",
            Scancode::AcHome => "AcHome",
            Scancode::AcBack => "AcBack",
            Scancode::AcForward => "AcForward",
            Scancode::AcStop => "AcStop",
            Scancode::AcRefresh => "AcRefresh",
            Scancode::AcBookmarks => "AcBookmarks",
            Scancode::SoftLeft => "SoftLeft",
            Scancode::SoftRight => "SoftRight",
            Scancode::Call => "Call",
            Scancode::EndCall => "EndCall",
            Scancode::Reserved => "Reserved",
            Scancode::Count => "Count",
        };
    }
}

impl From<Scancode> for crate::sdl3_scancode::Scancode {
    fn from(value: Scancode) -> crate::sdl3_scancode::Scancode {
        return value.into_raw();
    }
}

impl From<Scancode> for i32 {
    fn from(value: Scancode) -> i32 {
        return value.to_i32();
    }
}

impl TryFrom<i32> for Scancode {
    type Error = ();
    fn try_from(value: i32) -> Result<Scancode, ()> {
        return match Scancode::from_i32(value) {
            Some(scancode) => Ok(scancode),
            None => Err(()),
        };
    }
}

impl TryFrom<crate::sdl3_scancode::Scancode> for Scancode {
    type Error = ();
    fn try_from(value: crate::sdl3_scancode::Scancode) -> Result<Scancode, ()> {
        return match Scancode::from_i32(value as i32) {
            Some(scancode) => Ok(scancode),
            None => Err(()),
        };
    }
}

impl fmt::Display for Scancode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.write_str(self.name());
    }
}

/// A virtual keyboard keycode.
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub struct Keycode(pub u32);

impl Keycode {
    pub const ScancodeMask: Keycode = Keycode(1073741824);
    pub const Unknown: Keycode = Keycode(0);
    pub const Return: Keycode = Keycode(13);
    pub const Escape: Keycode = Keycode(27);
    pub const Backspace: Keycode = Keycode(8);
    pub const Tab: Keycode = Keycode(9);
    pub const Space: Keycode = Keycode(32);
    pub const Exclaim: Keycode = Keycode(33);
    pub const DblApostrophe: Keycode = Keycode(34);
    pub const Hash: Keycode = Keycode(35);
    pub const Dollar: Keycode = Keycode(36);
    pub const Percent: Keycode = Keycode(37);
    pub const Ampersand: Keycode = Keycode(38);
    pub const Apostrophe: Keycode = Keycode(39);
    pub const LeftParen: Keycode = Keycode(40);
    pub const RightParen: Keycode = Keycode(41);
    pub const Asterisk: Keycode = Keycode(42);
    pub const Plus: Keycode = Keycode(43);
    pub const Comma: Keycode = Keycode(44);
    pub const Minus: Keycode = Keycode(45);
    pub const Period: Keycode = Keycode(46);
    pub const Slash: Keycode = Keycode(47);
    pub const _0: Keycode = Keycode(48);
    pub const _1: Keycode = Keycode(49);
    pub const _2: Keycode = Keycode(50);
    pub const _3: Keycode = Keycode(51);
    pub const _4: Keycode = Keycode(52);
    pub const _5: Keycode = Keycode(53);
    pub const _6: Keycode = Keycode(54);
    pub const _7: Keycode = Keycode(55);
    pub const _8: Keycode = Keycode(56);
    pub const _9: Keycode = Keycode(57);
    pub const Colon: Keycode = Keycode(58);
    pub const Semicolon: Keycode = Keycode(59);
    pub const Less: Keycode = Keycode(60);
    pub const Equals: Keycode = Keycode(61);
    pub const Greater: Keycode = Keycode(62);
    pub const Question: Keycode = Keycode(63);
    pub const At: Keycode = Keycode(64);
    pub const LeftBracket: Keycode = Keycode(91);
    pub const Backslash: Keycode = Keycode(92);
    pub const RightBracket: Keycode = Keycode(93);
    pub const Caret: Keycode = Keycode(94);
    pub const Underscore: Keycode = Keycode(95);
    pub const Grave: Keycode = Keycode(96);
    pub const A: Keycode = Keycode(97);
    pub const B: Keycode = Keycode(98);
    pub const C: Keycode = Keycode(99);
    pub const D: Keycode = Keycode(100);
    pub const E: Keycode = Keycode(101);
    pub const F: Keycode = Keycode(102);
    pub const G: Keycode = Keycode(103);
    pub const H: Keycode = Keycode(104);
    pub const I: Keycode = Keycode(105);
    pub const J: Keycode = Keycode(106);
    pub const K: Keycode = Keycode(107);
    pub const L: Keycode = Keycode(108);
    pub const M: Keycode = Keycode(109);
    pub const N: Keycode = Keycode(110);
    pub const O: Keycode = Keycode(111);
    pub const P: Keycode = Keycode(112);
    pub const Q: Keycode = Keycode(113);
    pub const R: Keycode = Keycode(114);
    pub const S: Keycode = Keycode(115);
    pub const T: Keycode = Keycode(116);
    pub const U: Keycode = Keycode(117);
    pub const V: Keycode = Keycode(118);
    pub const W: Keycode = Keycode(119);
    pub const X: Keycode = Keycode(120);
    pub const Y: Keycode = Keycode(121);
    pub const Z: Keycode = Keycode(122);
    pub const LeftBrace: Keycode = Keycode(123);
    pub const Pipe: Keycode = Keycode(124);
    pub const RightBrace: Keycode = Keycode(125);
    pub const Tilde: Keycode = Keycode(126);
    pub const Delete: Keycode = Keycode(127);
    pub const PlusMinus: Keycode = Keycode(177);
    pub const CapsLock: Keycode = Keycode(1073741881);
    pub const F1: Keycode = Keycode(1073741882);
    pub const F2: Keycode = Keycode(1073741883);
    pub const F3: Keycode = Keycode(1073741884);
    pub const F4: Keycode = Keycode(1073741885);
    pub const F5: Keycode = Keycode(1073741886);
    pub const F6: Keycode = Keycode(1073741887);
    pub const F7: Keycode = Keycode(1073741888);
    pub const F8: Keycode = Keycode(1073741889);
    pub const F9: Keycode = Keycode(1073741890);
    pub const F10: Keycode = Keycode(1073741891);
    pub const F11: Keycode = Keycode(1073741892);
    pub const F12: Keycode = Keycode(1073741893);
    pub const PrintScreen: Keycode = Keycode(1073741894);
    pub const ScrollLock: Keycode = Keycode(1073741895);
    pub const Pause: Keycode = Keycode(1073741896);
    pub const Insert: Keycode = Keycode(1073741897);
    pub const Home: Keycode = Keycode(1073741898);
    pub const PageUp: Keycode = Keycode(1073741899);
    pub const End: Keycode = Keycode(1073741901);
    pub const PageDown: Keycode = Keycode(1073741902);
    pub const Right: Keycode = Keycode(1073741903);
    pub const Left: Keycode = Keycode(1073741904);
    pub const Down: Keycode = Keycode(1073741905);
    pub const Up: Keycode = Keycode(1073741906);
    pub const NumLockClear: Keycode = Keycode(1073741907);
    pub const KpDivide: Keycode = Keycode(1073741908);
    pub const KpMultiply: Keycode = Keycode(1073741909);
    pub const KpMinus: Keycode = Keycode(1073741910);
    pub const KpPlus: Keycode = Keycode(1073741911);
    pub const KpEnter: Keycode = Keycode(1073741912);
    pub const Kp1: Keycode = Keycode(1073741913);
    pub const Kp2: Keycode = Keycode(1073741914);
    pub const Kp3: Keycode = Keycode(1073741915);
    pub const Kp4: Keycode = Keycode(1073741916);
    pub const Kp5: Keycode = Keycode(1073741917);
    pub const Kp6: Keycode = Keycode(1073741918);
    pub const Kp7: Keycode = Keycode(1073741919);
    pub const Kp8: Keycode = Keycode(1073741920);
    pub const Kp9: Keycode = Keycode(1073741921);
    pub const Kp0: Keycode = Keycode(1073741922);
    pub const KpPeriod: Keycode = Keycode(1073741923);
    pub const Application: Keycode = Keycode(1073741925);
    pub const Power: Keycode = Keycode(1073741926);
    pub const KpEquals: Keycode = Keycode(1073741927);
    pub const F13: Keycode = Keycode(1073741928);
    pub const F14: Keycode = Keycode(1073741929);
    pub const F15: Keycode = Keycode(1073741930);
    pub const F16: Keycode = Keycode(1073741931);
    pub const F17: Keycode = Keycode(1073741932);
    pub const F18: Keycode = Keycode(1073741933);
    pub const F19: Keycode = Keycode(1073741934);
    pub const F20: Keycode = Keycode(1073741935);
    pub const F21: Keycode = Keycode(1073741936);
    pub const F22: Keycode = Keycode(1073741937);
    pub const F23: Keycode = Keycode(1073741938);
    pub const F24: Keycode = Keycode(1073741939);
    pub const Execute: Keycode = Keycode(1073741940);
    pub const Help: Keycode = Keycode(1073741941);
    pub const Menu: Keycode = Keycode(1073741942);
    pub const Select: Keycode = Keycode(1073741943);
    pub const Stop: Keycode = Keycode(1073741944);
    pub const Again: Keycode = Keycode(1073741945);
    pub const Undo: Keycode = Keycode(1073741946);
    pub const Cut: Keycode = Keycode(1073741947);
    pub const Copy: Keycode = Keycode(1073741948);
    pub const Paste: Keycode = Keycode(1073741949);
    pub const Find: Keycode = Keycode(1073741950);
    pub const Mute: Keycode = Keycode(1073741951);
    pub const VolumeUp: Keycode = Keycode(1073741952);
    pub const VolumeDown: Keycode = Keycode(1073741953);
    pub const KpComma: Keycode = Keycode(1073741957);
    pub const KpEqualsAs400: Keycode = Keycode(1073741958);
    pub const AltErase: Keycode = Keycode(1073741977);
    pub const SysReq: Keycode = Keycode(1073741978);
    pub const Cancel: Keycode = Keycode(1073741979);
    pub const Clear: Keycode = Keycode(1073741980);
    pub const Prior: Keycode = Keycode(1073741981);
    pub const Return2: Keycode = Keycode(1073741982);
    pub const Separator: Keycode = Keycode(1073741983);
    pub const Out: Keycode = Keycode(1073741984);
    pub const Oper: Keycode = Keycode(1073741985);
    pub const ClearAgain: Keycode = Keycode(1073741986);
    pub const CrSel: Keycode = Keycode(1073741987);
    pub const ExSel: Keycode = Keycode(1073741988);
    pub const Kp00: Keycode = Keycode(1073742000);
    pub const Kp000: Keycode = Keycode(1073742001);
    pub const ThousandsSeparator: Keycode = Keycode(1073742002);
    pub const DecimalSeparator: Keycode = Keycode(1073742003);
    pub const CurrencyUnit: Keycode = Keycode(1073742004);
    pub const CurrencySubunit: Keycode = Keycode(1073742005);
    pub const KpLeftParen: Keycode = Keycode(1073742006);
    pub const KpRightParen: Keycode = Keycode(1073742007);
    pub const KpLeftBrace: Keycode = Keycode(1073742008);
    pub const KpRightBrace: Keycode = Keycode(1073742009);
    pub const KpTab: Keycode = Keycode(1073742010);
    pub const KpBackspace: Keycode = Keycode(1073742011);
    pub const KpA: Keycode = Keycode(1073742012);
    pub const KpB: Keycode = Keycode(1073742013);
    pub const KpC: Keycode = Keycode(1073742014);
    pub const KpD: Keycode = Keycode(1073742015);
    pub const KpE: Keycode = Keycode(1073742016);
    pub const KpF: Keycode = Keycode(1073742017);
    pub const KpXor: Keycode = Keycode(1073742018);
    pub const KpPower: Keycode = Keycode(1073742019);
    pub const KpPercent: Keycode = Keycode(1073742020);
    pub const KpLess: Keycode = Keycode(1073742021);
    pub const KpGreater: Keycode = Keycode(1073742022);
    pub const KpAmpersand: Keycode = Keycode(1073742023);
    pub const KpDblAmpersand: Keycode = Keycode(1073742024);
    pub const KpVerticalBar: Keycode = Keycode(1073742025);
    pub const KpDblVerticalBar: Keycode = Keycode(1073742026);
    pub const KpColon: Keycode = Keycode(1073742027);
    pub const KpHash: Keycode = Keycode(1073742028);
    pub const KpSpace: Keycode = Keycode(1073742029);
    pub const KpAt: Keycode = Keycode(1073742030);
    pub const KpExclam: Keycode = Keycode(1073742031);
    pub const KpMemStore: Keycode = Keycode(1073742032);
    pub const KpMemRecall: Keycode = Keycode(1073742033);
    pub const KpMemClear: Keycode = Keycode(1073742034);
    pub const KpMemAdd: Keycode = Keycode(1073742035);
    pub const KpMemSubtract: Keycode = Keycode(1073742036);
    pub const KpMemMultiply: Keycode = Keycode(1073742037);
    pub const KpMemDivide: Keycode = Keycode(1073742038);
    pub const KpPlusMinus: Keycode = Keycode(1073742039);
    pub const KpClear: Keycode = Keycode(1073742040);
    pub const KpClearEntry: Keycode = Keycode(1073742041);
    pub const KpBinary: Keycode = Keycode(1073742042);
    pub const KpOctal: Keycode = Keycode(1073742043);
    pub const KpDecimal: Keycode = Keycode(1073742044);
    pub const KpHexadecimal: Keycode = Keycode(1073742045);
    pub const LCtrl: Keycode = Keycode(1073742048);
    pub const LShift: Keycode = Keycode(1073742049);
    pub const LAlt: Keycode = Keycode(1073742050);
    pub const LGui: Keycode = Keycode(1073742051);
    pub const RCtrl: Keycode = Keycode(1073742052);
    pub const RShift: Keycode = Keycode(1073742053);
    pub const RAlt: Keycode = Keycode(1073742054);
    pub const RGui: Keycode = Keycode(1073742055);
    pub const Mode: Keycode = Keycode(1073742081);
    pub const Sleep: Keycode = Keycode(1073742082);
    pub const Wake: Keycode = Keycode(1073742083);
    pub const ChannelIncrement: Keycode = Keycode(1073742084);
    pub const ChannelDecrement: Keycode = Keycode(1073742085);
    pub const MediaPlay: Keycode = Keycode(1073742086);
    pub const MediaPause: Keycode = Keycode(1073742087);
    pub const MediaRecord: Keycode = Keycode(1073742088);
    pub const MediaFastForward: Keycode = Keycode(1073742089);
    pub const MediaRewind: Keycode = Keycode(1073742090);
    pub const MediaNextTrack: Keycode = Keycode(1073742091);
    pub const MediaPreviousTrack: Keycode = Keycode(1073742092);
    pub const MediaStop: Keycode = Keycode(1073742093);
    pub const MediaEject: Keycode = Keycode(1073742094);
    pub const MediaPlayPause: Keycode = Keycode(1073742095);
    pub const MediaSelect: Keycode = Keycode(1073742096);
    pub const AcNew: Keycode = Keycode(1073742097);
    pub const AcOpen: Keycode = Keycode(1073742098);
    pub const AcClose: Keycode = Keycode(1073742099);
    pub const AcExit: Keycode = Keycode(1073742100);
    pub const AcSave: Keycode = Keycode(1073742101);
    pub const AcPrint: Keycode = Keycode(1073742102);
    pub const AcProperties: Keycode = Keycode(1073742103);
    pub const AcSearch: Keycode = Keycode(1073742104);
    pub const AcHome: Keycode = Keycode(1073742105);
    pub const AcBack: Keycode = Keycode(1073742106);
    pub const AcForward: Keycode = Keycode(1073742107);
    pub const AcStop: Keycode = Keycode(1073742108);
    pub const AcRefresh: Keycode = Keycode(1073742109);
    pub const AcBookmarks: Keycode = Keycode(1073742110);
    pub const SoftLeft: Keycode = Keycode(1073742111);
    pub const SoftRight: Keycode = Keycode(1073742112);
    pub const Call: Keycode = Keycode(1073742113);
    pub const EndCall: Keycode = Keycode(1073742114);
    /// Creates a keycode from a raw u32 value when it is a known key.
    pub const fn from_u32(n: u32) -> Option<Keycode> {
        return match n {
            1073741824 => Some(Keycode(1073741824)),
            0 => Some(Keycode(0)),
            13 => Some(Keycode(13)),
            27 => Some(Keycode(27)),
            8 => Some(Keycode(8)),
            9 => Some(Keycode(9)),
            32 => Some(Keycode(32)),
            33 => Some(Keycode(33)),
            34 => Some(Keycode(34)),
            35 => Some(Keycode(35)),
            36 => Some(Keycode(36)),
            37 => Some(Keycode(37)),
            38 => Some(Keycode(38)),
            39 => Some(Keycode(39)),
            40 => Some(Keycode(40)),
            41 => Some(Keycode(41)),
            42 => Some(Keycode(42)),
            43 => Some(Keycode(43)),
            44 => Some(Keycode(44)),
            45 => Some(Keycode(45)),
            46 => Some(Keycode(46)),
            47 => Some(Keycode(47)),
            48 => Some(Keycode(48)),
            49 => Some(Keycode(49)),
            50 => Some(Keycode(50)),
            51 => Some(Keycode(51)),
            52 => Some(Keycode(52)),
            53 => Some(Keycode(53)),
            54 => Some(Keycode(54)),
            55 => Some(Keycode(55)),
            56 => Some(Keycode(56)),
            57 => Some(Keycode(57)),
            58 => Some(Keycode(58)),
            59 => Some(Keycode(59)),
            60 => Some(Keycode(60)),
            61 => Some(Keycode(61)),
            62 => Some(Keycode(62)),
            63 => Some(Keycode(63)),
            64 => Some(Keycode(64)),
            91 => Some(Keycode(91)),
            92 => Some(Keycode(92)),
            93 => Some(Keycode(93)),
            94 => Some(Keycode(94)),
            95 => Some(Keycode(95)),
            96 => Some(Keycode(96)),
            97 => Some(Keycode(97)),
            98 => Some(Keycode(98)),
            99 => Some(Keycode(99)),
            100 => Some(Keycode(100)),
            101 => Some(Keycode(101)),
            102 => Some(Keycode(102)),
            103 => Some(Keycode(103)),
            104 => Some(Keycode(104)),
            105 => Some(Keycode(105)),
            106 => Some(Keycode(106)),
            107 => Some(Keycode(107)),
            108 => Some(Keycode(108)),
            109 => Some(Keycode(109)),
            110 => Some(Keycode(110)),
            111 => Some(Keycode(111)),
            112 => Some(Keycode(112)),
            113 => Some(Keycode(113)),
            114 => Some(Keycode(114)),
            115 => Some(Keycode(115)),
            116 => Some(Keycode(116)),
            117 => Some(Keycode(117)),
            118 => Some(Keycode(118)),
            119 => Some(Keycode(119)),
            120 => Some(Keycode(120)),
            121 => Some(Keycode(121)),
            122 => Some(Keycode(122)),
            123 => Some(Keycode(123)),
            124 => Some(Keycode(124)),
            125 => Some(Keycode(125)),
            126 => Some(Keycode(126)),
            127 => Some(Keycode(127)),
            177 => Some(Keycode(177)),
            1073741881 => Some(Keycode(1073741881)),
            1073741882 => Some(Keycode(1073741882)),
            1073741883 => Some(Keycode(1073741883)),
            1073741884 => Some(Keycode(1073741884)),
            1073741885 => Some(Keycode(1073741885)),
            1073741886 => Some(Keycode(1073741886)),
            1073741887 => Some(Keycode(1073741887)),
            1073741888 => Some(Keycode(1073741888)),
            1073741889 => Some(Keycode(1073741889)),
            1073741890 => Some(Keycode(1073741890)),
            1073741891 => Some(Keycode(1073741891)),
            1073741892 => Some(Keycode(1073741892)),
            1073741893 => Some(Keycode(1073741893)),
            1073741894 => Some(Keycode(1073741894)),
            1073741895 => Some(Keycode(1073741895)),
            1073741896 => Some(Keycode(1073741896)),
            1073741897 => Some(Keycode(1073741897)),
            1073741898 => Some(Keycode(1073741898)),
            1073741899 => Some(Keycode(1073741899)),
            1073741901 => Some(Keycode(1073741901)),
            1073741902 => Some(Keycode(1073741902)),
            1073741903 => Some(Keycode(1073741903)),
            1073741904 => Some(Keycode(1073741904)),
            1073741905 => Some(Keycode(1073741905)),
            1073741906 => Some(Keycode(1073741906)),
            1073741907 => Some(Keycode(1073741907)),
            1073741908 => Some(Keycode(1073741908)),
            1073741909 => Some(Keycode(1073741909)),
            1073741910 => Some(Keycode(1073741910)),
            1073741911 => Some(Keycode(1073741911)),
            1073741912 => Some(Keycode(1073741912)),
            1073741913 => Some(Keycode(1073741913)),
            1073741914 => Some(Keycode(1073741914)),
            1073741915 => Some(Keycode(1073741915)),
            1073741916 => Some(Keycode(1073741916)),
            1073741917 => Some(Keycode(1073741917)),
            1073741918 => Some(Keycode(1073741918)),
            1073741919 => Some(Keycode(1073741919)),
            1073741920 => Some(Keycode(1073741920)),
            1073741921 => Some(Keycode(1073741921)),
            1073741922 => Some(Keycode(1073741922)),
            1073741923 => Some(Keycode(1073741923)),
            1073741925 => Some(Keycode(1073741925)),
            1073741926 => Some(Keycode(1073741926)),
            1073741927 => Some(Keycode(1073741927)),
            1073741928 => Some(Keycode(1073741928)),
            1073741929 => Some(Keycode(1073741929)),
            1073741930 => Some(Keycode(1073741930)),
            1073741931 => Some(Keycode(1073741931)),
            1073741932 => Some(Keycode(1073741932)),
            1073741933 => Some(Keycode(1073741933)),
            1073741934 => Some(Keycode(1073741934)),
            1073741935 => Some(Keycode(1073741935)),
            1073741936 => Some(Keycode(1073741936)),
            1073741937 => Some(Keycode(1073741937)),
            1073741938 => Some(Keycode(1073741938)),
            1073741939 => Some(Keycode(1073741939)),
            1073741940 => Some(Keycode(1073741940)),
            1073741941 => Some(Keycode(1073741941)),
            1073741942 => Some(Keycode(1073741942)),
            1073741943 => Some(Keycode(1073741943)),
            1073741944 => Some(Keycode(1073741944)),
            1073741945 => Some(Keycode(1073741945)),
            1073741946 => Some(Keycode(1073741946)),
            1073741947 => Some(Keycode(1073741947)),
            1073741948 => Some(Keycode(1073741948)),
            1073741949 => Some(Keycode(1073741949)),
            1073741950 => Some(Keycode(1073741950)),
            1073741951 => Some(Keycode(1073741951)),
            1073741952 => Some(Keycode(1073741952)),
            1073741953 => Some(Keycode(1073741953)),
            1073741957 => Some(Keycode(1073741957)),
            1073741958 => Some(Keycode(1073741958)),
            1073741977 => Some(Keycode(1073741977)),
            1073741978 => Some(Keycode(1073741978)),
            1073741979 => Some(Keycode(1073741979)),
            1073741980 => Some(Keycode(1073741980)),
            1073741981 => Some(Keycode(1073741981)),
            1073741982 => Some(Keycode(1073741982)),
            1073741983 => Some(Keycode(1073741983)),
            1073741984 => Some(Keycode(1073741984)),
            1073741985 => Some(Keycode(1073741985)),
            1073741986 => Some(Keycode(1073741986)),
            1073741987 => Some(Keycode(1073741987)),
            1073741988 => Some(Keycode(1073741988)),
            1073742000 => Some(Keycode(1073742000)),
            1073742001 => Some(Keycode(1073742001)),
            1073742002 => Some(Keycode(1073742002)),
            1073742003 => Some(Keycode(1073742003)),
            1073742004 => Some(Keycode(1073742004)),
            1073742005 => Some(Keycode(1073742005)),
            1073742006 => Some(Keycode(1073742006)),
            1073742007 => Some(Keycode(1073742007)),
            1073742008 => Some(Keycode(1073742008)),
            1073742009 => Some(Keycode(1073742009)),
            1073742010 => Some(Keycode(1073742010)),
            1073742011 => Some(Keycode(1073742011)),
            1073742012 => Some(Keycode(1073742012)),
            1073742013 => Some(Keycode(1073742013)),
            1073742014 => Some(Keycode(1073742014)),
            1073742015 => Some(Keycode(1073742015)),
            1073742016 => Some(Keycode(1073742016)),
            1073742017 => Some(Keycode(1073742017)),
            1073742018 => Some(Keycode(1073742018)),
            1073742019 => Some(Keycode(1073742019)),
            1073742020 => Some(Keycode(1073742020)),
            1073742021 => Some(Keycode(1073742021)),
            1073742022 => Some(Keycode(1073742022)),
            1073742023 => Some(Keycode(1073742023)),
            1073742024 => Some(Keycode(1073742024)),
            1073742025 => Some(Keycode(1073742025)),
            1073742026 => Some(Keycode(1073742026)),
            1073742027 => Some(Keycode(1073742027)),
            1073742028 => Some(Keycode(1073742028)),
            1073742029 => Some(Keycode(1073742029)),
            1073742030 => Some(Keycode(1073742030)),
            1073742031 => Some(Keycode(1073742031)),
            1073742032 => Some(Keycode(1073742032)),
            1073742033 => Some(Keycode(1073742033)),
            1073742034 => Some(Keycode(1073742034)),
            1073742035 => Some(Keycode(1073742035)),
            1073742036 => Some(Keycode(1073742036)),
            1073742037 => Some(Keycode(1073742037)),
            1073742038 => Some(Keycode(1073742038)),
            1073742039 => Some(Keycode(1073742039)),
            1073742040 => Some(Keycode(1073742040)),
            1073742041 => Some(Keycode(1073742041)),
            1073742042 => Some(Keycode(1073742042)),
            1073742043 => Some(Keycode(1073742043)),
            1073742044 => Some(Keycode(1073742044)),
            1073742045 => Some(Keycode(1073742045)),
            1073742048 => Some(Keycode(1073742048)),
            1073742049 => Some(Keycode(1073742049)),
            1073742050 => Some(Keycode(1073742050)),
            1073742051 => Some(Keycode(1073742051)),
            1073742052 => Some(Keycode(1073742052)),
            1073742053 => Some(Keycode(1073742053)),
            1073742054 => Some(Keycode(1073742054)),
            1073742055 => Some(Keycode(1073742055)),
            1073742081 => Some(Keycode(1073742081)),
            1073742082 => Some(Keycode(1073742082)),
            1073742083 => Some(Keycode(1073742083)),
            1073742084 => Some(Keycode(1073742084)),
            1073742085 => Some(Keycode(1073742085)),
            1073742086 => Some(Keycode(1073742086)),
            1073742087 => Some(Keycode(1073742087)),
            1073742088 => Some(Keycode(1073742088)),
            1073742089 => Some(Keycode(1073742089)),
            1073742090 => Some(Keycode(1073742090)),
            1073742091 => Some(Keycode(1073742091)),
            1073742092 => Some(Keycode(1073742092)),
            1073742093 => Some(Keycode(1073742093)),
            1073742094 => Some(Keycode(1073742094)),
            1073742095 => Some(Keycode(1073742095)),
            1073742096 => Some(Keycode(1073742096)),
            1073742097 => Some(Keycode(1073742097)),
            1073742098 => Some(Keycode(1073742098)),
            1073742099 => Some(Keycode(1073742099)),
            1073742100 => Some(Keycode(1073742100)),
            1073742101 => Some(Keycode(1073742101)),
            1073742102 => Some(Keycode(1073742102)),
            1073742103 => Some(Keycode(1073742103)),
            1073742104 => Some(Keycode(1073742104)),
            1073742105 => Some(Keycode(1073742105)),
            1073742106 => Some(Keycode(1073742106)),
            1073742107 => Some(Keycode(1073742107)),
            1073742108 => Some(Keycode(1073742108)),
            1073742109 => Some(Keycode(1073742109)),
            1073742110 => Some(Keycode(1073742110)),
            1073742111 => Some(Keycode(1073742111)),
            1073742112 => Some(Keycode(1073742112)),
            1073742113 => Some(Keycode(1073742113)),
            1073742114 => Some(Keycode(1073742114)),
            _ => None,
        };
    }

    /// Creates a keycode from a raw i32 value.
    pub const fn from_i32(n: i32) -> Option<Keycode> {
        return Keycode::from_u32(n as u32);
    }

    /// Returns the raw u32 value.
    pub const fn to_u32(self) -> u32 {
        return self.0;
    }

    /// Returns the raw binding keycode.
    pub const fn to_ll(self) -> crate::sdl3_keycode::Keycode {
        return crate::sdl3_keycode::Keycode(self.0);
    }

    /// Wraps a raw binding keycode.
    pub const fn from_ll(raw: crate::sdl3_keycode::Keycode) -> Keycode {
        return Keycode(raw.0);
    }

    /// Returns the key name.
    pub fn name(self) -> String {
        let name = match self {
            Keycode(1073741824) => "ScancodeMask",
            Keycode(0) => "Unknown",
            Keycode(13) => "Return",
            Keycode(27) => "Escape",
            Keycode(8) => "Backspace",
            Keycode(9) => "Tab",
            Keycode(32) => "Space",
            Keycode(33) => "Exclaim",
            Keycode(34) => "DblApostrophe",
            Keycode(35) => "Hash",
            Keycode(36) => "Dollar",
            Keycode(37) => "Percent",
            Keycode(38) => "Ampersand",
            Keycode(39) => "Apostrophe",
            Keycode(40) => "LeftParen",
            Keycode(41) => "RightParen",
            Keycode(42) => "Asterisk",
            Keycode(43) => "Plus",
            Keycode(44) => "Comma",
            Keycode(45) => "Minus",
            Keycode(46) => "Period",
            Keycode(47) => "Slash",
            Keycode(48) => "_0",
            Keycode(49) => "_1",
            Keycode(50) => "_2",
            Keycode(51) => "_3",
            Keycode(52) => "_4",
            Keycode(53) => "_5",
            Keycode(54) => "_6",
            Keycode(55) => "_7",
            Keycode(56) => "_8",
            Keycode(57) => "_9",
            Keycode(58) => "Colon",
            Keycode(59) => "Semicolon",
            Keycode(60) => "Less",
            Keycode(61) => "Equals",
            Keycode(62) => "Greater",
            Keycode(63) => "Question",
            Keycode(64) => "At",
            Keycode(91) => "LeftBracket",
            Keycode(92) => "Backslash",
            Keycode(93) => "RightBracket",
            Keycode(94) => "Caret",
            Keycode(95) => "Underscore",
            Keycode(96) => "Grave",
            Keycode(97) => "A",
            Keycode(98) => "B",
            Keycode(99) => "C",
            Keycode(100) => "D",
            Keycode(101) => "E",
            Keycode(102) => "F",
            Keycode(103) => "G",
            Keycode(104) => "H",
            Keycode(105) => "I",
            Keycode(106) => "J",
            Keycode(107) => "K",
            Keycode(108) => "L",
            Keycode(109) => "M",
            Keycode(110) => "N",
            Keycode(111) => "O",
            Keycode(112) => "P",
            Keycode(113) => "Q",
            Keycode(114) => "R",
            Keycode(115) => "S",
            Keycode(116) => "T",
            Keycode(117) => "U",
            Keycode(118) => "V",
            Keycode(119) => "W",
            Keycode(120) => "X",
            Keycode(121) => "Y",
            Keycode(122) => "Z",
            Keycode(123) => "LeftBrace",
            Keycode(124) => "Pipe",
            Keycode(125) => "RightBrace",
            Keycode(126) => "Tilde",
            Keycode(127) => "Delete",
            Keycode(177) => "PlusMinus",
            Keycode(1073741881) => "CapsLock",
            Keycode(1073741882) => "F1",
            Keycode(1073741883) => "F2",
            Keycode(1073741884) => "F3",
            Keycode(1073741885) => "F4",
            Keycode(1073741886) => "F5",
            Keycode(1073741887) => "F6",
            Keycode(1073741888) => "F7",
            Keycode(1073741889) => "F8",
            Keycode(1073741890) => "F9",
            Keycode(1073741891) => "F10",
            Keycode(1073741892) => "F11",
            Keycode(1073741893) => "F12",
            Keycode(1073741894) => "PrintScreen",
            Keycode(1073741895) => "ScrollLock",
            Keycode(1073741896) => "Pause",
            Keycode(1073741897) => "Insert",
            Keycode(1073741898) => "Home",
            Keycode(1073741899) => "PageUp",
            Keycode(1073741901) => "End",
            Keycode(1073741902) => "PageDown",
            Keycode(1073741903) => "Right",
            Keycode(1073741904) => "Left",
            Keycode(1073741905) => "Down",
            Keycode(1073741906) => "Up",
            Keycode(1073741907) => "NumLockClear",
            Keycode(1073741908) => "KpDivide",
            Keycode(1073741909) => "KpMultiply",
            Keycode(1073741910) => "KpMinus",
            Keycode(1073741911) => "KpPlus",
            Keycode(1073741912) => "KpEnter",
            Keycode(1073741913) => "Kp1",
            Keycode(1073741914) => "Kp2",
            Keycode(1073741915) => "Kp3",
            Keycode(1073741916) => "Kp4",
            Keycode(1073741917) => "Kp5",
            Keycode(1073741918) => "Kp6",
            Keycode(1073741919) => "Kp7",
            Keycode(1073741920) => "Kp8",
            Keycode(1073741921) => "Kp9",
            Keycode(1073741922) => "Kp0",
            Keycode(1073741923) => "KpPeriod",
            Keycode(1073741925) => "Application",
            Keycode(1073741926) => "Power",
            Keycode(1073741927) => "KpEquals",
            Keycode(1073741928) => "F13",
            Keycode(1073741929) => "F14",
            Keycode(1073741930) => "F15",
            Keycode(1073741931) => "F16",
            Keycode(1073741932) => "F17",
            Keycode(1073741933) => "F18",
            Keycode(1073741934) => "F19",
            Keycode(1073741935) => "F20",
            Keycode(1073741936) => "F21",
            Keycode(1073741937) => "F22",
            Keycode(1073741938) => "F23",
            Keycode(1073741939) => "F24",
            Keycode(1073741940) => "Execute",
            Keycode(1073741941) => "Help",
            Keycode(1073741942) => "Menu",
            Keycode(1073741943) => "Select",
            Keycode(1073741944) => "Stop",
            Keycode(1073741945) => "Again",
            Keycode(1073741946) => "Undo",
            Keycode(1073741947) => "Cut",
            Keycode(1073741948) => "Copy",
            Keycode(1073741949) => "Paste",
            Keycode(1073741950) => "Find",
            Keycode(1073741951) => "Mute",
            Keycode(1073741952) => "VolumeUp",
            Keycode(1073741953) => "VolumeDown",
            Keycode(1073741957) => "KpComma",
            Keycode(1073741958) => "KpEqualsAs400",
            Keycode(1073741977) => "AltErase",
            Keycode(1073741978) => "SysReq",
            Keycode(1073741979) => "Cancel",
            Keycode(1073741980) => "Clear",
            Keycode(1073741981) => "Prior",
            Keycode(1073741982) => "Return2",
            Keycode(1073741983) => "Separator",
            Keycode(1073741984) => "Out",
            Keycode(1073741985) => "Oper",
            Keycode(1073741986) => "ClearAgain",
            Keycode(1073741987) => "CrSel",
            Keycode(1073741988) => "ExSel",
            Keycode(1073742000) => "Kp00",
            Keycode(1073742001) => "Kp000",
            Keycode(1073742002) => "ThousandsSeparator",
            Keycode(1073742003) => "DecimalSeparator",
            Keycode(1073742004) => "CurrencyUnit",
            Keycode(1073742005) => "CurrencySubunit",
            Keycode(1073742006) => "KpLeftParen",
            Keycode(1073742007) => "KpRightParen",
            Keycode(1073742008) => "KpLeftBrace",
            Keycode(1073742009) => "KpRightBrace",
            Keycode(1073742010) => "KpTab",
            Keycode(1073742011) => "KpBackspace",
            Keycode(1073742012) => "KpA",
            Keycode(1073742013) => "KpB",
            Keycode(1073742014) => "KpC",
            Keycode(1073742015) => "KpD",
            Keycode(1073742016) => "KpE",
            Keycode(1073742017) => "KpF",
            Keycode(1073742018) => "KpXor",
            Keycode(1073742019) => "KpPower",
            Keycode(1073742020) => "KpPercent",
            Keycode(1073742021) => "KpLess",
            Keycode(1073742022) => "KpGreater",
            Keycode(1073742023) => "KpAmpersand",
            Keycode(1073742024) => "KpDblAmpersand",
            Keycode(1073742025) => "KpVerticalBar",
            Keycode(1073742026) => "KpDblVerticalBar",
            Keycode(1073742027) => "KpColon",
            Keycode(1073742028) => "KpHash",
            Keycode(1073742029) => "KpSpace",
            Keycode(1073742030) => "KpAt",
            Keycode(1073742031) => "KpExclam",
            Keycode(1073742032) => "KpMemStore",
            Keycode(1073742033) => "KpMemRecall",
            Keycode(1073742034) => "KpMemClear",
            Keycode(1073742035) => "KpMemAdd",
            Keycode(1073742036) => "KpMemSubtract",
            Keycode(1073742037) => "KpMemMultiply",
            Keycode(1073742038) => "KpMemDivide",
            Keycode(1073742039) => "KpPlusMinus",
            Keycode(1073742040) => "KpClear",
            Keycode(1073742041) => "KpClearEntry",
            Keycode(1073742042) => "KpBinary",
            Keycode(1073742043) => "KpOctal",
            Keycode(1073742044) => "KpDecimal",
            Keycode(1073742045) => "KpHexadecimal",
            Keycode(1073742048) => "LCtrl",
            Keycode(1073742049) => "LShift",
            Keycode(1073742050) => "LAlt",
            Keycode(1073742051) => "LGui",
            Keycode(1073742052) => "RCtrl",
            Keycode(1073742053) => "RShift",
            Keycode(1073742054) => "RAlt",
            Keycode(1073742055) => "RGui",
            Keycode(1073742081) => "Mode",
            Keycode(1073742082) => "Sleep",
            Keycode(1073742083) => "Wake",
            Keycode(1073742084) => "ChannelIncrement",
            Keycode(1073742085) => "ChannelDecrement",
            Keycode(1073742086) => "MediaPlay",
            Keycode(1073742087) => "MediaPause",
            Keycode(1073742088) => "MediaRecord",
            Keycode(1073742089) => "MediaFastForward",
            Keycode(1073742090) => "MediaRewind",
            Keycode(1073742091) => "MediaNextTrack",
            Keycode(1073742092) => "MediaPreviousTrack",
            Keycode(1073742093) => "MediaStop",
            Keycode(1073742094) => "MediaEject",
            Keycode(1073742095) => "MediaPlayPause",
            Keycode(1073742096) => "MediaSelect",
            Keycode(1073742097) => "AcNew",
            Keycode(1073742098) => "AcOpen",
            Keycode(1073742099) => "AcClose",
            Keycode(1073742100) => "AcExit",
            Keycode(1073742101) => "AcSave",
            Keycode(1073742102) => "AcPrint",
            Keycode(1073742103) => "AcProperties",
            Keycode(1073742104) => "AcSearch",
            Keycode(1073742105) => "AcHome",
            Keycode(1073742106) => "AcBack",
            Keycode(1073742107) => "AcForward",
            Keycode(1073742108) => "AcStop",
            Keycode(1073742109) => "AcRefresh",
            Keycode(1073742110) => "AcBookmarks",
            Keycode(1073742111) => "SoftLeft",
            Keycode(1073742112) => "SoftRight",
            Keycode(1073742113) => "Call",
            Keycode(1073742114) => "EndCall",
            _ => "Unknown",
        };
        return name.to_owned();
    }
}

impl From<Keycode> for crate::sdl3_keycode::Keycode {
    fn from(value: Keycode) -> crate::sdl3_keycode::Keycode {
        return value.to_ll();
    }
}

impl TryFrom<crate::sdl3_keycode::Keycode> for Keycode {
    type Error = ();
    fn try_from(value: crate::sdl3_keycode::Keycode) -> Result<Keycode, ()> {
        return match Keycode::from_u32(value.0) {
            Some(keycode) => Ok(keycode),
            None => Err(()),
        };
    }
}

impl fmt::Display for Keycode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.write_str(&self.name());
    }
}

/// Converts a physical scancode into its masked keycode.
pub fn scancode_to_keycode(scancode: Scancode) -> Keycode {
    return Keycode((scancode as u32) | crate::sdl3_keycode::K_SCANCODE_MASK);
}

/// Modifier key flags.
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub struct Mod(u16);

impl Mod {
    pub const NOMOD: Mod = Mod(0x0000);
    pub const LSHIFTMOD: Mod = Mod(0x0001);
    pub const RSHIFTMOD: Mod = Mod(0x0002);
    pub const LEVEL5MOD: Mod = Mod(0x0004);
    pub const LCTRLMOD: Mod = Mod(0x0040);
    pub const RCTRLMOD: Mod = Mod(0x0080);
    pub const LALTMOD: Mod = Mod(0x0100);
    pub const RALTMOD: Mod = Mod(0x0200);
    pub const LGUIMOD: Mod = Mod(0x0400);
    pub const RGUIMOD: Mod = Mod(0x0800);
    pub const NUMMOD: Mod = Mod(0x1000);
    pub const CAPSMOD: Mod = Mod(0x2000);
    pub const MODEMOD: Mod = Mod(0x4000);
    pub const SCROLLMOD: Mod = Mod(0x8000);

    /// Returns an empty modifier set.
    pub const fn empty() -> Mod {
        return Mod(0);
    }

    /// Returns the set of all known modifier flags.
    pub const fn all() -> Mod {
        return Mod(0xFFFF);
    }

    /// Returns the raw modifier bit mask.
    pub const fn bits(self) -> u16 {
        return self.0;
    }

    /// Builds a modifier set from a raw bit mask.
    pub const fn from_bits(bits: u16) -> Option<Mod> {
        return Some(Mod(bits));
    }

    /// Builds a modifier set from a raw bit mask, discarding unknown bits.
    pub const fn from_bits_truncate(bits: u16) -> Mod {
        return Mod(bits & Mod::all().0);
    }

    /// Returns true if no flags are set.
    pub const fn is_empty(self) -> bool {
        return self.0 == 0;
    }

    /// Returns true if all flags in `other` are set.
    pub const fn contains(self, other: Mod) -> bool {
        return (self.0 & other.0) == other.0;
    }

    /// Returns true if any flag in `other` is set.
    pub const fn intersects(self, other: Mod) -> bool {
        return (self.0 & other.0) != 0;
    }

    /// Inserts flags from `other`.
    pub fn insert(&mut self, other: Mod) {
        self.0 |= other.0;
        return;
    }

    /// Removes flags in `other`.
    pub fn remove(&mut self, other: Mod) {
        self.0 &= !other.0;
        return;
    }

    /// Toggles flags in `other`.
    pub fn toggle(&mut self, other: Mod) {
        self.0 ^= other.0;
        return;
    }

    /// Sets or clears all flags in `other`.
    pub fn set(&mut self, other: Mod, value: bool) {
        if value {
            self.insert(other);
        } else {
            self.remove(other);
        }
        return;
    }

    /// Wraps a raw key modifier value.
    pub const fn from_ll(raw: crate::sdl3_keycode::Keymod) -> Mod {
        return Mod(raw.0);
    }

    /// Returns the raw key modifier value.
    pub const fn to_ll(self) -> crate::sdl3_keycode::Keymod {
        return crate::sdl3_keycode::Keymod(self.0);
    }
}

impl core::ops::BitOr for Mod {
    type Output = Mod;
    fn bitor(self, rhs: Mod) -> Mod {
        return Mod(self.0 | rhs.0);
    }
}

impl core::ops::BitAnd for Mod {
    type Output = Mod;
    fn bitand(self, rhs: Mod) -> Mod {
        return Mod(self.0 & rhs.0);
    }
}

impl core::ops::BitXor for Mod {
    type Output = Mod;
    fn bitxor(self, rhs: Mod) -> Mod {
        return Mod(self.0 ^ rhs.0);
    }
}

impl core::ops::BitOrAssign for Mod {
    fn bitor_assign(&mut self, rhs: Mod) {
        self.0 |= rhs.0;
        return;
    }
}

impl core::ops::BitAndAssign for Mod {
    fn bitand_assign(&mut self, rhs: Mod) {
        self.0 &= rhs.0;
        return;
    }
}

impl core::ops::BitXorAssign for Mod {
    fn bitxor_assign(&mut self, rhs: Mod) {
        self.0 ^= rhs.0;
        return;
    }
}

impl core::ops::Not for Mod {
    type Output = Mod;
    fn not(self) -> Mod {
        return Mod(!self.0);
    }
}

impl fmt::Display for Mod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return write!(f, "{:04x}", self.0);
    }
}

impl From<Mod> for crate::sdl3_keycode::Keymod {
    fn from(value: Mod) -> crate::sdl3_keycode::Keymod {
        return value.to_ll();
    }
}

impl From<crate::sdl3_keycode::Keymod> for Mod {
    fn from(value: crate::sdl3_keycode::Keymod) -> Mod {
        return Mod::from_ll(value);
    }
}

/// A snapshot of keyboard state.
pub struct KeyboardState {
    keyboard_state: Box<[bool]>,
}

impl KeyboardState {
    /// Reads the current keyboard state. Requires an event pump.
    #[doc(alias = "SDL_GetKeyboardState")]
    pub fn new(_e: &crate::EventPump) -> KeyboardState {
        let mut count = 0;
        let ptr = unsafe { crate::sdl3_keyboard::GetKeyboardState(&mut count) };
        let mut state = vec![false; count as usize].into_boxed_slice();
        if !ptr.is_null() && count > 0 {
            unsafe {
                std::ptr::copy_nonoverlapping(ptr, state.as_mut_ptr(), state.len());
            }
        }
        return KeyboardState {
            keyboard_state: state,
        };
    }

    /// Returns true if the scancode is pressed.
    pub fn is_scancode_pressed(&self, scancode: Scancode) -> bool {
        let index = scancode as usize;
        if index >= self.keyboard_state.len() {
            return false;
        }
        return self.keyboard_state[index];
    }
}

/// Keyboard utility functions. Access with `Sdl::keyboard()`.
pub struct KeyboardUtil {
    _sdldrop: crate::SdlDrop,
}

impl KeyboardUtil {
    pub(crate) fn new(sdldrop: crate::SdlDrop) -> KeyboardUtil {
        return KeyboardUtil { _sdldrop: sdldrop };
    }

    /// Gets the id of the window which currently has keyboard focus.
    #[doc(alias = "SDL_GetKeyboardFocus")]
    pub fn focused_window_id(&self) -> Option<u32> {
        let raw = unsafe { crate::sdl3_keyboard::GetKeyboardFocus() };
        if raw.is_null() {
            return None;
        }
        let id = unsafe { crate::sdl3_video::GetWindowID(raw) };
        return Some(id.0);
    }

    /// Returns the current key modifier state.
    #[doc(alias = "SDL_GetModState")]
    pub fn mod_state(&self) -> Mod {
        let raw = unsafe { crate::sdl3_keyboard::GetModState() };
        return Mod::from_ll(raw);
    }

    /// Sets the current key modifier state.
    #[doc(alias = "SDL_SetModState")]
    pub fn set_mod_state(&self, flags: Mod) {
        unsafe {
            crate::sdl3_keyboard::SetModState(flags.to_ll());
        }
        return;
    }
}

/// Keeps Event imported for API signatures.
#[allow(dead_code)]
fn _event_marker(_event: Option<Event>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scancode_round_trip() {
        assert_eq!(Scancode::A.to_i32(), 4, "A scancode value");
        assert_eq!(
            Scancode::from_i32(40),
            Some(Scancode::Return),
            "Return parse"
        );
        assert_eq!(Scancode::from_i32(-1), None, "invalid scancode");
        assert_eq!(Scancode::A.into_raw() as i32, 4, "raw A scancode");
    }

    #[test]
    fn keycode_lookup() {
        assert_eq!(Keycode::from_u32(97), Some(Keycode::A), "a keycode");
        assert_eq!(
            Keycode::from_u32(13),
            Some(Keycode::Return),
            "return keycode"
        );
        assert_eq!(Keycode::from_u32(0xDEAD_BEEF), None, "unknown keycode");
        assert_eq!(Keycode::A.to_ll().0, 97, "raw keycode");
    }

    #[test]
    fn mod_flags_and_display() {
        let combined = Mod::LSHIFTMOD | Mod::LCTRLMOD;
        assert!(combined.contains(Mod::LSHIFTMOD), "contains shift");
        assert!(combined.intersects(Mod::LCTRLMOD), "intersects ctrl");
        assert!(!combined.contains(Mod::RALTMOD), "does not contain ralt");
        assert_eq!(format!("{}", Mod::LSHIFTMOD), "0001", "mod display");
        let mut mutable = Mod::NOMOD;
        mutable.insert(Mod::RSHIFTMOD);
        mutable.remove(Mod::RSHIFTMOD);
        assert!(mutable.is_empty(), "insert and remove");
    }
}
