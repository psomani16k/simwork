use simwork_util::protocols::SocketProtocol;
use std::{collections::HashMap, vec};

use crate::{
    context::{SimCtx, node::NodeCtx},
    device::{events::DeviceEvent, id::DeviceId},
    event::EventType,
    node::{
        events::{DeviceToNode, NodeEvent, NodeOutput, NodeToSelf, SocketToNode},
        id::NodeId,
        interface::NodeImpl,
    },
    socket::{events::SocketEvent, id::SocketId},
};
use simwork_util::{address::MacAddress, duration::Duration, time::SimTime};

pub struct Node {
    id: NodeId,
    sockets: HashMap<SocketProtocol, SocketId>,
    devices: HashMap<MacAddress, DeviceId>,

    node_impl: Box<dyn NodeImpl>,
}

impl Node {
    pub fn get_id(&self) -> NodeId {
        self.id
    }

    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: NodeEvent,
    ) -> Vec<(SimTime, EventType)> {
        let event_data = match event {
            NodeEvent::FromSelf(from_self) => self.handle_event_from_self(ctx, from_self),
            NodeEvent::FromSocket(from_socket) => self.handle_event_from_socket(ctx, from_socket),
            NodeEvent::FromDevice(from_device) => self.handle_event_from_device(ctx, from_device),
        };

        let events = event_data
            .into_iter()
            .filter_map(|(delay, data)| {
                let event = match data {
                    NodeOutput::ToSelf(node_to_self) => {
                        EventType::ToNode(self.id, NodeEvent::FromSelf(node_to_self))
                    }
                    NodeOutput::ToSocket(node_to_socket, protocol) => {
                        let socket_id = *self.sockets.get(&protocol)?;
                        EventType::ToSocket(
                            socket_id,
                            SocketEvent::FromNode(self.id, node_to_socket),
                        )
                    }
                    NodeOutput::ToDevice(node_to_device, mac) => {
                        let device_id = *self.devices.get(&mac)?;
                        EventType::ToDevice(device_id, DeviceEvent::FromNode(node_to_device))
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
        event: NodeToSelf,
    ) -> Vec<(Duration, NodeOutput)> {
        let node_ctx: NodeCtx = ctx.view(self.id);
        match event {}
    }

    fn handle_event_from_socket(
        &mut self,
        ctx: &mut SimCtx,
        event: SocketToNode,
    ) -> Vec<(Duration, NodeOutput)> {
        let mut node_ctx: NodeCtx = ctx.view(self.id);
        match event {
            SocketToNode::Send(packet, dst_ip) => {
                self.node_impl
                    .on_packet_from_socket(&mut node_ctx, packet, dst_ip)
            }
            SocketToNode::Error(err) => todo!(),
        }
    }

    fn handle_event_from_device(
        &mut self,
        ctx: &mut SimCtx,
        event: DeviceToNode,
    ) -> Vec<(Duration, NodeOutput)> {
        let mut node_ctx: NodeCtx = ctx.view(self.id);
        match event {
            DeviceToNode::Data(packet) => {
                self.node_impl.on_packet_from_device(&mut node_ctx, packet)
            }
        }
    }
}
