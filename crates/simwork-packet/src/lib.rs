mod checksum;
pub mod data;
pub mod header;
pub mod id;
pub mod trailer;

use std::ops::{Index, IndexMut};

use crate::{data::PacketData, header::Header, id::PacketId, trailer::Trailer};
use simwork_util::size::{Size, SizeOf};

#[derive(Debug)]
pub struct Packet {
    header: Header,
    data: PacketData,
    trailer: Trailer,
    id: PacketId,
}

impl Packet {
    pub fn from_raw_data(data: Vec<u8>, id: PacketId) -> Self {
        Self {
            header: Header::RawData,
            data: PacketData::Data(data),
            trailer: Trailer::None,
            id,
        }
    }

    pub fn from_header<T: Into<PacketId>>(header: Header, id: T) -> Self {
        Self {
            header,
            data: PacketData::empty_data(),
            trailer: Trailer::None,
            id: id.into(),
        }
    }

    pub fn unwrap(self) -> (Header, PacketData, Trailer) {
        (self.header, self.data, self.trailer)
    }

    pub fn id(&self) -> PacketId {
        self.id
    }

    pub fn peek_data(&self) -> &PacketData {
        &self.data
    }

    pub fn peek_header(&self) -> &Header {
        &self.header
    }

    pub fn peek_trailer(&self) -> &Trailer {
        &self.trailer
    }
}

impl Into<Vec<u8>> for Packet {
    fn into(self) -> Vec<u8> {
        let mut header: Vec<u8> = self.header.into();
        let mut data = self.data.into();
        let mut trailer: Vec<u8> = self.trailer.into();
        header.append(&mut data);
        header.append(&mut trailer);
        return header;
    }
}

impl SizeOf for Packet {
    fn size(&self) -> Size {
        let header_size = self.header.size();
        let data_size = self.data.size();
        let trailer_size = self.trailer.size();
        header_size + data_size + trailer_size
    }
}

impl Index<usize> for Packet {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        let header_len = self.header.size().as_bytes() as usize;
        if index < header_len {
            return self.header.index(index);
        }
        let data_len = self.data.size().as_bytes() as usize;
        if index < header_len + data_len {
            return self.data.index(index - header_len);
        }
        let trailer_len = self.trailer.size().as_bytes() as usize;
        if index < header_len + data_len + trailer_len {
            return self.trailer.index(index - header_len - data_len);
        }
        panic!(
            "index {} out of bounds for packet of size {} bytes",
            index,
            self.size().as_bytes()
        );
    }
}

impl IndexMut<usize> for Packet {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        let header_len = self.header.size().as_bytes() as usize;
        let data_len = self.data.size().as_bytes() as usize;
        let trailer_len = self.trailer.size().as_bytes() as usize;
        if index < header_len {
            return self.header.index_mut(index);
        }
        if index < header_len + data_len {
            return self.data.index_mut(index - header_len);
        }
        if index < header_len + data_len + trailer_len {
            return self.trailer.index_mut(index - header_len - data_len);
        }
        panic!(
            "index {} out of bounds for packet of size {} bytes",
            index,
            self.size().as_bytes()
        );
    }
}

pub struct PacketBytes<'a> {
    packet: &'a Packet,
    pos: usize,
    len: usize,
}

impl<'a> Iterator for PacketBytes<'a> {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.len {
            return None;
        }
        let byte = self.packet[self.pos];
        self.pos += 1;
        Some(byte)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.len - self.pos;
        (remaining, Some(remaining))
    }
}

impl<'a> IntoIterator for &'a Packet {
    type Item = u8;
    type IntoIter = PacketBytes<'a>;

    fn into_iter(self) -> Self::IntoIter {
        PacketBytes {
            packet: self,
            pos: 0,
            len: self.size().as_bytes() as usize,
        }
    }
}

impl Packet {
    pub fn bytes(&self) -> PacketBytes<'_> {
        self.into_iter()
    }
}

pub trait Wrap<T> {
    fn wrap(self, header: T, id: PacketId) -> Self;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::{
        ethernet::{EtherType, EthernetHeader},
        udp::UdpHeader,
    };
    use simwork_util::{
        address::{Endpoint, IpAddress, Ipv4Address, MacAddress, Port},
        id::IdGenerator,
    };

    /// `data` in a UDP datagram in an ethernet frame: header, nested packet and trailer.
    fn frame(data: &[u8]) -> Packet {
        let ids = IdGenerator::new();
        let ep = |last| {
            let ip = IpAddress::Ipv4(Ipv4Address::new([10, 0, 0, last]));
            Endpoint::new(ip, Port::Udp(last as u16))
        };
        let mac = MacAddress::BROADCAST;
        Packet::from_raw_data(data.to_vec(), ids.next())
            .wrap(UdpHeader::new(ep(1), ep(2)), ids.next())
            .wrap(EthernetHeader::new(mac, mac, EtherType::Ipv4), ids.next())
    }

    #[test]
    fn size_index_iterator_and_into_agree() {
        for len in [0, 1, 37, 38, 39, 1000] {
            let packet = frame(&vec![0xab; len]);
            let size = packet.size().as_bytes() as usize;
            let indexed: Vec<u8> = (0..size).map(|i| packet[i]).collect();
            assert_eq!(packet.bytes().size_hint(), (size, Some(size)));
            assert_eq!(packet.bytes().collect::<Vec<_>>(), indexed);
            assert_eq!(Into::<Vec<u8>>::into(packet), indexed);
        }
    }

    #[test]
    fn index_mut_changes_only_that_byte() {
        let original: Vec<u8> = frame(b"hello").into();
        for i in 0..original.len() {
            let mut packet = frame(b"hello");
            packet[i] ^= 0xff;
            let mut expected = original.clone();
            expected[i] ^= 0xff;
            assert_eq!(Into::<Vec<u8>>::into(packet), expected, "byte {i}");
        }
    }

    #[test]
    #[should_panic(expected = "out of bounds for packet of size 64 bytes")]
    fn indexing_past_the_end_panics() {
        frame(b"hello")[64];
    }

    #[test]
    fn unwrap_undoes_wrap() {
        let (header, data, _) = frame(b"hello").unwrap();
        assert!(matches!(header, Header::Ethernet(_)));
        let PacketData::Packet(datagram) = data else {
            panic!("expected a nested packet")
        };
        // ethernet padding stays in the trailer, so the datagram has its own size
        assert_eq!(datagram.size().as_bytes(), 13);
        let (header, data, _) = datagram.unwrap();
        assert!(header.is_udp());
        assert_eq!(Into::<Vec<u8>>::into(data), b"hello");
    }

    #[test]
    fn header_only_packet_has_no_payload() {
        let packet = Packet::from_header(Header::RawData, IdGenerator::new().next::<PacketId>());
        assert_eq!(packet.size(), Size::ZERO);
        assert_eq!(packet.bytes().next(), None);
    }

    #[test]
    fn each_wrap_gets_its_own_id() {
        let ids = IdGenerator::new();
        let (inner, outer): (PacketId, PacketId) = (ids.next(), ids.next());
        let mac = MacAddress::BROADCAST;
        let packet = Packet::from_raw_data(vec![], inner)
            .wrap(EthernetHeader::new(mac, mac, EtherType::Arp), outer);
        assert_eq!(packet.id(), outer);
        let PacketData::Packet(nested) = packet.peek_data() else {
            panic!("expected a nested packet")
        };
        assert_eq!(nested.id(), inner);
    }
}
