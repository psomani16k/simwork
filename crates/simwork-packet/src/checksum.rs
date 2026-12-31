//! Internet checksum (RFC 1071) helpers, shared by headers whose checksums cover a pseudo-header.

use simwork_util::address::IpAddress;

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

/// Pseudo-header sum minus the length; zero byte(s) + protocol give the same words in IPv4 and IPv6
pub(crate) fn pseudo_sum(src: IpAddress, dst: IpAddress, protocol: u8) -> u32 {
    match (src, dst) {
        (IpAddress::Ipv4(s), IpAddress::Ipv4(d)) => {
            sum(s.octets().into_iter().chain(d.octets()), protocol as u32)
        }
        (IpAddress::Ipv6(s), IpAddress::Ipv6(d)) => {
            sum(s.octets().into_iter().chain(d.octets()), protocol as u32)
        }
        _ => panic!("checksum across IP families {src:?} -> {dst:?}"),
    }
}

/// Folds carries back into the low 16 bits (end-around carry)
pub(crate) fn fold(mut sum: u32) -> u16 {
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    sum as u16
}

#[cfg(test)]
mod tests {
    use super::{fold, sum};

    #[test]
    fn rfc1071_worked_example() {
        let bytes = [0x00, 0x01, 0xf2, 0x03, 0xf4, 0xf5, 0xf6, 0xf7];
        assert_eq!(sum(bytes, 0), 0x2ddf0);
        assert_eq!(fold(sum(bytes, 0)), 0xddf2);
    }

    /// A known IPv4 header, with its checksum field zeroed and then filled in.
    #[test]
    fn known_ipv4_header() {
        let mut header = [
            0x45, 0x00, 0x00, 0x73, 0x00, 0x00, 0x40, 0x00, 0x40, 0x11, 0x00, 0x00, 0xc0, 0xa8,
            0x00, 0x01, 0xc0, 0xa8, 0x00, 0xc7,
        ];
        assert_eq!(!fold(sum(header, 0)), 0xb861);
        header[10..12].copy_from_slice(&[0xb8, 0x61]);
        assert_eq!(fold(sum(header, 0)), 0xffff);
    }

    #[test]
    fn odd_last_byte_is_the_high_half_of_a_word() {
        assert_eq!(sum([0xab], 0), 0xab00);
        assert_eq!(sum([0x01, 0x02, 0x03], 0), sum([0x01, 0x02, 0x03, 0x00], 0));
    }

    #[test]
    fn seed_continues_an_earlier_sum() {
        let bytes: Vec<u8> = (0..=255).collect();
        let (a, b) = bytes.split_at(100);
        assert_eq!(
            sum(b.iter().copied(), sum(a.iter().copied(), 0)),
            sum(bytes.iter().copied(), 0)
        );
        assert_eq!(sum([], 7), 7);
    }

    #[test]
    fn fold_carries_until_it_fits() {
        assert_eq!(fold(0), 0);
        assert_eq!(fold(0xffff), 0xffff);
        assert_eq!(fold(0x1_0000), 1);
        // the first carry overflows again: 0xffff + 0xffff = 0x1fffe
        assert_eq!(fold(0xffff_ffff), 0xffff);
    }

    #[test]
    fn largest_ip_packet_does_not_overflow() {
        assert_eq!(fold(sum(vec![0xff; 65535], 0)), 0xff00);
    }
}
