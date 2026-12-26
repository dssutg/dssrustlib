// All value rows, inverse rows, monotonicity sweeps, dispatch assertions and flux behaviour tests are preserved. Only the allocator/time/callback plumbing changed: std::time::Duration replaces core:time.Duration and callbacks are plain functions taking raw data pointers.

use crate::ease::Ease;
use crate::ease_inverse::ease_inverse;
use crate::flux::{
    flux_clear, flux_init, flux_stop, flux_to, flux_tween_time_left, flux_update, Flux_Map,
    Flux_Tween,
};
use crate::half::f16;
use crate::{ease, EaseFloat};

const GRID: [f64; 7] = [0.0625, 0.1875, 0.3125, 0.5, 0.6875, 0.8125, 0.9375];

struct Row {
    kind: Ease,
    want: [f64; 7],
}

const EASE_ROWS: [Row; 31] = [
    Row {
        kind: Ease::Linear,
        want: [
            f64::from_bits(0x3fb0000000000000),
            f64::from_bits(0x3fc8000000000000),
            f64::from_bits(0x3fd4000000000000),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe6000000000000),
            f64::from_bits(0x3fea000000000000),
            f64::from_bits(0x3fee000000000000),
        ],
    },
    Row {
        kind: Ease::Quadratic_In,
        want: [
            f64::from_bits(0x3f70000000000000),
            f64::from_bits(0x3fa2000000000000),
            f64::from_bits(0x3fb9000000000000),
            f64::from_bits(0x3fd0000000000000),
            f64::from_bits(0x3fde400000000000),
            f64::from_bits(0x3fe5200000000000),
            f64::from_bits(0x3fec200000000000),
        ],
    },
    Row {
        kind: Ease::Quadratic_Out,
        want: [
            f64::from_bits(0x3fbf000000000000),
            f64::from_bits(0x3fd5c00000000000),
            f64::from_bits(0x3fe0e00000000000),
            f64::from_bits(0x3fe8000000000000),
            f64::from_bits(0x3fece00000000000),
            f64::from_bits(0x3feee00000000000),
            f64::from_bits(0x3fefe00000000000),
        ],
    },
    Row {
        kind: Ease::Quadratic_In_Out,
        want: [
            f64::from_bits(0x3f80000000000000),
            f64::from_bits(0x3fb2000000000000),
            f64::from_bits(0x3fc9000000000000),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe9c00000000000),
            f64::from_bits(0x3fedc00000000000),
            f64::from_bits(0x3fefc00000000000),
        ],
    },
    Row {
        kind: Ease::Cubic_In,
        want: [
            f64::from_bits(0x3f30000000000000),
            f64::from_bits(0x3f7b000000000000),
            f64::from_bits(0x3f9f400000000000),
            f64::from_bits(0x3fc0000000000000),
            f64::from_bits(0x3fd4cc0000000000),
            f64::from_bits(0x3fe12a0000000000),
            f64::from_bits(0x3fea5e0000000000),
        ],
    },
    Row {
        kind: Ease::Cubic_Out,
        want: [
            f64::from_bits(0x3fc6880000000000),
            f64::from_bits(0x3fddac0000000000),
            f64::from_bits(0x3fe59a0000000000),
            f64::from_bits(0x3fec000000000000),
            f64::from_bits(0x3fef060000000000),
            f64::from_bits(0x3fefca0000000000),
            f64::from_bits(0x3feffe0000000000),
        ],
    },
    Row {
        kind: Ease::Cubic_In_Out,
        want: [
            f64::from_bits(0x3f50000000000000),
            f64::from_bits(0x3f9b000000000000),
            f64::from_bits(0x3fbf400000000000),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fec180000000000),
            f64::from_bits(0x3fef280000000000),
            f64::from_bits(0x3feff80000000000),
        ],
    },
    Row {
        kind: Ease::Quartic_In,
        want: [
            f64::from_bits(0x3ef0000000000000),
            f64::from_bits(0x3f54400000000000),
            f64::from_bits(0x3f83880000000000),
            f64::from_bits(0x3fb0000000000000),
            f64::from_bits(0x3fcc988000000000),
            f64::from_bits(0x3fdbe44000000000),
            f64::from_bits(0x3fe8b82000000000),
        ],
    },
    Row {
        kind: Ease::Quartic_Out,
        want: [
            f64::from_bits(0x3fcd1f8000000000),
            f64::from_bits(0x3fe20de000000000),
            f64::from_bits(0x3fe8d9e000000000),
            f64::from_bits(0x3fee000000000000),
            f64::from_bits(0x3fefb1e000000000),
            f64::from_bits(0x3feff5e000000000),
            f64::from_bits(0x3fefffe000000000),
        ],
    },
    Row {
        kind: Ease::Quartic_In_Out,
        want: [
            f64::from_bits(0x3f20000000000000),
            f64::from_bits(0x3f84400000000000),
            f64::from_bits(0x3fb3880000000000),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fed8f0000000000),
            f64::from_bits(0x3fefaf0000000000),
            f64::from_bits(0x3fefff0000000000),
        ],
    },
    Row {
        kind: Ease::Quintic_In,
        want: [
            f64::from_bits(0x3eb0000000000000),
            f64::from_bits(0x3f2e600000000000),
            f64::from_bits(0x3f686a0000000000),
            f64::from_bits(0x3fa0000000000000),
            f64::from_bits(0x3fc3a8d800000000),
            f64::from_bits(0x3fd6a97400000000),
            f64::from_bits(0x3fe72c9e00000000),
        ],
    },
    Row {
        kind: Ease::Quintic_Out,
        want: [
            f64::from_bits(0x3fd1a6c400000000),
            f64::from_bits(0x3fe4ab4600000000),
            f64::from_bits(0x3feb15ca00000000),
            f64::from_bits(0x3fef000000000000),
            f64::from_bits(0x3fefe79600000000),
            f64::from_bits(0x3feffe1a00000000),
            f64::from_bits(0x3feffffe00000000),
        ],
    },
    Row {
        kind: Ease::Quintic_In_Out,
        want: [
            f64::from_bits(0x3ef0000000000000),
            f64::from_bits(0x3f6e600000000000),
            f64::from_bits(0x3fa86a0000000000),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fee796000000000),
            f64::from_bits(0x3fefe1a000000000),
            f64::from_bits(0x3fefffe000000000),
        ],
    },
    Row {
        kind: Ease::Sine_In,
        want: [
            f64::from_bits(0x3f73b92e176d6d31),
            f64::from_bits(0x3fa60bea939d225a),
            f64::from_bits(0x3fbe3a6873fa1279),
            f64::from_bits(0x3fd2bec333018867),
            f64::from_bits(0x3fe0ea5163fc84e2),
            f64::from_bits(0x3fe6b5fce895307d),
            f64::from_bits(0x3fecdd0b287ac97b),
        ],
    },
    Row {
        kind: Ease::Sine_Out,
        want: [
            f64::from_bits(0x3fb917a6bc29b42c),
            f64::from_bits(0x3fd294062ed59f06),
            f64::from_bits(0x3fde2b5d3806f63b),
            f64::from_bits(0x3fe6a09e667f3bcd),
            f64::from_bits(0x3fec38b2f180bdb1),
            f64::from_bits(0x3fee9f4156c62dda),
            f64::from_bits(0x3fefd88da3d12526),
        ],
    },
    Row {
        kind: Ease::Sine_In_Out,
        want: [
            f64::from_bits(0x3f83ad06011469fb),
            f64::from_bits(0x3fb592675bc57974),
            f64::from_bits(0x3fcc71898ca32e6f),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe8e39d9cd73464),
            f64::from_bits(0x3fed4db3148750d2),
            f64::from_bits(0x3fefb14be7fbae58),
        ],
    },
    Row {
        kind: Ease::Circular_In,
        want: [
            f64::from_bits(0x3f6004020140e0a9),
            f64::from_bits(0x3f92293a5b119e6a),
            f64::from_bits(0x3fa9a4612145c722),
            f64::from_bits(0x3fc126145e9ecd56),
            f64::from_bits(0x3fd18631f60909b9),
            f64::from_bits(0x3fdab0c38ba65a35),
            f64::from_bits(0x3fe4dd4dfd4b9f1e),
        ],
    },
    Row {
        kind: Ease::Circular_Out,
        want: [
            f64::from_bits(0x3fd645640568c1c3),
            f64::from_bits(0x3fe2a79e3a2cd2e6),
            f64::from_bits(0x3fe73ce704fb7b23),
            f64::from_bits(0x3febb67ae8584caa),
            f64::from_bits(0x3fee65b9edeba38e),
            f64::from_bits(0x3fef6eb62d27730d),
            f64::from_bits(0x3fefeffbfdfebf1f),
        ],
    },
    Row {
        kind: Ease::Circular_In_Out,
        want: [
            f64::from_bits(0x3f70102050e2a85b),
            f64::from_bits(0x3fa2ae8082a8f140),
            f64::from_bits(0x3fbc147cfa94b1d8),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fec7d7060ad69c5),
            f64::from_bits(0x3feed517f7d570ec),
            f64::from_bits(0x3fefdfdfbf5e3aaf),
        ],
    },
    Row {
        kind: Ease::Exponential_In,
        want: [
            f64::from_bits(0x3f58ace5422aa0db),
            f64::from_bits(0x3f6d5818dcfba487),
            f64::from_bits(0x3f8172b83c7d517b),
            f64::from_bits(0x3fa0000000000000),
            f64::from_bits(0x3fbd5818dcfba487),
            f64::from_bits(0x3fd172b83c7d517b),
            f64::from_bits(0x3fe4bfdad5362a27),
        ],
    },
    Row {
        kind: Ease::Exponential_Out,
        want: [
            f64::from_bits(0x3fd6804a5593abb2),
            f64::from_bits(0x3fe746a3e1c15743),
            f64::from_bits(0x3fec54fce4608b6f),
            f64::from_bits(0x3fef000000000000),
            f64::from_bits(0x3fefba351f0e0aba),
            f64::from_bits(0x3fefe2a7e723045b),
            f64::from_bits(0x3feff3a98d5eeab0),
        ],
    },
    Row {
        kind: Ease::Exponential_In_Out,
        want: [
            f64::from_bits(0x3f5306fe0a31b715),
            f64::from_bits(0x3f7ae89f995ad3ad),
            f64::from_bits(0x3fa306fe0a31b715),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3feecf901f5ce48f),
            f64::from_bits(0x3fefca2ec0cd4a59),
            f64::from_bits(0x3feff67c80fae724),
        ],
    },
    Row {
        kind: Ease::Elastic_In,
        want: [
            f64::from_bits(0x3f579ce46343e24b),
            f64::from_bits(0xbf629d9fbc1d2375),
            f64::from_bits(0x3f4b5d0a9ac3a643),
            f64::from_bits(0xbf96a09e667f3bcd),
            f64::from_bits(0x3fbd33eca04d7fc7),
            f64::from_bits(0xbfcaf9a45a0acea2),
            f64::from_bits(0x3fc817ccdcbfd1d6),
        ],
    },
    Row {
        kind: Ease::Elastic_Out,
        want: [
            f64::from_bits(0x3fe9fa0cc8d00b8a),
            f64::from_bits(0x3ff35f348b4159d4),
            f64::from_bits(0x3fec59826bf65007),
            f64::from_bits(0x3ff05a827999fcef),
            f64::from_bits(0x3feff928bd594f16),
            f64::from_bits(0x3ff0094ecfde0e92),
            f64::from_bits(0x3feff4318dce5e0f),
        ],
    },
    Row {
        kind: Ease::Elastic_In_Out,
        want: [
            f64::from_bits(0x3f45245b50d4b41e),
            f64::from_bits(0x3f7a6442ade788c6),
            f64::from_bits(0x3f7db2448929e670),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fefc49b76edac33),
            f64::from_bits(0x3fefcb377aa430ee),
            f64::from_bits(0x3feffab6e92bcad3),
        ],
    },
    Row {
        kind: Ease::Back_In,
        want: [
            f64::from_bits(0xbf8878b83c69a60b),
            f64::from_bits(0xbfb8fad8d6859d2d),
            f64::from_bits(0xbfcd5a3fb3524a0c),
            f64::from_bits(0xbfd8000000000000),
            f64::from_bits(0xbfcf9358f0e83c80),
            f64::from_bits(0x3fb5c0ff091256e9),
            f64::from_bits(0x3fe483b4d1d73d15),
        ],
    },
    Row {
        kind: Ease::Back_Out,
        want: [
            f64::from_bits(0x3fd6f8965c5185d5),
            f64::from_bits(0x3fed47e01eddb523),
            f64::from_bits(0x3ff3f26b1e1d0790),
            f64::from_bits(0x3ff6000000000000),
            f64::from_bits(0x3ff3ab47f66a4941),
            f64::from_bits(0x3ff18fad8d6859d3),
            f64::from_bits(0x3ff030f17078d34c),
        ],
    },
    Row {
        kind: Ease::Back_In_Out,
        want: [
            f64::from_bits(0xbf977de2a6aea963),
            f64::from_bits(0xbfc2cc50db65e9f5),
            f64::from_bits(0xbfc55486c2ff3098),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3ff2aa90d85fe613),
            f64::from_bits(0x3ff2598a1b6cbd3f),
            f64::from_bits(0x3ff05df78a9abaa6),
        ],
    },
    Row {
        kind: Ease::Bounce_In,
        want: [
            f64::from_bits(0x3f99eb851eb851ec),
            f64::from_bits(0x3fb7093805ac5243),
            f64::from_bits(0x3fbdeccccccccccd),
            f64::from_bits(0x3fd2000000000000),
            f64::from_bits(0x3fd0bc0000000000),
            f64::from_bits(0x3fe77e0000000000),
            f64::from_bits(0x3fef0e0000000000),
        ],
    },
    Row {
        kind: Ease::Bounce_Out,
        want: [
            f64::from_bits(0x3f9e400000000000),
            f64::from_bits(0x3fd1040000000000),
            f64::from_bits(0x3fe7a20000000000),
            f64::from_bits(0x3fe7000000000000),
            f64::from_bits(0x3fec426666666666),
            f64::from_bits(0x3fed1ed8ff4a75b8),
            f64::from_bits(0x3fef30a3d70a3d71),
        ],
    },
    Row {
        kind: Ease::Bounce_In_Out,
        want: [
            f64::from_bits(0x3f96d10e0a7ecb62),
            f64::from_bits(0x3fbf0ccccccccccd),
            f64::from_bits(0x3f9299999999999a),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fef6b3333333333),
            f64::from_bits(0x3fec1e6666666666),
            f64::from_bits(0x3fef49778fac09a5),
        ],
    },
];

