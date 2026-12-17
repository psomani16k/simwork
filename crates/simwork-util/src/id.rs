use std::cell::Cell;

#[derive(Debug, Default)]
pub struct IdGenerator(Cell<u64>);

impl IdGenerator {
    fn get_id(&self) -> u64 {
        let id = self.0.get();
        self.0.set(id + 1);
        id
    }

    /// Hands out the next id as any id type, e.g. `ids.next::<NodeId>()`.
    /// One counter backs every type, so ids are unique across all of them.
    pub fn next<T: From<u64>>(&self) -> T {
        T::from(self.get_id())
    }

    pub fn new() -> Self {
        Default::default()
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct CallbackId(u64);

impl From<u64> for CallbackId {
    fn from(value: u64) -> Self {
        Self(value)
    }
}
