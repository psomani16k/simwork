pub mod application;
pub mod channel;
pub mod device;
pub mod node;
pub mod socket;

use std::collections::HashMap;

use simwork_util::{address::Endpoint, duration::Duration, id::IdGenerator, time::SimTime};

use crate::{
    application::{events::ConnectionHandle, id::ApplicationId},
    channel::id::ChannelId,
    context::{
        application::ApplicationContext, channel::ChannelContext, device::DeviceContext,
        node::NodeContext, socket::SocketContext,
    },
    device::id::DeviceId,
    node::id::NodeId,
    socket::{id::SocketId, protocols::SocketProtocol},
};

#[derive(Default)]
pub struct SimCtx {
    id_generator: IdGenerator,
    now: SimTime,
    handle_metadata: HashMap<ConnectionHandle, HandleMetadata>,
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
        assert!(
            self.now <= timestamp,
            "tried to take timestamp to a past value!"
        );
        self.now = timestamp;
    }

    pub fn view<I: Copy>(&self, id: I) -> Ctx<'_, I> {
        Ctx { id, sim_ctx: self }
    }

    pub(crate) fn register_connection_handle(
        &mut self,
        application_id: ApplicationId,
        handle: ConnectionHandle,
        socket_id: SocketId,
        local: Endpoint,
        remote: Endpoint,
    ) {
        assert!(
            !self.handle_metadata.contains_key(&handle),
            "handle {handle:?} registered twice"
        );
        let metadata = HandleMetadata {
            socket_id,
            application_id,
            protocol: SocketProtocol::from(local),
            src_endpoint: local,
            dest_endpoint: remote,
        };
        self.handle_metadata.insert(handle, metadata);
        self.app_ctx
            .entry(application_id)
            .or_default()
            .handles
            .insert(handle);
        self.sock_ctx
            .entry(socket_id)
            .or_default()
            .handles
            .insert(handle);
    }

    pub(crate) fn unregister_connection_handle(&mut self, handle: ConnectionHandle) {
        assert!(
            self.handle_metadata.contains_key(&handle),
            "handle {handle:?} unregistered without registering"
        );
        let meta = self.handle_metadata.remove(&handle).unwrap();
        if let Some(app) = self.app_ctx.get_mut(&meta.application_id) {
            app.handles.remove(&handle);
        }
        if let Some(sock) = self.sock_ctx.get_mut(&meta.socket_id) {
            sock.handles.remove(&handle);
        }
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

pub(crate) struct HandleMetadata {
    socket_id: SocketId,
    application_id: ApplicationId,
    protocol: SocketProtocol,
    src_endpoint: Endpoint,
    dest_endpoint: Endpoint,
}
