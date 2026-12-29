use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct LinkLayerId(Id);

impl From<Id> for LinkLayerId {
    fn from(id: Id) -> Self {
        LinkLayerId(id)
    }
}
