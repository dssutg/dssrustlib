use crate::bcj2::check_output_lengths;
use crate::bcj2::{bcj2_decode_to_dynamic, bcj2_decode_to_slice, bcj2_encode};
use crate::branch::{branch_decode, branch_encode, branch_init};
use crate::common::{
    Bcj2_Streams, Branch_Arch, Branch_State, Delta_State, Error, General_Error,
    BCJ2_RELAT_LIMIT_DEFAULT, BCJ2_RELAT_LIMIT_MAX, BRANCH_ALIGNMENT, DELTA_DISTANCE_MAX,
};
use crate::delta::{delta_decode, delta_encode, delta_init};
use crate::swap::{swap2, swap4};

const FILTERS_TEST_BYTES: [u8; 24] = [
    0x00, 0xFF, 0xE8, 0xE9, 0x0F, 0x80, 0x48, 0x4B, 0xEB, 0xF0, 0xF8, 0x94, 0x97, 0x90, 0x40, 0x7F,
    0x01, 0x03, 0x17, 0x6F, 0xEF, 0x10, 0x12, 0x16,
];
pub(crate) const FILTERS_TEST_PC: u32 = 0x1000;

struct Filters_Branch_Reference {
    arch: Branch_Arch,
    encoded: usize,
    encode_crc: u32,
    decoded: usize,
    decode_crc: u32,
}

const BRANCH_REFERENCES: [Filters_Branch_Reference; 8] = [
    Filters_Branch_Reference {
        arch: Branch_Arch::X86,
        encoded: 65545,
        encode_crc: 0xea388d35,
        decoded: 65545,
        decode_crc: 0x9a9de3ed,
    },
    Filters_Branch_Reference {
        arch: Branch_Arch::PowerPC,
        encoded: 65548,
        encode_crc: 0x14d0e4bf,
        decoded: 65548,
        decode_crc: 0xab2aa8e8,
    },
    Filters_Branch_Reference {
        arch: Branch_Arch::IA64,
        encoded: 65536,
        encode_crc: 0x68f84c1e,
        decoded: 65536,
        decode_crc: 0xc3334c39,
    },
    Filters_Branch_Reference {
        arch: Branch_Arch::ARM,
        encoded: 65548,
        encode_crc: 0xe03d6863,
        decoded: 65548,
        decode_crc: 0x53522070,
    },
    Filters_Branch_Reference {
        arch: Branch_Arch::ARM_Thumb,
        encoded: 65546,
        encode_crc: 0x4028de1f,
        decoded: 65546,
        decode_crc: 0x623ddcf8,
    },
    Filters_Branch_Reference {
        arch: Branch_Arch::SPARC,
        encoded: 65548,
        encode_crc: 0x1134dd5e,
        decoded: 65548,
        decode_crc: 0x3fa01707,
    },
    Filters_Branch_Reference {
        arch: Branch_Arch::ARM64,
        encoded: 65548,
        encode_crc: 0xff3f1ba2,
        decoded: 65548,
        decode_crc: 0x33de1863,
    },
    Filters_Branch_Reference {
        arch: Branch_Arch::RISCV,
        encoded: 65544,
        encode_crc: 0xba2f4292,
        decoded: 65544,
        decode_crc: 0x7e269795,
    },
];

pub(crate) struct Filters_Bcj2_Reference {
    pub(crate) calls: bool,
    pub(crate) relat_limit: u32,
    pub(crate) file_size: i64,
    pub(crate) sizes: [usize; 4],
    pub(crate) crcs: [u32; 4],
}