const INVERSE_ROWS: [Row; 22] = [
    Row {
        kind: Ease::Linear,
        want: [
            f64::from_bits(0x3fb0000000000000),
            f64::from_bits(0x3fc8000000000000),
            f64::from_bits(0x3fd4000000000000),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe6000000000000),
            f64::from_bits(0x3fea000000000000),
            f64::from_bits(0x3fee000000000000),
        ],
    },
    Row {
        kind: Ease::Quadratic_In,
        want: [
            f64::from_bits(0x3fd0000000000000),
            f64::from_bits(0x3fdbb67ae8584caa),
            f64::from_bits(0x3fe1e3779b97f4a8),
            f64::from_bits(0x3fe6a09e667f3bcd),
            f64::from_bits(0x3fea887293fd6f34),
            f64::from_bits(0x3fecd82b446159f3),
            f64::from_bits(0x3feefbdeb14f4eda),
        ],
    },
    Row {
        kind: Ease::Quadratic_Out,
        want: [
            f64::from_bits(0x3fa04214eb0b1265),
            f64::from_bits(0x3fb93ea5dcf53065),
            f64::from_bits(0x3fc5de35b00a4330),
            f64::from_bits(0x3fd2bec333018867),
            f64::from_bits(0x3fdc3910c8d016b0),
            f64::from_bits(0x3fe224c28bd3d9ab),
            f64::from_bits(0x3fe8000000000000),
        ],
    },
    Row {
        kind: Ease::Quadratic_In_Out,
        want: [
            f64::from_bits(0x3fc6a09e667f3bcd),
            f64::from_bits(0x3fd3988e1409212e),
            f64::from_bits(0x3fd94c583ada5b53),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe359d3e292d257),
            f64::from_bits(0x3fe633b8f5fb6f69),
            f64::from_bits(0x3fea57d86660310d),
        ],
    },
    Row {
        kind: Ease::Cubic_In,
        want: [
            f64::from_bits(0x3fd965fea53d6e3d),
            f64::from_bits(0x3fe250bfe1b082f5),
            f64::from_bits(0x3fe5b7209557b0ee),
            f64::from_bits(0x3fe965fea53d6e3d),
            f64::from_bits(0x3fec3e27449db536),
            f64::from_bits(0x3feddc2ecf33e1b5),
            f64::from_bits(0x3fef51a62037e955),
        ],
    },
    Row {
        kind: Ease::Cubic_Out,
        want: [
            f64::from_bits(0x3f95cb3bf902d554),
            f64::from_bits(0x3fb11e898660f257),
            f64::from_bits(0x3fbe0ec5db12564f),
            f64::from_bits(0x3fca68056b0a470e),
            f64::from_bits(0x3fd491bed5509e25),
            f64::from_bits(0x3fdb5e803c9efa16),
            f64::from_bits(0x3fe34d00ad6148e2),
        ],
    },
    Row {
        kind: Ease::Cubic_In_Out,
        want: [
            f64::from_bits(0x3fd0000000000000),
            f64::from_bits(0x3fd7137449123ef6),
            f64::from_bits(0x3fdb5c0fbcfec4d4),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe251f821809d96),
            f64::from_bits(0x3fe47645db76e085),
            f64::from_bits(0x3fe8000000000000),
        ],
    },
    Row {
        kind: Ease::Quartic_In,
        want: [
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe50ea39fcbf166),
            f64::from_bits(0x3fe7ecf2d7f7566e),
            f64::from_bits(0x3feae89f995ad3ad),
            f64::from_bits(0x3fed2378f80be1d9),
            f64::from_bits(0x3fee619a6f92fd8c),
            f64::from_bits(0x3fef7ce2bccf3689),
        ],
    },
    Row {
        kind: Ease::Quartic_Out,
        want: [
            f64::from_bits(0x3f9063a866192ed5),
            f64::from_bits(0x3fa9e65906d02740),
            f64::from_bits(0x3fb6e4383fa0f134),
            f64::from_bits(0x3fc45d819a94b14b),
            f64::from_bits(0x3fd0261a50115324),
            f64::from_bits(0x3fd5e2b8c0681d33),
            f64::from_bits(0x3fe0000000000000),
        ],
    },
    Row {
        kind: Ease::Quartic_In_Out,
        want: [
            f64::from_bits(0x3fd306fe0a31b715),
            f64::from_bits(0x3fd90a9620ee37f6),
            f64::from_bits(0x3fdc73d51c54470e),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe1c61571d5dc79),
            f64::from_bits(0x3fe37ab4ef88e405),
            f64::from_bits(0x3fe67c80fae72475),
        ],
    },
    Row {
        kind: Ease::Quintic_In,
        want: [
            f64::from_bits(0x3fe2611186bae675),
            f64::from_bits(0x3fe6e53fd5cef2aa),
            f64::from_bits(0x3fe95bb8f6d46052),
            f64::from_bits(0x3febdb8cdadbe120),
            f64::from_bits(0x3fedb08a65ca9787),
            f64::from_bits(0x3feeb2c54cea8893),
            f64::from_bits(0x3fef96f088f80944),
        ],
    },
    Row {
        kind: Ease::Quintic_Out,
        want: [
            f64::from_bits(0x3f8a43ddc1fdaee7),
            f64::from_bits(0x3fa4d3ab315776ce),
            f64::from_bits(0x3fb27bacd1ab43cb),
            f64::from_bits(0x3fc091cc94907b7f),
            f64::from_bits(0x3fca911c24ae7eb6),
            f64::from_bits(0x3fd2358054621aad),
            f64::from_bits(0x3fdb3ddcf28a3317),
        ],
    },
    Row {
        kind: Ease::Quintic_In_Out,
        want: [
            f64::from_bits(0x3fd51cb453b9536c),
            f64::from_bits(0x3fda4cceb7e84435),
            f64::from_bits(0x3fdd2107ee043ebf),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe16f7c08fde0a0),
            f64::from_bits(0x3fe2d998a40bdde5),
            f64::from_bits(0x3fe571a5d623564a),
        ],
    },
    Row {
        kind: Ease::Sine_In,
        want: [
            f64::from_bits(0x3fccf65aef5bb0e9),
            f64::from_bits(0x3fd95b89ef63a29b),
            f64::from_bits(0x3fe08eac8ba44167),
            f64::from_bits(0x3fe5555555555555),
            f64::from_bits(0x3fe9867d401eb24a),
            f64::from_bits(0x3fec28547200bd60),
            f64::from_bits(0x3feeb9d68d76c2da),
        ],
    },
    Row {
        kind: Ease::Sine_Out,
        want: [
            f64::from_bits(0x3fa462972893d260),
            f64::from_bits(0x3fbebd5c6ffa1501),
            f64::from_bits(0x3fc9e60aff8536d7),
            f64::from_bits(0x3fd5555555555555),
            f64::from_bits(0x3fdee2a6e8b77d33),
            f64::from_bits(0x3fe3523b084e2eb3),
            f64::from_bits(0x3fe8c269442913c6),
        ],
    },
    Row {
        kind: Ease::Sine_In_Out,
        want: [
            f64::from_bits(0x3fc49719f07a5377),
            f64::from_bits(0x3fd23f0fb3d19b8b),
            f64::from_bits(0x3fd82b4c5074a21b),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe3ea59d7c5aef3),
            f64::from_bits(0x3fe6e0782617323b),
            f64::from_bits(0x3feada3983e16b22),
        ],
    },
    Row {
        kind: Ease::Circular_In,
        want: [
            f64::from_bits(0x3fd645640568c1c3),
            f64::from_bits(0x3fe2a79e3a2cd2e6),
            f64::from_bits(0x3fe73ce704fb7b23),
            f64::from_bits(0x3febb67ae8584caa),
            f64::from_bits(0x3fee65b9edeba38e),
            f64::from_bits(0x3fef6eb62d27730d),
            f64::from_bits(0x3fefeffbfdfebf1f),
        ],
    },
    Row {
        kind: Ease::Circular_Out,
        want: [
            f64::from_bits(0x3f6004020140e0a9),
            f64::from_bits(0x3f92293a5b119e6a),
            f64::from_bits(0x3fa9a4612145c722),
            f64::from_bits(0x3fc126145e9ecd56),
            f64::from_bits(0x3fd18631f60909b9),
            f64::from_bits(0x3fdab0c38ba65a35),
            f64::from_bits(0x3fe4dd4dfd4b9f1e),
        ],
    },
    Row {
        kind: Ease::Circular_In_Out,
        want: [
            f64::from_bits(0x3fcefbdeb14f4eda),
            f64::from_bits(0x3fd8fae0c15ad38a),
            f64::from_bits(0x3fddaa2fefaae1d8),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe12ae8082a8f14),
            f64::from_bits(0x3fe3828f9f52963b),
            f64::from_bits(0x3fe8410853ac2c4a),
        ],
    },
    Row {
        kind: Ease::Exponential_In,
        want: [
            f64::from_bits(0x3fe3333333333333),
            f64::from_bits(0x3fe84599ed865915),
            f64::from_bits(0x3feaa152d0970e2d),
            f64::from_bits(0x3feccccccccccccd),
            f64::from_bits(0x3fee452a98028bb4),
            f64::from_bits(0x3fef0a99a7d3f414),
            f64::from_bits(0x3fefb3b98aea340f),
        ],
    },
    Row {
        kind: Ease::Exponential_Out,
        want: [
            f64::from_bits(0x3f83119d4572fc3d),
            f64::from_bits(0x3f9eaccb05817d74),
            f64::from_bits(0x3fabad567fd744c1),
            f64::from_bits(0x3fb999999999999a),
            f64::from_bits(0x3fc57ab4bda3c74b),
            f64::from_bits(0x3fcee99849e69bac),
            f64::from_bits(0x3fd999999999999a),
        ],
    },
    Row {
        kind: Ease::Exponential_In_Out,
        want: [
            f64::from_bits(0x3fd6666666666666),
            f64::from_bits(0x3fdb78cd20b98c48),
            f64::from_bits(0x3fddd48603ca4161),
            f64::from_bits(0x3fe0000000000000),
            f64::from_bits(0x3fe115bcfe1adf50),
            f64::from_bits(0x3fe243996fa339dc),
            f64::from_bits(0x3fe4cccccccccccd),
        ],
    },
];

