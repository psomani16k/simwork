use std::cell::Cell;

#[derive(Debug, Default)]
pub struct IdGenerator(Cell<u64>);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Id(u64);

impl IdGenerator {
    fn get_id(&self) -> Id {
        let id = self.0.get();
        self.0.set(id + 1);
        Id(id)
    }

    /// Hands out the next id as any id type, e.g. `ids.next::<NodeId>()`.
    /// One counter backs every type, so ids are unique across all of them.
    pub fn next<T: From<Id>>(&self) -> T {
        T::from(self.get_id())
    }

    pub fn new() -> Self {
        Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Other(Id);

    impl From<Id> for Other {
        fn from(id: Id) -> Self {
            Other(id)
        }
    }

    /// The event queue breaks ties by id, so later ids must compare greater.
    #[test]
    fn ids_increase_across_types() {
        let ids = IdGenerator::new();
        let a: Id = ids.next();
        let Other(b) = ids.next();
        let c: Id = ids.next();
        assert!(a < b && b < c);
    }
}
