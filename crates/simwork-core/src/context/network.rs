use crate::{
    context::{node::NodeId, view::ViewCtx},
    network::{
        events::NetworkLayerOutput,
        id::NetworkLayerId,
    },
    transport::events::{IpPair, NetworkToTransport, NetworkToTransportSend},
};
use simwork_packet::Packet;
use simwork_util::protocols::TransportLayerProtocol;

pub struct NetworkLayerContext {
    node: NodeId,
}

pub type NetCtx<'a> = ViewCtx<'a, NetworkLayerId>;

impl NetCtx<'_> {
    fn ctx(&self) -> &NetworkLayerContext {
        self.sim_ctx.net_ctx.get(&self.id()).expect("Exists")
    }

    fn ctx_mut(&mut self) -> &mut NetworkLayerContext {
        self.sim_ctx.net_ctx.get_mut(&self.id()).expect("Exists")
    }

    pub fn has_transport(&self, transport_protocol: TransportLayerProtocol) -> bool {
        let node = self.ctx().node;
        self.sim_ctx
            .node(node)
            .transport_id_from_protocol(transport_protocol)
            .is_some()
    }

    pub fn send_to_transport(
        &self,
        packet: Packet,
        ips: IpPair,
        transport: TransportLayerProtocol,
    ) -> Result<NetworkLayerOutput, Packet> {
        match self.has_transport(transport) {
            true => Ok(NetworkLayerOutput::ToTransport(
                NetworkToTransport::Data(NetworkToTransportSend { packet, ips }),
                transport,
            )),
            false => Err(packet),
        }
    }
}