fn check_rows_f64(rows: &[Row], inverse: bool, tolerance: f64) {
    for i in 0..rows.len() {
        let row = &rows[i];
        for j in 0..GRID.len() {
            let p: f64 = GRID[j];
            let got: f64;
            if inverse {
                got = ease_inverse(row.kind, p);
            } else {
                got = ease(row.kind, p);
            }
            assert!(
                (got - row.want[j]).abs() <= tolerance,
                "{:?}{}({}) = {}, want {}",
                row.kind,
                if inverse { "_inverse" } else { "" },
                p,
                got,
                row.want[j]
            );
        }
    }
    return;
}

fn check_rows_f32(rows: &[Row], inverse: bool, tolerance: f64) {
    for i in 0..rows.len() {
        let row = &rows[i];
        for j in 0..GRID.len() {
            let p: f32 = GRID[j] as f32;
            let got: f64;
            if inverse {
                got = ease_inverse(row.kind, p) as f64;
            } else {
                got = ease(row.kind, p) as f64;
            }
            assert!(
                (got - row.want[j]).abs() <= tolerance,
                "f32 {:?}{}({}) = {}, want {}",
                row.kind,
                if inverse { "_inverse" } else { "" },
                p,
                got,
                row.want[j]
            );
        }
    }
    return;
}

