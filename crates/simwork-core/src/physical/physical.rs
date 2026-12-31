use std::collections::HashMap;

use crate::{
    context::{physical::PhyCtx, sim::SimCtx},
    event::{Event, EventType},
    link::{events::LinkEvent, id::LinkLayerId},
    physical::{
        events::{LinkToPhysical, PhysicalEvent, PhysicalLayerOutput, PhysicalToSelf},
        id::PhysicalLayerId,
        interface::PhysicalLayerImpl,
    },
};
use simwork_util::{address::MacAddress, duration::Duration};

pub struct PhysicalLayer {
    id: PhysicalLayerId,
    devices: HashMap<MacAddress, LinkLayerId>,

    layer_impl: Box<dyn PhysicalLayerImpl>,
}

impl PhysicalLayer {
    pub fn get_id(&self) -> PhysicalLayerId {
        self.id
    }

    pub fn handle_event(&mut self, ctx: &mut SimCtx, event: PhysicalEvent) -> Vec<Event> {
        let output_events = match event {
            PhysicalEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            PhysicalEvent::FromDevice(source, from_device) => {
                self.handle_event_from_device(ctx, source, from_device)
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
        match event {}
    }

    fn handle_event_from_device(
        &mut self,
        ctx: &mut SimCtx,
        source: MacAddress,
        event: LinkToPhysical,
    ) -> Vec<(Duration, PhysicalLayerOutput)> {
        let mut chan_ctx: PhyCtx = ctx.view(self.id);
        match event {
            LinkToPhysical::Send(packet) => {
                self.layer_impl
                    .on_packet_from_device(&mut chan_ctx, source, packet)
            }
        }
    }

    fn sim_event(&self, ctx: &mut SimCtx, delay: Duration, event: PhysicalLayerOutput) -> Event {
        todo!()
    }
}
