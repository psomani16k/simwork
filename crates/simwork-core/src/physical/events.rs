use crate::link::events::PhysicalToLink;
use simwork_packet::Packet;
use simwork_util::address::MacAddress;

pub enum PhysicalEvent {
    FromSelf(ChannelToSelf),
    FromDevice(MacAddress, LinkToPhysical),
}

pub enum ChannelToSelf {}

pub enum LinkToPhysical {
    Send(Packet),
}

pub enum ChannelOutput {
    ToSelf(ChannelToSelf),
    ToDevice(MacAddress, PhysicalToLink),
}
