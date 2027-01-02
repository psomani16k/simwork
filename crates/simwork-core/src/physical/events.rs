use crate::{
    context::callback::CallbackId,
    link::{events::PhysicalToLink, id::LinkLayerId},
};
use simwork_packet::Packet;

#[derive(Debug)]
pub enum PhysicalEvent {
    FromSelf(PhysicalToSelf),
    FromLink(LinkLayerId, LinkToPhysical),
}

#[derive(Debug)]
pub enum PhysicalToSelf {
    Callback(CallbackId),
}

#[derive(Debug)]
pub enum LinkToPhysical {
    Send(LinkToPhysicalSend),
}

#[derive(Debug)]
pub struct LinkToPhysicalSend {
    pub(crate) packet: Packet,
}

pub enum PhysicalLayerOutput {
    ToSelf(PhysicalToSelf),
    ToLink(PhysicalToLink, LinkLayerId),
}
