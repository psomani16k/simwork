use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct NodeId(Id);

impl From<Id> for NodeId {
    fn from(id: Id) -> Self {
        NodeId(id)
    }
}
