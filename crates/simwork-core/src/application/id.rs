use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct ApplicationLayerId(Id);

impl From<Id> for ApplicationLayerId {
    fn from(id: Id) -> Self {
        ApplicationLayerId(id)
    }
}
