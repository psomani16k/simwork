use crate::{
    context::{network::NetCtx, node::NodeId, sim::SimCtx},
    event::Event,
    network::{
        events::{
            LinkToNetwork, NetworkEvent, NetworkLayerOutput, NetworkToNetwork, NetworkToSelf,
            TransportToNetwork,
        },
        id::NetworkLayerId,
        interface::NetworkLayerImpl,
    },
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
            NetworkEvent::FromTransport(from_socket) => {
                self.handle_event_from_socket(ctx, from_socket)
            }
            NetworkEvent::FromLink(from_device) => self.handle_event_from_device(ctx, from_device),
            NetworkEvent::FromNetwork(from_network) => {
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
            NetworkToSelf::Callback(callback_id) => todo!(),
        }
    }

    fn handle_event_from_socket(
        &mut self,
        ctx: &mut SimCtx,
        event: TransportToNetwork,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        let mut node_ctx: NetCtx = ctx.view(self.id);
        match event {
            TransportToNetwork::Send(packet, dst_ip) => {
                self.layer_impl
                    .on_packet_from_socket(&mut node_ctx, packet, dst_ip)
            }
            TransportToNetwork::Error(err) => todo!(),
        }
    }

    fn handle_event_from_device(
        &mut self,
        ctx: &mut SimCtx,
        event: LinkToNetwork,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        let mut node_ctx: NetCtx = ctx.view(self.id);
        match event {
            LinkToNetwork::Data(packet) => {
                self.layer_impl.on_packet_from_device(&mut node_ctx, packet)
            }
        }
    }

    fn handle_event_from_network(
        &mut self,
        ctx: &mut SimCtx,
        event: NetworkToNetwork,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        match event {}
    }

    fn sim_event(&self, ctx: &mut SimCtx, delay: Duration, event: NetworkLayerOutput) -> Event {
        todo!()
    }
}
