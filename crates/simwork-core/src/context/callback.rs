use simwork_util::id::Id;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct CallbackId(Id);

impl From<Id> for CallbackId {
    fn from(value: Id) -> Self {
        Self(value)
    }
}

pub trait CancelCallback {
    fn cancel_callback(&mut self, id: CallbackId);
}
