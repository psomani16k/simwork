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

    pub fn can_accept(&self, ip: Self) -> bool {
        match (*self, ip) {
            (IpAddress::Ipv4(s), IpAddress::Ipv4(o)) => s == o || s.is_unspecified(),
            (IpAddress::Ipv6(s), IpAddress::Ipv6(o)) => s == o || s.is_unspecified(),
            (IpAddress::Ipv4(_), IpAddress::Ipv6(_)) => todo!(),
            (IpAddress::Ipv6(_), IpAddress::Ipv4(_)) => todo!(),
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
