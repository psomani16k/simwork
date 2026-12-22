#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct ConnectionHandle(u64);

impl From<u64> for ConnectionHandle {
    fn from(value: u64) -> Self {
        ConnectionHandle(value)
    }
}
