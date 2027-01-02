use crate::{
    context::{physical::PhyCtx, sim::SimCtx},
    event::{Event, EventType},
    link::{events::LinkEvent, id::LinkLayerId},
    physical::{
        events::{
            LinkToPhysical, LinkToPhysicalSend, PhysicalEvent, PhysicalLayerOutput, PhysicalToSelf,
        },
        id::PhysicalLayerId,
        interface::PhysicalLayerImpl,
    },
};
use simwork_util::duration::Duration;

pub struct PhysicalLayer {
    id: PhysicalLayerId,

    layer_impl: Box<dyn PhysicalLayerImpl>,
}

impl PhysicalLayer {
    pub fn get_id(&self) -> PhysicalLayerId {
        self.id
    }

    pub fn handle_event(&mut self, ctx: &mut SimCtx, event: PhysicalEvent) -> Vec<Event> {
        let output_events = match event {
            PhysicalEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            PhysicalEvent::FromLink(source, from_link) => {
                self.handle_event_from_link(ctx, source, from_link)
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
        event: PhysicalToSelf,
    ) -> Vec<(Duration, PhysicalLayerOutput)> {
        match event {
            PhysicalToSelf::Callback(id) => {
                ctx.forget_callback(id);
                self.layer_impl.on_callback(&mut ctx.view(self.id), id)
            }
        }
    }

    fn handle_event_from_link(
        &mut self,
        ctx: &mut SimCtx,
        source: LinkLayerId,
        event: LinkToPhysical,
    ) -> Vec<(Duration, PhysicalLayerOutput)> {
        let mut chan_ctx: PhyCtx = ctx.view(self.id);
        match event {
            LinkToPhysical::Send(LinkToPhysicalSend { packet }) => {
                assert!(
                    chan_ctx.has_link(source),
                    "Tried to send on a channel the link is not attached to"
                );
                self.layer_impl
                    .on_packet_from_link(&mut chan_ctx, source, packet)
            }
        }
    }

    fn sim_event(&self, ctx: &mut SimCtx, delay: Duration, event: PhysicalLayerOutput) -> Event {
        let event_id = ctx.next_id();
        let ts = ctx.now() + delay;
        let event_type = match event {
            PhysicalLayerOutput::ToSelf(PhysicalToSelf::Callback(id)) => {
                ctx.register_callback(id, event_id);
                EventType::ToPhysical(
                    self.id,
                    PhysicalEvent::FromSelf(PhysicalToSelf::Callback(id)),
                )
            }
            PhysicalLayerOutput::ToLink(e, id) => {
                assert!(
                    ctx.view(self.id).has_link(id),
                    "Tried to deliver to a link that is not on this channel"
                );
                EventType::ToLink(id, LinkEvent::FromPhysical(self.id, e))
            }
        };
        Event::new(event_id, ts, event_type)
    }
}
