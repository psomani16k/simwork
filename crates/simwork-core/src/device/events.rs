use crate::{
    channel::events::DeviceToChannel,
    node::{events::DeviceToNode, protocols::NodeProtocols},
};
use simwork_packet::Packet;
use simwork_util::address::MacAddress;

pub enum DeviceEvent {
    FromSelf(DeviceToSelf),
    FromNode(NodeToDevice),
    FromChannel(ChannelToDevice),
}

pub enum DeviceToSelf {}

pub enum NodeToDevice {
    Send(
        Packet,
        NodeProtocols,
        MacAddress, // next hop mac
    ),
}

pub enum ChannelToDevice {
    Data(Packet),
    ReadyToTransmit,
    ChannelBusy(Packet),
}

pub enum DeviceOutput {
    ToSelf(DeviceToSelf),
    ToNode(DeviceToNode),
    ToChannel(DeviceToChannel),
}
