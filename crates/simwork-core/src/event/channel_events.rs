use crate::event::device_events::ChannelToDevice;
use simwork_packet::Packet;
use simwork_util::address::MacAddress;

pub enum ChannelEvent {
    FromSelf(ChannelToSelf),
    FromDevice(MacAddress, DeviceToChannel),
}

pub enum ChannelToSelf {}

pub enum DeviceToChannel {
    Send(Packet),
}

pub enum ChannelOutput {
    ToSelf(ChannelToSelf),
    ToDevice(MacAddress, ChannelToDevice),
}