pub(crate) const BCJ2_REFERENCES: [Filters_Bcj2_Reference; 8] = [
    Filters_Bcj2_Reference {
        calls: false,
        relat_limit: 0x0f000000,
        file_size: -1,
        sizes: [63057, 1232, 1260, 341],
        crcs: [0x2e729b58, 0xfb59bf2a, 0xcfb525b8, 0xb6e17321],
    },
    Filters_Bcj2_Reference {
        calls: false,
        relat_limit: 0x80000000,
        file_size: -1,
        sizes: [53749, 5832, 5968, 131],
        crcs: [0xea412e5b, 0xf0ecb56b, 0x213c01f7, 0x94ae1cec],
    },
    Filters_Bcj2_Reference {
        calls: true,
        relat_limit: 0x0f000000,
        file_size: -1,
        sizes: [20773, 9568, 9660, 261],
        crcs: [0x7f129a42, 0xa5994f33, 0x34e9c63a, 0xfc87a21e],
    },
    Filters_Bcj2_Reference {
        calls: true,
        relat_limit: 0x80000000,
        file_size: -1,
        sizes: [20637, 9588, 9776, 215],
        crcs: [0x636374f5, 0x3b82c4ab, 0x5801bb6e, 0x471c165f],
    },
    Filters_Bcj2_Reference {
        calls: true,
        relat_limit: 0x00001000,
        file_size: -1,
        sizes: [38169, 820, 1012, 402],
        crcs: [0x993a3f5d, 0x74ea9197, 0x94f509d4, 0xc57e2ccc],
    },
    Filters_Bcj2_Reference {
        calls: true,
        relat_limit: 0x00000000,
        file_size: -1,
        sizes: [40001, 0, 0, 222],
        crcs: [0x1b9ddbeb, 0x00000000, 0x00000000, 0x128868f3],
    },
    Filters_Bcj2_Reference {
        calls: true,
        relat_limit: 0x0f000000,
        file_size: 20000,
        sizes: [35161, 2388, 2452, 545],
        crcs: [0xe2d63f21, 0x95e719cb, 0x066ffaad, 0xef2962ab],
    },
    Filters_Bcj2_Reference {
        calls: true,
        relat_limit: 0x0f000000,
        file_size: 0,
        sizes: [20773, 9568, 9660, 261],
        crcs: [0x7f129a42, 0xa5994f33, 0x34e9c63a, 0xfc87a21e],
    },
];

pub(crate) struct Lcg {
    pub(crate) state: u64,
}

impl Lcg {
    pub(crate) fn next(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        return (self.state >> 32) as u32;
    }
}

pub(crate) struct Test_Inputs {
    pub(crate) mixed: Vec<u8>,
    pub(crate) calls: Vec<u8>,
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    let mut i: usize = 0;
    while i < data.len() {
        crc ^= data[i] as u32;
        let mut j: usize = 0;
        while j < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
            j += 1;
        }
        i += 1;
    }
    return !crc;
}

pub(crate) fn test_inputs() -> Test_Inputs {
    let mut g = Lcg { state: 0x46494c54 };
    let mut mixed: Vec<u8> = Vec::new();
    mixed.resize(65_549, 0);
    let mut i: usize = 0;
    while i < mixed.len() {
        let x = g.next();
        if (x & 0xFF) < 160 {
            mixed[i] = FILTERS_TEST_BYTES[((x >> 8) as usize) % FILTERS_TEST_BYTES.len()];
        } else {
            mixed[i] = (x >> 24) as u8;
        }
        i += 1;
    }
    let size: usize = 40_001;
    let mut calls: Vec<u8> = Vec::new();
    calls.resize(size, 0);
    let mut pos: usize = 0;
    while pos < size {
        let x = g.next();
        let kind = x & 15;
        if kind > 3 || pos + 6 > size {
            calls[pos] = (x >> 24) as u8;
            pos += 1;
            continue;
        }
        match kind {
            0 | 1 => {
                calls[pos] = 0xE8;
                pos += 1;
            }
            2 => {
                calls[pos] = 0xE9;
                pos += 1;
            }
            3 => {
                calls[pos] = 0x0F;
                calls[pos + 1] = 0x80 | ((x >> 8) & 0xF) as u8;
                pos += 2;
            }
            _ => {
                calls[pos] = 0xE8;
                pos += 1;
            }
        }
        let raw = g.next() % (2 * size as u32);
        let rel = (raw as i32).wrapping_sub(size as i32) as u32;
        calls[pos] = rel as u8;
        calls[pos + 1] = (rel >> 8) as u8;
        calls[pos + 2] = (rel >> 16) as u8;
        calls[pos + 3] = (rel >> 24) as u8;
        pos += 4;
    }
    return Test_Inputs { mixed, calls };
}

