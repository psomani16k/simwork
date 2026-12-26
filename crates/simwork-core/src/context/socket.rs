use std::collections::HashSet;

use simwork_util::{
    address::{Endpoint, IpAddress, Port},
    protocols::SocketProtocol,
};

use crate::{
    application::{
        events::SocketToApplicationErr,
        handles::{Connected, ConnectionHandle, Disconnected},
    },
    context::Ctx,
    socket::{
        handles::{BindHandle, Bound, Unbound},
        id::SocketId,
    },
};

pub struct SocketContext {
    protocol: SocketProtocol,

    bind_metadata_new: Vec<BindMetadataNew>,
    conn_metadata_new: Vec<ConnectionMetadataNew>,
}

impl SocketContext {
    pub(crate) fn new(protocol: SocketProtocol) -> Self {
        Self {
            protocol,
            bind_metadata_new: Vec::new(),
            conn_metadata_new: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct BindMetadataNew {
    bind: BindHandle<Bound>,
    endpoint: Endpoint,
}

#[derive(Clone, Copy, Debug)]
struct ConnectionMetadataNew {
    remote: Endpoint,
    local: Endpoint,
    bind: BindHandle<Bound>,
    connection: ConnectionHandle<Connected>,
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
        let ports: HashSet<_> = ctx
            .bind_metadata_new
            .iter()
            .map(|md| md.endpoint.port())
            .collect();
        let raw_port = (32768..=60999).find(|p| !ports.contains(&self.port_from_raw(*p)))?;
        Some(self.port_from_raw(raw_port))
    }

    pub fn conflicts(&self, ep: Endpoint) -> bool {
        let ctx = self.ctx();
        ctx.bind_metadata_new.iter().any(|bind_md| {
            let existing = bind_md.endpoint;
            existing.port() == ep.port() && existing.ip().conflicts_with(ep.ip())
        })
    }

    pub fn bind_for_received_endpoint(&self, ep: Endpoint) -> Option<BindHandle<Bound>> {
        self.ctx()
            .bind_metadata_new
            .iter()
            .find(|bind_md| {
                let bind_ep = bind_md.endpoint;
                bind_ep.port() == ep.port() && bind_ep.ip().can_accept(ep.ip())
            })
            .map(|bind_md| bind_md.bind)
    }

    pub fn register_bind(
        &mut self,
        ep: Endpoint,
        bind: BindHandle<Unbound>,
    ) -> Result<BindHandle<Bound>, SocketToApplicationErr> {
        if self.conflicts(ep) {
            return Err(SocketToApplicationErr::EndpointInUse(bind, ep));
        }
        let ctx = self.ctx_mut();

        // create the bind and insert
        let bound_handle = bind.bind();
        ctx.bind_metadata_new.push(BindMetadataNew {
            bind: bound_handle,
            endpoint: ep,
        });
        return Ok(bound_handle);
    }

    pub fn unregister_bind(
        &mut self,
        bind: BindHandle<Bound>,
    ) -> Vec<ConnectionHandle<Disconnected>> {
        let ctx = self.ctx_mut();
        let ind = ctx
            .bind_metadata_new
            .iter()
            .position(|md| md.bind == bind)
            .expect("Bind has to exist to unregister!");
        let bind_md = ctx.bind_metadata_new.swap_remove(ind);

        let mut conns: Vec<_> = ctx
            .conn_metadata_new
            .extract_if(.., |md| md.bind == bind_md.bind)
            .map(|md| md.connection.disconnect())
            .collect();
        conns.sort();
        conns
    }

    pub fn register_conn(
        &mut self,
        bind: BindHandle<Bound>,
        conn: ConnectionHandle<Disconnected>,
        remote: Endpoint,
    ) -> Result<ConnectionHandle<Connected>, SocketToApplicationErr> {
        let ctx = self.ctx();
        let bind = ctx
            .bind_metadata_new
            .iter()
            .find(|md| md.bind == bind)
            .copied();
        assert!(bind.is_some());
        let bind = bind.unwrap();
        let local_ip = if bind.endpoint.ip().is_unspecified() {
            let i = self.source_ip_for(remote.ip());
            if i.is_none() {
                return Err(SocketToApplicationErr::Unreachable(conn));
            }
            i.unwrap()
        } else {
            bind.endpoint.ip()
        };
        let local = Endpoint::new(local_ip, bind.endpoint.port());
        let ctx = self.ctx_mut();
        let conn = conn.connect();
        ctx.conn_metadata_new.push(ConnectionMetadataNew {
            remote,
            local,
            bind: bind.bind,
            connection: conn,
        });
        Ok(conn)
    }

    pub fn unregister_conn(
        &mut self,
        conn: ConnectionHandle<Connected>,
    ) -> ConnectionHandle<Disconnected> {
        let ctx = self.ctx_mut();
        let index = ctx
            .conn_metadata_new
            .iter()
            .position(|md| md.connection == conn);
        assert!(index.is_some());
        let md = ctx.conn_metadata_new.swap_remove(index.unwrap());
        md.connection.disconnect()
    }

    /// (bind, local, remote) of `conn`
    pub fn conn_endpoints(
        &self,
        conn: ConnectionHandle<Connected>,
    ) -> Option<(BindHandle<Bound>, Endpoint, Endpoint)> {
        let md = self
            .ctx()
            .conn_metadata_new
            .iter()
            .find(|md| md.connection == conn)?;
        Some((md.bind, md.local, md.remote))
    }

    pub fn conn_from_endpoints(
        &self,
        local: Endpoint,
        remote: Endpoint,
    ) -> Option<ConnectionHandle<Connected>> {
        let md = self
            .ctx()
            .conn_metadata_new
            .iter()
            .find(|md| md.local == local && md.remote == remote)?;
        Some(md.connection)
    }

    pub fn conns_for_bind(&self, bind: BindHandle<Bound>) -> Vec<ConnectionHandle<Connected>> {
        let mut conns: Vec<_> = self
            .ctx()
            .conn_metadata_new
            .iter()
            .filter(|md| md.bind == bind)
            .map(|md| md.connection)
            .collect();
        conns.sort();
        conns
    }
}

#[cfg(test)]
mod tests {
    use simwork_util::address::{Ipv4Address, Ipv6Address};

    use super::*;
    use crate::{application::handles::Disconnected, context::SimCtx};

    /// A sim with one UDP socket context registered
    fn world() -> (SimCtx, SocketId) {
        let mut sim = SimCtx::default();
        let id: SocketId = sim.next_id();
        sim.sock_ctx
            .insert(id, SocketContext::new(SocketProtocol::Udp));
        (sim, id)
    }

    fn ep4(ip: [u8; 4], port: u16) -> Endpoint {
        Endpoint::new(IpAddress::Ipv4(Ipv4Address::new(ip)), Port::Udp(port))
    }

    fn ep6(ip: [u8; 16], port: u16) -> Endpoint {
        Endpoint::new(IpAddress::Ipv6(Ipv6Address::new(ip)), Port::Udp(port))
    }

    /// 2001:db8::1
    fn v6_doc() -> [u8; 16] {
        let mut ip = [0u8; 16];
        ip[..4].copy_from_slice(&[0x20, 0x01, 0x0d, 0xb8]);
        ip[15] = 1;
        ip
    }

    /// Registers a fresh handle at `ep`; panics if it fails
    fn bind(sc: &mut SockCtx, ep: Endpoint) -> BindHandle<Bound> {
        let h = sc.next_id();
        match sc.register_bind(ep, h) {
            Ok(b) => b,
            Err(_) => panic!("bind {ep:?} failed"),
        }
    }

    /// Registers a fresh conn on a specific bind; panics if it fails
    fn conn(
        sc: &mut SockCtx,
        bind: BindHandle<Bound>,
        remote: Endpoint,
    ) -> ConnectionHandle<Connected> {
        let c: ConnectionHandle<Disconnected> = sc.next_id();
        let res = sc.register_conn(bind, c, remote);
        assert!(res.is_ok(), "conn failed");
        res.unwrap()
    }

    // ---------- bind registration ----------

    /// Register the same endpoint twice.
    /// Expect `EndpointInUse` naming that endpoint.
    #[test]
    fn register_same_endpoint_is_in_use() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let ep = ep4([10, 0, 0, 1], 53);
        bind(&mut sc, ep);

        let h = sc.next_id();
        match sc.register_bind(ep, h) {
            Err(SocketToApplicationErr::EndpointInUse(_, e)) => assert_eq!(e, ep),
            _ => panic!("expected EndpointInUse"),
        }
    }

    /// A conflicting register fails, the original is removed, then register again.
    /// Expect success: the failed attempt left nothing behind.
    #[test]
    fn failed_register_leaves_no_trace() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let ep = ep4([10, 0, 0, 1], 53);
        let b = bind(&mut sc, ep);
        let h = sc.next_id();
        assert!(sc.register_bind(ep, h).is_err());

        sc.unregister_bind(b);
        bind(&mut sc, ep);
    }

