//   0                   1                   2                   3
//   0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |          Source Port          |       Destination Port        |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                        Sequence Number                        |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                    Acknowledgment Number                      |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |  Data |       |C|E|U|A|P|R|S|F|                               |
//  | Offset| Rsrvd |W|C|R|C|S|S|Y|I|            Window             |
//  |       |       |R|E|G|K|H|T|N|N|                               |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |           Checksum            |         Urgent Pointer        |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                           [Options]                           |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                                                               :
//  :                             Data                              :
//  :                                                               |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+

use std::ops::{Index, IndexMut};

use crate::{
    Packet, Wrap, checksum,
    data::PacketData,
    header::{Header, ProtocolHeader},
    id::PacketId,
    trailer::Trailer,
};
use simwork_util::{
    address::{Endpoint, IpAddress, Port},
    size::{Size, SizeOf},
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct TcpHeader {
    source_port: [u8; 2],
    dest_port: [u8; 2],

    seq_number: [u8; 4],

    ack_number: [u8; 4],

    data_offset_reserved: u8,
    flags: u8,
    window: [u8; 2],

    checksum: [u8; 2],
    urgent_pointer: [u8; 2],

    options: TcpOptions,
}

impl TcpHeader {
    const FIN: u8 = 0x01;
    const SYN: u8 = 0x02;
    const ACK: u8 = 0x10;
    const PROTOCOL: u8 = 6;

    /// No flags or options, sequence and ACK number 0, and the largest window without scaling.
    /// `checksum` holds the pseudo-header sum (IPs + protocol) until `wrap` completes it
    pub fn new(src: Endpoint, dst: Endpoint) -> Self {
        assert!(
            src.port().is_tcp() && dst.port().is_tcp(),
            "TCP header for non-TCP endpoints {src:?} -> {dst:?}"
        );
        assert!(
            !src.ip().is_unspecified() && !dst.ip().is_unspecified(),
            "TCP header needs specified IPs, got {src:?} -> {dst:?}"
        );
        Self {
            source_port: src.port().raw_port().to_be_bytes(),
            dest_port: dst.port().raw_port().to_be_bytes(),
            seq_number: [0; 4],
            ack_number: [0; 4],
            // Upper 4 bits: header length in 4-byte words, 5 without options.
            data_offset_reserved: 5 << 4,
            flags: 0,
            window: u16::MAX.to_be_bytes(),
            checksum: checksum::fold(checksum::pseudo_sum(src.ip(), dst.ip(), Self::PROTOCOL))
                .to_be_bytes(),
            urgent_pointer: [0; 2],
            options: TcpOptions {
                len: 0,
                buf: [0; 40],
            },
        }
    }

    /// Pseudo-header + header + payload must sum to all-ones; unlike UDP, TCP has no "no checksum"
    pub fn verify(&self, src: IpAddress, dst: IpAddress, payload: &PacketData) -> bool {
        let len = (self.size() + payload.size()).as_bytes() as u32;
        let seed = checksum::pseudo_sum(src, dst, Self::PROTOCOL) + len;
        let header = Into::<Vec<u8>>::into(*self).into_iter();
        let total = match payload {
            PacketData::Data(d) => checksum::sum(header.chain(d.iter().copied()), seed),
            PacketData::Packet(p) => checksum::sum(header.chain(p.bytes()), seed),
        };
        checksum::fold(total) == 0xffff
    }

    pub fn source_port(&self) -> Port {
        Port::Tcp(u16::from_be_bytes(self.source_port))
    }

    pub fn destination_port(&self) -> Port {
        Port::Tcp(self.destination_port_raw())
    }

    pub fn destination_port_raw(&self) -> u16 {
        u16::from_be_bytes(self.dest_port)
    }

    pub fn seq_number(&self) -> u32 {
        u32::from_be_bytes(self.seq_number)
    }

    pub fn ack_number(&self) -> u32 {
        u32::from_be_bytes(self.ack_number)
    }

    pub fn set_src_port(&mut self, port: u16) {
        self.source_port = port.to_be_bytes();
    }

    pub fn set_dest_port(&mut self, port: u16) {
        self.dest_port = port.to_be_bytes();
    }

    pub fn set_syn(&mut self) {
        self.flags |= Self::SYN;
    }

    pub fn set_seq_number(&mut self, seq: u32) {
        self.seq_number = seq.to_be_bytes();
    }

    pub fn set_ack_number(&mut self, ack: u32) {
        self.ack_number = ack.to_be_bytes();
    }

    /// Sets the ACK flag and the ACK number: the next sequence number expected
    /// from the peer.
    pub fn set_ack(&mut self, ack_number: u32) {
        self.flags |= Self::ACK;
        self.ack_number = ack_number.to_be_bytes();
    }

    pub fn set_fin(&mut self) {
        self.flags |= Self::FIN;
    }

    pub fn is_syn(&self) -> bool {
        self.flags & Self::SYN != 0
    }

    pub fn is_ack(&self) -> bool {
        self.flags & Self::ACK != 0
    }

    pub fn is_fin(&self) -> bool {
        self.flags & Self::FIN != 0
    }
}

impl IndexMut<usize> for TcpHeader {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0..=1 => &mut self.source_port[index],
            2..=3 => &mut self.dest_port[index - 2],
            4..=7 => &mut self.seq_number[index - 4],
            8..=11 => &mut self.ack_number[index - 8],
            12 => &mut self.data_offset_reserved,
            13 => &mut self.flags,
            14..=15 => &mut self.window[index - 14],
            16..=17 => &mut self.checksum[index - 16],
            18..=19 => &mut self.urgent_pointer[index - 18],
            _ => self.options.index_mut(index - 20),
        }
    }
}

