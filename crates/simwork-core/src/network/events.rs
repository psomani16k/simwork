use crate::context::callback::CallbackId;
use crate::{link::events::NetworkToLink, transport::events::NetworkToTransport};
use simwork_packet::Packet;
use simwork_util::address::{Endpoint, IpAddress, MacAddress};
use simwork_util::protocols::TransportLayerProtocol;

#[derive(Debug)]
pub enum NetworkEvent {
    FromSelf(NetworkToSelf),
    FromTransport(TransportToNetwork),
    FromNetwork(NetworkToNetwork),
    FromLink(LinkToNetwork),
}

#[derive(Debug)]
pub enum NetworkToSelf {
    Callback(CallbackId),
}

#[derive(Debug)]
pub enum NetworkToNetwork {}

#[derive(Debug)]
pub enum TransportToNetwork {
    Send(Packet, IpAddress),
    Error(TransportToNetworkErr),
}

#[derive(Debug)]
pub enum TransportToNetworkErr {
    /// (packet, local, remote)
    PortUnreachable(Packet, Endpoint, Endpoint),
}

#[derive(Debug)]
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
