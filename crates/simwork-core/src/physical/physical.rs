use std::collections::HashMap;

use crate::{
    context::{physical::ChanCtx, sim::SimCtx},
    event::EventType,
    link::{events::LinkEvent, id::LinkLayerId},
    physical::{
        events::{ChannelOutput, ChannelToSelf, LinkToPhysical, PhysicalEvent},
        id::PhysicalLayerId,
        interface::PhysicalLayerImpl,
    },
};
use simwork_util::{address::MacAddress, duration::Duration, time::SimTime};

pub struct PhysicalLayer {
    id: PhysicalLayerId,
    devices: HashMap<MacAddress, LinkLayerId>,

    layer_impl: Box<dyn PhysicalLayerImpl>,
}

impl PhysicalLayer {
    pub fn get_id(&self) -> PhysicalLayerId {
        self.id
    }

    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: PhysicalEvent,
    ) -> Vec<(SimTime, EventType)> {
        let event_data = match event {
            PhysicalEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            PhysicalEvent::FromDevice(source, from_device) => {
                self.handle_event_from_device(ctx, source, from_device)
            }
        };

        event_data
            .into_iter()
            .filter_map(|(delay, data)| {
                let event = match data {
                    ChannelOutput::ToSelf(channel_to_self) => {
                        EventType::ToPhysical(self.id, PhysicalEvent::FromSelf(channel_to_self))
                    }
                    ChannelOutput::ToDevice(mac, channel_to_device) => {
                        let device_id = *self.devices.get(&mac)?;
                        EventType::ToLink(device_id, LinkEvent::FromPhysical(channel_to_device))
                    }
                };
                Some((ctx.now() + delay, event))
            })
            .collect()
    }

    fn handle_event_from_self(
        &mut self,
        ctx: &mut SimCtx,
        event: ChannelToSelf,
    ) -> Vec<(Duration, ChannelOutput)> {
        match event {}
    }

    fn handle_event_from_device(
        &mut self,
        ctx: &mut SimCtx,
        source: MacAddress,
        event: LinkToPhysical,
    ) -> Vec<(Duration, ChannelOutput)> {
        let mut chan_ctx: ChanCtx = ctx.view(self.id);
        match event {
            LinkToPhysical::Send(packet) => {
                self.layer_impl
                    .on_packet_from_device(&mut chan_ctx, source, packet)
            }
        }
    }
}
