use simwork_packet::Packet;
use simwork_util::{
    address::{MacAddress, MacPair},
    protocols::NetworkLayerProtocol,
};

use crate::{
    context::{node::NodeId, view::ViewCtx},
    link::{events::LinkLayerOutput, id::LinkLayerId},
    network::events::{LinkToNetwork, LinkToNetworkSend},
    physical::{
        events::{LinkToPhysical, LinkToPhysicalSend},
        id::PhysicalLayerId,
    },
};

pub struct LinkLayerContext {
    pub(crate) node: NodeId,
    pub(crate) physical: PhysicalLayerId,
    pub(crate) send_state: SendState,

    mac: MacAddress,
}

#[derive(PartialEq, Eq, Debug)]
pub(crate) enum SendState {
    Sendable,
    Requested,
    Sending,
}

pub type LinkCtx<'a> = ViewCtx<'a, LinkLayerId>;

impl LinkCtx<'_> {
    fn ctx(&self) -> &LinkLayerContext {
        self.sim_ctx.link_ctx.get(&self.id()).expect("Exists")
    }

    fn ctx_mut(&mut self) -> &mut LinkLayerContext {
        self.sim_ctx.link_ctx.get_mut(&self.id()).expect("Exists")
    }

    pub fn mac(&self) -> MacAddress {
        self.ctx().mac
    }

    pub fn has_network(&self, network: NetworkLayerProtocol) -> bool {
        let node = self.ctx().node;
        self.sim_ctx
            .node(node)
            .network_id_from_protocol(network)
            .is_some()
    }

    pub fn send_to_network(
        &self,
        data: Packet,
        source: MacAddress,
        network: NetworkLayerProtocol,
    ) -> Result<LinkLayerOutput, Packet> {
        let macs = MacPair {
            local: self.mac(),
            remote: source,
        };
        match self.has_network(network) {
            true => Ok(LinkLayerOutput::ToNetwork(
                LinkToNetwork::Data(LinkToNetworkSend { packet: data, macs }),
                network,
            )),
            false => Err(data),
        }
    }

    pub fn can_send(&self) -> bool {
        self.ctx().send_state == SendState::Sendable
    }

    pub fn send_to_physical(&mut self, packet: Packet) -> Result<LinkLayerOutput, Packet> {
        if self.can_send() {
            self.ctx_mut().send_state = SendState::Requested;
            Ok(LinkLayerOutput::ToPhysical(LinkToPhysical::Send(
                LinkToPhysicalSend { packet },
            )))
        } else {
            Err(packet)
        }
    }
}
