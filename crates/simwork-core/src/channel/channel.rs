use std::collections::HashMap;

use crate::{
    channel::{
        events::{ChannelEvent, ChannelOutput, ChannelToSelf, DeviceToChannel},
        id::ChannelId,
        interface::ChannelImpl,
    },
    context::{SimCtx, channel::ChanCtx},
    device::{events::DeviceEvent, id::DeviceId},
    event::EventType,
};
use simwork_util::{address::MacAddress, duration::Duration, time::SimTime};

pub struct Channel {
    id: ChannelId,
    devices: HashMap<MacAddress, DeviceId>,

    channel_impl: Box<dyn ChannelImpl>,
}

impl Channel {
    pub fn get_id(&self) -> ChannelId {
        self.id
    }

    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: ChannelEvent,
    ) -> Vec<(SimTime, EventType)> {
        let event_data = match event {
            ChannelEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            ChannelEvent::FromDevice(source, from_device) => {
                self.handle_event_from_device(ctx, source, from_device)
            }
        };

        event_data
            .into_iter()
            .filter_map(|(delay, data)| {
                let event = match data {
                    ChannelOutput::ToSelf(channel_to_self) => {
                        EventType::ToChannel(self.id, ChannelEvent::FromSelf(channel_to_self))
                    }
                    ChannelOutput::ToDevice(mac, channel_to_device) => {
                        let device_id = *self.devices.get(&mac)?;
                        EventType::ToDevice(device_id, DeviceEvent::FromChannel(channel_to_device))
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
        event: DeviceToChannel,
    ) -> Vec<(Duration, ChannelOutput)> {
        let mut chan_ctx: ChanCtx = ctx.view(self.id);
        match event {
            DeviceToChannel::Send(packet) => {
                self.channel_impl
                    .on_packet_from_device(&mut chan_ctx, source, packet)
            }
        }
    }
}