#[test]
fn filters_branch_references() {
    let inputs = test_inputs();
    assert_eq!(crc32(&inputs.mixed), 0x55381a8c, "mixed crc");
    assert_eq!(crc32(&inputs.calls), 0x1b9ddbeb, "calls crc");

    let mut data: Vec<u8> = Vec::new();
    data.resize(inputs.mixed.len(), 0);
    let mut r_index: usize = 0;
    while r_index < BRANCH_REFERENCES.len() {
        let r = &BRANCH_REFERENCES[r_index];
        let mut st = Branch_State::default();
        let mut i: usize = 0;
        while i < data.len() {
            data[i] = inputs.mixed[i];
            i += 1;
        }
        assert!(branch_init(&mut st, r.arch, FILTERS_TEST_PC), "branch init");
        let n = branch_encode(&mut st, &mut data);
        assert!(
            n == r.encoded && crc32(&data) == r.encode_crc,
            "encode arch {:?}: {} bytes, crc {:x}",
            r.arch,
            n,
            crc32(&data)
        );
        assert_eq!(st.pc, FILTERS_TEST_PC.wrapping_add(n as u32));

        branch_init(&mut st, r.arch, FILTERS_TEST_PC);
        branch_decode(&mut st, &mut data);
        assert!(data == inputs.mixed, "round trip arch {:?}", r.arch);

        i = 0;
        while i < data.len() {
            data[i] = inputs.mixed[i];
            i += 1;
        }
        branch_init(&mut st, r.arch, FILTERS_TEST_PC);
        let n = branch_decode(&mut st, &mut data);
        assert!(
            n == r.decoded && crc32(&data) == r.decode_crc,
            "decode arch {:?}: {} bytes, crc {:x}",
            r.arch,
            n,
            crc32(&data)
        );
        r_index += 1;
    }

    let mut calls = inputs.calls.clone();
    let mut st = Branch_State::default();
    branch_init(&mut st, Branch_Arch::X86, 0);
    branch_encode(&mut st, &mut calls);
    assert_eq!(crc32(&calls), 0xd423bc0e, "calls encode crc");
    calls = inputs.calls.clone();
    st = Branch_State::default();
    branch_init(&mut st, Branch_Arch::X86, 0);
    branch_decode(&mut st, &mut calls);
    assert_eq!(crc32(&calls), 0x3da18db7, "calls decode crc");

    let mut tail: [u8; 12] = [0; 12];
    tail[8] = 0x48;
    tail[11] = 0x01;
    branch_init(&mut st, Branch_Arch::PowerPC, 0);
    assert_eq!(branch_encode(&mut st, &mut tail), 12);
    let mut want = [0u8; 12];
    want[8] = 0x48;
    want[11] = 0x09;
    assert_eq!(tail, want);
    return;
}

fn branch_chunked(
    arch: Branch_Arch,
    data: &mut [u8],
    pc: u32,
    encoding: bool,
    g: &mut Lcg,
) -> bool {
    let mut st = Branch_State::default();
    if !branch_init(&mut st, arch, pc) {
        return false;
    }
    let mut pos: usize = 0;
    let mut end: usize = 0;
    while end < data.len() {
        let step: usize;
        if (g.next() & 1) == 0 {
            step = 1 + (g.next() % 37) as usize;
        } else {
            step = 1 + (g.next() % 4096) as usize;
        }
        end = usize::min(data.len(), end + step);
        let n = if encoding {
            branch_encode(&mut st, &mut data[pos..end])
        } else {
            branch_decode(&mut st, &mut data[pos..end])
        };
        pos += n;
    }
    return st.pc == pc.wrapping_add(pos as u32);
}

