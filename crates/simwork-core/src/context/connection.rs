use simwork_util::{address::Endpoint, id::Id, size::Size};

use crate::context::bind::BindId;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct ConnectionId(Id);

impl From<Id> for ConnectionId {
    fn from(value: Id) -> Self {
        Self(value)
    }
}

pub struct ConnectionMetadata {
    pub id: ConnectionId,
    pub local: Endpoint,
    pub remote: Endpoint,
    pub bind: BindId,
    pub connected: bool,
    pub buffer: ConnectionBuffer,
}

#[derive(PartialEq, Eq, Debug)]
pub enum ConnectionBuffer {
    Full,
    PartialAccept(Size),
    CompleteAccept(Size),
}

pub trait ConnectionLookup {
    fn bind_from_conn(&self, conn: ConnectionId) -> BindId;
    fn local_endpoint_from_conn(&self, conn: ConnectionId) -> Endpoint;
    fn remote_endpoint_from_conn(&self, conn: ConnectionId) -> Endpoint;
    fn is_connected(&self, conn: ConnectionId) -> bool;
}
