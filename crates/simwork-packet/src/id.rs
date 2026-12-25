use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PacketId(Id);

impl From<Id> for PacketId {
    fn from(id: Id) -> Self {
        PacketId(id)
    }
}
