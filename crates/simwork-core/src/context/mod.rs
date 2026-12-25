pub mod application;
pub mod channel;
pub mod device;
pub mod node;
pub mod sim;
pub mod socket;

use simwork_util::{id::Id, time::SimTime};

pub use sim::SimCtx;

pub struct Ctx<'a, I> {
    id: I,
    sim_ctx: &'a mut SimCtx,
}

impl<'a, I: Copy> Ctx<'a, I> {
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
    pub fn view<I: Copy>(&mut self, id: I) -> Ctx<'_, I> {
        Ctx { id, sim_ctx: self }
    }
}