fn check_rows_f16(rows: &[Row], inverse: bool, tolerance: f64) {
    for i in 0..rows.len() {
        let row = &rows[i];
        for j in 0..GRID.len() {
            let p: f16 = f16::from_f64(GRID[j]);
            let got: f64;
            if inverse {
                got = ease_inverse(row.kind, p).to_f64();
            } else {
                got = ease(row.kind, p).to_f64();
            }
            assert!(
                (got - row.want[j]).abs() <= tolerance,
                "f16 {:?}{}({}) = {}, want {}",
                row.kind,
                if inverse { "_inverse" } else { "" },
                GRID[j],
                got,
                row.want[j]
            );
        }
    }
    return;
}

#[test]
fn test_ease_values() {
    check_rows_f64(&EASE_ROWS, false, 1.0 / ((1u64 << 48) as f64));
    check_rows_f32(&EASE_ROWS, false, 1.0 / ((1u64 << 23) as f64));
    check_rows_f16(&EASE_ROWS, false, 1.0 / ((1u64 << 10) as f64));
    return;
}

#[test]
fn test_ease_inverse_values() {
    check_rows_f64(&INVERSE_ROWS, true, 1.0 / ((1u64 << 48) as f64));
    check_rows_f32(&INVERSE_ROWS, true, 1.0 / ((1u64 << 23) as f64));
    check_rows_f16(&INVERSE_ROWS, true, 1.0 / ((1u64 << 10) as f64));
    return;
}

