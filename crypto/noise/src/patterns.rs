// Each pattern records its pre-messages, message token sequences and flags.

/// Pre_Token is a public-key pre-message token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pre_Token {
    /// res_s hashes the responder static public key.
    res_s,
    /// ini_s hashes the initiator static public key.
    ini_s,
}

/// Token is a handshake message token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Token {
    /// e is the Noise token 'e'.
    e,
    /// s is the Noise token 's'.
    s,
    /// ee is the Noise token 'ee'.
    ee,
    /// es is the Noise token 'es'.
    es,
    /// se is the Noise token 'se'.
    se,
    /// ss is the Noise token 'ss'.
    ss,
    /// psk is the Noise token 'psk'.
    psk,
}

/// Message_Pattern is the token layout of one Noise handshake pattern.
pub(crate) struct Message_Pattern {
    pub(crate) pre_messages: &'static [Pre_Token],
    pub(crate) messages: &'static [&'static [Token]],
    pub(crate) is_psk: bool,
    pub(crate) is_one_way: bool,
}

/// Handshake_Pattern is the list of currently supported Noise Handshake Patterns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Handshake_Pattern {
    /// Invalid is the Noise Invalid handshake pattern.
    Invalid,
    /// N is the Noise N handshake pattern.
    N,
    /// K is the Noise K handshake pattern.
    K,
    /// X is the Noise X handshake pattern.
    X,
    /// XX is the Noise XX handshake pattern.
    XX,
    /// NK is the Noise NK handshake pattern.
    NK,
    /// NN is the Noise NN handshake pattern.
    NN,
    /// KN is the Noise KN handshake pattern.
    KN,
    /// KK is the Noise KK handshake pattern.
    KK,
    /// NX is the Noise NX handshake pattern.
    NX,
    /// KX is the Noise KX handshake pattern.
    KX,
    /// XN is the Noise XN handshake pattern.
    XN,
    /// IN is the Noise IN handshake pattern.
    IN,
    /// XK is the Noise XK handshake pattern.
    XK,
    /// IK is the Noise IK handshake pattern.
    IK,
    /// IX is the Noise IX handshake pattern.
    IX,
    /// NK1 is the Noise NK1 handshake pattern.
    NK1,
    /// NX1 is the Noise NX1 handshake pattern.
    NX1,
    /// X1N is the Noise X1N handshake pattern.
    X1N,
    /// X1K is the Noise X1K handshake pattern.
    X1K,
    /// XK1 is the Noise XK1 handshake pattern.
    XK1,
    /// X1K1 is the Noise X1K1 handshake pattern.
    X1K1,
    /// X1X is the Noise X1X handshake pattern.
    X1X,
    /// XX1 is the Noise XX1 handshake pattern.
    XX1,
    /// X1X1 is the Noise X1X1 handshake pattern.
    X1X1,
    /// K1N is the Noise K1N handshake pattern.
    K1N,
    /// K1K is the Noise K1K handshake pattern.
    K1K,
    /// KK1 is the Noise KK1 handshake pattern.
    KK1,
    /// K1K1 is the Noise K1K1 handshake pattern.
    K1K1,
    /// K1X is the Noise K1X handshake pattern.
    K1X,
    /// KX1 is the Noise KX1 handshake pattern.
    KX1,
    /// K1X1 is the Noise K1X1 handshake pattern.
    K1X1,
    /// I1N is the Noise I1N handshake pattern.
    I1N,
    /// I1K is the Noise I1K handshake pattern.
    I1K,
    /// IK1 is the Noise IK1 handshake pattern.
    IK1,
    /// I1K1 is the Noise I1K1 handshake pattern.
    I1K1,
    /// I1X is the Noise I1X handshake pattern.
    I1X,
    /// IX1 is the Noise IX1 handshake pattern.
    IX1,
    /// I1X1 is the Noise I1X1 handshake pattern.
    I1X1,
    /// Npsk0 is the Noise Npsk0 handshake pattern.
    Npsk0,
    /// Kpsk0 is the Noise Kpsk0 handshake pattern.
    Kpsk0,
    /// Xpsk1 is the Noise Xpsk1 handshake pattern.
    Xpsk1,
    /// NNpsk0 is the Noise NNpsk0 handshake pattern.
    NNpsk0,
    /// NNpsk2 is the Noise NNpsk2 handshake pattern.
    NNpsk2,
    /// NKpsk0 is the Noise NKpsk0 handshake pattern.
    NKpsk0,
    /// NKpsk2 is the Noise NKpsk2 handshake pattern.
    NKpsk2,
    /// NXpsk2 is the Noise NXpsk2 handshake pattern.
    NXpsk2,
    /// XNpsk3 is the Noise XNpsk3 handshake pattern.
    XNpsk3,
    /// XKpsk3 is the Noise XKpsk3 handshake pattern.
    XKpsk3,
    /// XXpsk3 is the Noise XXpsk3 handshake pattern.
    XXpsk3,
    /// KNpsk0 is the Noise KNpsk0 handshake pattern.
    KNpsk0,
    /// KNpsk2 is the Noise KNpsk2 handshake pattern.
    KNpsk2,
    /// KKpsk0 is the Noise KKpsk0 handshake pattern.
    KKpsk0,
    /// KKpsk2 is the Noise KKpsk2 handshake pattern.
    KKpsk2,
    /// KXpsk2 is the Noise KXpsk2 handshake pattern.
    KXpsk2,
    /// INpsk1 is the Noise INpsk1 handshake pattern.
    INpsk1,
    /// INpsk2 is the Noise INpsk2 handshake pattern.
    INpsk2,
    /// IKpsk1 is the Noise IKpsk1 handshake pattern.
    IKpsk1,
    /// IKpsk2 is the Noise IKpsk2 handshake pattern.
    IKpsk2,
    /// IXpsk2 is the Noise IXpsk2 handshake pattern.
    IXpsk2,
}

