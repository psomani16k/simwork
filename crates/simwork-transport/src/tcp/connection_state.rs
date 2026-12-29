use simwork_core::{
    context::socket::SockCtx,
    socket::{
        events::SocketOutput,
        handles::{BindHandle, Bound},
    },
};
use simwork_packet::{
    Packet,
    header::{Header, tcp::TcpHeader},
    id::PacketId,
};
use simwork_util::{address::Endpoint, duration::Duration, id::CallbackId};

enum TcpConnectionState {
    Closed,

    SynSent,
    SynReceived,
    // these are states of the ConnectionHandle<Connected>
    Established,
    FinWaitOne,
    FinWaitTwo,
    Closing,
    CloseWait,
    LastAck,
    TimeWait,
}

pub struct ConnectionState {
    bind: BindHandle<Bound>,
    local: Endpoint,
    remote: Endpoint,
    state: TcpConnectionState,
}

impl ConnectionState {
    pub fn new(bind: BindHandle<Bound>, remote: Endpoint, local: Endpoint) -> Self {
        Self {
            bind,
            local,
            remote,
            state: TcpConnectionState::Closed,
        }
    }

    pub fn connect(&mut self, ctx: &mut SockCtx) -> ConnectionUpdateResult {
        todo!()
    }

    pub fn on_callback(
        &mut self,
        ctx: &mut SockCtx,
        callback: CallbackId,
    ) -> ConnectionUpdateResult {
        todo!()
    }

    pub fn on_send(&mut self, ctx: &mut SockCtx, data: Vec<u8>) -> ConnectionUpdateResult {
        todo!()
    }

    pub fn on_receive(
        &mut self,
        ctx: &mut SockCtx,
        local: IpAddress,
        packet: Packet,
    )

    // private helpers

    fn header(&self, ctx: &SockCtx) -> TcpHeader {
        let local = ctx.endpoint_for_bind(self.bind).unwrap();
        let mut header = TcpHeader::default();
        header.set_dest_port(self.remote.port().raw_port());
        header.set_src_port(local.port().raw_port());
        header
    }

    fn isn(&self, ctx: &SockCtx) -> u32 {
        let now = ctx.now().as_us();
        (now / 4) as u32
    }
}

pub struct ConnectionUpdateResult {
    pub events: Vec<(Duration, SocketOutput)>,
    pub callbacks: Vec<CallbackId>,
}
