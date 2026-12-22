use crate::{
    channel::{events::ChannelEvent, id::ChannelId},
    context::{SimCtx, device::DevCtx},
    device::{
        events::{ChannelToDevice, DeviceEvent, DeviceOutput, DeviceToSelf, NodeToDevice},
        id::DeviceId,
        interface::DeviceImpl,
    },
    event::EventType,
    node::{events::NodeEvent, id::NodeId},
};
use simwork_util::{address::MacAddress, duration::Duration, time::SimTime};

pub struct Device {
    id: DeviceId,
    node: NodeId,
    channel: ChannelId,
    mac_address: MacAddress,

    device_impl: Box<dyn DeviceImpl>,
}

impl Device {
    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: DeviceEvent,
    ) -> Vec<(SimTime, EventType)> {
        let event_data = match event {
            DeviceEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            DeviceEvent::FromNode(from_node) => self.handle_event_from_node(ctx, from_node),
            DeviceEvent::FromChannel(from_channel) => {
                self.handle_event_from_channel(ctx, from_channel)
            }
        };

        event_data
            .into_iter()
            .map(|(delay, data)| {
                let event = match data {
                    DeviceOutput::ToSelf(device_to_self) => {
                        EventType::ToDevice(self.id, DeviceEvent::FromSelf(device_to_self))
                    }
                    DeviceOutput::ToNode(device_to_node) => {
                        EventType::ToNode(self.node, NodeEvent::FromDevice(device_to_node))
                    }
                    DeviceOutput::ToChannel(device_to_channel) => EventType::ToChannel(
                        self.channel,
                        ChannelEvent::FromDevice(self.mac_address, device_to_channel),
                    ),
                };
                (ctx.now() + delay, event)
            })
            .collect()
    }

    fn handle_event_from_self(
        &mut self,
        ctx: &mut SimCtx,
        event: DeviceToSelf,
    ) -> Vec<(Duration, DeviceOutput)> {
        let dev_ctx: DevCtx = ctx.view(self.id);
        match event {}
    }

    fn handle_event_from_node(
        &mut self,
        ctx: &mut SimCtx,
        event: NodeToDevice,
    ) -> Vec<(Duration, DeviceOutput)> {
        let mut dev_ctx: DevCtx = ctx.view(self.id);
        match event {
            NodeToDevice::Send(packet, protocol, dest_mac) => {
                self.device_impl
                    .on_packet_from_node(&mut dev_ctx, packet, protocol, dest_mac)
            }
        }
    }

    fn handle_event_from_channel(
        &mut self,
        ctx: &mut SimCtx,
        event: ChannelToDevice,
    ) -> Vec<(Duration, DeviceOutput)> {
        let mut dev_ctx: DevCtx = ctx.view(self.id);
        match event {
            ChannelToDevice::Data(packet) => self
                .device_impl
                .on_packet_from_channel(&mut dev_ctx, packet),
            ChannelToDevice::ReadyToTransmit => self.device_impl.on_channel_free(&mut dev_ctx),
            ChannelToDevice::ChannelBusy(returned_packet) => self
                .device_impl
                .on_channel_busy(&mut dev_ctx, returned_packet),
        }
    }
}
