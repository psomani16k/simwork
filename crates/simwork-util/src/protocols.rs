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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_follows_the_port() {
        for (ep, protocol) in [
            (Endpoint::unspecified_tcp_v4(), TransportLayerProtocol::Tcp),
            (Endpoint::unspecified_tcp_v6(), TransportLayerProtocol::Tcp),
            (Endpoint::unspecified_udp_v4(), TransportLayerProtocol::Udp),
            (Endpoint::unspecified_udp_v6(), TransportLayerProtocol::Udp),
        ] {
            assert_eq!(TransportLayerProtocol::from(ep), protocol);
        }
    }
}
