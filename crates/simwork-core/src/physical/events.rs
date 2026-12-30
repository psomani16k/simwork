use crate::link::events::PhysicalToLink;
use simwork_packet::Packet;
use simwork_util::address::MacAddress;

#[derive(Debug)]
pub enum PhysicalEvent {
    FromSelf(ChannelToSelf),
    FromDevice(MacAddress, LinkToPhysical),
}

#[derive(Debug)]
pub enum ChannelToSelf {}

#[derive(Debug)]
pub enum LinkToPhysical {
    Send(Packet),
}

pub enum ChannelOutput {
    ToSelf(ChannelToSelf),
    ToDevice(MacAddress, PhysicalToLink),
}
