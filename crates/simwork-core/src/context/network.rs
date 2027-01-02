use crate::{
    context::{node::NodeId, view::ViewCtx},
    link::events::{NetworkToLink, NetworkToLinkSend},
    network::{events::NetworkLayerOutput, id::NetworkLayerId},
    transport::events::{NetworkToTransport, NetworkToTransportSend},
};
use simwork_packet::Packet;
use simwork_util::{
    address::{IpPair, MacAddress, MacPair},
    protocols::{NetworkLayerProtocol, TransportLayerProtocol},
};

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

    pub fn has_transport(&self, transport: TransportLayerProtocol) -> bool {
        let node = self.ctx().node;
        self.sim_ctx
            .node(node)
            .transport_id_from_protocol(transport)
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

    pub fn has_link(&self, mac: MacAddress) -> bool {
        let node = self.ctx().node;
        self.sim_ctx.node(node).link_id_from_mac(mac).is_some()
    }

    pub fn send_to_link(
        &self,
        packet: Packet,
        macs: MacPair,
        network: NetworkLayerProtocol,
    ) -> Result<NetworkLayerOutput, Packet> {
        match self.has_link(macs.local) {
            true => Ok(NetworkLayerOutput::ToLink(
                NetworkToLink::Send(NetworkToLinkSend {
                    packet,
                    proto: network,
                    dest_mac: macs.remote,
                }),
                macs.local,
            )),
            false => Err(packet),
        }
    }
}
