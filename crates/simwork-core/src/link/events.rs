use crate::{
    context::callback::CallbackId,
    network::{events::LinkToNetwork, id::NetworkLayerId},
    physical::{events::LinkToPhysical, id::PhysicalLayerId},
};
use simwork_packet::Packet;
use simwork_util::{address::MacAddress, protocols::NetworkLayerProtocol};

#[derive(Debug)]
pub enum LinkEvent {
    FromSelf(LinkToSelf),
    FromNetwork(NetworkLayerId, NetworkToLink),
    FromPhysical(PhysicalLayerId, PhysicalToLink),
}

#[derive(Debug)]
pub enum LinkToSelf {
    Callback(CallbackId),
}

#[derive(Debug)]
pub enum NetworkToLink {
    Send(NetworkToLinkSend),
}

#[derive(Debug)]
pub struct NetworkToLinkSend {
    pub(crate) packet: Packet,
    pub(crate) proto: NetworkLayerProtocol,
    pub(crate) dest_mac: MacAddress,
}

#[derive(Debug)]
pub enum PhysicalToLink {
    Data(Packet),
    ReadyToTransmit,
    MediumBusy,
    MediumFree,
}

pub enum LinkLayerOutput {
    ToSelf(LinkToSelf),
    ToNetwork(LinkToNetwork, NetworkLayerProtocol),
    ToPhysical(LinkToPhysical),
}
