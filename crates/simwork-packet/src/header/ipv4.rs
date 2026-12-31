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

use crate::{Packet, Wrap, data::PacketData, header::Header, id::PacketId, trailer::Trailer};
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
    pub fn source_addr(&self) -> Ipv4Address {
        Ipv4Address::new(self.source_addr)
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
    fn wrap(self, header: Ipv4Header, id: PacketId) -> Self {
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
    use crate::{checksum, header::tests::assert_layout};
    use simwork_util::id::IdGenerator;

    fn header(options_len: u8) -> Ipv4Header {
        Ipv4Header {
            version_ihl: 0x45 + options_len / 4,
            type_of_service: 0,
            total_len: [0; 2],
            identification: [0; 2],
            flags_fragment_offset: [0; 2],
            ttl: 64,
            protocol: 17,
            header_checksum: [0; 2],
            source_addr: [10, 0, 0, 1],
            dest_addr: [10, 0, 0, 2],
            options: Ipv4Options {
                len: options_len,
                buf: [0; 40],
            },
        }
    }

    #[test]
    fn layout_with_and_without_options() {
        for options_len in [0, 4, 40] {
            assert_layout(header(options_len), 20 + options_len as usize);
        }
    }

    #[test]
    fn source_addr_is_read_back() {
        assert_eq!(header(0).source_addr().octets(), [10, 0, 0, 1]);
    }

    #[test]
    #[ignore = "wrap doesn't fill in total_len and header_checksum yet"]
    fn wrap_fills_length_and_checksum() {
        let ids = IdGenerator::new();
        let packet = Packet::from_raw_data(vec![0; 10], ids.next()).wrap(header(0), ids.next());
        let bytes: Vec<u8> = packet.into();
        assert_eq!(bytes[2..4], [0, 30]);
        assert_eq!(
            checksum::fold(checksum::sum(bytes[..20].to_vec(), 0)),
            0xffff
        );
    }
}
