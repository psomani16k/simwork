use crate::{device::events::NodeToDevice, socket::events::NodeToSocket};
use simwork_packet::Packet;
use simwork_util::address::{Endpoint, IpAddress, MacAddress};
use simwork_util::protocols::SocketProtocol;

pub enum NodeEvent {
    FromSelf(NodeToSelf),
    FromSocket(SocketToNode),
    FromDevice(DeviceToNode),
}

pub enum NodeToSelf {}

pub enum SocketToNode {
    Send(Packet, IpAddress),
    Error(SocketToNodeErr),
}

pub enum SocketToNodeErr {
    /// (packet, local, remote)
    PortUnreachable(Packet, Endpoint, Endpoint),
}

pub enum DeviceToNode {
    Data(Packet),
}

pub enum NodeOutput {
    ToSelf(NodeToSelf),
    ToSocket(NodeToSocket, SocketProtocol),
    ToDevice(
        NodeToDevice,
        MacAddress, // mac of device this event addresses
    ),
}
