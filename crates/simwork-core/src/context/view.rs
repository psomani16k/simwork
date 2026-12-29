use simwork_util::{id::Id, time::SimTime};

use crate::context::sim::SimCtx;

pub struct ViewCtx<'a, I> {
    id: I,
    pub(crate) sim_ctx: &'a mut SimCtx,
}

impl<'a, I: Copy> ViewCtx<'a, I> {
    pub(crate) fn id(&self) -> I {
        self.id
    }

    pub fn next_id<T: From<Id>>(&self) -> T {
        self.sim_ctx.id_generator.next()
    }

    pub fn now(&self) -> SimTime {
        self.sim_ctx.now
    }
}

impl SimCtx {
    pub fn view<I: Copy>(&mut self, id: I) -> ViewCtx<'_, I> {
        ViewCtx { id, sim_ctx: self }
    }
}
