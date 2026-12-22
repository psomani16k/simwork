//! Internet checksum (RFC 1071) helpers, shared by headers whose checksums cover a pseudo-header.

/// One's-complement sum of big-endian 16-bit words, starting at `seed`; an odd last byte is zero-padded
pub(crate) fn sum(bytes: impl IntoIterator<Item = u8>, seed: u32) -> u32 {
    let mut bytes = bytes.into_iter();
    let mut sum = seed;
    while let Some(hi) = bytes.next() {
        let lo = bytes.next().unwrap_or(0);
        sum += u16::from_be_bytes([hi, lo]) as u32;
    }
    sum
}

/// Folds carries back into the low 16 bits (end-around carry)
pub(crate) fn fold(mut sum: u32) -> u16 {
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    sum as u16
}
