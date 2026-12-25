use simwork_util::id::Id;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConnectionHandle(Id);

impl From<Id> for ConnectionHandle {
    fn from(value: Id) -> Self {
        ConnectionHandle(value)
    }
}
