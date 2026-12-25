use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DeviceId(Id);

impl From<Id> for DeviceId {
    fn from(id: Id) -> Self {
        DeviceId(id)
    }
}