pub(crate) const NUM_HANDSHAKE_PATTERNS: usize = 60;

pub(crate) static HANDSHAKE_PATTERNS: [Option<&'static Message_Pattern>; NUM_HANDSHAKE_PATTERNS] = [
    None,
    Some(&PATTERN_N),
    Some(&PATTERN_K),
    Some(&PATTERN_X),
    Some(&PATTERN_XX),
    Some(&PATTERN_NK),
    Some(&PATTERN_NN),
    Some(&PATTERN_KN),
    Some(&PATTERN_KK),
    Some(&PATTERN_NX),
    Some(&PATTERN_KX),
    Some(&PATTERN_XN),
    Some(&PATTERN_IN),
    Some(&PATTERN_XK),
    Some(&PATTERN_IK),
    Some(&PATTERN_IX),
    Some(&PATTERN_NK1),
    Some(&PATTERN_NX1),
    Some(&PATTERN_X1N),
    Some(&PATTERN_X1K),
    Some(&PATTERN_XK1),
    Some(&PATTERN_X1K1),
    Some(&PATTERN_X1X),
    Some(&PATTERN_XX1),
    Some(&PATTERN_X1X1),
    Some(&PATTERN_K1N),
    Some(&PATTERN_K1K),
    Some(&PATTERN_KK1),
    Some(&PATTERN_K1K1),
    Some(&PATTERN_K1X),
    Some(&PATTERN_KX1),
    Some(&PATTERN_K1X1),
    Some(&PATTERN_I1N),
    Some(&PATTERN_I1K),
    Some(&PATTERN_IK1),
    Some(&PATTERN_I1K1),
    Some(&PATTERN_I1X),
    Some(&PATTERN_IX1),
    Some(&PATTERN_I1X1),
    Some(&PATTERN_Npsk0),
    Some(&PATTERN_Kpsk0),
    Some(&PATTERN_Xpsk1),
    Some(&PATTERN_NNpsk0),
    Some(&PATTERN_NNpsk2),
    Some(&PATTERN_NKpsk0),
    Some(&PATTERN_NKpsk2),
    Some(&PATTERN_NXpsk2),
    Some(&PATTERN_XNpsk3),
    Some(&PATTERN_XKpsk3),
    Some(&PATTERN_XXpsk3),
    Some(&PATTERN_KNpsk0),
    Some(&PATTERN_KNpsk2),
    Some(&PATTERN_KKpsk0),
    Some(&PATTERN_KKpsk2),
    Some(&PATTERN_KXpsk2),
    Some(&PATTERN_INpsk1),
    Some(&PATTERN_INpsk2),
    Some(&PATTERN_IKpsk1),
    Some(&PATTERN_IKpsk2),
    Some(&PATTERN_IXpsk2),
];

const PATTERN_N: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[&[Token::e, Token::es]],
    is_psk: false,
    is_one_way: true,
};

