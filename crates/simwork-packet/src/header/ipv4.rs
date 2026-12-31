//   0               1               2               3
//   0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |Version|  IHL  |Type of Service|          Total Length         |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |         Identification        |Flags|      Fragment Offset    |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |  Time to Live |    Protocol   |         Header Checksum       |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                       Source Address                          |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                    Destination Address                        |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                    Options                    |    Padding    |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+

use std::ops::{Index, IndexMut};

use crate::{
    Packet, Wrap, checksum,
    data::PacketData,
    header::{Header, ProtocolHeader, ip_protocol::IpProtocol},
    id::PacketId,
    trailer::Trailer,
};
use simwork_util::{
    address::Ipv4Address,
    size::{Size, SizeOf},
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ipv4Header {
    version_ihl: u8,
    type_of_service: u8,
    total_len: [u8; 2],

    identification: [u8; 2],
    flags_fragment_offset: [u8; 2],

    ttl: u8,
    protocol: u8,
    header_checksum: [u8; 2],

    source_addr: [u8; 4],

    dest_addr: [u8; 4],

    options: Ipv4Options,
}

impl Ipv4Header {
    const DEFAULT_TTL: u8 = 64;

    /// No options, not a fragment. `wrap` fills in the total length and the checksum
    pub fn new(src: Ipv4Address, dst: Ipv4Address, protocol: IpProtocol) -> Self {
        Self {
            // version 4, header length of 5 4-byte words
            version_ihl: 0x45,
            type_of_service: 0,
            total_len: [0; 2],
            identification: [0; 2],
            flags_fragment_offset: [0; 2],
            ttl: Self::DEFAULT_TTL,
            protocol: protocol.into(),
            header_checksum: [0; 2],
            source_addr: src.octets(),
            dest_addr: dst.octets(),
            options: Ipv4Options {
                len: 0,
                buf: [0; 40],
            },
        }
    }

    /// The checksum covers only this header, not the payload
    pub fn verify(&self) -> bool {
        checksum::fold(checksum::sum(Into::<Vec<u8>>::into(*self), 0)) == 0xffff
    }

    pub fn source_addr(&self) -> Ipv4Address {
        Ipv4Address::new(self.source_addr)
    }

    pub fn dest_addr(&self) -> Ipv4Address {
        Ipv4Address::new(self.dest_addr)
    }

    pub fn protocol(&self) -> IpProtocol {
        self.protocol.into()
    }

    /// Header + payload, in bytes
    pub fn total_len(&self) -> u16 {
        u16::from_be_bytes(self.total_len)
    }

    pub fn ttl(&self) -> u8 {
        self.ttl
    }

    /// Makes the checksum stale until the next `wrap`
    pub fn set_ttl(&mut self, ttl: u8) {
        self.ttl = ttl;
    }
}

impl IndexMut<usize> for Ipv4Header {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.version_ihl,
            1 => &mut self.type_of_service,
            2..=3 => &mut self.total_len[index - 2],
            4..=5 => &mut self.identification[index - 4],
            6..=7 => &mut self.flags_fragment_offset[index - 6],
            8 => &mut self.ttl,
            9 => &mut self.protocol,
            10..=11 => &mut self.header_checksum[index - 10],
            12..=15 => &mut self.source_addr[index - 12],
            16..=19 => &mut self.dest_addr[index - 16],
            _ => self.options.index_mut(index - 20),
        }
    }
}

impl Index<usize> for Ipv4Header {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.version_ihl,
            1 => &self.type_of_service,
            2..=3 => &self.total_len[index - 2],
            4..=5 => &self.identification[index - 4],
            6..=7 => &self.flags_fragment_offset[index - 6],
            8 => &self.ttl,
            9 => &self.protocol,
            10..=11 => &self.header_checksum[index - 10],
            12..=15 => &self.source_addr[index - 12],
            16..=19 => &self.dest_addr[index - 16],
            _ => self.options.index(index - 20),
        }
    }
}

impl SizeOf for Ipv4Header {
    fn size(&self) -> Size {
        Size::from_bytes(20) + self.options.size()
    }
}

impl Wrap<Ipv4Header> for Packet {
    fn wrap(self, mut header: Ipv4Header, id: PacketId) -> Self {
        header.total_len = u16::try_from((header.size() + self.size()).as_bytes())
            .expect("ipv4 packet does not fit in the 16-bit length field")
            .to_be_bytes();
        header.header_checksum = [0; 2];
        let sum = checksum::sum(Into::<Vec<u8>>::into(header), 0);
        header.header_checksum = (!checksum::fold(sum)).to_be_bytes();

        Self {
            header: Header::Ipv4(header),
            data: PacketData::Packet(Box::new(self)),
            trailer: Trailer::None,
            id,
        }
    }
}

