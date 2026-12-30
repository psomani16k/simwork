use crate::{
    application::{events::ApplicationEvent, id::ApplicationLayerId},
    link::{events::LinkEvent, id::LinkLayerId},
    network::{events::NetworkEvent, id::NetworkLayerId},
    physical::{events::PhysicalEvent, id::PhysicalLayerId},
    transport::{events::TransportLayerEvent, id::TransportLayerId},
};
use simwork_util::{id::Id, time::SimTime};

#[derive(Debug)]
pub struct Event {
    id: EventId,
    timestamp: SimTime,
    cancelled: bool,
    pub event_type: EventType,
}

impl Event {
    pub fn new(id: EventId, timestamp: SimTime, event_type: EventType) -> Self {
        Event {
            id,
            timestamp,
            cancelled: false,
            event_type,
        }
    }

    pub fn id(&self) -> EventId {
        self.id
    }

    pub fn timestamp(&self) -> SimTime {
        self.timestamp
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash, Debug)]
pub struct EventId(Id);

impl From<Id> for EventId {
    fn from(id: Id) -> Self {
        EventId(id)
    }
}

#[derive(Debug)]
pub enum EventType {
    ToApplication(ApplicationLayerId, ApplicationEvent),
    ToTransport(TransportLayerId, TransportLayerEvent),
    ToNetwork(NetworkLayerId, NetworkEvent),
    ToLink(LinkLayerId, LinkEvent),
    ToPhysical(PhysicalLayerId, PhysicalEvent),
}
