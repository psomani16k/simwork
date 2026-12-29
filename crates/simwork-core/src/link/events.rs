use crate::{network::events::LinkToNetwork, physical::events::LinkToPhysical};
use simwork_packet::Packet;
use simwork_util::{address::MacAddress, protocols::NetworkLayerProtocol};

pub enum LinkEvent {
    FromSelf(LinkToSelf),
    FromNetwork(NetworkToLink),
    FromPhysical(PhysicalToLink),
}

pub enum LinkToSelf {}

pub enum NetworkToLink {
    Send(
        Packet,
        NetworkLayerProtocol,
        MacAddress, // next hop mac
    ),
}

pub enum PhysicalToLink {
    Data(Packet),
    ReadyToTransmit,
    ChannelBusy(Packet),
}

pub enum LinkOutput {
    ToSelf(LinkToSelf),
    ToNetwork(LinkToNetwork),
    ToPhysical(LinkToPhysical),
}
