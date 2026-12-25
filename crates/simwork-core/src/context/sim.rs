use simwork_util::{id::Id, protocols::SocketProtocol};
use std::collections::{HashMap, HashSet};

use simwork_util::{address::Endpoint, duration::Duration, id::IdGenerator, time::SimTime};

use crate::{
    application::{handles::ConnectionHandle, id::ApplicationId},
    channel::id::ChannelId,
    context::{
        application::ApplicationContext, channel::ChannelContext, device::DeviceContext,
        node::NodeContext, socket::SocketContext,
    },
    device::id::DeviceId,
    node::id::NodeId,
    socket::{handles::BindId, id::SocketId},
};

#[derive(Default)]
pub struct SimCtx {
    pub id_generator: IdGenerator,
    pub now: SimTime,
    pub app_ctx: HashMap<ApplicationId, ApplicationContext>,
    pub sock_ctx: HashMap<SocketId, SocketContext>,
    pub node_ctx: HashMap<NodeId, NodeContext>,
    pub dev_ctx: HashMap<DeviceId, DeviceContext>,
    pub chan_ctx: HashMap<ChannelId, ChannelContext>,
}

impl SimCtx {
    pub(crate) fn next_id<T: From<Id>>(&mut self) -> T {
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
        assert!(
            self.now <= timestamp,
            "tried to take timestamp to a past value!"
        );
        self.now = timestamp;
    }
}
