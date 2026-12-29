use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PhysicalLayerId(Id);

impl From<Id> for PhysicalLayerId {
    fn from(id: Id) -> Self {
        PhysicalLayerId(id)
    }
}
