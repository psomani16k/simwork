use simwork_core::socket::ctx::SocketCtx;
use simwork_util::address::{Endpoint, IpAddress, Ipv4Address, Ipv6Address};

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct TcpStateKey {
    local: Endpoint,
    remote: Endpoint,
}

impl TcpStateKey {
    pub fn new(local: Endpoint, remote: Endpoint) -> Self {
        Self { local, remote }
    }

    pub fn from_remote(ctx: &SocketCtx, remote: Endpoint) -> Self {
        let local_ip = match remote.ip() {
            IpAddress::Ipv4(_) => IpAddress::Ipv4(Ipv4Address::UNSPECIFIED),
            IpAddress::Ipv6(_) => IpAddress::Ipv6(Ipv6Address::UNSPECIFIED),
        };
        let local = Endpoint::new(local_ip, ctx.local_port);
        Self { local, remote }
    }
}
