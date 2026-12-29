use simwork_util::{address::Endpoint, id::Id};

use crate::{application::id::ApplicationLayerId, transport::id::TransportLayerId};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct BindId(Id);

impl From<Id> for BindId {
    fn from(value: Id) -> Self {
        Self(value)
    }
}

pub struct BindMetadata {
    pub id: BindId,
    pub transport: TransportLayerId,
    pub application: ApplicationLayerId,
    pub endpoint: Endpoint,
}

pub trait BindLookup {
    fn connected_endpoint(&self, id: BindId) -> Option<Endpoint>;
}