    /// Unregister the same bind twice.
    /// Expect a panic: a stale handle is misuse.
    #[test]
    #[should_panic]
    fn unregister_bind_twice_panics() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let b = bind(&mut sc, ep4([10, 0, 0, 1], 53));
        sc.unregister_bind(b);

        sc.unregister_bind(b);
    }

    /// Bind :53 on two IPs, unregister the first.
    /// Expect the first endpoint freed and the second still held.
    #[test]
    fn unregister_keeps_sibling_ip() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let b1 = bind(&mut sc, ep4([10, 0, 0, 1], 53));
        bind(&mut sc, ep4([10, 0, 0, 2], 53));

        sc.unregister_bind(b1);
        assert!(!sc.conflicts(ep4([10, 0, 0, 1], 53)));
        assert!(sc.conflicts(ep4([10, 0, 0, 2], 53)));
    }

    /// Bind 0.0.0.0:53, then unregister it.
    /// Expect a specific IP on :53 to be free again.
    #[test]
    fn unregister_wildcard_frees_specifics() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let b = bind(&mut sc, ep4([0, 0, 0, 0], 53));

        sc.unregister_bind(b);
        assert!(!sc.conflicts(ep4([10, 0, 0, 1], 53)));
    }

    /// Bind [::]:53, check [2001:db8::1]:53.
    /// Expect a conflict: the v6 wildcard covers every v6 address.
    #[test]
    fn v6_wildcard_conflicts_with_v6_specific() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        bind(&mut sc, ep6([0; 16], 53));

        assert!(sc.conflicts(ep6(v6_doc(), 53)));
    }

    /// Bind 0.0.0.0:53, check [2001:db8::1]:53.
    /// Expect no conflict: families don't overlap (current rule).
    #[test]
    fn v4_wildcard_ignores_v6() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        bind(&mut sc, ep4([0, 0, 0, 0], 53));

        assert!(!sc.conflicts(ep6(v6_doc(), 53)));
    }

    /// Bind :53, check :54 on the same IP.
    /// Expect no conflict.
    #[test]
    fn conflicts_ignores_other_ports() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        bind(&mut sc, ep4([10, 0, 0, 1], 53));

        assert!(!sc.conflicts(ep4([10, 0, 0, 1], 54)));
    }

    // ---------- ephemeral ports ----------

    /// No binds yet.
    /// Expect the first ephemeral port, 32768.
    #[test]
    fn first_free_port_empty_is_32768() {
        let (mut sim, id) = world();
        let sc = sim.view(id);

        assert_eq!(sc.first_free_port(), Some(Port::Udp(32768)));
    }

    /// 32768 is held on another IP.
    /// Expect 32769: a port used on any IP is skipped.
    #[test]
    fn first_free_port_skips_port_on_any_ip() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        bind(&mut sc, ep4([10, 0, 0, 2], 32768));

        assert_eq!(sc.first_free_port(), Some(Port::Udp(32769)));
    }

    /// 32768 is held by a v6 bind.
    /// Expect 32769: the port space is shared across families.
    #[test]
    fn first_free_port_skips_port_on_other_family() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        bind(&mut sc, ep6(v6_doc(), 32768));

        assert_eq!(sc.first_free_port(), Some(Port::Udp(32769)));
    }

    /// Bind 32768, then unregister it.
    /// Expect 32768 to be handed out again.
    #[test]
    fn first_free_port_reuses_freed_port() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let b = bind(&mut sc, ep4([10, 0, 0, 1], 32768));
        sc.unregister_bind(b);

        assert_eq!(sc.first_free_port(), Some(Port::Udp(32768)));
    }

    /// Hold every port in 32768..=60999.
    /// Expect `None`. (Slow-ish in debug: each register scans every bind.)
    #[test]
    fn first_free_port_none_when_exhausted() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        for p in 32768..=60999 {
            bind(&mut sc, ep4([10, 0, 0, 1], p));
        }

        assert_eq!(sc.first_free_port(), None);
    }

    // ---------- receive demux ----------

    /// Bind 10.0.0.1:53, receive on 10.0.0.1:53.
    /// Expect that bind.
    #[test]
    fn received_matches_specific_bind() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let ep = ep4([10, 0, 0, 1], 53);
        let b = bind(&mut sc, ep);

        assert_eq!(sc.bind_for_received_endpoint(ep), Some(b));
    }

    /// Bind 0.0.0.0:53, receive on 10.0.0.1:53.
    /// Expect the wildcard bind.
    #[test]
    fn received_falls_back_to_wildcard() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let b = bind(&mut sc, ep4([0, 0, 0, 0], 53));

        assert_eq!(
            sc.bind_for_received_endpoint(ep4([10, 0, 0, 1], 53)),
            Some(b)
        );
    }

    /// Bind 10.0.0.1:53, receive on 10.0.0.2:53.
    /// Expect `None`: a specific bind only takes its own IP.
    #[test]
    fn received_wrong_ip_is_none() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        bind(&mut sc, ep4([10, 0, 0, 1], 53));

        assert_eq!(sc.bind_for_received_endpoint(ep4([10, 0, 0, 2], 53)), None);
    }

    /// Bind :53, receive on :54.
    /// Expect `None`.
    #[test]
    fn received_unknown_port_is_none() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        bind(&mut sc, ep4([10, 0, 0, 1], 53));

        assert_eq!(sc.bind_for_received_endpoint(ep4([10, 0, 0, 1], 54)), None);
    }

    /// Bind, unregister, then receive on that endpoint.
    /// Expect `None`.
    #[test]
    fn received_after_unregister_is_none() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let ep = ep4([10, 0, 0, 1], 53);
        let b = bind(&mut sc, ep);
        sc.unregister_bind(b);

        assert_eq!(sc.bind_for_received_endpoint(ep), None);
    }

    /// Bind v6 :53, receive a v4 datagram on :53.
    /// Expect `None`, not a panic (fails today: `can_accept` is `todo!` across families).
    #[test]
    fn received_v4_with_v6_bind_on_port_is_none() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        bind(&mut sc, ep6(v6_doc(), 53));

        assert_eq!(sc.bind_for_received_endpoint(ep4([10, 0, 0, 1], 53)), None);
    }

    // ---------- connections ----------

    /// Register a conn on 10.0.0.1:5000 to 10.0.0.2:53.
    /// Expect `conn_endpoints` to return (bind, bind's endpoint, remote).
    #[test]
    fn register_conn_records_endpoints() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let (local, remote) = (ep4([10, 0, 0, 1], 5000), ep4([10, 0, 0, 2], 53));
        let b = bind(&mut sc, local);
        let c = conn(&mut sc, b, remote);

        assert_eq!(sc.conn_endpoints(c), Some((b, local, remote)));
    }

    /// Look a conn up by its (local, remote).
    /// Expect the same conn back.
    #[test]
    fn conn_from_endpoints_round_trips() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let (local, remote) = (ep4([10, 0, 0, 1], 5000), ep4([10, 0, 0, 2], 53));
        let b = bind(&mut sc, local);
        let c = conn(&mut sc, b, remote);

        assert_eq!(sc.conn_from_endpoints(local, remote), Some(c));
    }

    /// Two conns to the same remote IP on :53 and :54.
    /// Expect each lookup to find its own conn.
    #[test]
    fn conn_from_endpoints_tells_remote_ports_apart() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let local = ep4([10, 0, 0, 1], 5000);
        let (r1, r2) = (ep4([10, 0, 0, 2], 53), ep4([10, 0, 0, 2], 54));
        let b = bind(&mut sc, local);
        let c1 = conn(&mut sc, b, r1);
        let c2 = conn(&mut sc, b, r2);

        assert_eq!(sc.conn_from_endpoints(local, r1), Some(c1));
        assert_eq!(sc.conn_from_endpoints(local, r2), Some(c2));
    }

    /// Look up a conn's remote with a different local endpoint.
    /// Expect `None`: lookup matches the full 4-tuple.
    #[test]
    fn conn_from_endpoints_wrong_local_is_none() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let remote = ep4([10, 0, 0, 2], 53);
        let b = bind(&mut sc, ep4([10, 0, 0, 1], 5000));
        conn(&mut sc, b, remote);

        assert_eq!(
            sc.conn_from_endpoints(ep4([10, 0, 0, 1], 5001), remote),
            None
        );
    }

    /// Register a conn on a bind that was already unregistered.
    /// Expect a panic.
    #[test]
    #[should_panic]
    fn register_conn_on_unknown_bind_panics() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let b = bind(&mut sc, ep4([10, 0, 0, 1], 5000));
        sc.unregister_bind(b);

        let c: ConnectionHandle<Disconnected> = sc.next_id();
        let _ = sc.register_conn(b, c, ep4([10, 0, 0, 2], 53));
    }

    /// Unregister the same conn twice.
    /// Expect a panic.
    #[test]
    #[should_panic]
    fn unregister_conn_twice_panics() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let b = bind(&mut sc, ep4([10, 0, 0, 1], 5000));
        let c = conn(&mut sc, b, ep4([10, 0, 0, 2], 53));
        sc.unregister_conn(c);

        sc.unregister_conn(c);
    }

    /// Two conns on one bind, unregister the first.
    /// Expect only the second left, its endpoints intact.
    #[test]
    fn unregister_conn_keeps_siblings() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let local = ep4([10, 0, 0, 1], 5000);
        let r2 = ep4([10, 0, 0, 3], 53);
        let b = bind(&mut sc, local);
        let c1 = conn(&mut sc, b, ep4([10, 0, 0, 2], 53));
        let c2 = conn(&mut sc, b, r2);

        sc.unregister_conn(c1);
        assert_eq!(sc.conns_for_bind(b), vec![c2]);
        assert_eq!(sc.conn_endpoints(c2), Some((b, local, r2)));
    }

    /// Binds A and B with a conn each, unregister A.
    /// Expect A's conn gone and B's untouched.
    #[test]
    fn unregister_bind_drops_only_its_conns() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let remote = ep4([10, 0, 0, 9], 53);
        let (la, lb) = (ep4([10, 0, 0, 1], 5000), ep4([10, 0, 0, 1], 5001));
        let a = bind(&mut sc, la);
        let b = bind(&mut sc, lb);
        let ca = conn(&mut sc, a, remote);
        let cb = conn(&mut sc, b, remote);

        sc.unregister_bind(a);
        assert_eq!(sc.conn_endpoints(ca), None);
        assert_eq!(sc.conn_endpoints(cb), Some((b, lb, remote)));
        assert_eq!(sc.conns_for_bind(b), vec![cb]);
    }

    /// Bind with a conn, unregister, rebind the same endpoint.
    /// Expect the new bind to start with no conns and the old 4-tuple unknown.
    #[test]
    fn rebind_has_no_stale_conns() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let (local, remote) = (ep4([10, 0, 0, 1], 5000), ep4([10, 0, 0, 2], 53));
        let old = bind(&mut sc, local);
        conn(&mut sc, old, remote);
        sc.unregister_bind(old);

        let new = bind(&mut sc, local);
        assert!(sc.conns_for_bind(new).is_empty());
        assert_eq!(sc.conn_from_endpoints(local, remote), None);
    }

    /// Connect the same bind to the same remote twice.
    /// Expect a panic: two conns can't share a 4-tuple (fails today).
    #[test]
    #[should_panic]
    fn duplicate_four_tuple_panics() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let remote = ep4([10, 0, 0, 2], 53);
        let b = bind(&mut sc, ep4([10, 0, 0, 1], 5000));
        conn(&mut sc, b, remote);

        conn(&mut sc, b, remote);
    }

    /// Register one conn handle twice, to different remotes.
    /// Expect a panic: handles are unique (fails today).
    #[test]
    #[should_panic]
    fn duplicate_conn_handle_panics() {
        let (mut sim, id) = world();
        let mut sc = sim.view(id);
        let b = bind(&mut sc, ep4([10, 0, 0, 1], 5000));
        let c = conn(&mut sc, b, ep4([10, 0, 0, 2], 53));

        let c = c.disconnect();
        let _ = sc.register_conn(b, c, ep4([10, 0, 0, 3], 53));
    }
}
