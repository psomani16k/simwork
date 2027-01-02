use crate::{
    context::{node::NodeId, sim::SimCtx},
    event::{Event, EventType},
    link::{
        events::{
            LinkEvent, LinkLayerOutput, LinkToSelf, NetworkToLink, NetworkToLinkSend,
            PhysicalToLink,
        },
        id::LinkLayerId,
        interface::LinkLayerImpl,
    },
    network::events::NetworkEvent,
    physical::events::PhysicalEvent::FromLink,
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
            LinkEvent::FromNetwork(_, from_net) => self.handle_event_from_network(ctx, from_net),
            LinkEvent::FromPhysical(_, from_phy) => self.handle_event_from_physical(ctx, from_phy),
        };

        let mut events = Vec::with_capacity(output_events.len());
        for (delay, data) in output_events {
            let transformed = self.sim_event(ctx, delay, data);
            events.push(transformed);
        }
        ctx.reset_requested(self.id);
        events
    }

    fn handle_event_from_self(
        &mut self,
        ctx: &mut SimCtx,
        event: LinkToSelf,
    ) -> Vec<(Duration, LinkLayerOutput)> {
        match event {
            LinkToSelf::Callback(id) => {
                ctx.forget_callback(id);
                self.layer_impl.on_callback(&mut ctx.view(self.id), id)
            }
        }
    }

    fn handle_event_from_network(
        &mut self,
        ctx: &mut SimCtx,
        event: NetworkToLink,
    ) -> Vec<(Duration, LinkLayerOutput)> {
        match event {
            NetworkToLink::Send(NetworkToLinkSend {
                proto,
                packet,
                dest_mac,
            }) => self.layer_impl.on_packet_from_network(
                &mut ctx.view(self.id),
                packet,
                proto,
                dest_mac,
            ),
        }
    }

    fn handle_event_from_physical(
        &mut self,
        ctx: &mut SimCtx,
        event: PhysicalToLink,
    ) -> Vec<(Duration, LinkLayerOutput)> {
        match event {
            PhysicalToLink::Data(packet) => self
                .layer_impl
                .on_packet_from_physical(&mut ctx.view(self.id), packet),
            PhysicalToLink::MediumBusy => self
                .layer_impl
                .on_physical_medium_busy(&mut ctx.view(self.id)),
            PhysicalToLink::MediumFree => self
                .layer_impl
                .on_physical_medium_free(&mut ctx.view(self.id)),
            PhysicalToLink::ReadyToTransmit => {
                ctx.set_sendable(self.id);
                self.layer_impl.on_ready_to_transmit(&mut ctx.view(self.id))
            }
        }
    }

    fn sim_event(&self, ctx: &mut SimCtx, delay: Duration, event: LinkLayerOutput) -> Event {
        let event_id = ctx.next_id();
        let ts = ctx.now() + delay;
        let event_type = match event {
            LinkLayerOutput::ToSelf(LinkToSelf::Callback(id)) => {
                ctx.register_callback(id, event_id);
                EventType::ToLink(self.id, LinkEvent::FromSelf(LinkToSelf::Callback(id)))
            }
            LinkLayerOutput::ToNetwork(e, p) => {
                let net_id = ctx
                    .node(self.node_id)
                    .network_id_from_protocol(p)
                    .expect("Data requests ensures network layer exists");
                EventType::ToNetwork(net_id, NetworkEvent::FromLink(self.id, e))
            }
            LinkLayerOutput::ToPhysical(e) => {
                ctx.set_sending(self.id);
                let phy = ctx.channel_for(self.id);
                EventType::ToPhysical(phy, FromLink(self.id, e))
            }
        };
        Event::new(event_id, ts, event_type)
    }
}
