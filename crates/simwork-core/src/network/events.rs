use crate::{link::events::NetworkToLink, transport::events::NetworkToTransport};
use simwork_packet::Packet;
use simwork_util::address::{Endpoint, IpAddress, MacAddress};
use simwork_util::protocols::TransportLayerProtocol;

pub enum NetworkEvent {
    FromSelf(NetworkToSelf),
    FromTransport(TransportToNetwork),
    FromLink(LinkToNetwork),
}

pub enum NetworkToSelf {}

pub enum TransportToNetwork {
    Send(Packet, IpAddress),
    Error(TransportToNetworkErr),
}

pub enum TransportToNetworkErr {
    /// (packet, local, remote)
    PortUnreachable(Packet, Endpoint, Endpoint),
}

pub enum LinkToNetwork {
    Data(Packet),
}

pub enum NetworkLayerOutput {
    ToSelf(NetworkToSelf),
    ToTransport(NetworkToTransport, TransportLayerProtocol),
    ToLink(
        NetworkToLink,
        MacAddress, // mac of device this event addresses
    ),
}
