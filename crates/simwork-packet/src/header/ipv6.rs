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

use crate::{Packet, Wrap, data::PacketData, header::Header, id::PacketId, trailer::Trailer};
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
    pub fn source_addr(&self) -> Ipv6Address {
        Ipv6Address::new(self.source_addr)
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
    fn wrap(self, header: Ipv6Header, id: PacketId) -> Self {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::tests::assert_layout;
    use simwork_util::id::IdGenerator;

    fn header() -> Ipv6Header {
        Ipv6Header {
            version_traffic_class_flow_label: [0x60, 0, 0, 0],
            payload_len: [0; 2],
            next_header: 17,
            hop_limit: 64,
            source_addr: [1; 16],
            dest_addr: [2; 16],
        }
    }

    #[test]
    fn layout() {
        assert_layout(header(), 40);
    }

    #[test]
    fn source_addr_is_read_back() {
        assert_eq!(header().source_addr().octets(), [1; 16]);
    }

    #[test]
    #[ignore = "wrap doesn't fill in payload_len yet"]
    fn wrap_fills_payload_length() {
        let ids = IdGenerator::new();
        let packet = Packet::from_raw_data(vec![0; 10], ids.next()).wrap(header(), ids.next());
        let bytes: Vec<u8> = packet.into();
        assert_eq!(bytes[4..6], [0, 10]);
    }
}