fn monotonic<T: EaseFloat>(kind: Ease, p: T, prev: &mut [T; 2]) -> bool {
    let y: T = ease(kind, p);
    let ok: bool = prev[0].to_f64() <= y.to_f64() && y.to_f64() <= 1.0;
    assert!(
        ok,
        "{:?}({}) = {}, after {}",
        kind,
        p.to_f64(),
        y.to_f64(),
        prev[0].to_f64()
    );
    prev[0] = y;
    let pf: f64 = p.to_f64();
    if pf == 0.0 || pf == 1.0 {
        return ok;
    }
    let x: T = ease_inverse(kind, p);
    let ok_inverse: bool = prev[1].to_f64() <= x.to_f64();
    assert!(
        ok_inverse,
        "{:?}_inverse({}) = {}, after {}",
        kind,
        p.to_f64(),
        x.to_f64(),
        prev[1].to_f64()
    );
    prev[1] = x;
    return ok && ok_inverse;
}

const MONOTONIC: [Ease; 21] = [
    Ease::Linear,
    Ease::Quadratic_In,
    Ease::Quadratic_Out,
    Ease::Quadratic_In_Out,
    Ease::Cubic_In,
    Ease::Cubic_Out,
    Ease::Cubic_In_Out,
    Ease::Quartic_In,
    Ease::Quartic_Out,
    Ease::Quartic_In_Out,
    Ease::Quintic_In,
    Ease::Quintic_Out,
    Ease::Quintic_In_Out,
    Ease::Sine_In,
    Ease::Sine_Out,
    Ease::Sine_In_Out,
    Ease::Circular_In,
    Ease::Circular_Out,
    Ease::Circular_In_Out,
    Ease::Exponential_In,
    Ease::Exponential_Out,
];

