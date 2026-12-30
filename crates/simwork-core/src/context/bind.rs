use std::collections::HashSet;

use simwork_util::{address::Endpoint, id::Id};

use crate::{
    application::id::ApplicationLayerId, context::connection::ConnectionId,
    transport::id::TransportLayerId,
};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct BindId(Id);

impl From<Id> for BindId {
    fn from(value: Id) -> Self {
        Self(value)
    }
}

pub struct BindMetadata {
    pub id: BindId,
    pub application: ApplicationLayerId,
    pub requested: Endpoint,
    pub state: BindState,
    pub connections: HashSet<ConnectionId>,

    // assigned when the bind request is successfully registered
    pub transport: Option<TransportLayerId>,
    pub assigned: Option<Endpoint>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BindState {
    Bound,
    Failed,
    Unbound,
}

pub trait BindLookup {
    fn requested_endpoint(&self, id: BindId) -> Option<Endpoint>;
}
