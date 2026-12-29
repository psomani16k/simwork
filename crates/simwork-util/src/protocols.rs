use crate::address::{Endpoint, Port};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum TransportLayerProtocol {
    Tcp,
    Udp,
}

impl From<Endpoint> for TransportLayerProtocol {
    fn from(value: Endpoint) -> Self {
        match value.port() {
            Port::Tcp(_) => Self::Tcp,
            Port::Udp(_) => Self::Udp,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum NetworkLayerProtocol {
    Ipv4,
    Ipv6,
    Arp,
}