#[test]
fn test_monotonic() {
    let steps: i32 = 1 << 16;
    for k in 0..MONOTONIC.len() {
        let kind: Ease = MONOTONIC[k];
        let mut prev16 = [f16::ZERO, f16::MIN];
        for bits in 0u16..=0x3c00 {
            let p: f16 = f16::from_bits(bits);
            if !monotonic(kind, p, &mut prev16) {
                break;
            }
        }
        let mut prev32 = [0.0f32, f32::MIN];
        for i in 0..=steps {
            let p: f32 = (i as f32) / (steps as f32);
            if !monotonic(kind, p, &mut prev32) {
                break;
            }
        }
        let mut prev64 = [0.0f64, f64::MIN];
        for i in 0..=steps {
            let p: f64 = (i as f64) / (steps as f64);
            if !monotonic(kind, p, &mut prev64) {
                break;
            }
        }
    }
    return;
}

struct Procs {
    kind: Ease,
    forward: fn(f64) -> f64,
    inverse: Option<fn(f64) -> f64>,
}

fn q_in(x: f64) -> f64 {
    return crate::quadratic_in(x);
}
fn q_out(x: f64) -> f64 {
    return crate::quadratic_out(x);
}
fn q_in_out(x: f64) -> f64 {
    return crate::quadratic_in_out(x);
}
fn c_in(x: f64) -> f64 {
    return crate::cubic_in(x);
}
fn c_out(x: f64) -> f64 {
    return crate::cubic_out(x);
}
fn c_in_out(x: f64) -> f64 {
    return crate::cubic_in_out(x);
}
fn qu_in(x: f64) -> f64 {
    return crate::quartic_in(x);
}
fn qu_out(x: f64) -> f64 {
    return crate::quartic_out(x);
}
fn qu_in_out(x: f64) -> f64 {
    return crate::quartic_in_out(x);
}
fn qi_in(x: f64) -> f64 {
    return crate::quintic_in(x);
}
fn qi_out(x: f64) -> f64 {
    return crate::quintic_out(x);
}
fn qi_in_out(x: f64) -> f64 {
    return crate::quintic_in_out(x);
}
fn s_in(x: f64) -> f64 {
    return crate::sine_in(x);
}
fn s_out(x: f64) -> f64 {
    return crate::sine_out(x);
}
fn s_in_out(x: f64) -> f64 {
    return crate::sine_in_out(x);
}
fn ci_in(x: f64) -> f64 {
    return crate::circular_in(x);
}
fn ci_out(x: f64) -> f64 {
    return crate::circular_out(x);
}
fn ci_in_out(x: f64) -> f64 {
    return crate::circular_in_out(x);
}
fn e_in(x: f64) -> f64 {
    return crate::exponential_in(x);
}
fn e_out(x: f64) -> f64 {
    return crate::exponential_out(x);
}
fn e_in_out(x: f64) -> f64 {
    return crate::exponential_in_out(x);
}
fn el_in(x: f64) -> f64 {
    return crate::elastic_in(x);
}
fn el_out(x: f64) -> f64 {
    return crate::elastic_out(x);
}
fn el_in_out(x: f64) -> f64 {
    return crate::elastic_in_out(x);
}
fn b_in(x: f64) -> f64 {
    return crate::back_in(x);
}
fn b_out(x: f64) -> f64 {
    return crate::back_out(x);
}
fn b_in_out(x: f64) -> f64 {
    return crate::back_in_out(x);
}
fn bo_in(x: f64) -> f64 {
    return crate::bounce_in(x);
}
fn bo_out(x: f64) -> f64 {
    return crate::bounce_out(x);
}
fn bo_in_out(x: f64) -> f64 {
    return crate::bounce_in_out(x);
}

fn q_in_i(x: f64) -> f64 {
    return crate::quadratic_in_inverse(x);
}
fn q_out_i(x: f64) -> f64 {
    return crate::quadratic_out_inverse(x);
}
fn q_in_out_i(x: f64) -> f64 {
    return crate::quadratic_in_out_inverse(x);
}
fn c_in_i(x: f64) -> f64 {
    return crate::cubic_in_inverse(x);
}
fn c_out_i(x: f64) -> f64 {
    return crate::cubic_out_inverse(x);
}
fn c_in_out_i(x: f64) -> f64 {
    return crate::cubic_in_out_inverse(x);
}
fn qu_in_i(x: f64) -> f64 {
    return crate::quartic_in_inverse(x);
}
fn qu_out_i(x: f64) -> f64 {
    return crate::quartic_out_inverse(x);
}
fn qu_in_out_i(x: f64) -> f64 {
    return crate::quartic_in_out_inverse(x);
}
fn qi_in_i(x: f64) -> f64 {
    return crate::quintic_in_inverse(x);
}
fn qi_out_i(x: f64) -> f64 {
    return crate::quintic_out_inverse(x);
}
fn qi_in_out_i(x: f64) -> f64 {
    return crate::quintic_in_out_inverse(x);
}
fn s_in_i(x: f64) -> f64 {
    return crate::sine_in_inverse(x);
}
fn s_out_i(x: f64) -> f64 {
    return crate::sine_out_inverse(x);
}
fn s_in_out_i(x: f64) -> f64 {
    return crate::sine_in_out_inverse(x);
}
fn ci_in_i(x: f64) -> f64 {
    return crate::circular_in_inverse(x);
}
fn ci_out_i(x: f64) -> f64 {
    return crate::circular_out_inverse(x);
}
fn ci_in_out_i(x: f64) -> f64 {
    return crate::circular_in_out_inverse(x);
}
fn e_in_i(x: f64) -> f64 {
    return crate::exponential_in_inverse(x);
}
fn e_out_i(x: f64) -> f64 {
    return crate::exponential_out_inverse(x);
}
fn e_in_out_i(x: f64) -> f64 {
    return crate::exponential_in_out_inverse(x);
}

