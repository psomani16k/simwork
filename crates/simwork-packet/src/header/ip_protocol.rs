use simwork_util::protocols::TransportLayerProtocol;

/// What an IP packet carries: `protocol` in IPv4, `next_header` in IPv6.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum IpProtocol {
    Unknown(u8),
    Icmp,
    Tcp,
    Udp,
    Icmpv6,
}

impl From<IpProtocol> for u8 {
    fn from(value: IpProtocol) -> Self {
        match value {
            IpProtocol::Icmp => 1,
            IpProtocol::Tcp => 6,
            IpProtocol::Udp => 17,
            IpProtocol::Icmpv6 => 58,
            IpProtocol::Unknown(v) => v,
        }
    }
}

impl From<u8> for IpProtocol {
    fn from(value: u8) -> Self {
        match value {
            1 => IpProtocol::Icmp,
            6 => IpProtocol::Tcp,
            17 => IpProtocol::Udp,
            58 => IpProtocol::Icmpv6,
            v => IpProtocol::Unknown(v),
        }
    }
}

impl From<TransportLayerProtocol> for IpProtocol {
    fn from(value: TransportLayerProtocol) -> Self {
        match value {
            TransportLayerProtocol::Tcp => IpProtocol::Tcp,
            TransportLayerProtocol::Udp => IpProtocol::Udp,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_round_trip() {
        for raw in 0..=255 {
            assert_eq!(u8::from(IpProtocol::from(raw)), raw);
        }
        assert_eq!(u8::from(IpProtocol::from(TransportLayerProtocol::Tcp)), 6);
        assert_eq!(u8::from(IpProtocol::from(TransportLayerProtocol::Udp)), 17);
        assert_eq!(IpProtocol::from(1), IpProtocol::Icmp);
        assert_eq!(IpProtocol::from(58), IpProtocol::Icmpv6);
    }
}