impl Index<usize> for TcpHeader {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0..=1 => &self.source_port[index],
            2..=3 => &self.dest_port[index - 2],
            4..=7 => &self.seq_number[index - 4],
            8..=11 => &self.ack_number[index - 8],
            12 => &self.data_offset_reserved,
            13 => &self.flags,
            14..=15 => &self.window[index - 14],
            16..=17 => &self.checksum[index - 16],
            18..=19 => &self.urgent_pointer[index - 18],
            _ => self.options.index(index - 20),
        }
    }
}

impl SizeOf for TcpHeader {
    fn size(&self) -> Size {
        Size::from_bytes(20) + self.options.size()
    }
}

impl Wrap<TcpHeader> for Packet {
    fn wrap(self, mut header: TcpHeader, id: PacketId) -> Self {
        // pseudo-header seed from `new` + the segment length, then header (checksum as 0) + payload
        let len = u16::try_from((header.size() + self.size()).as_bytes())
            .expect("tcp segment does not fit in an IP packet");
        let seed = u16::from_be_bytes(header.checksum) as u32 + len as u32;
        header.checksum = [0; 2];
        let bytes = Into::<Vec<u8>>::into(header).into_iter();
        let sum = checksum::sum(bytes.chain(self.bytes()), seed);
        header.checksum = (!checksum::fold(sum)).to_be_bytes();

        Self {
            header: Header::Tcp(header),
            data: PacketData::Packet(Box::new(self)),
            trailer: Trailer::None,
            id,
        }
    }
}

impl Into<Vec<u8>> for TcpHeader {
    fn into(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(20 + self.options.len as usize);
        bytes.extend_from_slice(&self.source_port);
        bytes.extend_from_slice(&self.dest_port);
        bytes.extend_from_slice(&self.seq_number);
        bytes.extend_from_slice(&self.ack_number);
        bytes.push(self.data_offset_reserved);
        bytes.push(self.flags);
        bytes.extend_from_slice(&self.window);
        bytes.extend_from_slice(&self.checksum);
        bytes.extend_from_slice(&self.urgent_pointer);
        bytes.append(&mut self.options.into());
        bytes
    }
}

