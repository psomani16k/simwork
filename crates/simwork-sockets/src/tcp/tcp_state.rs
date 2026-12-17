pub struct TcpSocketState {
    state: TcpState,
}

impl TcpSocketState {
    pub fn new_syn_sent() -> Self {
        Self {
            state: TcpState::SynSent,
        }
    }
}

pub enum TcpState {
    SynSent,
    SynReceived,
    Established,
    Listen,
    Closed,
}
