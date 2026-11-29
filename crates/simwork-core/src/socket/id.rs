#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct SocketId(u64);

impl From<u64> for SocketId {
    fn from(id: u64) -> Self {
        SocketId(id)
    }
}
