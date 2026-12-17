pub mod application;
pub mod channel;
pub mod device;
pub mod node;
pub mod socket;

use std::collections::HashMap;

use simwork_util::{duration::Duration, id::IdGenerator, time::SimTime};

use crate::{
    application::id::ApplicationId,
    channel::id::ChannelId,
    context::{
        application::ApplicationContext, channel::ChannelContext, device::DeviceContext,
        node::NodeContext, socket::SocketContext,
    },
    device::id::DeviceId,
    node::id::NodeId,
    socket::id::SocketId,
};

#[derive(Default)]
pub struct SimCtx {
    id_generator: IdGenerator,
    now: SimTime,
    app_ctx: HashMap<ApplicationId, ApplicationContext>,
    sock_ctx: HashMap<SocketId, SocketContext>,
    node_ctx: HashMap<NodeId, NodeContext>,
    dev_ctx: HashMap<DeviceId, DeviceContext>,
    chan_ctx: HashMap<ChannelId, ChannelContext>,
}

impl SimCtx {
    pub(crate) fn next_id<T: From<u64>>(&mut self) -> T {
        self.id_generator.next()
    }

    pub fn now(&self) -> SimTime {
        self.now
    }

    pub fn forward_clock_by_duration(&mut self, duration: Duration) {
        self.now += duration
    }

    /// panics if provided timestamp is strictly in the past
    pub fn forward_clock_to_timestamp(&mut self, timestamp: SimTime) {
        if self.now <= timestamp {
            self.now = timestamp;
        } else {
            panic!("Tried to take timestamp to a past value!")
        }
    }

    pub fn view<I: Copy>(&self, id: I) -> Ctx<'_, I> {
        Ctx { id, sim_ctx: self }
    }
}

pub struct Ctx<'a, I> {
    id: I,
    sim_ctx: &'a SimCtx,
}

impl<'a, I: Copy> Ctx<'a, I> {
    pub(crate) fn id(&self) -> I {
        self.id
    }

    pub fn next_id<T: From<u64>>(&self) -> T {
        self.sim_ctx.id_generator.next()
    }

    pub fn now(&self) -> SimTime {
        self.sim_ctx.now
    }
}
