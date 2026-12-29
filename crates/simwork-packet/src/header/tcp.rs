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

use crate::{Packet, Wrap, data::PacketData, header::Header, id::PacketId, trailer::Trailer};
use simwork_util::{
    address::Port,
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
    const RST: u8 = 0x04;
    const PSH: u8 = 0x08;
    const ACK: u8 = 0x10;
    const URG: u8 = 0x20;
    const ECE: u8 = 0x40;
    const CWR: u8 = 0x80;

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

    pub fn set_src_port(&mut self, port: u16) {
        self.source_port = port.to_be_bytes();
    }

    pub fn set_dest_port(&mut self, port: u16) {
        self.dest_port = port.to_be_bytes();
    }

    pub fn set_seq_number(&mut self, seq_number: u32) {
        self.seq_number = seq_number.to_be_bytes();
    }

    /// `None` unless ACK is set.
    pub fn ack_number(&self) -> Option<u32> {
        self.is_ack()
            .then(|| u32::from_be_bytes(self.ack_number))
    }

    pub fn window(&self) -> u16 {
        u16::from_be_bytes(self.window)
    }

    pub fn set_window(&mut self, window: u16) {
        self.window = window.to_be_bytes();
    }

    pub fn checksum(&self) -> u16 {
        u16::from_be_bytes(self.checksum)
    }

    pub fn set_checksum(&mut self, checksum: u16) {
        self.checksum = checksum.to_be_bytes();
    }

    /// `None` unless URG is set.
    pub fn urgent_pointer(&self) -> Option<u16> {
        self.is_urg()
            .then(|| u16::from_be_bytes(self.urgent_pointer))
    }

    /// Header length in bytes, options included.
    pub fn header_len(&self) -> usize {
        (self.data_offset_reserved >> 4) as usize * 4
    }

    pub fn options(&self) -> &[u8] {
        &self.options.buf[..self.options.len as usize]
    }

    /// Zero-pads to a 4-byte boundary and updates the data offset; panics over 40 bytes.
    pub fn set_options(&mut self, options: &[u8]) {
        assert!(options.len() <= 40, "tcp options exceed 40 bytes");
        let len = options.len().next_multiple_of(4);
        self.options.buf = [0; 40];
        self.options.buf[..options.len()].copy_from_slice(options);
        self.options.len = len as u8;
        self.data_offset_reserved =
            (((20 + len) / 4) as u8) << 4 | (self.data_offset_reserved & 0x0f);
    }

    pub fn set_syn(&mut self) {
        self.flags |= Self::SYN;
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

    pub fn set_rst(&mut self) {
        self.flags |= Self::RST;
    }

    pub fn set_psh(&mut self) {
        self.flags |= Self::PSH;
    }

    /// Sets the URG flag and the urgent pointer.
    pub fn set_urg(&mut self, urgent_pointer: u16) {
        self.flags |= Self::URG;
        self.urgent_pointer = urgent_pointer.to_be_bytes();
    }

    pub fn set_ece(&mut self) {
        self.flags |= Self::ECE;
    }

    pub fn set_cwr(&mut self) {
        self.flags |= Self::CWR;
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

    pub fn is_rst(&self) -> bool {
        self.flags & Self::RST != 0
    }

    pub fn is_psh(&self) -> bool {
        self.flags & Self::PSH != 0
    }

    pub fn is_urg(&self) -> bool {
        self.flags & Self::URG != 0
    }

    pub fn is_ece(&self) -> bool {
        self.flags & Self::ECE != 0
    }

    pub fn is_cwr(&self) -> bool {
        self.flags & Self::CWR != 0
    }
}

/// A header with no flags and no options. Ports, sequence number and ACK number
/// are zero, and the window is the largest that fits without window scaling.
impl Default for TcpHeader {
    fn default() -> Self {
        TcpHeader {
            source_port: [0; 2],
            dest_port: [0; 2],
            seq_number: [0; 4],
            ack_number: [0; 4],
            // Upper 4 bits: header length in 4-byte words, 5 without options.
            data_offset_reserved: 5 << 4,
            flags: 0,
            window: u16::MAX.to_be_bytes(),
            checksum: [0; 2],
            urgent_pointer: [0; 2],
            options: TcpOptions {
                len: 0,
                buf: [0; 40],
            },
        }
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
    fn wrap(self, header: TcpHeader, id: PacketId) -> Self {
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
