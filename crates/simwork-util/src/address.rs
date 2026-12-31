#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Ipv4Address([u8; 4]);

impl Ipv4Address {
    /// `0.0.0.0`: any local address.
    pub const UNSPECIFIED: Self = Ipv4Address([0u8; 4]);

    pub fn new(octets: [u8; 4]) -> Self {
        Ipv4Address(octets)
    }

    pub fn octets(&self) -> [u8; 4] {
        self.0
    }

    pub fn is_unspecified(&self) -> bool {
        *self == Self::UNSPECIFIED
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Ipv6Address([u8; 16]);

impl Ipv6Address {
    /// `::`: any local address.
    pub const UNSPECIFIED: Self = Ipv6Address([0u8; 16]);

    pub fn new(octets: [u8; 16]) -> Self {
        Ipv6Address(octets)
    }

    pub fn octets(&self) -> [u8; 16] {
        self.0
    }

    pub fn is_unspecified(&self) -> bool {
        *self == Self::UNSPECIFIED
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum IpAddress {
    Ipv4(Ipv4Address),
    Ipv6(Ipv6Address),
}

impl IpAddress {
    pub fn is_unspecified(&self) -> bool {
        match self {
            IpAddress::Ipv4(ip) => ip.is_unspecified(),
            IpAddress::Ipv6(ip) => ip.is_unspecified(),
        }
    }

    pub fn is_ipv6(&self) -> bool {
        match self {
            IpAddress::Ipv4(_) => false,
            IpAddress::Ipv6(_) => true,
        }
    }

    pub fn is_ipv4(&self) -> bool {
        match self {
            IpAddress::Ipv4(_) => true,
            IpAddress::Ipv6(_) => false,
        }
    }

    pub fn as_unspecified(&self) -> Self {
        match self {
            IpAddress::Ipv4(_) => Self::Ipv4(Ipv4Address::UNSPECIFIED),
            IpAddress::Ipv6(_) => Self::Ipv6(Ipv6Address::UNSPECIFIED),
        }
    }

    pub fn conflicts_with(&self, ip: Self) -> bool {
        match (*self, ip) {
            (IpAddress::Ipv4(s), IpAddress::Ipv4(o)) => {
                s == o || s.is_unspecified() || o.is_unspecified()
            }
            (IpAddress::Ipv6(s), IpAddress::Ipv6(o)) => {
                s == o || s.is_unspecified() || o.is_unspecified()
            }
            (IpAddress::Ipv4(_), IpAddress::Ipv6(_)) => false,
            (IpAddress::Ipv6(_), IpAddress::Ipv4(_)) => false,
        }
    }

    /// Never across IP families, so an IPv6 `::` doesn't take IPv4 traffic
    pub fn can_accept(&self, ip: Self) -> bool {
        match (*self, ip) {
            (IpAddress::Ipv4(s), IpAddress::Ipv4(o)) => s == o || s.is_unspecified(),
            (IpAddress::Ipv6(s), IpAddress::Ipv6(o)) => s == o || s.is_unspecified(),
            (IpAddress::Ipv4(_), IpAddress::Ipv6(_)) => false,
            (IpAddress::Ipv6(_), IpAddress::Ipv4(_)) => false,
        }
    }
}

/// The name a socket is reachable by, and the widest address vocabulary the
/// application layer is given: an application may name a peer, but nothing it
/// holds can say how that peer is reached.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Endpoint {
    ip: IpAddress,
    port: Port,
}

impl Endpoint {
    pub fn new(ip: IpAddress, port: Port) -> Self {
        Endpoint { ip, port }
    }

    pub fn ip(&self) -> IpAddress {
        self.ip
    }

    pub fn port(&self) -> Port {
        self.port
    }

    pub fn unspecified_tcp_v4() -> Self {
        Endpoint {
            ip: IpAddress::Ipv4(Ipv4Address::UNSPECIFIED),
            port: Port::Tcp(0),
        }
    }

    pub fn unspecified_udp_v4() -> Self {
        Endpoint {
            ip: IpAddress::Ipv4(Ipv4Address::UNSPECIFIED),
            port: Port::Udp(0),
        }
    }

    pub fn unspecified_tcp_v6() -> Self {
        Endpoint {
            ip: IpAddress::Ipv6(Ipv6Address::UNSPECIFIED),
            port: Port::Tcp(0),
        }
    }

    pub fn unspecified_udp_v6() -> Self {
        Endpoint {
            ip: IpAddress::Ipv6(Ipv6Address::UNSPECIFIED),
            port: Port::Udp(0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Port {
    Tcp(u16),
    Udp(u16),
}

impl Port {
    pub fn raw_port(&self) -> u16 {
        match *self {
            Port::Tcp(p) => p,
            Port::Udp(p) => p,
        }
    }

    pub fn is_udp(&self) -> bool {
        match self {
            Port::Tcp(_) => false,
            Port::Udp(_) => true,
        }
    }

    pub fn is_tcp(&self) -> bool {
        match self {
            Port::Tcp(_) => true,
            Port::Udp(_) => false,
        }
    }

    pub fn is_unspecified(&self) -> bool {
        match self {
            Port::Tcp(t) => *t == 0,
            Port::Udp(u) => *u == 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct MacAddress([u8; 6]);

impl MacAddress {
    pub const BROADCAST: Self = MacAddress([255u8; 6]);

    pub fn new(octets: [u8; 6]) -> Self {
        Self(octets)
    }

    pub fn octets(&self) -> [u8; 6] {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v4(octets: [u8; 4]) -> IpAddress {
        IpAddress::Ipv4(Ipv4Address::new(octets))
    }

    fn v6(octets: [u8; 16]) -> IpAddress {
        IpAddress::Ipv6(Ipv6Address::new(octets))
    }

    #[test]
    fn octets_round_trip() {
        let mac = [1, 2, 3, 4, 5, 6];
        let ip6: [u8; 16] = std::array::from_fn(|i| i as u8);
        assert_eq!(Ipv4Address::new([1, 2, 3, 4]).octets(), [1, 2, 3, 4]);
        assert_eq!(Ipv6Address::new(ip6).octets(), ip6);
        assert_eq!(MacAddress::new(mac).octets(), mac);
        assert_eq!(MacAddress::BROADCAST.octets(), [0xff; 6]);
    }

    #[test]
    fn only_all_zeros_is_unspecified() {
        assert!(v4([0; 4]).is_unspecified() && v6([0; 16]).is_unspecified());
        assert!(!v4([0, 0, 0, 1]).is_unspecified());
        assert!(!v6([1; 16]).is_unspecified());
    }

    #[test]
    fn as_unspecified_keeps_the_family() {
        assert_eq!(v4([1; 4]).as_unspecified(), v4([0; 4]));
        assert_eq!(v6([1; 16]).as_unspecified(), v6([0; 16]));
        assert!(v4([1; 4]).is_ipv4() && !v4([1; 4]).is_ipv6());
        assert!(v6([1; 16]).is_ipv6() && !v6([1; 16]).is_ipv4());
    }

    #[test]
    fn conflicts_are_symmetric() {
        let (a, b, any) = (v4([1; 4]), v4([2; 4]), v4([0; 4]));
        let (a6, b6, any6) = (v6([1; 16]), v6([2; 16]), v6([0; 16]));
        for (x, y, conflict) in [
            (a, a, true),
            (a, b, false),
            (a, any, true),
            (any, any, true),
            (a6, a6, true),
            (a6, b6, false),
            (a6, any6, true),
            (a, a6, false),
            (any, any6, false),
        ] {
            assert_eq!(x.conflicts_with(y), conflict, "{x:?} {y:?}");
            assert_eq!(y.conflicts_with(x), conflict, "{y:?} {x:?}");
        }
    }

    /// Unlike a conflict, only the accepting side may be unspecified.
    #[test]
    fn can_accept_is_one_way() {
        for (one, two, any) in [
            (v4([1; 4]), v4([2; 4]), v4([0; 4])),
            (v6([1; 16]), v6([2; 16]), v6([0; 16])),
        ] {
            assert!(one.can_accept(one));
            assert!(!one.can_accept(two));
            assert!(any.can_accept(one));
            assert!(!one.can_accept(any));
        }
        assert!(!v4([0; 4]).can_accept(v6([1; 16])));
        assert!(!v6([0; 16]).can_accept(v4([1; 4])));
    }

    #[test]
    fn ports_of_different_protocols_differ() {
        let (tcp, udp) = (Port::Tcp(80), Port::Udp(80));
        assert_ne!(tcp, udp);
        assert_eq!((tcp.raw_port(), udp.raw_port()), (80, 80));
        assert!(tcp.is_tcp() && !tcp.is_udp());
        assert!(udp.is_udp() && !udp.is_tcp());
        assert!(!tcp.is_unspecified() && !udp.is_unspecified());
        assert!(Port::Tcp(0).is_unspecified() && Port::Udp(0).is_unspecified());
    }

    #[test]
    fn unspecified_endpoints() {
        for (ep, is_v6, port) in [
            (Endpoint::unspecified_tcp_v4(), false, Port::Tcp(0)),
            (Endpoint::unspecified_udp_v4(), false, Port::Udp(0)),
            (Endpoint::unspecified_tcp_v6(), true, Port::Tcp(0)),
            (Endpoint::unspecified_udp_v6(), true, Port::Udp(0)),
        ] {
            assert!(ep.ip().is_unspecified());
            assert_eq!(ep.ip().is_ipv6(), is_v6);
            assert_eq!(ep.port(), port);
        }
    }
}