#[test]
fn test_dispatch() {
    let procs: [Procs; 30] = [
        Procs {
            kind: Ease::Quadratic_In,
            forward: q_in,
            inverse: Some(q_in_i),
        },
        Procs {
            kind: Ease::Quadratic_Out,
            forward: q_out,
            inverse: Some(q_out_i),
        },
        Procs {
            kind: Ease::Quadratic_In_Out,
            forward: q_in_out,
            inverse: Some(q_in_out_i),
        },
        Procs {
            kind: Ease::Cubic_In,
            forward: c_in,
            inverse: Some(c_in_i),
        },
        Procs {
            kind: Ease::Cubic_Out,
            forward: c_out,
            inverse: Some(c_out_i),
        },
        Procs {
            kind: Ease::Cubic_In_Out,
            forward: c_in_out,
            inverse: Some(c_in_out_i),
        },
        Procs {
            kind: Ease::Quartic_In,
            forward: qu_in,
            inverse: Some(qu_in_i),
        },
        Procs {
            kind: Ease::Quartic_Out,
            forward: qu_out,
            inverse: Some(qu_out_i),
        },
        Procs {
            kind: Ease::Quartic_In_Out,
            forward: qu_in_out,
            inverse: Some(qu_in_out_i),
        },
        Procs {
            kind: Ease::Quintic_In,
            forward: qi_in,
            inverse: Some(qi_in_i),
        },
        Procs {
            kind: Ease::Quintic_Out,
            forward: qi_out,
            inverse: Some(qi_out_i),
        },
        Procs {
            kind: Ease::Quintic_In_Out,
            forward: qi_in_out,
            inverse: Some(qi_in_out_i),
        },
        Procs {
            kind: Ease::Sine_In,
            forward: s_in,
            inverse: Some(s_in_i),
        },
        Procs {
            kind: Ease::Sine_Out,
            forward: s_out,
            inverse: Some(s_out_i),
        },
        Procs {
            kind: Ease::Sine_In_Out,
            forward: s_in_out,
            inverse: Some(s_in_out_i),
        },
        Procs {
            kind: Ease::Circular_In,
            forward: ci_in,
            inverse: Some(ci_in_i),
        },
        Procs {
            kind: Ease::Circular_Out,
            forward: ci_out,
            inverse: Some(ci_out_i),
        },
        Procs {
            kind: Ease::Circular_In_Out,
            forward: ci_in_out,
            inverse: Some(ci_in_out_i),
        },
        Procs {
            kind: Ease::Exponential_In,
            forward: e_in,
            inverse: Some(e_in_i),
        },
        Procs {
            kind: Ease::Exponential_Out,
            forward: e_out,
            inverse: Some(e_out_i),
        },
        Procs {
            kind: Ease::Exponential_In_Out,
            forward: e_in_out,
            inverse: Some(e_in_out_i),
        },
        Procs {
            kind: Ease::Elastic_In,
            forward: el_in,
            inverse: None,
        },
        Procs {
            kind: Ease::Elastic_Out,
            forward: el_out,
            inverse: None,
        },
        Procs {
            kind: Ease::Elastic_In_Out,
            forward: el_in_out,
            inverse: None,
        },
        Procs {
            kind: Ease::Back_In,
            forward: b_in,
            inverse: None,
        },
        Procs {
            kind: Ease::Back_Out,
            forward: b_out,
            inverse: None,
        },
        Procs {
            kind: Ease::Back_In_Out,
            forward: b_in_out,
            inverse: None,
        },
        Procs {
            kind: Ease::Bounce_In,
            forward: bo_in,
            inverse: None,
        },
        Procs {
            kind: Ease::Bounce_Out,
            forward: bo_out,
            inverse: None,
        },
        Procs {
            kind: Ease::Bounce_In_Out,
            forward: bo_in_out,
            inverse: None,
        },
    ];
    let mut seen_count: usize = 0;
    let mut seen: [bool; 31] = [false; 31];
    for i in 0..procs.len() {
        let idx = procs[i].kind as usize;
        if !seen[idx] {
            seen[idx] = true;
            seen_count += 1;
        }
    }
    assert!(seen_count == 30);
    assert!(!seen[Ease::Linear as usize]);

    for i in 0..GRID.len() {
        let p: f64 = GRID[i];
        assert!(ease(Ease::Linear, p) == p);
        assert!(ease_inverse(Ease::Linear, p) == p);
        for j in 0..procs.len() {
            let row = &procs[j];
            let got: f64 = ease(row.kind, p);
            let want: f64 = (row.forward)(p);
            assert!(
                got == want,
                "{:?} ease({}) = {}, want {}",
                row.kind,
                p,
                got,
                want
            );
            let got_inv: f64 = ease_inverse(row.kind, p);
            let want_inv: f64;
            match row.inverse {
                Some(func) => want_inv = func(p),
                None => want_inv = 0.0,
            }
            assert!(
                got_inv == want_inv,
                "{:?} inverse({}) = {}, want {}",
                row.kind,
                p,
                got_inv,
                want_inv
            );
        }
    }
    return;
}

struct Flux_State {
    value: f64,
    starts: i32,
    updates: i32,
    completes: i32,
}

fn on_start_state(_flux: &mut Flux_Map<f64>, data: *mut ()) {
    unsafe {
        let s: *mut Flux_State = data as *mut Flux_State;
        (*s).starts += 1;
    }
    return;
}

fn on_update_state(_flux: &mut Flux_Map<f64>, data: *mut ()) {
    unsafe {
        let s: *mut Flux_State = data as *mut Flux_State;
        (*s).updates += 1;
    }
    return;
}

fn on_complete_state(_flux: &mut Flux_Map<f64>, data: *mut ()) {
    unsafe {
        let s: *mut Flux_State = data as *mut Flux_State;
        (*s).completes += 1;
    }
    return;
}

fn count_calls(tween: &mut Flux_Tween<f64>, s: *mut Flux_State) {
    tween.data = s as *mut ();
    tween.on_start = Some(on_start_state);
    tween.on_update = Some(on_update_state);
    tween.on_complete = Some(on_complete_state);
    return;
}

