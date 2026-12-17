use std::collections::HashMap;

use simwork_util::address::Endpoint;

use crate::{
    application::{events::ConnectionHandle, id::ApplicationId},
    context::{Ctx, SimCtx},
    socket::{id::SocketId, protocols::SocketProtocol},
};

#[derive(Default)]
pub(super) struct ApplicationContext {
    handle_metadata: HashMap<ConnectionHandle, HandleMetadata>,
}

pub(crate) struct HandleMetadata {
    socket_id: SocketId,
    protocol: SocketProtocol,
    src_endpoint: Endpoint,
    dest_endpoint: Endpoint,
}

impl SimCtx {
    pub(crate) fn register_handle(
        &mut self,
        app: ApplicationId,
        handle: ConnectionHandle,
        socket_id: SocketId,
        local: Endpoint,
        remote: Endpoint,
    ) {
        let metadata = HandleMetadata {
            socket_id,
            protocol: SocketProtocol::from(local),
            src_endpoint: local,
            dest_endpoint: remote,
        };
        self.app_ctx
            .entry(app)
            .or_default()
            .handle_metadata
            .insert(handle, metadata);
    }

    pub(crate) fn unregister_handle(&mut self, app: ApplicationId, handle: ConnectionHandle) {
        if let Some(app_ctx) = self.app_ctx.get_mut(&app) {
            app_ctx.handle_metadata.remove(&handle);
        }
    }
}

pub type AppCtx<'a> = Ctx<'a, ApplicationId>;

impl AppCtx<'_> {
    fn ctx(&self) -> Option<&ApplicationContext> {
        self.sim_ctx.app_ctx.get(&self.id)
    }

    pub(crate) fn socket_id_for_handle(&self, conn: ConnectionHandle) -> Option<SocketId> {
        Some(self.ctx()?.handle_metadata.get(&conn)?.socket_id)
    }

    pub fn socket_protocol_for_handle(&self, conn: ConnectionHandle) -> Option<SocketProtocol> {
        let md = self.ctx()?.handle_metadata.get(&conn)?;
        Some(md.protocol)
    }

    pub fn endpoints_for_handle(
        &self,
        conn_handle: ConnectionHandle,
    ) -> Option<(Endpoint, Endpoint)> {
        let md = self.ctx()?.handle_metadata.get(&conn_handle)?;
        Some((md.src_endpoint, md.dest_endpoint))
    }
}
