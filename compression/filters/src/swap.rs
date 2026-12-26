//! Both filters are their own inverse.

/// Swaps the bytes of each 2-byte word in place and returns how many bytes were swapped. An odd trailing byte is left as is.
pub fn swap2(data: &mut [u8]) -> usize {
    let processed = data.len() & !1;
    let mut i: usize = 0;
    while i < processed {
        let tmp = data[i];
        data[i] = data[i + 1];
        data[i + 1] = tmp;
        i += 2;
    }
    return processed;
}

/// Reverses the bytes of each 4-byte word in place and returns how many bytes were swapped. The last `data.len() % 4` bytes are left as is.
pub fn swap4(data: &mut [u8]) -> usize {
    let processed = data.len() & !3;
    let mut i: usize = 0;
    while i < processed {
        let a = data[i];
        let b = data[i + 1];
        let c = data[i + 2];
        let d = data[i + 3];
        data[i] = d;
        data[i + 1] = c;
        data[i + 2] = b;
        data[i + 3] = a;
        i += 4;
    }
    return processed;
}