#[test]
fn test_flux_tween() {
    let mut m: Flux_Map<f64> = flux_init(8);
    let mut s = Flux_State {
        value: 2.0,
        starts: 0,
        updates: 0,
        completes: 0,
    };
    let ptr: *mut f64 = &mut s.value;
    let state_ptr: *mut Flux_State = &mut s;
    {
        let tween = flux_to(
            &mut m,
            ptr,
            10.0,
            Ease::Quadratic_In,
            std::time::Duration::from_secs(2),
            0.0,
        );
        count_calls(tween, state_ptr);
    }
    assert!(flux_tween_time_left(&m, ptr) == 2.0);
    flux_update(&mut m, 0.5);
    assert!(s.value == 2.5);
    assert!(flux_tween_time_left(&m, ptr) == 1.5);
    flux_update(&mut m, 0.5);
    assert!(s.value == 4.0);
    flux_update(&mut m, 1.0);
    assert!(s.value == 10.0);
    assert!(m.values.len() == 0);
    flux_update(&mut m, 1.0);
    assert!(s.value == 10.0);
    assert!(s.starts == 1);
    assert!(s.updates == 3);
    assert!(s.completes == 1);
    crate::flux::flux_destroy(m);
    return;
}

#[test]
fn test_flux_defaults() {
    let mut m: Flux_Map<f32> = flux_init(8);
    let mut v: f32 = 0.0;
    let ptr: *mut f32 = &mut v;
    let tween = flux_to(
        &mut m,
        ptr,
        1.0,
        Ease::Quadratic_Out,
        std::time::Duration::from_secs(1),
        0.0,
    );
    assert!(tween.kind == Ease::Quadratic_Out);
    assert!(tween.duration == std::time::Duration::from_secs(1));
    assert!(tween.delay == 0.0);
    assert!(tween.data == ptr as *mut ());
    flux_update(&mut m, 0.5);
    assert!(v == 0.75);
    crate::flux::flux_destroy(m);
    return;
}

#[test]
fn test_flux_retarget() {
    let mut m: Flux_Map<f64> = flux_init(8);
    let mut v: f64 = 0.0;
    let ptr: *mut f64 = &mut v;
    let _ = flux_to(
        &mut m,
        ptr,
        10.0,
        Ease::Linear,
        std::time::Duration::from_secs(1),
        0.0,
    );
    flux_update(&mut m, 0.5);
    assert!(v == 5.0);
    let _ = flux_to(
        &mut m,
        ptr,
        0.0,
        Ease::Linear,
        std::time::Duration::from_secs(1),
        0.0,
    );
    assert!(m.values.len() == 1);
    flux_update(&mut m, 0.5);
    assert!(v == 2.5);
    flux_update(&mut m, 0.5);
    assert!(v == 0.0);
    assert!(m.values.len() == 0);
    crate::flux::flux_destroy(m);
    return;
}

#[test]
fn test_flux_stop() {
    let mut m: Flux_Map<f64> = flux_init(8);
    let mut a = Flux_State {
        value: 0.0,
        starts: 0,
        updates: 0,
        completes: 0,
    };
    let mut b = Flux_State {
        value: 0.0,
        starts: 0,
        updates: 0,
        completes: 0,
    };
    let ap: *mut f64 = &mut a.value;
    let bp: *mut f64 = &mut b.value;
    let asp: *mut Flux_State = &mut a;
    {
        let tween = flux_to(
            &mut m,
            ap,
            1.0,
            Ease::Linear,
            std::time::Duration::from_secs(1),
            0.0,
        );
        count_calls(tween, asp);
    }
    let _ = flux_to(
        &mut m,
        bp,
        1.0,
        Ease::Linear,
        std::time::Duration::from_secs(1),
        0.0,
    );
    flux_update(&mut m, 0.25);
    assert!(flux_stop(&mut m, ap));
    assert!(!flux_stop(&mut m, ap));
    assert!(flux_tween_time_left(&m, ap) == 0.0);
    assert!(m.values.len() == 1);
    flux_update(&mut m, 1.0);
    assert!(a.value == 0.25);
    assert!(a.updates == 1);
    assert!(a.completes == 0);
    assert!(b.value == 1.0);
    assert!(m.values.len() == 0);
    crate::flux::flux_destroy(m);
    return;
}

#[test]
fn test_flux_clear() {
    let mut m: Flux_Map<f64> = flux_init(8);
    let mut vs: [f64; 4] = [0.0; 4];
    for i in 0..4 {
        let ptr: *mut f64 = &mut vs[i];
        let _ = flux_to(
            &mut m,
            ptr,
            1.0,
            Ease::Linear,
            std::time::Duration::from_secs(1),
            0.0,
        );
    }
    flux_update(&mut m, 0.5);
    flux_clear(&mut m);
    assert!(m.values.len() == 0);
    flux_update(&mut m, 1.0);
    for i in 0..4 {
        assert!(vs[i] == 0.5);
    }
    crate::flux::flux_destroy(m);
    return;
}

#[test]
fn test_flux_zero_duration() {
    let mut m: Flux_Map<f64> = flux_init(8);
    let mut a = Flux_State {
        value: 0.0,
        starts: 0,
        updates: 0,
        completes: 0,
    };
    let mut b = Flux_State {
        value: 0.0,
        starts: 0,
        updates: 0,
        completes: 0,
    };
    let ap: *mut f64 = &mut a.value;
    let bp: *mut f64 = &mut b.value;
    let asp: *mut Flux_State = &mut a;
    let bsp: *mut Flux_State = &mut b;
    {
        let tween = flux_to(
            &mut m,
            ap,
            5.0,
            Ease::Linear,
            std::time::Duration::from_secs(0),
            0.0,
        );
        count_calls(tween, asp);
    }
    {
        let tween = flux_to(
            &mut m,
            bp,
            5.0,
            Ease::Linear,
            std::time::Duration::from_secs(0),
            0.5,
        );
        count_calls(tween, bsp);
    }
    assert!(flux_tween_time_left(&m, ap) == 0.0);
    assert!(flux_tween_time_left(&m, bp) == 0.5);
    flux_update(&mut m, 0.0);
    assert!(a.value == 5.0);
    assert!(a.completes == 1);
    assert!(b.value == 0.0);
    assert!(m.values.len() == 1);
    flux_update(&mut m, 0.5);
    assert!(b.value == 5.0);
    assert!(b.starts == 1);
    assert!(b.updates == 1);
    assert!(b.completes == 1);
    assert!(m.values.len() == 0);
    crate::flux::flux_destroy(m);
    return;
}
