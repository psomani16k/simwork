use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct NetworkLayerId(Id);

impl From<Id> for NetworkLayerId {
    fn from(id: Id) -> Self {
        NetworkLayerId(id)
    }
}