#[test]
fn filters_branch_chunked() {
    let inputs = test_inputs();
    let mut g = Lcg { state: 0x12345678 };
    let source_mixed = inputs.mixed.clone();
    let source_calls = inputs.calls.clone();
    let mut which: usize = 0;
    while which < 2 {
        let input: &[u8] = if which == 0 {
            &source_mixed
        } else {
            &source_calls
        };
        let size = (g.next() % 20_001) as usize;
        let start = (g.next() as usize) % (input.len() - size + 1);
        let source = input[start..start + size].to_vec();
        let mut arch_index: usize = 0;
        while arch_index < 8 {
            let arch = Branch_Arch::from_u8(arch_index as u8).unwrap();
            let pcs: [u32; 5] = [
                0,
                0x1000,
                0x7FFF_FFF0,
                0xFFFF_FFE0,
                g.next() & !(BRANCH_ALIGNMENT[arch_index] - 1),
            ];
            let mut pi: usize = 0;
            while pi < 5 {
                let pc = pcs[pi];
                let mut enc_i: usize = 0;
                while enc_i < 2 {
                    let encoding = enc_i == 0;
                    let mut whole = source.clone();
                    let mut st = Branch_State::default();
                    branch_init(&mut st, arch, pc);
                    if encoding {
                        branch_encode(&mut st, &mut whole);
                    } else {
                        branch_decode(&mut st, &mut whole);
                    }
                    let mut chunked = source.clone();
                    let ok = branch_chunked(arch, &mut chunked, pc, encoding, &mut g);
                    assert!(
                        ok,
                        "state pc mismatch arch {:?} pc {:x} size {} encode {}",
                        arch, pc, size, encoding
                    );
                    assert!(
                        chunked == whole,
                        "chunked output differs arch {:?} pc {:x} size {} encode {}",
                        arch,
                        pc,
                        size,
                        encoding
                    );
                    if encoding {
                        branch_chunked(arch, &mut chunked, pc, false, &mut g);
                        assert!(chunked == source, "chunked round trip failed");
                    }
                    enc_i += 1;
                }
                pi += 1;
            }
            arch_index += 1;
        }
        which += 1;
    }
    return;
}

#[test]
fn filters_branch_alignment() {
    let mut data = [0u8; 32];
    let mut ai: usize = 0;
    while ai < 8 {
        let arch = Branch_Arch::from_u8(ai as u8).unwrap();
        let align = BRANCH_ALIGNMENT[ai];
        let mut offset: u32 = 0;
        while offset < 32 {
            let mut st = Branch_State::default();
            let ok = branch_init(&mut st, arch, offset);
            assert_eq!(ok, offset % align == 0, "arch {:?} offset {}", arch, offset);
            offset += 1;
        }
        let mut st = Branch_State::default();
        branch_init(&mut st, arch, 0);
        assert_eq!(branch_encode(&mut st, &mut data[..0]), 0);
        assert_eq!(branch_encode(&mut st, &mut data[..1]), 0);
        ai += 1;
    }
    assert_eq!(Branch_Arch::from_u8(8), None);
    assert_eq!(Branch_Arch::from_u8(255), None);
    let mut st = Branch_State::default();
    assert!(!branch_init(&mut st, Branch_Arch::ARM64, 2));
    assert!(branch_init(&mut st, Branch_Arch::ARM64, 8));
    return;
}

fn delta_reference(data: &mut [u8], distance: usize, encoding: bool) {
    if encoding {
        let mut i: isize = data.len() as isize - 1;
        while i >= distance as isize {
            let idx = i as usize;
            data[idx] = data[idx].wrapping_sub(data[idx - distance]);
            i -= 1;
        }
    } else {
        let mut i = distance;
        while i < data.len() {
            data[i] = data[i].wrapping_add(data[i - distance]);
            i += 1;
        }
    }
    return;
}

