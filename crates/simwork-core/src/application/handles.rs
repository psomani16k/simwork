use std::marker::PhantomData;

use simwork_util::id::Id;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConnectionId(Id);

impl From<Id> for ConnectionId {
    fn from(value: Id) -> Self {
        Self(value)
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConnectionHandle<T> {
    id: ConnectionId,
    state: PhantomData<T>,
}

impl<T> ConnectionHandle<T> {
    pub fn id(&self) -> ConnectionId {
        self.id
    }
}

impl From<Id> for ConnectionHandle<Disconnected> {
    fn from(value: Id) -> Self {
        ConnectionHandle {
            id: ConnectionId::from(value),
            state: PhantomData,
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Connected;

impl ConnectionHandle<Connected> {
    pub fn disconnect(self) -> ConnectionHandle<Disconnected> {
        ConnectionHandle {
            id: self.id(),
            state: PhantomData,
        }
    }
}

#[derive(Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Disconnected;

impl ConnectionHandle<Disconnected> {
    pub fn connect(self) -> ConnectionHandle<Connected> {
        ConnectionHandle {
            id: self.id(),
            state: PhantomData,
        }
    }
}
