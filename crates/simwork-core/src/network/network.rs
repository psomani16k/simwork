use simwork_util::protocols::TransportLayerProtocol;
use std::collections::HashMap;

use crate::{
    context::{network::NetCtx, sim::SimCtx},
    event::EventType,
    link::{events::LinkEvent, id::LinkLayerId},
    network::{
        events::{
            LinkToNetwork, NetworkEvent, NetworkLayerOutput, NetworkToSelf, TransportToNetwork,
        },
        id::NetworkLayerId,
        interface::NetworkLayerImpl,
    },
    transport::{events::TransportLayerEvent, id::TransportLayerId},
};
use simwork_util::{address::MacAddress, duration::Duration, time::SimTime};

pub struct NetworkLayer {
    id: NetworkLayerId,
    sockets: HashMap<TransportLayerProtocol, TransportLayerId>,
    devices: HashMap<MacAddress, LinkLayerId>,

    node_impl: Box<dyn NetworkLayerImpl>,
}

impl NetworkLayer {
    pub fn get_id(&self) -> NetworkLayerId {
        self.id
    }

    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: NetworkEvent,
    ) -> Vec<(SimTime, EventType)> {
        let event_data = match event {
            NetworkEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            NetworkEvent::FromTransport(from_socket) => {
                self.handle_event_from_socket(ctx, from_socket)
            }
            NetworkEvent::FromLink(from_device) => self.handle_event_from_device(ctx, from_device),
        };

        let events = event_data
            .into_iter()
            .filter_map(|(delay, data)| {
                let event = match data {
                    NetworkLayerOutput::ToSelf(node_to_self) => {
                        EventType::ToNetwork(self.id, NetworkEvent::FromSelf(node_to_self))
                    }
                    NetworkLayerOutput::ToTransport(node_to_socket, protocol) => {
                        let socket_id = *self.sockets.get(&protocol)?;
                        EventType::ToTransport(
                            socket_id,
                            TransportLayerEvent::FromNetwork(self.id, node_to_socket),
                        )
                    }
                    NetworkLayerOutput::ToLink(node_to_device, mac) => {
                        let device_id = *self.devices.get(&mac)?;
                        EventType::ToLink(device_id, LinkEvent::FromNetwork(node_to_device))
                    }
                };
                Some((ctx.now() + delay, event))
            })
            .collect();
        events
    }

    fn handle_event_from_self(
        &mut self,
        ctx: &mut SimCtx,
        event: NetworkToSelf,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        let node_ctx: NetCtx = ctx.view(self.id);
        match event {}
    }

    fn handle_event_from_socket(
        &mut self,
        ctx: &mut SimCtx,
        event: TransportToNetwork,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        let mut node_ctx: NetCtx = ctx.view(self.id);
        match event {
            TransportToNetwork::Send(packet, dst_ip) => {
                self.node_impl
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
                self.node_impl.on_packet_from_device(&mut node_ctx, packet)
            }
        }
    }
}
