use crate::{
    context::{link::LinkCtx, node::NodeId, sim::SimCtx},
    event::Event,
    link::{
        events::{LinkEvent, LinkLayerOutput, LinkToSelf, NetworkToLink, PhysicalToLink},
        id::LinkLayerId,
        interface::LinkLayerImpl,
    },
};
use simwork_util::duration::Duration;

pub struct LinkLayer {
    id: LinkLayerId,
    node_id: NodeId,

    layer_impl: Box<dyn LinkLayerImpl>,
}

impl LinkLayer {
    pub fn handle_event(&mut self, ctx: &mut SimCtx, event: LinkEvent) -> Vec<Event> {
        let output_events = match event {
            LinkEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            LinkEvent::FromNetwork(from_node) => self.handle_event_from_node(ctx, from_node),
            LinkEvent::FromPhysical(from_channel) => {
                self.handle_event_from_channel(ctx, from_channel)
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
        event: LinkToSelf,
    ) -> Vec<(Duration, LinkLayerOutput)> {
        match event {}
    }

    fn handle_event_from_node(
        &mut self,
        ctx: &mut SimCtx,
        event: NetworkToLink,
    ) -> Vec<(Duration, LinkLayerOutput)> {
        match event {
            NetworkToLink::Send(packet, protocol, dest_mac) => {
                self.layer_impl
                    .on_packet_from_node(&mut ctx.view(self.id), packet, protocol, dest_mac)
            }
        }
    }

    fn handle_event_from_channel(
        &mut self,
        ctx: &mut SimCtx,
        event: PhysicalToLink,
    ) -> Vec<(Duration, LinkLayerOutput)> {
        let mut dev_ctx: LinkCtx = ctx.view(self.id);
        match event {
            PhysicalToLink::Data(packet) => {
                self.layer_impl.on_packet_from_channel(&mut dev_ctx, packet)
            }
            PhysicalToLink::ReadyToTransmit => self.layer_impl.on_channel_free(&mut dev_ctx),
            PhysicalToLink::ChannelBusy(returned_packet) => self
                .layer_impl
                .on_channel_busy(&mut dev_ctx, returned_packet),
        }
    }

    fn sim_event(&self, ctx: &mut SimCtx, delay: Duration, event: LinkLayerOutput) -> Event {
        todo!()
    }
}
