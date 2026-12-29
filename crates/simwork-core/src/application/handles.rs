use std::marker::PhantomData;

use simwork_util::{address::Endpoint, id::Id};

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
    local: Option<Endpoint>,
    remote: Endpoint,
    state: PhantomData<T>,
}

impl<T> ConnectionHandle<T> {
    pub fn id(&self) -> ConnectionId {
        self.id
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Connected;

impl ConnectionHandle<Connected> {
    pub fn local_endpoint(&self) -> Endpoint {
        self.local.unwrap()
    }

    pub fn remote_endpoint(&self) -> Endpoint {
        self.remote
    }
}

#[derive(Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Disconnected;

impl ConnectionHandle<Disconnected> {
    pub fn new(id: ConnectionId, remote: Endpoint) -> Self {
        ConnectionHandle {
            id,
            local: None,
            remote,
            state: PhantomData,
        }
    }
    pub fn connect(self, local: Endpoint) -> ConnectionHandle<Connected> {
        ConnectionHandle {
            id: self.id(),
            local: Some(local),
            remote: self.remote,
            state: PhantomData,
        }
    }
}
