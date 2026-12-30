use crate::{
    context::{link::LinkCtx, sim::SimCtx},
    event::EventType,
    link::{
        events::{LinkEvent, LinkOutput, LinkToSelf, NetworkToLink, PhysicalToLink},
        id::LinkLayerId,
        interface::LinkLayerImpl,
    },
    network::{events::NetworkEvent, id::NetworkLayerId},
    physical::{events::PhysicalEvent, id::PhysicalLayerId},
};
use simwork_util::{address::MacAddress, duration::Duration, time::SimTime};

pub struct LinkLayer {
    id: LinkLayerId,
    node: NetworkLayerId,
    channel: PhysicalLayerId,
    mac_address: MacAddress,

    layer_impl: Box<dyn LinkLayerImpl>,
}

impl LinkLayer {
    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: LinkEvent,
    ) -> Vec<(SimTime, EventType)> {
        let event_data = match event {
            LinkEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            LinkEvent::FromNetwork(from_node) => self.handle_event_from_node(ctx, from_node),
            LinkEvent::FromPhysical(from_channel) => {
                self.handle_event_from_channel(ctx, from_channel)
            }
        };

        event_data
            .into_iter()
            .map(|(delay, data)| {
                let event = match data {
                    LinkOutput::ToSelf(device_to_self) => {
                        EventType::ToLink(self.id, LinkEvent::FromSelf(device_to_self))
                    }
                    LinkOutput::ToNetwork(device_to_node) => {
                        EventType::ToNetwork(self.node, NetworkEvent::FromLink(device_to_node))
                    }
                    LinkOutput::ToPhysical(device_to_channel) => EventType::ToPhysical(
                        self.channel,
                        PhysicalEvent::FromDevice(self.mac_address, device_to_channel),
                    ),
                };
                (ctx.now() + delay, event)
            })
            .collect()
    }

    fn handle_event_from_self(
        &mut self,
        ctx: &mut SimCtx,
        event: LinkToSelf,
    ) -> Vec<(Duration, LinkOutput)> {
        let dev_ctx: LinkCtx = ctx.view(self.id);
        match event {}
    }

    fn handle_event_from_node(
        &mut self,
        ctx: &mut SimCtx,
        event: NetworkToLink,
    ) -> Vec<(Duration, LinkOutput)> {
        let mut dev_ctx: LinkCtx = ctx.view(self.id);
        match event {
            NetworkToLink::Send(packet, protocol, dest_mac) => {
                self.layer_impl
                    .on_packet_from_node(&mut dev_ctx, packet, protocol, dest_mac)
            }
        }
    }

    fn handle_event_from_channel(
        &mut self,
        ctx: &mut SimCtx,
        event: PhysicalToLink,
    ) -> Vec<(Duration, LinkOutput)> {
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
}
