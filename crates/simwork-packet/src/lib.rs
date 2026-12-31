mod checksum;
pub mod data;
pub mod header;
pub mod id;
pub mod trailer;

use std::ops::{Index, IndexMut};

use crate::{
    data::PacketData,
    header::{Header, ProtocolHeader},
    id::PacketId,
    trailer::Trailer,
};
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

    /// This packet and everything nested in it, outermost first
    pub fn layers(&self) -> PacketLayers<'_> {
        PacketLayers { next: Some(self) }
    }

    /// The outermost `H`
    pub fn header<H: ProtocolHeader>(&self) -> Option<H> {
        self.layers()
            .find_map(|layer| H::from_header(&layer.header))
    }

    /// The packet from the outermost `H` inwards. Measure this one: `size` and `bytes` include
    /// every header around it
    pub fn layer<H: ProtocolHeader>(&self) -> Option<&Packet> {
        self.layers()
            .find(|layer| H::from_header(&layer.header).is_some())
    }

    /// Same as `layer`, but drops everything around it. Needed before wrapping again
    pub fn into_layer<H: ProtocolHeader>(mut self) -> Option<Packet> {
        while H::from_header(&self.header).is_none() {
            match self.data {
                PacketData::Packet(inner) => self = *inner,
                PacketData::Data(_) => return None,
            }
        }
        Some(self)
    }

    #[deprecated]
    pub fn peek_header(&self) -> &Header {
        &self.header
    }

    pub fn header_at(&self, index: usize) -> Option<Header> {
        if index == 0 {
            Some(self.header)
        } else {
            match &self.data {
                PacketData::Data(_) => None,
                PacketData::Packet(packet) => packet.header_at(index - 1),
            }
        }
    }

    pub fn headers(&self) -> PacketHeaders<'_> {
        PacketHeaders {
            packet: self,
            index: 0,
        }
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

pub struct PacketLayers<'a> {
    next: Option<&'a Packet>,
}

impl<'a> Iterator for PacketLayers<'a> {
    type Item = &'a Packet;

    fn next(&mut self) -> Option<Self::Item> {
        let packet = self.next?;
        self.next = match &packet.data {
            PacketData::Packet(inner) => Some(inner),
            PacketData::Data(_) => None,
        };
        Some(packet)
    }
}

pub struct PacketHeaders<'a> {
    packet: &'a Packet,
    index: usize,
}

impl<'a> Iterator for PacketHeaders<'a> {
    type Item = Header;

    fn next(&mut self) -> Option<Self::Item> {
        let h = self.packet.header_at(self.index)?;
        match h.is_raw_data() {
            true => None,
            false => {
                self.index += 1;
                Some(h)
            }
        }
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
        ip_protocol::IpProtocol,
        ipv4::Ipv4Header,
        tcp::TcpHeader,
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

    fn ip(last: u8) -> Ipv4Address {
        Ipv4Address::new([10, 0, 0, last])
    }

    /// "hello" in UDP in IPv4, from 10.0.0.1 to 10.0.0.2
    fn ip_packet(ids: &IdGenerator) -> Packet {
        let ep = |last| Endpoint::new(IpAddress::Ipv4(ip(last)), Port::Udp(7));
        Packet::from_raw_data(b"hello".to_vec(), ids.next())
            .wrap(UdpHeader::new(ep(1), ep(2)), ids.next())
            .wrap(Ipv4Header::new(ip(1), ip(2), IpProtocol::Udp), ids.next())
    }

    fn ethernet() -> EthernetHeader {
        let mac = MacAddress::BROADCAST;
        EthernetHeader::new(mac, mac, EtherType::Ipv4)
    }

    #[test]
    fn layers_and_headers_go_from_the_outside_in() {
        let ids = IdGenerator::new();
        let packet = ip_packet(&ids).wrap(ethernet(), ids.next());
        // ethernet pads to 64, the others have their own sizes
        let sizes: Vec<_> = packet.layers().map(|l| l.size().as_bytes()).collect();
        assert_eq!(sizes, [64, 33, 13, 5]);
        // without the raw data
        let sizes: Vec<_> = packet.headers().map(|h| h.size().as_bytes()).collect();
        assert_eq!(sizes, [14, 20, 8]);
    }

    #[test]
    fn a_header_is_found_at_any_depth() {
        let ids = IdGenerator::new();
        let bare = ip_packet(&ids);
        let framed = ip_packet(&ids).wrap(ethernet(), ids.next());
        for packet in [bare, framed] {
            assert_eq!(packet.header::<Ipv4Header>().unwrap().dest_addr(), ip(2));
            let udp = packet.header::<UdpHeader>().unwrap();
            let segment = packet.layer::<UdpHeader>().unwrap();
            assert_eq!(segment.size().as_bytes(), 13);
            let (src, dst) = (IpAddress::Ipv4(ip(1)), IpAddress::Ipv4(ip(2)));
            assert!(udp.verify(src, dst, segment.peek_data()));

            // only looks inwards
            assert!(segment.header::<Ipv4Header>().is_none());
            assert!(packet.header::<TcpHeader>().is_none());
            assert!(packet.layer::<TcpHeader>().is_none());
            assert!(packet.into_layer::<TcpHeader>().is_none());
        }
    }

    #[test]
    fn the_outermost_match_wins() {
        let ids = IdGenerator::new();
        let tunnel =
            ip_packet(&ids).wrap(Ipv4Header::new(ip(2), ip(1), IpProtocol::Udp), ids.next());
        assert_eq!(tunnel.header::<Ipv4Header>().unwrap().dest_addr(), ip(1));
        assert_eq!(tunnel.layer::<Ipv4Header>().unwrap().id(), tunnel.id());
    }

    #[test]
    fn into_layer_drops_what_is_outside() {
        let ids = IdGenerator::new();
        let packet = ip_packet(&ids);
        let (id, bytes) = (packet.id(), packet.bytes().collect::<Vec<_>>());
        let packet = packet.wrap(ethernet(), ids.next());
        let packet = packet.into_layer::<Ipv4Header>().unwrap();
        assert_eq!(packet.id(), id);
        assert_eq!(packet.bytes().collect::<Vec<_>>(), bytes);
        assert!(packet.header::<EthernetHeader>().is_none());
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
