use crate::{context::Ctx, socket::id::SocketId};

pub(crate) struct SocketContext {}

pub type SockCtx<'a> = Ctx<'a, SocketId>;

impl SockCtx<'_> {
    fn ctx(&self) -> Option<&SocketContext> {
        self.sim_ctx.sock_ctx.get(&self.id)
    }
}

