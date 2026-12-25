use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct SocketId(Id);

impl From<Id> for SocketId {
    fn from(id: Id) -> Self {
        SocketId(id)
    }
}
