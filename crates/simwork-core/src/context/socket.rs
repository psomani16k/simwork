use std::collections::HashSet;

use crate::{application::events::ConnectionHandle, context::Ctx, socket::id::SocketId};

#[derive(Default)]
pub(super) struct SocketContext {
    pub handles: HashSet<ConnectionHandle>,
}

pub type SockCtx<'a> = Ctx<'a, SocketId>;

impl SockCtx<'_> {
    fn ctx(&self) -> Option<&SocketContext> {
        self.sim_ctx.sock_ctx.get(&self.id)
    }
}
