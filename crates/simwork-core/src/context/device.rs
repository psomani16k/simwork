use crate::{context::Ctx, device::id::DeviceId};

pub(crate) struct DeviceContext {}

pub type DevCtx<'a> = Ctx<'a, DeviceId>;

impl DevCtx<'_> {
    fn ctx(&self) -> Option<&DeviceContext> {
        self.sim_ctx.dev_ctx.get(&self.id)
    }
}
