pub mod arp;
pub mod ethernet;
pub mod icmp;
pub mod ipv4;
pub mod ipv6;
pub mod tcp;
pub mod udp;

use std::ops::{Index, IndexMut};

use crate::header::{
    arp::ArpHeader, ethernet::EthernetHeader, ipv4::Ipv4Header, ipv6::Ipv6Header, tcp::TcpHeader,
    udp::UdpHeader,
};
use simwork_util::size::{Size, SizeOf};

#[derive(Clone, Copy, Debug)]
pub enum Header {
    RawData,
    Tcp(TcpHeader),
    Udp(UdpHeader),
    Ipv4(Ipv4Header),
    Ipv6(Ipv6Header),
    Ethernet(EthernetHeader),
    Arp(ArpHeader),
}

impl Header {
    pub fn is_raw_data(&self) -> bool {
        match self {
            Header::RawData => true,
            _ => false,
        }
    }

    pub fn is_tcp(&self) -> bool {
        match self {
            Header::Tcp(_) => true,
            _ => false,
        }
    }

    pub fn is_udp(&self) -> bool {
        match self {
            Header::Udp(_) => true,
            _ => false,
        }
    }

    pub fn is_ipv4(&self) -> bool {
        match self {
            Header::Ipv4(_) => true,
            _ => false,
        }
    }

    pub fn is_ipv6(&self) -> bool {
        match self {
            Header::Ipv6(_) => true,
            _ => false,
        }
    }

    pub fn is_arp(&self) -> bool {
        match self {
            Header::Arp(_) => true,
            _ => false,
        }
    }
}

impl Into<Vec<u8>> for Header {
    fn into(self) -> Vec<u8> {
        match self {
            Header::RawData => vec![],
            Header::Tcp(tcp_header) => tcp_header.into(),
            Header::Udp(udp_header) => udp_header.into(),
            Header::Ipv4(ipv4_header) => ipv4_header.into(),
            Header::Ipv6(ipv6_header) => ipv6_header.into(),
            Header::Ethernet(ethernet_header) => ethernet_header.into(),
            Header::Arp(arp_header) => arp_header.into(),
        }
    }
}

impl SizeOf for Header {
    fn size(&self) -> Size {
        match self {
            Header::RawData => Size::ZERO,
            Header::Tcp(tcp_header) => tcp_header.size(),
            Header::Udp(udp_header) => udp_header.size(),
            Header::Ipv4(ipv4_header) => ipv4_header.size(),
            Header::Ipv6(ipv6_header) => ipv6_header.size(),
            Header::Ethernet(ethernet_header) => ethernet_header.size(),
            Header::Arp(arp_header) => arp_header.size(),
        }
    }
}

impl Index<usize> for Header {
    type Output = u8;

    fn index(&self, index: usize) -> &Self::Output {
        match self {
            Header::RawData => panic!("trying to index into a header of size 0"),
            Header::Tcp(tcp_header) => tcp_header.index(index),
            Header::Udp(udp_header) => udp_header.index(index),
            Header::Ipv4(ipv4_header) => ipv4_header.index(index),
            Header::Ipv6(ipv6_header) => ipv6_header.index(index),
            Header::Ethernet(ethernet_header) => ethernet_header.index(index),
            Header::Arp(arp_header) => arp_header.index(index),
        }
    }
}

impl IndexMut<usize> for Header {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match self {
            Header::RawData => panic!("trying to index into a header of size 0"),
            Header::Tcp(tcp_header) => tcp_header.index_mut(index),
            Header::Udp(udp_header) => udp_header.index_mut(index),
            Header::Ipv4(ipv4_header) => ipv4_header.index_mut(index),
            Header::Ipv6(ipv6_header) => ipv6_header.index_mut(index),
            Header::Ethernet(ethernet_header) => ethernet_header.index_mut(index),
            Header::Arp(arp_header) => arp_header.index_mut(index),
        }
    }
}
