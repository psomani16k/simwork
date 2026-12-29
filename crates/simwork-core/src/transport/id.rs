use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct TransportLayerId(Id);

impl From<Id> for TransportLayerId {
    fn from(id: Id) -> Self {
        TransportLayerId(id)
    }
}
