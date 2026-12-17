use std::ops::{Index, IndexMut};

use crate::Packet;
use simwork_util::size::{Size, SizeOf};

#[derive(Debug)]
pub enum PacketData {
    Data(Vec<u8>),
    Packet(Box<Packet>),
}

impl PacketData {
    pub fn empty_data() -> Self {
        Self::Data(Vec::new())
    }
}

impl Into<Vec<u8>> for PacketData {
    fn into(self) -> Vec<u8> {
        match self {
            PacketData::Data(items) => items,
            PacketData::Packet(packet) => (*packet).into(),
        }
    }
}

impl SizeOf for PacketData {
    fn size(&self) -> Size {
        match self {
            PacketData::Data(d) => Size::from_bytes(d.len() as u32),
            PacketData::Packet(packet) => packet.size(),
        }
    }
}

impl Index<usize> for PacketData {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        match self {
            PacketData::Data(items) => items.index(index),
            PacketData::Packet(packet) => (*packet).index(index),
        }
    }
}

impl IndexMut<usize> for PacketData {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match self {
            PacketData::Data(items) => items.index_mut(index),
            PacketData::Packet(packet) => (*packet).index_mut(index),
        }
    }
}
