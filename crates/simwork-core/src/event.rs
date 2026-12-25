use crate::{
    application::{events::ApplicationEvent, id::ApplicationId},
    channel::{events::ChannelEvent, id::ChannelId},
    device::{events::DeviceEvent, id::DeviceId},
    node::{events::NodeEvent, id::NodeId},
    socket::{events::SocketEvent, id::SocketId},
};
use simwork_util::{id::Id, time::SimTime};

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

pub enum EventType {
    ToApplication(ApplicationId, ApplicationEvent),
    ToSocket(SocketId, SocketEvent),
    ToNode(NodeId, NodeEvent),
    ToDevice(DeviceId, DeviceEvent),
    ToChannel(ChannelId, ChannelEvent),
}