#[test]
fn filters_delta() {
    let inputs = test_inputs();
    let mut g = Lcg { state: 0x23456789 };
    let size = 1000 + (g.next() % 4001) as usize;
    let start = (g.next() as usize) % (inputs.mixed.len() - size + 1);
    let source = inputs.mixed[start..start + size].to_vec();
    let distances: [isize; 12] = [1, 2, 3, 4, 7, 15, 16, 17, 31, 100, 255, 256];
    let mut di: usize = 0;
    while di < distances.len() {
        let distance = distances[di];
        let mut enc_i: usize = 0;
        while enc_i < 2 {
            let encoding = enc_i == 0;
            let mut want = source.clone();
            delta_reference(&mut want, distance as usize, encoding);
            let mut got = source.clone();
            let mut st = Delta_State::default();
            assert!(delta_init(&mut st, distance));
            let mut pos: usize = 0;
            while pos < got.len() {
                let step: usize;
                if (g.next() & 1) == 0 {
                    step = 1 + (g.next() % (distance as u32 + 2)) as usize;
                } else {
                    step = 1 + (g.next() % 1500) as usize;
                }
                let end = usize::min(got.len(), pos + step);
                if encoding {
                    delta_encode(&mut st, &mut got[pos..end]);
                } else {
                    delta_decode(&mut st, &mut got[pos..end]);
                }
                pos = end;
            }
            assert!(
                got == want,
                "distance {} size {} encode {}",
                distance,
                size,
                encoding
            );
            enc_i += 1;
        }
        let mut got = source.clone();
        let mut st = Delta_State::default();
        delta_init(&mut st, distance);
        delta_encode(&mut st, &mut got);
        delta_init(&mut st, distance);
        delta_decode(&mut st, &mut got);
        assert!(got == source, "distance {} round trip", distance);
        di += 1;
    }
    let mut st = Delta_State::default();
    assert!(!delta_init(&mut st, 0));
    assert!(!delta_init(&mut st, DELTA_DISTANCE_MAX + 1));
    return;
}

#[test]
fn filters_swap() {
    let mut data: [u8; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];
    assert_eq!(swap2(&mut data), 8);
    assert_eq!(data, [1, 0, 3, 2, 5, 4, 7, 6, 8]);
    assert_eq!(swap2(&mut data), 8);
    assert_eq!(swap4(&mut data), 8);
    assert_eq!(data, [3, 2, 1, 0, 7, 6, 5, 4, 8]);
    assert_eq!(swap4(&mut data[..3]), 0);
    assert_eq!(swap2(&mut data[..1]), 0);
    assert_eq!(data, [3, 2, 1, 0, 7, 6, 5, 4, 8]);
    return;
}

#[test]
fn filters_bcj2_references() {
    let inputs = test_inputs();
    let mut streams = Bcj2_Streams::default();
    let mut r_index: usize = 0;
    while r_index < BCJ2_REFERENCES.len() {
        let r = &BCJ2_REFERENCES[r_index];
        let input: &[u8] = if r.calls {
            &inputs.calls
        } else {
            &inputs.mixed
        };
        let result = bcj2_encode(&mut streams, input, r.relat_limit, r.file_size);
        assert!(
            result.is_ok(),
            "calls {} limit {:x} size {}: {:?}",
            r.calls,
            r.relat_limit,
            r.file_size,
            result
        );
        let streams_arrays: [&[u8]; 4] = [&streams.main, &streams.call, &streams.jump, &streams.rc];
        let mut s: usize = 0;
        while s < 4 {
            assert!(
                streams_arrays[s].len() == r.sizes[s] && crc32(streams_arrays[s]) == r.crcs[s],
                "calls {} limit {:x} size {} stream {}: {} bytes crc {:x}",
                r.calls,
                r.relat_limit,
                r.file_size,
                s,
                streams_arrays[s].len(),
                crc32(streams_arrays[s])
            );
            s += 1;
        }
        let mut output: Vec<u8> = Vec::new();
        let result = bcj2_decode_to_dynamic(
            &mut output,
            &streams.main,
            &streams.call,
            &streams.jump,
            &streams.rc,
        );
        assert!(
            result.is_ok() && output == input,
            "decode calls {} limit {:x}: {:?}",
            r.calls,
            r.relat_limit,
            result
        );
        r_index += 1;
    }
    return;
}

