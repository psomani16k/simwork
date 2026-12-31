use crate::link::events::PhysicalToLink;
use simwork_packet::Packet;
use simwork_util::address::MacAddress;

#[derive(Debug)]
pub enum PhysicalEvent {
    FromSelf(PhysicalToSelf),
    FromDevice(MacAddress, LinkToPhysical),
}

#[derive(Debug)]
pub enum PhysicalToSelf {}

#[derive(Debug)]
pub enum LinkToPhysical {
    Send(Packet),
}

pub enum PhysicalLayerOutput {
    ToSelf(PhysicalToSelf),
    ToDevice(MacAddress, PhysicalToLink),
}
