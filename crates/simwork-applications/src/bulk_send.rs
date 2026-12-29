use simwork_core::{
    application::handles::ConnectionId,
    transport::handles::{BindHandle, Bound},
};
use simwork_util::{address::Endpoint, size::Size};

/// BulkSendApplication pushes 0's on the channel at the rate supported by the
/// underlaying stack. Intended to be used with Tcp.
pub struct BulkSendApplication {
    bind: Option<BindHandle<Bound>>,
    conn: Option<ConnectionId>,
    destination: Endpoint,
    source: Endpoint,
    sent: Size,
}