const PATTERN_K: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s, Pre_Token::res_s],
    messages: &[&[Token::e, Token::es, Token::ss]],
    is_psk: false,
    is_one_way: true,
};

const PATTERN_X: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[&[Token::e, Token::es, Token::s, Token::ss]],
    is_psk: false,
    is_one_way: true,
};

const PATTERN_XX: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::s, Token::es],
        &[Token::s, Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_NK: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[&[Token::e, Token::es], &[Token::e, Token::ee]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_NN: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[&[Token::e], &[Token::e, Token::ee]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_KN: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[&[Token::e], &[Token::e, Token::ee, Token::se]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_KK: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s, Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es, Token::ss],
        &[Token::e, Token::ee, Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_NX: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[&[Token::e], &[Token::e, Token::ee, Token::s, Token::es]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_KX: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::se, Token::s, Token::es],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_XN: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[&[Token::e], &[Token::e, Token::ee], &[Token::s, Token::se]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_IN: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[&[Token::e, Token::s], &[Token::e, Token::ee, Token::se]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_XK: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es],
        &[Token::e, Token::ee],
        &[Token::s, Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_IK: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es, Token::s, Token::ss],
        &[Token::e, Token::ee, Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_IX: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e, Token::s],
        &[Token::e, Token::ee, Token::se, Token::s, Token::es],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_NK1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[&[Token::e], &[Token::e, Token::ee, Token::es]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_NX1: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[&[Token::e], &[Token::e, Token::ee, Token::s], &[Token::es]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_X1N: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee],
        &[Token::s],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_X1K: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es],
        &[Token::e, Token::ee],
        &[Token::s],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_XK1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::es],
        &[Token::s, Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_X1K1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::es],
        &[Token::s],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_X1X: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::s, Token::es],
        &[Token::s],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_XX1: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::s],
        &[Token::es, Token::s, Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_X1X1: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::s],
        &[Token::es, Token::s],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_K1N: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[&[Token::e], &[Token::e, Token::ee], &[Token::se]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_K1K: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s, Pre_Token::res_s],
    messages: &[&[Token::e, Token::es], &[Token::e, Token::ee], &[Token::se]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_KK1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s, Pre_Token::res_s],
    messages: &[&[Token::e], &[Token::e, Token::ee, Token::se, Token::es]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_K1K1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s, Pre_Token::res_s],
    messages: &[&[Token::e], &[Token::e, Token::ee, Token::es], &[Token::se]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_K1X: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::s, Token::es],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_KX1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::se, Token::s],
        &[Token::es],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_K1X1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::s],
        &[Token::se, Token::es],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_I1N: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[&[Token::e, Token::s], &[Token::e, Token::ee], &[Token::se]],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_I1K: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es, Token::s],
        &[Token::e, Token::ee],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_IK1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::s],
        &[Token::e, Token::ee, Token::se, Token::es],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_I1K1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::s],
        &[Token::e, Token::ee, Token::es],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_I1X: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e, Token::s],
        &[Token::e, Token::ee, Token::s, Token::es],
        &[Token::se],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_IX1: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e, Token::s],
        &[Token::e, Token::ee, Token::se, Token::s],
        &[Token::es],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_I1X1: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e, Token::s],
        &[Token::e, Token::ee, Token::s],
        &[Token::se, Token::es],
    ],
    is_psk: false,
    is_one_way: false,
};

const PATTERN_Npsk0: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[&[Token::psk, Token::e, Token::es]],
    is_psk: true,
    is_one_way: true,
};

const PATTERN_Kpsk0: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s, Pre_Token::res_s],
    messages: &[&[Token::psk, Token::e, Token::es, Token::ss]],
    is_psk: true,
    is_one_way: true,
};

const PATTERN_Xpsk1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[&[Token::e, Token::es, Token::s, Token::ss, Token::psk]],
    is_psk: true,
    is_one_way: true,
};

