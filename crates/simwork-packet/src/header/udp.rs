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

use crate::{Packet, Wrap, data::PacketData, header::Header, id::PacketId, trailer::Trailer};
use simwork_util::{
    address::Port,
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

    pub fn new(src_port: u16, dest_port: u16) -> Self {
        Self {
            source_port: src_port.to_be_bytes(),
            dest_port: dest_port.to_be_bytes(),
            len: 8u16.to_be_bytes(),
            checksum: [0, 0],
        }
    }

    pub fn destination_port(&self) -> Port {
        Port::UDP(self.destination_port_raw())
    }

    pub fn destination_port_raw(&self) -> u16 {
        u16::from_be_bytes(self.dest_port)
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

        // Internet checksum (RFC 1071) over the header, with the checksum
        // field counted as zero, followed by the payload. The IP pseudo-header
        // is not included, since the header does not know the IP addresses.
        let mut bytes = [header.source_port, header.dest_port, header.len, [0, 0]]
            .into_iter()
            .flatten()
            .chain(self.bytes());
        let mut sum: u32 = 0;
        while let Some(hi) = bytes.next() {
            let lo = bytes.next().unwrap_or(0);
            sum += u16::from_be_bytes([hi, lo]) as u32;
        }
        while sum >> 16 != 0 {
            sum = (sum & 0xffff) + (sum >> 16);
        }
        // An all-zero result is sent as all-ones, because 0 means "no checksum".
        header.checksum = match !(sum as u16) {
            0 => [0xff, 0xff],
            c => c.to_be_bytes(),
        };

        Self {
            header: Header::UDP(header),
            data: PacketData::Packet(Box::new(self)),
            trailer: Trailer::None,
            id,
        }
    }
}