impl Into<Vec<u8>> for Ipv4Header {
    fn into(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(20 + self.options.len as usize);
        bytes.push(self.version_ihl);
        bytes.push(self.type_of_service);
        bytes.extend_from_slice(&self.total_len);
        bytes.extend_from_slice(&self.identification);
        bytes.extend_from_slice(&self.flags_fragment_offset);
        bytes.push(self.ttl);
        bytes.push(self.protocol);
        bytes.extend_from_slice(&self.header_checksum);
        bytes.extend_from_slice(&self.source_addr);
        bytes.extend_from_slice(&self.dest_addr);
        bytes.append(&mut self.options.into());
        bytes
    }
}

impl ProtocolHeader for Ipv4Header {
    fn from_header(header: &Header) -> Option<Self> {
        match header {
            Header::Ipv4(h) => Some(*h),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Ipv4Options {
    pub len: u8,
    pub buf: [u8; 40],
}

impl IndexMut<usize> for Ipv4Options {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        if (self.len as usize) <= index {
            panic!(
                "index {} out of bounds for ipv4 option of size {} bytes",
                index, self.len
            );
        }
        return &mut self.buf[index];
    }
}

impl Index<usize> for Ipv4Options {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        if (self.len as usize) <= index {
            panic!(
                "index {} out of bounds for ipv4 option of size {} bytes",
                index, self.len
            );
        }
        return &self.buf[index];
    }
}

impl SizeOf for Ipv4Options {
    fn size(&self) -> Size {
        Size::from_bytes(self.len as u32)
    }
}

impl Into<Vec<u8>> for Ipv4Options {
    fn into(self) -> Vec<u8> {
        let actual = &self.buf[..self.len as usize];
        return actual.to_vec();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::tests::assert_layout;
    use simwork_util::id::IdGenerator;

    fn header() -> Ipv4Header {
        Ipv4Header::new(
            Ipv4Address::new([192, 168, 0, 1]),
            Ipv4Address::new([192, 168, 0, 199]),
            IpProtocol::Udp,
        )
    }

    fn wrap(header: Ipv4Header, len: usize) -> Ipv4Header {
        let ids = IdGenerator::new();
        let packet = Packet::from_raw_data(vec![0; len], ids.next()).wrap(header, ids.next());
        let Header::Ipv4(header) = packet.unwrap().0 else {
            panic!("not an ipv4 header")
        };
        header
    }

    #[test]
    fn layout_with_and_without_options() {
        for options_len in [0, 4, 40] {
            let mut header = header();
            header.options.len = options_len;
            assert_layout(header, 20 + options_len as usize);
        }
    }

    #[test]
    fn accessors_return_what_was_built() {
        let mut header = header();
        assert_eq!(header.source_addr().octets(), [192, 168, 0, 1]);
        assert_eq!(header.dest_addr().octets(), [192, 168, 0, 199]);
        assert_eq!(header.protocol(), IpProtocol::Udp);
        assert_eq!(header.ttl(), 64);
        header.set_ttl(63);
        assert_eq!(header.ttl(), 63);
    }

    /// The well known example header: 0x73 bytes, don't fragment, checksum b861.
    #[test]
    fn wrap_matches_a_known_header() {
        let mut header = header();
        header.flags_fragment_offset = [0x40, 0];
        let wrapped = wrap(header, 0x73 - 20);
        #[rustfmt::skip]
        assert_eq!(Into::<Vec<u8>>::into(wrapped), [
            0x45, 0x00, 0x00, 0x73, 0x00, 0x00, 0x40, 0x00, 0x40, 0x11, 0xb8, 0x61,
            192, 168, 0, 1, 192, 168, 0, 199,
        ]);
        assert_eq!(wrapped.total_len(), 0x73);
        assert!(wrapped.verify());
    }

    #[test]
    fn verify_catches_every_flipped_bit() {
        let header = wrap(header(), 10);
        for bit in 0..160 {
            let mut bad = header;
            bad[bit / 8] ^= 1 << (bit % 8);
            assert!(!bad.verify(), "bit {bit}");
        }
    }

    /// What a router does: change the TTL, then wrap again.
    #[test]
    fn wrapping_again_refreshes_the_checksum() {
        let mut header = wrap(header(), 10);
        header.set_ttl(header.ttl() - 1);
        assert!(!header.verify());
        assert!(wrap(header, 10).verify());
    }

    #[test]
    #[should_panic(expected = "does not fit in the 16-bit length field")]
    fn oversized_packet_panics() {
        wrap(header(), 65516);
    }
}
