use crate::{
    context::{network::NetCtx, node::NodeId, sim::SimCtx},
    event::{Event, EventType},
    link::events::{LinkEvent, NetworkToLink, NetworkToLinkSend},
    network::{
        events::{
            LinkToNetwork, LinkToNetworkSend, NetworkEvent, NetworkLayerOutput, NetworkToNetwork,
            NetworkToSelf, TransportToNetwork, TransportToNetworkSend,
        },
        id::NetworkLayerId,
        interface::NetworkLayerImpl,
    },
    transport::events::TransportEvent,
};
use simwork_util::duration::Duration;

pub struct NetworkLayer {
    id: NetworkLayerId,
    node_id: NodeId,

    layer_impl: Box<dyn NetworkLayerImpl>,
}

impl NetworkLayer {
    pub fn handle_event(&mut self, ctx: &mut SimCtx, event: NetworkEvent) -> Vec<Event> {
        let output_events = match event {
            NetworkEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            NetworkEvent::FromTransport(_, from_tran) => {
                self.handle_event_from_transport(ctx, from_tran)
            }
            NetworkEvent::FromLink(_, from_link) => self.handle_event_from_link(ctx, from_link),
            NetworkEvent::FromNetwork(_, from_network) => {
                self.handle_event_from_network(ctx, from_network)
            }
        };

        let mut events = Vec::with_capacity(output_events.len());
        for (delay, data) in output_events {
            let transformed = self.sim_event(ctx, delay, data);
            events.push(transformed);
        }
        events
    }

    fn handle_event_from_self(
        &mut self,
        ctx: &mut SimCtx,
        event: NetworkToSelf,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        match event {
            NetworkToSelf::Callback(id) => {
                ctx.forget_callback(id);
                self.layer_impl.on_callback(&mut ctx.view(self.id), id)
            }
        }
    }

    fn handle_event_from_transport(
        &mut self,
        ctx: &mut SimCtx,
        event: TransportToNetwork,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        let mut node_ctx: NetCtx = ctx.view(self.id);
        match event {
            TransportToNetwork::Send(TransportToNetworkSend { packet, ips, proto }) => self
                .layer_impl
                .on_packet_from_transport(&mut node_ctx, packet, ips, proto),
            TransportToNetwork::Error(err) => self
                .layer_impl
                .on_error_from_transport(&mut ctx.view(self.id), err),
        }
    }

    fn handle_event_from_link(
        &mut self,
        ctx: &mut SimCtx,
        event: LinkToNetwork,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        let mut node_ctx: NetCtx = ctx.view(self.id);
        match event {
            LinkToNetwork::Data(LinkToNetworkSend { packet: data, macs }) => self
                .layer_impl
                .on_packet_from_link(&mut node_ctx, data, macs),
            LinkToNetwork::Error(err) => self
                .layer_impl
                .on_error_from_link(&mut ctx.view(self.id), err),
        }
    }

    /// is to be used to cross communicate between various network protocols
    fn handle_event_from_network(
        &mut self,
        ctx: &mut SimCtx,
        event: NetworkToNetwork,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        match event {}
    }

    fn sim_event(&self, ctx: &mut SimCtx, delay: Duration, event: NetworkLayerOutput) -> Event {
        let event_id = ctx.next_id();
        let ts = ctx.now() + delay;
        let event_type = match event {
            NetworkLayerOutput::ToSelf(NetworkToSelf::Callback(id)) => {
                ctx.register_callback(id, event_id);
                EventType::ToNetwork(self.id, NetworkEvent::FromSelf(NetworkToSelf::Callback(id)))
            }
            NetworkLayerOutput::ToTransport(e, p) => {
                let trans_id = ctx
                    .node(self.node_id)
                    .transport_id_from_protocol(p)
                    .expect("A send event coming should mean the transport layer exists");
                EventType::ToTransport(trans_id, TransportEvent::FromNetwork(self.id, e))
            }
            NetworkLayerOutput::ToNetwork(net_to_net, p) => {
                let net_id = ctx
                    .node(self.node_id)
                    .network_id_from_protocol(p)
                    .expect("Node has no layer for this network protocol");
                EventType::ToNetwork(net_id, NetworkEvent::FromNetwork(self.id, net_to_net))
            }
            NetworkLayerOutput::ToLink(e, mac) => {
                let NetworkToLink::Send(NetworkToLinkSend { proto, .. }) = &e;
                assert!(
                    *proto == self.layer_impl.protocol(),
                    "Tried to send as another network protocol"
                );
                let link_id = ctx
                    .node(self.node_id)
                    .link_id_from_mac(mac)
                    .expect("Send request is created only when the mac address exists");
                EventType::ToLink(link_id, LinkEvent::FromNetwork(self.id, e))
            }
        };
        Event::new(event_id, ts, event_type)
    }
}
