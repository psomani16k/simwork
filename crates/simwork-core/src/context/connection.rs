use simwork_util::{address::Endpoint, id::Id};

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
}

