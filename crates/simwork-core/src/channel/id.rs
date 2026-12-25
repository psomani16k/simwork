use simwork_util::id::Id;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ChannelId(Id);

impl From<Id> for ChannelId {
    fn from(id: Id) -> Self {
        ChannelId(id)
    }
}
