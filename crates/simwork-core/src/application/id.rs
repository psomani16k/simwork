use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct ApplicationId(Id);

impl From<Id> for ApplicationId {
    fn from(id: Id) -> Self {
        ApplicationId(id)
    }
}
