//   0      7 8     15 16    23 24    31
//  +--------+--------+--------+--------+
//  |     Source      |   Destination   |
//  |      Port       |      Port       |
//  +--------+--------+--------+--------+
//  |                 |                 |
//  |     Length      |    Checksum     |
//  +--------+--------+--------+--------+
//  |                                   |
//  :          data octets ...          :
//  |                                   |
//  +-----------------------------------+

use std::ops::{Index, IndexMut};

use crate::{
    Packet, Wrap, checksum, data::PacketData, header::Header, id::PacketId, trailer::Trailer,
};
use simwork_util::{
    address::{Endpoint, IpAddress, Port},
    size::{Size, SizeOf},
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct UdpHeader {
    source_port: [u8; 2],
    dest_port: [u8; 2],

    len: [u8; 2],
    checksum: [u8; 2],
}

impl UdpHeader {
    const LEN: usize = 8;
    const PROTOCOL: u32 = 17;

    /// `checksum` holds the pseudo-header sum (IPs + protocol) until `wrap` completes it
    pub fn new(src: Endpoint, dst: Endpoint) -> Self {
        assert!(
            src.port().is_udp() && dst.port().is_udp(),
            "UDP header for non-UDP endpoints {src:?} -> {dst:?}"
        );
        assert!(
            !src.ip().is_unspecified() && !dst.ip().is_unspecified(),
            "UDP header needs specified IPs, got {src:?} -> {dst:?}"
        );
        Self {
            source_port: src.port().raw_port().to_be_bytes(),
            dest_port: dst.port().raw_port().to_be_bytes(),
            len: (Self::LEN as u16).to_be_bytes(),
            checksum: checksum::fold(Self::pseudo_sum(src.ip(), dst.ip())).to_be_bytes(),
        }
    }

    /// Pseudo-header sum minus UDP length; zero byte(s) + protocol give the same words in IPv4 and IPv6
    fn pseudo_sum(src: IpAddress, dst: IpAddress) -> u32 {
        match (src, dst) {
            (IpAddress::Ipv4(s), IpAddress::Ipv4(d)) => {
                checksum::sum(s.octets().into_iter().chain(d.octets()), Self::PROTOCOL)
            }
            (IpAddress::Ipv6(s), IpAddress::Ipv6(d)) => {
                checksum::sum(s.octets().into_iter().chain(d.octets()), Self::PROTOCOL)
            }
            _ => panic!("UDP checksum across IP families {src:?} -> {dst:?}"),
        }
    }

    /// Pseudo-header + header + payload must sum to all-ones; checksum 0 is "none", legal on IPv4 only
    pub fn verify(&self, src: IpAddress, dst: IpAddress, payload: &PacketData) -> bool {
        if self.checksum == [0, 0] {
            return matches!(src, IpAddress::Ipv4(_));
        }
        let seed = Self::pseudo_sum(src, dst) + u16::from_be_bytes(self.len) as u32;
        // header is 8 bytes, so summing it apart from the payload keeps word alignment
        let seed = checksum::sum(Into::<Vec<u8>>::into(*self), seed);
        let total = match payload {
            PacketData::Data(d) => checksum::sum(d.iter().copied(), seed),
            PacketData::Packet(p) => checksum::sum(p.bytes(), seed),
        };
        checksum::fold(total) == 0xffff
    }

    pub fn dest_port(&self) -> Port {
        Port::Udp(self.dest_port_raw())
    }

    pub fn src_port(&self) -> Port {
        Port::Udp(self.src_port_raw())
    }

    pub fn dest_port_raw(&self) -> u16 {
        u16::from_be_bytes(self.dest_port)
    }

    pub fn src_port_raw(&self) -> u16 {
        u16::from_be_bytes(self.source_port)
    }
}

impl IndexMut<usize> for UdpHeader {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0..=1 => &mut self.source_port[index],
            2..=3 => &mut self.dest_port[index - 2],
            4..=5 => &mut self.len[index - 4],
            6..=7 => &mut self.checksum[index - 6],
            _ => {
                panic!(
                    "index {} out of bounds for udp header of size {} bytes",
                    index,
                    self.size()
                );
            }
        }
    }
}

impl Index<usize> for UdpHeader {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0..=1 => &self.source_port[index],
            2..=3 => &self.dest_port[index - 2],
            4..=5 => &self.len[index - 4],
            6..=7 => &self.checksum[index - 6],
            _ => {
                panic!(
                    "index {} out of bounds for udp header of size {} bytes",
                    index,
                    self.size()
                );
            }
        }
    }
}

impl SizeOf for UdpHeader {
    fn size(&self) -> Size {
        Size::from_bytes(8)
    }
}

impl Into<Vec<u8>> for UdpHeader {
    fn into(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(8);
        bytes.extend_from_slice(&self.source_port);
        bytes.extend_from_slice(&self.dest_port);
        bytes.extend_from_slice(&self.len);
        bytes.extend_from_slice(&self.checksum);
        bytes
    }
}

impl Wrap<UdpHeader> for Packet {
    fn wrap(self, mut header: UdpHeader, id: PacketId) -> Self {
        let payload_len = self.size().as_bytes() as usize;
        let len = u16::try_from(UdpHeader::LEN + payload_len)
            .expect("udp datagram does not fit in the 16-bit length field");
        header.len = len.to_be_bytes();

        // pseudo-header seed from `new` + its UDP length, then header (checksum as 0) + payload
        let seed = u16::from_be_bytes(header.checksum) as u32 + len as u32;
        let bytes = [header.source_port, header.dest_port, header.len, [0, 0]]
            .into_iter()
            .flatten()
            .chain(self.bytes());
        // An all-zero result is sent as all-ones, because 0 means "no checksum".
        header.checksum = match !checksum::fold(checksum::sum(bytes, seed)) {
            0 => [0xff, 0xff],
            c => c.to_be_bytes(),
        };

        Self {
            header: Header::Udp(header),
            data: PacketData::Packet(Box::new(self)),
            trailer: Trailer::None,
            id,
        }
    }
}
