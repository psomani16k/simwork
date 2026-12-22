use crate::{application::id::ApplicationId, context::Ctx};

#[derive(Default)]
pub(crate) struct ApplicationContext {}

pub type AppCtx<'a> = Ctx<'a, ApplicationId>;

impl AppCtx<'_> {
    /// Metadata for `conn`; panics if it belongs to another app.
    fn ctx(&self) -> &ApplicationContext {
        self.sim_ctx.app_ctx.get(&self.id).expect("Exists")
    }

    fn ctx_mut(&mut self) -> &mut ApplicationContext {
        self.sim_ctx.app_ctx.get_mut(&self.id).expect("Exists")
    }
}
