use std::marker::PhantomData;

use simwork_util::id::Id;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct BindHandle<T> {
    id: BindId,
    state: PhantomData<T>,
}

/// Registry key for a bind handle; the same for every state of one handle.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(crate) struct BindId(Id);

impl<T> BindHandle<T> {
    pub(crate) fn id(&self) -> BindId {
        self.id
    }
}

impl BindHandle<Bound> {
    /// only for handles the registry already holds as bound
    pub(crate) fn from_bound_id(id: BindId) -> Self {
        BindHandle {
            id: id,
            state: PhantomData,
        }
    }
}

impl BindHandle<Unbound> {
    pub fn bind(self) -> BindHandle<Bound> {
        BindHandle {
            id: self.id,
            state: PhantomData,
        }
    }
}

/// not `Copy`: `Bind` consumes it, so an unbound handle can't be bound twice
#[derive(Debug, Hash, PartialEq, Eq)]
pub struct Unbound;

/// `Copy`: a bound handle is reused for `Connect`, `SendTo`, ...
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct Bound;

impl From<Id> for BindHandle<Unbound> {
    fn from(value: Id) -> Self {
        BindHandle {
            id: BindId(value),
            state: PhantomData,
        }
    }
}
