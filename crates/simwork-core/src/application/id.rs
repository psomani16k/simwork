#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct ApplicationId(u64);

impl From<u64> for ApplicationId {
    fn from(id: u64) -> Self {
        ApplicationId(id)
    }
}