const PATTERN_NNpsk0: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[&[Token::psk, Token::e], &[Token::e, Token::ee]],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_NNpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[&[Token::e], &[Token::e, Token::ee, Token::psk]],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_NKpsk0: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[&[Token::psk, Token::e, Token::es], &[Token::e, Token::ee]],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_NKpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[&[Token::e, Token::es], &[Token::e, Token::ee, Token::psk]],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_NXpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::s, Token::es, Token::psk],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_XNpsk3: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee],
        &[Token::s, Token::se, Token::psk],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_XKpsk3: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es],
        &[Token::e, Token::ee],
        &[Token::s, Token::se, Token::psk],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_XXpsk3: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e],
        &[Token::e, Token::ee, Token::s, Token::es],
        &[Token::s, Token::se, Token::psk],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_KNpsk0: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[&[Token::psk, Token::e], &[Token::e, Token::ee, Token::se]],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_KNpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[&[Token::e], &[Token::e, Token::ee, Token::se, Token::psk]],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_KKpsk0: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s, Pre_Token::res_s],
    messages: &[
        &[Token::psk, Token::e, Token::es, Token::ss],
        &[Token::e, Token::ee, Token::se],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_KKpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s, Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es, Token::ss],
        &[Token::e, Token::ee, Token::se, Token::psk],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_KXpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::ini_s],
    messages: &[
        &[Token::e],
        &[
            Token::e,
            Token::ee,
            Token::se,
            Token::s,
            Token::es,
            Token::psk,
        ],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_INpsk1: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e, Token::s, Token::psk],
        &[Token::e, Token::ee, Token::se],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_INpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e, Token::s],
        &[Token::e, Token::ee, Token::se, Token::psk],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_IKpsk1: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es, Token::s, Token::ss, Token::psk],
        &[Token::e, Token::ee, Token::se],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_IKpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[Pre_Token::res_s],
    messages: &[
        &[Token::e, Token::es, Token::s, Token::ss],
        &[Token::e, Token::ee, Token::se, Token::psk],
    ],
    is_psk: true,
    is_one_way: false,
};

const PATTERN_IXpsk2: Message_Pattern = Message_Pattern {
    pre_messages: &[],
    messages: &[
        &[Token::e, Token::s],
        &[
            Token::e,
            Token::ee,
            Token::se,
            Token::s,
            Token::es,
            Token::psk,
        ],
    ],
    is_psk: true,
    is_one_way: false,
};

fn pattern_ref(pattern: Handshake_Pattern) -> &'static Message_Pattern {
    match HANDSHAKE_PATTERNS[pattern as usize] {
        Some(p) => {
            return p;
        }
        None => {
            panic!("crypto/noise: invalid handshake pattern");
        }
    }
}

fn pre_contains(tokens: &[Pre_Token], needle: Pre_Token) -> bool {
    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i] == needle {
            return true;
        }
        i += 1;
    }
    return false;
}

fn msg_contains(tokens: &[Token], needle: Token) -> bool {
    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i] == needle {
            return true;
        }
        i += 1;
    }
    return false;
}

/// pattern_requires_initiator_s returns whether the pattern requires the initiator's static key in the pre-messages (`pre`) or in handshake messages (`hs`).
pub fn pattern_requires_initiator_s(pattern: Handshake_Pattern) -> (bool, bool) {
    let p = pattern_ref(pattern);
    let mut pre = false;
    let mut hs = false;
    if pre_contains(p.pre_messages, Pre_Token::ini_s) {
        pre = true;
    }
    let mut i = 0usize;
    while i < p.messages.len() {
        if i & 1 == 0 && msg_contains(p.messages[i], Token::s) {
            hs = true;
            break;
        }
        i += 1;
    }
    return (pre, hs);
}

/// pattern_requires_responder_s returns whether the pattern requires the responder's static key in the pre-messages (`pre`) or in handshake messages (`hs`).
pub fn pattern_requires_responder_s(pattern: Handshake_Pattern) -> (bool, bool) {
    let p = pattern_ref(pattern);
    let mut pre = false;
    let mut hs = false;
    if pre_contains(p.pre_messages, Pre_Token::res_s) {
        pre = true;
    }
    let mut i = 0usize;
    while i < p.messages.len() {
        if i & 1 != 0 && msg_contains(p.messages[i], Token::s) {
            hs = true;
            break;
        }
        i += 1;
    }
    return (pre, hs);
}

/// pattern_is_psk returns true if the pattern is a PSK pattern.
pub fn pattern_is_psk(pattern: Handshake_Pattern) -> bool {
    return pattern_ref(pattern).is_psk;
}

/// pattern_is_one_way returns true if the pattern is a one-way pattern.
pub fn pattern_is_one_way(pattern: Handshake_Pattern) -> bool {
    return pattern_ref(pattern).is_one_way;
}

/// pattern_num_messages returns the number of handshake messages in the pattern.
pub fn pattern_num_messages(pattern: Handshake_Pattern) -> usize {
    return pattern_ref(pattern).messages.len();
}
