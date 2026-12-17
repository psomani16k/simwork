use std::collections::HashSet;

use simwork_util::address::Endpoint;

use crate::{
    application::{events::ConnectionHandle, id::ApplicationId},
    context::{Ctx, HandleMetadata},
    socket::{id::SocketId, protocols::SocketProtocol},
};

#[derive(Default)]
pub(super) struct ApplicationContext {
    pub handles: HashSet<ConnectionHandle>,
}

pub type AppCtx<'a> = Ctx<'a, ApplicationId>;

impl AppCtx<'_> {
    /// Metadata for `conn`; panics if it belongs to another app.
    fn metadata(&self, conn: ConnectionHandle) -> Option<&HandleMetadata> {
        let md = self.sim_ctx.handle_metadata.get(&conn)?;
        assert_eq!(
            md.application_id, self.id,
            "handle {conn:?} belongs to another application"
        );
        Some(md)
    }

    pub(crate) fn socket_id_for_handle(&self, conn: ConnectionHandle) -> Option<SocketId> {
        Some(self.metadata(conn)?.socket_id)
    }

    pub fn socket_protocol_for_handle(&self, conn: ConnectionHandle) -> Option<SocketProtocol> {
        Some(self.metadata(conn)?.protocol)
    }

    pub fn endpoints_for_handle(
        &self,
        conn_handle: ConnectionHandle,
    ) -> Option<(Endpoint, Endpoint)> {
        let md = self.metadata(conn_handle)?;
        Some((md.src_endpoint, md.dest_endpoint))
    }
}
