#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PacketId(u64);

impl From<u64> for PacketId {
    fn from(id: u64) -> Self {
        PacketId(id)
    }
}
