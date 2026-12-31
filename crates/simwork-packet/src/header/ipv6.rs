//   0               1               2               3
//   0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7 0 1 2 3 4 5 6 7
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |Version| Traffic Class |           Flow Label                  |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |         Payload Length        |  Next Header  |   Hop Limit   |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                                                               |
//  +                                                               +
//  |                                                               |
//  +                         Source Address                        +
//  |                                                               |
//  +                                                               +
//  |                                                               |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
//  |                                                               |
//  +                                                               +
//  |                                                               |
//  +                      Destination Address                      +
//  |                                                               |
//  +                                                               +
//  |                                                               |
//  +-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+

use std::ops::{Index, IndexMut};

use crate::{
    Packet, Wrap,
    data::PacketData,
    header::{Header, ProtocolHeader, ip_protocol::IpProtocol},
    id::PacketId,
    trailer::Trailer,
};
use simwork_util::{
    address::Ipv6Address,
    size::{Size, SizeOf},
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ipv6Header {
    version_traffic_class_flow_label: [u8; 4],

    payload_len: [u8; 2],
    next_header: u8,
    hop_limit: u8,

    source_addr: [u8; 16],
    dest_addr: [u8; 16],
}

impl Ipv6Header {
    const DEFAULT_HOP_LIMIT: u8 = 64;

    /// Traffic class and flow label are 0. `wrap` fills in the payload length
    pub fn new(src: Ipv6Address, dst: Ipv6Address, next_header: IpProtocol) -> Self {
        Self {
            version_traffic_class_flow_label: [0x60, 0, 0, 0],
            payload_len: [0; 2],
            next_header: next_header.into(),
            hop_limit: Self::DEFAULT_HOP_LIMIT,
            source_addr: src.octets(),
            dest_addr: dst.octets(),
        }
    }

    pub fn source_addr(&self) -> Ipv6Address {
        Ipv6Address::new(self.source_addr)
    }

    pub fn dest_addr(&self) -> Ipv6Address {
        Ipv6Address::new(self.dest_addr)
    }

    pub fn next_header(&self) -> IpProtocol {
        self.next_header.into()
    }

    /// Payload without this header, in bytes
    pub fn payload_len(&self) -> u16 {
        u16::from_be_bytes(self.payload_len)
    }

    pub fn hop_limit(&self) -> u8 {
        self.hop_limit
    }

    pub fn set_hop_limit(&mut self, hop_limit: u8) {
        self.hop_limit = hop_limit;
    }
}

impl IndexMut<usize> for Ipv6Header {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0..=3 => &mut self.version_traffic_class_flow_label[index],
            4..=5 => &mut self.payload_len[index - 4],
            6 => &mut self.next_header,
            7 => &mut self.hop_limit,
            8..=23 => &mut self.source_addr[index - 8],
            24..=39 => &mut self.dest_addr[index - 24],
            _ => {
                panic!(
                    "index {} out of bounds for ipv6 header of size {} bytes",
                    index,
                    self.size()
                );
            }
        }
    }
}

impl Index<usize> for Ipv6Header {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0..=3 => &self.version_traffic_class_flow_label[index],
            4..=5 => &self.payload_len[index - 4],
            6 => &self.next_header,
            7 => &self.hop_limit,
            8..=23 => &self.source_addr[index - 8],
            24..=39 => &self.dest_addr[index - 24],
            _ => {
                panic!(
                    "index {} out of bounds for ipv6 header of size {} bytes",
                    index,
                    self.size()
                );
            }
        }
    }
}

impl SizeOf for Ipv6Header {
    fn size(&self) -> Size {
        Size::from_bytes(40)
    }
}

impl Wrap<Ipv6Header> for Packet {
    fn wrap(self, mut header: Ipv6Header, id: PacketId) -> Self {
        header.payload_len = u16::try_from(self.size().as_bytes())
            .expect("ipv6 payload does not fit in the 16-bit length field")
            .to_be_bytes();

        Self {
            header: Header::Ipv6(header),
            data: PacketData::Packet(Box::new(self)),
            trailer: Trailer::None,
            id,
        }
    }
}

impl Into<Vec<u8>> for Ipv6Header {
    fn into(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(40);
        bytes.extend_from_slice(&self.version_traffic_class_flow_label);
        bytes.extend_from_slice(&self.payload_len);
        bytes.push(self.next_header);
        bytes.push(self.hop_limit);
        bytes.extend_from_slice(&self.source_addr);
        bytes.extend_from_slice(&self.dest_addr);
        bytes
    }
}

impl ProtocolHeader for Ipv6Header {
    fn from_header(header: &Header) -> Option<Self> {
        match header {
            Header::Ipv6(h) => Some(*h),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::tests::assert_layout;
    use simwork_util::id::IdGenerator;

    fn header() -> Ipv6Header {
        Ipv6Header::new(
            Ipv6Address::new([1; 16]),
            Ipv6Address::new([2; 16]),
            IpProtocol::Udp,
        )
    }

    #[test]
    fn layout() {
        assert_layout(header(), 40);
    }

    #[test]
    fn accessors_return_what_was_built() {
        let mut header = header();
        assert_eq!(header.source_addr().octets(), [1; 16]);
        assert_eq!(header.dest_addr().octets(), [2; 16]);
        assert_eq!(header.next_header(), IpProtocol::Udp);
        assert_eq!(header.hop_limit(), 64);
        header.set_hop_limit(63);
        assert_eq!(header.hop_limit(), 63);
    }

    #[test]
    fn wrap_fills_payload_length() {
        let ids = IdGenerator::new();
        let packet = Packet::from_raw_data(vec![0; 10], ids.next()).wrap(header(), ids.next());
        let bytes: Vec<u8> = packet.into();
        assert_eq!(bytes[..8], [0x60, 0, 0, 0, 0, 10, 17, 64]);
    }

    #[test]
    #[should_panic(expected = "does not fit in the 16-bit length field")]
    fn oversized_payload_panics() {
        let ids = IdGenerator::new();
        Packet::from_raw_data(vec![0; 65536], ids.next()).wrap(header(), ids.next());
    }
}
