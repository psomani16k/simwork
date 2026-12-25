use std::collections::{HashMap, HashSet};

use simwork_util::{
    address::{Endpoint, IpAddress, Port},
    protocols::SocketProtocol,
};

use crate::{
    application::{events::SocketToApplicationErr, handles::ConnectionHandle},
    context::Ctx,
    socket::{
        handles::{BindHandle, Bound, Unbound},
        id::SocketId,
    },
};

pub struct SocketContext {
    protocol: SocketProtocol,
    binds: HashMap<Port, HashMap<IpAddress, BindHandle<Bound>>>,
    conn_metadata: HashMap<ConnectionHandle, ConnectionMetadata>,

    bind_metadata: HashMap<BindHandle<Bound>, BindMetadata>,
}

impl SocketContext {
    pub(crate) fn new(protocol: SocketProtocol) -> Self {
        Self {
            protocol,
            binds: HashMap::new(),
            conn_metadata: HashMap::new(),
            bind_metadata: HashMap::new(),
        }
    }
}

struct BindMetadata {
    local: Endpoint,
    connections: HashSet<ConnectionHandle>,
}

struct ConnectionMetadata {
    remote: Endpoint,
    local: Endpoint,
    bind: BindHandle<Bound>,
}

pub type SockCtx<'a> = Ctx<'a, SocketId>;

impl SockCtx<'_> {
    /// Source IP the node would use to reach `dst`; `None` if there is no route.
    pub fn source_ip_for(&self, _dst: IpAddress) -> Option<IpAddress> {
        todo!("needs NodeContext: routes + interface addresses")
    }

    fn ctx(&self) -> &SocketContext {
        self.sim_ctx.sock_ctx.get(&self.id).expect("Exists")
    }

    fn ctx_mut(&mut self) -> &mut SocketContext {
        self.sim_ctx.sock_ctx.get_mut(&self.id).expect("Exists")
    }

    fn port_from_raw(&self, raw: u16) -> Port {
        match self.ctx().protocol {
            SocketProtocol::Tcp => Port::Tcp(raw),
            SocketProtocol::Udp => Port::Udp(raw),
        }
    }

    pub fn first_free_port(&self) -> Option<Port> {
        let ctx = self.ctx();
        let raw_port =
            (32768..=60999).find(|p| !ctx.binds.contains_key(&self.port_from_raw(*p)))?;
        Some(self.port_from_raw(raw_port))
    }

    pub fn conflicts(&self, ep: Endpoint) -> bool {
        let ctx = self.ctx();
        let ips = match ctx.binds.get(&ep.port()) {
            Some(ips) => ips,
            None => return false,
        };
        ips.keys().any(|ip| {
            ep.ip() == *ip || ep.ip().as_unspecified() == *ip || ep.ip() == ip.as_unspecified()
        })
    }

    pub fn bind_for_received_endpoint(&self, ep: Endpoint) -> Option<BindHandle<Bound>> {
        let ctx = self.ctx();
        let ips = ctx.binds.get(&ep.port())?;
        if let Some(bind) = ips.get(&ep.ip()) {
            return Some(*bind);
        }
        if let Some(bind) = ips.get(&ep.ip().as_unspecified()) {
            return Some(*bind);
        }
        return None;
    }

    pub fn register_bind(
        &mut self,
        ep: Endpoint,
        bind: BindHandle<Unbound>,
    ) -> Result<BindHandle<Bound>, SocketToApplicationErr> {
        if self.conflicts(ep) {
            return Err(SocketToApplicationErr::EndpointInUse(bind, ep));
        }
        let ctx: &mut SocketContext = self.ctx_mut();

        // create the bind and insert
        let bound_handle = bind.bind();
        let h = match ctx.binds.remove(&ep.port()) {
            Some(mut hm) => {
                hm.insert(ep.ip(), bound_handle);
                hm
            }
            None => {
                let mut map = HashMap::new();
                map.insert(ep.ip(), bound_handle);
                map
            }
        };
        ctx.binds.insert(ep.port(), h);

        ctx.bind_metadata.insert(
            bound_handle,
            BindMetadata {
                local: ep,
                connections: HashSet::new(),
            },
        );

        return Ok(bound_handle);
    }

    pub fn unregister_bind(&mut self, bind: BindHandle<Bound>) {
        let ctx = self.ctx_mut();
        assert!(
            ctx.bind_metadata.contains_key(&bind),
            "tried to unregister a bind that doesn't exist"
        );
        let bind_md = ctx.bind_metadata.remove(&bind).unwrap();
        let BindMetadata { local, connections } = bind_md;
        for conn in connections {
            ctx.conn_metadata.remove(&conn).expect("registered");
        }
        let mut h = ctx
            .binds
            .remove(&local.port())
            .expect("Port should have an entry");
        h.remove(&local.ip()).expect("The ip should be registered");
        if !h.is_empty() {
            ctx.binds.insert(local.port(), h);
        }
    }

    pub fn register_conn(
        &mut self,
        bind: BindHandle<Bound>,
        conn: ConnectionHandle,
        remote: Endpoint,
    ) {
        let ctx = self.ctx_mut();
        assert!(
            !ctx.conn_metadata.contains_key(&conn),
            "Tried to re-register a connection handle twice"
        );
        let bind_md = ctx
            .bind_metadata
            .get_mut(&bind)
            .expect("Bind handle should exists to register connection");
        bind_md.connections.insert(conn);
        let local = bind_md.local;
        ctx.conn_metadata.insert(
            conn,
            ConnectionMetadata {
                remote,
                local,
                bind,
            },
        );
    }

    pub fn unregister_conn(&mut self, conn: ConnectionHandle) {
        let ctx = self.ctx_mut();
        assert!(
            ctx.conn_metadata.contains_key(&conn),
            "tried to unregister a key that isn't registered",
        );
        let conn_md = ctx.conn_metadata.remove(&conn).unwrap();
        let bind_md = ctx
            .bind_metadata
            .get_mut(&conn_md.bind)
            .expect("Bind should exist if a connection exists");
        bind_md.connections.remove(&conn);
    }

    /// (bind, local, remote) of `conn`
    pub fn conn_endpoints(
        &self,
        conn: ConnectionHandle,
    ) -> Option<(BindHandle<Bound>, Endpoint, Endpoint)> {
        let md = self.ctx().conn_metadata.get(&conn)?;
        Some((md.bind, md.local, md.remote))
    }

    pub fn conn_from_endpoints(
        &self,
        local: Endpoint,
        remote: Endpoint,
    ) -> Option<ConnectionHandle> {
        let ctx = self.ctx();
        for (handle, md) in &ctx.conn_metadata {
            if md.local == local && md.remote == remote {
                return Some(*handle);
            }
        }
        None
    }

    pub fn conns_for_bind(&self, bind: BindHandle<Bound>) -> Vec<ConnectionHandle> {
        match self.ctx().bind_metadata.get(&bind) {
            Some(md) => md.connections.iter().copied().collect(),
            None => Vec::new(),
        }
    }
}
