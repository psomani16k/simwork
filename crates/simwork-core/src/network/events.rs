use crate::context::callback::CallbackId;
use crate::link::id::LinkLayerId;
use crate::network::id::NetworkLayerId;
use crate::transport::id::TransportLayerId;
use crate::{link::events::NetworkToLink, transport::events::NetworkToTransport};
use simwork_packet::Packet;
use simwork_util::address::{Endpoint, IpPair, MacAddress, MacPair};
use simwork_util::protocols::{NetworkLayerProtocol, TransportLayerProtocol};

#[derive(Debug)]
pub enum NetworkEvent {
    FromSelf(NetworkToSelf),
    FromTransport(TransportLayerId, TransportToNetwork),
    FromNetwork(NetworkLayerId, NetworkToNetwork),
    FromLink(LinkLayerId, LinkToNetwork),
}

#[derive(Debug)]
pub enum NetworkToSelf {
    Callback(CallbackId),
}

#[derive(Debug)]
pub enum NetworkToNetwork {}

#[derive(Debug)]
pub enum TransportToNetwork {
    Send(TransportToNetworkSend),
    Error(TransportToNetworkErr),
}

#[derive(Debug)]
pub struct TransportToNetworkSend {
    pub(crate) packet: Packet,
    pub(crate) ips: IpPair,
    pub(crate) proto: TransportLayerProtocol,
}

#[derive(Debug)]
pub enum TransportToNetworkErr {
    /// (packet, local, remote)
    PortUnreachable(Packet, Endpoint, Endpoint),
}

#[derive(Debug)]
pub enum LinkToNetwork {
    Data(LinkToNetworkSend),
    Error(LinkToNetworkErr),
}

#[derive(Debug)]
pub struct LinkToNetworkSend {
    pub(crate) packet: Packet,
    pub(crate) macs: MacPair,
}

#[derive(Debug)]
pub enum LinkToNetworkErr {}

pub enum NetworkLayerOutput {
    ToSelf(NetworkToSelf),
    ToTransport(NetworkToTransport, TransportLayerProtocol),
    ToNetwork(NetworkToNetwork, NetworkLayerProtocol),
    /// (MAC of our own link to send on, event)
    ToLink(NetworkToLink, MacAddress),
}
