use simwork_util::address::{Endpoint, Port};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum SocketProtocol {
    Udp,
    Tcp,
}

impl From<Endpoint> for SocketProtocol {
    fn from(value: Endpoint) -> Self {
        match value.port() {
            Port::TCP(_) => Self::Tcp,
            Port::UDP(_) => Self::Udp,
        }
    }
}