#[test]
fn filters_bcj2_edges() {
    let mut streams = Bcj2_Streams::default();
    assert!(bcj2_encode(&mut streams, &[], BCJ2_RELAT_LIMIT_DEFAULT, -1).is_ok());
    assert_eq!(streams.main.len(), 0);
    assert_eq!(streams.rc.len(), 5);
    let mut output = [0u8; 0];
    assert!(bcj2_decode_to_slice(
        &mut output,
        &streams.main,
        &streams.call,
        &streams.jump,
        &streams.rc
    )
    .is_ok());

    let input: [u8; 12] = [0xE8, 0x10, 0, 0, 0, 0x0F, 0x85, 0x20, 0, 0, 0, 0xE9];
    let mut n: usize = 0;
    while n < 12 {
        assert!(bcj2_encode(&mut streams, &input[..n], BCJ2_RELAT_LIMIT_DEFAULT, -1).is_ok());
        let mut out = [0u8; 12];
        let result = bcj2_decode_to_slice(
            &mut out[..n],
            &streams.main,
            &streams.call,
            &streams.jump,
            &streams.rc,
        );
        assert!(
            result.is_ok() && out[..n] == input[..n],
            "length {} decode {:?}",
            n,
            result
        );
        n += 1;
    }
    let err = bcj2_encode(&mut streams, &[], BCJ2_RELAT_LIMIT_MAX + 1, -1);
    assert_eq!(
        err,
        Err(Error::General(General_Error::Incompatible_Options))
    );
    return;
}

#[test]
fn filters_bcj2_corrupt() {
    let inputs = test_inputs();
    let input = &inputs.calls[..4000];
    let mut streams = Bcj2_Streams::default();
    assert!(bcj2_encode(&mut streams, input, BCJ2_RELAT_LIMIT_DEFAULT, -1).is_ok());
    let main = streams.main.clone();
    let call = streams.call.clone();
    let jump = streams.jump.clone();
    let rc = streams.rc.clone();

    let short: Vec<u8> = input[..input.len() - 1].to_vec();
    assert_eq!(
        bcj2_decode_to_slice(&mut short.clone(), &main, &call, &jump, &rc),
        Err(Error::General(General_Error::Size_Mismatch))
    );
    let mut full: Vec<u8> = input.to_vec();
    assert_eq!(
        bcj2_decode_to_slice(&mut full, &main[..main.len() - 1], &call, &jump, &rc),
        Err(Error::General(General_Error::Size_Mismatch))
    );

    let mut output: Vec<u8> = Vec::new();
    assert!(bcj2_decode_to_dynamic(&mut output, &main, &call, &jump, &rc[..rc.len() - 1]).is_err());
    assert_eq!(output.len(), 0);
    assert!(bcj2_decode_to_dynamic(&mut output, &main, &call, &jump, &rc[..4]).is_err());
    assert!(
        bcj2_decode_to_dynamic(&mut output, &main, &call[..call.len() - 4], &jump, &rc).is_err()
    );
    assert!(
        bcj2_decode_to_dynamic(&mut output, &main, &call, &jump[..jump.len() - 4], &rc).is_err()
    );

    let mut bad = rc.clone();
    bad[0] = 1;
    assert_eq!(
        bcj2_decode_to_dynamic(&mut output, &main, &call, &jump, &bad),
        Err(Error::BCJ2(crate::common::BCJ2_Error::Corrupt_Data))
    );
    bad[0] = 0;
    bad[1] = 0xFF;
    bad[2] = 0xFF;
    bad[3] = 0xFF;
    bad[4] = 0xFF;
    assert_eq!(
        bcj2_decode_to_dynamic(&mut output, &main, &call, &jump, &bad),
        Err(Error::BCJ2(crate::common::BCJ2_Error::Corrupt_Data))
    );

    let mut g = Lcg { state: 0x3456789a };
    let mut round: usize = 0;
    while round < 200 {
        let mut m0 = main.clone();
        let mut m1 = call.clone();
        let mut m2 = jump.clone();
        let mut m3 = rc.clone();
        let which = (g.next() % 4) as usize;
        match which {
            0 => {
                if (g.next() % 4) == 0 {
                    let len = (g.next() as usize) % (m0.len() + 1);
                    m0.truncate(len);
                } else if m0.len() > 0 {
                    let idx = (g.next() as usize) % m0.len();
                    m0[idx] ^= 1u8 << (g.next() % 8);
                }
            }
            1 => {
                if (g.next() % 4) == 0 {
                    let len = (g.next() as usize) % (m1.len() + 1);
                    m1.truncate(len);
                } else if m1.len() > 0 {
                    let idx = (g.next() as usize) % m1.len();
                    m1[idx] ^= 1u8 << (g.next() % 8);
                }
            }
            2 => {
                if (g.next() % 4) == 0 {
                    let len = (g.next() as usize) % (m2.len() + 1);
                    m2.truncate(len);
                } else if m2.len() > 0 {
                    let idx = (g.next() as usize) % m2.len();
                    m2[idx] ^= 1u8 << (g.next() % 8);
                }
            }
            _ => {
                if (g.next() % 4) == 0 {
                    let len = (g.next() as usize) % (m3.len() + 1);
                    m3.truncate(len);
                } else if m3.len() > 0 {
                    let idx = (g.next() as usize) % m3.len();
                    m3[idx] ^= 1u8 << (g.next() % 8);
                }
            }
        }
        let result = bcj2_decode_to_dynamic(&mut output, &m0, &m1, &m2, &m3);
        match result {
            Ok(()) => {
                assert_eq!(output.len(), m0.len() + m1.len() + m2.len());
            }
            Err(_) => {
                assert_eq!(output.len(), 0);
            }
        }
        round += 1;
    }
    return;
}

