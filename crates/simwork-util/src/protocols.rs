use crate::address::{Endpoint, Port};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum SocketProtocol {
    Tcp,
    Udp,
}

impl From<Endpoint> for SocketProtocol {
    fn from(value: Endpoint) -> Self {
        match value.port() {
            Port::Tcp(_) => Self::Tcp,
            Port::Udp(_) => Self::Udp,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum NodeProtocol {
    Ipv4,
    Ipv6,
    Arp,
}
