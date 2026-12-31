use crate::{network::events::LinkToNetwork, physical::events::LinkToPhysical};
use simwork_packet::Packet;
use simwork_util::{address::MacAddress, protocols::NetworkLayerProtocol};

#[derive(Debug)]
pub enum LinkEvent {
    FromSelf(LinkToSelf),
    FromNetwork(NetworkToLink),
    FromPhysical(PhysicalToLink),
}

#[derive(Debug)]
pub enum LinkToSelf {}

#[derive(Debug)]
pub enum NetworkToLink {
    Send(
        Packet,
        NetworkLayerProtocol,
        MacAddress, // next hop mac
    ),
}

#[derive(Debug)]
pub enum PhysicalToLink {
    Data(Packet),
    ReadyToTransmit,
    ChannelBusy(Packet),
}

pub enum LinkLayerOutput {
    ToSelf(LinkToSelf),
    ToNetwork(LinkToNetwork),
    ToPhysical(LinkToPhysical),
}