impl ProtocolHeader for TcpHeader {
    fn from_header(header: &Header) -> Option<Self> {
        match header {
            Header::Tcp(h) => Some(*h),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct TcpOptions {
    pub len: u8,
    pub buf: [u8; 40],
}

impl IndexMut<usize> for TcpOptions {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        if (self.len as usize) <= index {
            panic!(
                "index {} out of bounds for tcp option of size {} bytes",
                index, self.len
            );
        }
        return &mut self.buf[index];
    }
}

impl Index<usize> for TcpOptions {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        if (self.len as usize) <= index {
            panic!(
                "index {} out of bounds for tcp option of size {} bytes",
                index, self.len
            );
        }
        return &self.buf[index];
    }
}

impl SizeOf for TcpOptions {
    fn size(&self) -> Size {
        Size::from_bytes(self.len as u32)
    }
}

impl Into<Vec<u8>> for TcpOptions {
    fn into(self) -> Vec<u8> {
        let actual = &self.buf[..self.len as usize];
        return actual.to_vec();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::tests::assert_layout;
    use simwork_util::{
        address::{Ipv4Address, Ipv6Address},
        id::IdGenerator,
    };

    fn v4(last: u8) -> IpAddress {
        IpAddress::Ipv4(Ipv4Address::new([192, 168, 0, last]))
    }

    /// 2001:db8::`last`
    fn v6(last: u8) -> IpAddress {
        let mut octets = [0; 16];
        octets[..4].copy_from_slice(&[0x20, 0x01, 0x0d, 0xb8]);
        octets[15] = last;
        IpAddress::Ipv6(Ipv6Address::new(octets))
    }

    fn new(src: IpAddress, dst: IpAddress) -> TcpHeader {
        TcpHeader::new(
            Endpoint::new(src, Port::Tcp(12345)),
            Endpoint::new(dst, Port::Tcp(80)),
        )
    }

    fn syn_ack(src: IpAddress, dst: IpAddress) -> TcpHeader {
        let mut header = new(src, dst);
        header.set_seq_number(0x0102_0304);
        header.set_syn();
        header.set_ack(0x0506_0708);
        header
    }

    #[test]
    fn layout_with_and_without_options() {
        for options_len in [0, 4, 40] {
            let mut header = new(v4(1), v4(199));
            header.options.len = options_len;
            assert_layout(header, 20 + options_len as usize);
        }
    }

    #[test]
    fn wire_format() {
        #[rustfmt::skip]
        let expected = [
            0x30, 0x39, 0x00, 0x50, // ports
            1, 2, 3, 4, 5, 6, 7, 8, // seq, ack
            0x50, 0x12, 0xff, 0xff, // offset 5, SYN + ACK, window
            0, 0, 0, 0, // checksum, urgent pointer
        ];
        let mut header = syn_ack(v4(1), v4(199));
        header.checksum = [0; 2];
        assert_eq!(Into::<Vec<u8>>::into(header), expected);
    }

    #[test]
    fn accessors_return_what_was_set() {
        let header = syn_ack(v4(1), v4(199));
        assert_eq!(header.source_port(), Port::Tcp(12345));
        assert_eq!(header.destination_port(), Port::Tcp(80));
        assert_eq!(header.seq_number(), 0x0102_0304);
        assert_eq!(header.ack_number(), 0x0506_0708);
    }

    #[test]
    fn flags_are_independent() {
        let flags = |h: &TcpHeader| (h.is_syn(), h.is_ack(), h.is_fin());
        let mut header = new(v4(1), v4(199));
        assert_eq!(flags(&header), (false, false, false));
        header.set_ack_number(9);
        assert_eq!(flags(&header), (false, false, false));
        header.set_fin();
        assert_eq!(flags(&header), (false, false, true));
        header.set_ack(9);
        assert_eq!(flags(&header), (false, true, true));
        header.set_syn();
        assert_eq!(flags(&header), (true, true, true));
    }

    /// Expected checksums come from a separate Python implementation.
    #[test]
    fn verify_accepts_only_the_right_checksum() {
        for (src, dst, checksum) in [(v4(1), v4(199), [0xa9, 0x45]), (v6(1), v6(2), [0xcf, 0xe9])] {
            let payload = PacketData::Data(b"hello".to_vec());
            let mut header = syn_ack(src, dst);
            header.checksum = [0; 2];
            assert!(!header.verify(src, dst, &payload), "0 is not a free pass");
            header.checksum = checksum;
            assert!(header.verify(src, dst, &payload));
            for bit in 0..160 {
                let mut bad = header;
                bad[bit / 8] ^= 1 << (bit % 8);
                assert!(!bad.verify(src, dst, &payload), "header bit {bit}");
            }
            assert!(!header.verify(src, dst, &PacketData::Data(b"hellp".to_vec())));
        }
    }

    #[test]
    #[should_panic(expected = "across IP families")]
    fn mixed_ip_families_panic() {
        new(v4(1), v6(1));
    }

    #[test]
    #[should_panic(expected = "non-TCP endpoints")]
    fn udp_port_panics() {
        TcpHeader::new(
            Endpoint::new(v4(1), Port::Tcp(1)),
            Endpoint::new(v4(2), Port::Udp(2)),
        );
    }

    #[test]
    #[should_panic(expected = "needs specified IPs")]
    fn unspecified_ip_panics() {
        new(v4(1).as_unspecified(), v4(2));
    }

    #[test]
    fn wrap_fills_in_the_checksum() {
        for (src, dst, checksum) in [(v4(1), v4(199), [0xa9, 0x45]), (v6(1), v6(2), [0xcf, 0xe9])] {
            let ids = IdGenerator::new();
            let (header, payload, _) = Packet::from_raw_data(b"hello".to_vec(), ids.next())
                .wrap(syn_ack(src, dst), ids.next())
                .unwrap();
            let Header::Tcp(header) = header else {
                panic!("wrapped in {header:?}")
            };
            assert_eq!(header.checksum, checksum);
            assert!(header.verify(src, dst, &payload));
        }
    }
}