#[test]
fn filters_bcj2_sizes() {
    assert_eq!(
        check_output_lengths(1, isize::MAX as usize, 3),
        Err(Error::General(General_Error::Size_Mismatch))
    );
    assert_eq!(
        check_output_lengths(1, 1, usize::MAX),
        Err(Error::General(General_Error::Size_Mismatch))
    );
    assert_eq!(
        check_output_lengths(usize::MAX, usize::MAX, 3),
        Err(Error::General(General_Error::Size_Mismatch))
    );

    let mut streams = Bcj2_Streams::default();
    let input: [u8; 5] = [0xE8, 0xF0, 0xFF, 0xFF, 0x7F];
    let file_sizes: [i64; 6] = [0x7FFF_FFF5, 0x7FFF_FFF6, 1i64 << 32, 1, 0, -1];
    let converted: [bool; 6] = [false, true, true, false, true, true];
    let mut i: usize = 0;
    while i < file_sizes.len() {
        let result = bcj2_encode(&mut streams, &input, BCJ2_RELAT_LIMIT_MAX, file_sizes[i]);
        assert!(
            result.is_ok(),
            "file size {:x} encode {:?}",
            file_sizes[i],
            result
        );
        if converted[i] {
            assert_eq!(
                streams.call.len(),
                4,
                "file size {:x} call stream",
                file_sizes[i]
            );
        } else {
            assert_eq!(
                streams.call.len(),
                0,
                "file size {:x} call stream",
                file_sizes[i]
            );
        }
        let mut decoded = [0u8; 5];
        let result = bcj2_decode_to_slice(
            &mut decoded,
            &streams.main,
            &streams.call,
            &streams.jump,
            &streams.rc,
        );
        assert!(
            result.is_ok() && decoded == input,
            "file size {:x} decode {:?}",
            file_sizes[i],
            result
        );
        i += 1;
    }
    return;
}
