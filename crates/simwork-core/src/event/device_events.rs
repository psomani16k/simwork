use crate::{
    event::{channel_events::DeviceToChannel, node_events::DeviceToNode},
    node::protocol_key::NodeProtocolKey,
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
        NodeProtocolKey,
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
