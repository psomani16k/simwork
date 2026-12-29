use simwork_core::application::handles::ConnectionId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BindState {
    Inactive,
    Listen,
    Connect(ConnectionId),
}
