use crate::{
    application::{
        events::{ApplicationErr, ApplicationEvent, TransportToApplication},
        id::ApplicationLayerId,
    },
    context::{node::NodeId, sim::SimCtx},
    event::{Event, EventType},
    network::{
        events::{NetworkEvent, TransportToNetwork, TransportToNetworkSend},
        id::NetworkLayerId,
    },
    transport::{
        events::{
            ApplicationToTransport, NetworkToTransport, NetworkToTransportSend, SendRequest,
            TransportEvent, TransportLayerOutput, TransportToSelf,
        },
        id::TransportLayerId,
        interface::TransportLayerImpl,
    },
};
use simwork_util::duration::Duration;

pub struct TransportLayer {
    id: TransportLayerId,
    node_id: NodeId,

    layer_impl: Box<dyn TransportLayerImpl>,
}

impl TransportLayer {
    pub fn handle_event(&mut self, ctx: &mut SimCtx, event: TransportEvent) -> Vec<Event> {
        // send incoming requests to `socket_impl` and get the subsequent outputs
        let output_events = {
            match event {
                TransportEvent::FromApplication(_, event) => {
                    self.handle_event_from_application(ctx, event)
                }
                TransportEvent::FromNetwork(net, event) => {
                    self.handle_event_from_network(ctx, net, event)
                }
                TransportEvent::FromSelf(event) => self.handle_event_from_self(ctx, event),
            }
        };

        let mut events = Vec::with_capacity(output_events.len());
        for (delay, data) in output_events {
            let transformed = self.sim_event(ctx, delay, data);
            events.push(transformed);
        }
        events
    }

    fn handle_event_from_application(
        &mut self,
        ctx: &mut SimCtx,
        event: ApplicationToTransport,
    ) -> Vec<(Duration, TransportLayerOutput)> {
        match event {
            ApplicationToTransport::Bind(id) => {
                let requested_ep = ctx
                    .requested_endpoint_for_bind(id)
                    .expect("Creating a BindId should make it exist");
                match self
                    .layer_impl
                    .on_bind_request(&mut ctx.view(self.id), id, requested_ep)
                {
                    Ok(ep) => {
                        ctx.set_bind_bound(id, self.id, ep);
                        vec![(
                            Duration::ZERO,
                            TransportLayerOutput::ToApplication(TransportToApplication::Bound(
                                id, ep,
                            )),
                        )]
                    }
                    Err(err) => {
                        ctx.set_bind_failed(id);
                        vec![(
                            Duration::ZERO,
                            TransportLayerOutput::ToApplication(TransportToApplication::Error(
                                ApplicationErr::Bind(id, err),
                            )),
                        )]
                    }
                }
            }
            ApplicationToTransport::Listen(bind) => {
                assert!(ctx.is_bound(bind), "Listen on a bind that is not bound");
                match self
                    .layer_impl
                    .on_listen_request(&mut ctx.view(self.id), bind)
                {
                    Ok(_) => {
                        vec![]
                    }
                    Err(e) => vec![(
                        Duration::ZERO,
                        TransportLayerOutput::ToApplication(TransportToApplication::Error(
                            ApplicationErr::Bind(bind, e),
                        )),
                    )],
                }
            }
            ApplicationToTransport::Connect(conn) => {
                let bind = ctx.connections.get(&conn).map(|md| md.bind);
                assert!(
                    bind.is_some_and(|bind| ctx.is_bound(bind)),
                    "Connect on a bind that is not bound"
                );
                self.layer_impl
                    .on_connect_request(&mut ctx.view(self.id), conn)
            }
            ApplicationToTransport::Send(SendRequest { conn, data }) => self
                .layer_impl
                .on_send_request(&mut ctx.view(self.id), conn, data),
            ApplicationToTransport::Disconnect(conn) => self
                .layer_impl
                .on_disconnect_request(&mut ctx.view(self.id), conn),
            ApplicationToTransport::Unbind(bind) => {
                assert!(ctx.is_bound(bind), "Unbind on a bind that is not bound");
                let e = self
                    .layer_impl
                    .on_unbind_request(&mut ctx.view(self.id), bind);
                ctx.set_bind_unbound(bind);
                e
            }
        }
    }

    fn handle_event_from_network(
        &mut self,
        ctx: &mut SimCtx,
        node: NetworkLayerId,
        event: NetworkToTransport,
    ) -> Vec<(Duration, TransportLayerOutput)> {
        match event {
            NetworkToTransport::Data(NetworkToTransportSend { packet, ips }) => self
                .layer_impl
                .on_receive(&mut ctx.view(self.id), ips, packet),
            NetworkToTransport::Error(err) => self
                .layer_impl
                .on_network_error(&mut ctx.view(self.id), err),
        }
    }

    fn handle_event_from_self(
        &mut self,
        ctx: &mut SimCtx,
        event: TransportToSelf,
    ) -> Vec<(Duration, TransportLayerOutput)> {
        match event {
            TransportToSelf::Callback(id) => {
                ctx.forget_callback(id);
                self.layer_impl.on_callback(&mut ctx.view(self.id), id)
            }
        }
    }

    fn sim_event(&self, ctx: &mut SimCtx, delay: Duration, event: TransportLayerOutput) -> Event {
        let event_id = ctx.next_id();
        let ts = ctx.now() + delay;
        let event_type = match event {
            TransportLayerOutput::ToApplication(TransportToApplication::Bound(id, ep)) => {
                let app = ctx.application_for_bind(id).expect("No BindMetadata was found for the above BindId, this should not happen as ApplicationLayerId is taken during bind creation");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Bound(id, ep)),
                )
            }
            TransportLayerOutput::ToApplication(TransportToApplication::Error(e)) => {
                let app = self.app_from_application_err(ctx, &e);
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Error(e)),
                )
            }
            TransportLayerOutput::ToApplication(TransportToApplication::Accepted(conn)) => {
                ctx.set_conn_connected(conn);
                let app = ctx.application_for_conn(conn).expect("A newly created ConnectionId should have a corresponding application associated with it");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Accepted(conn)),
                )
            }
            TransportLayerOutput::ToApplication(TransportToApplication::Connected(conn)) => {
                ctx.set_conn_connected(conn);
                let app = ctx.application_for_conn(conn).expect("A newly created ConnectionId should have a corresponding application associated with it");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Connected(conn)),
                )
            }
            TransportLayerOutput::ToApplication(TransportToApplication::Received(conn, data)) => {
                let app = ctx.application_for_conn(conn).expect("A newly created ConnectionId should have a corresponding application associated with it");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Received(conn, data)),
                )
            }
            TransportLayerOutput::ToApplication(TransportToApplication::Sendable {
                conn,
                freed,
                partial,
            }) => {
                ctx.add_buffer_size(conn, freed, partial);
                let app = ctx.application_for_conn(conn).expect("A newly created ConnectionId should have a corresponding application associated with it");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Sendable {
                        conn,
                        freed,
                        partial,
                    }),
                )
            }
            TransportLayerOutput::ToApplication(TransportToApplication::Disconnected(conn)) => {
                ctx.set_conn_disconnected(conn);
                let app = ctx.application_for_conn(conn).expect(
                    "ApplicationLayerId should exist for disconnected call on a ConnectionId",
                );
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Disconnected(conn)),
                )
            }
            TransportLayerOutput::ToSelf(TransportToSelf::Callback(id)) => {
                ctx.register_callback(id, event_id);
                EventType::ToTransport(
                    self.id,
                    TransportEvent::FromSelf(TransportToSelf::Callback(id)),
                )
            }
            TransportLayerOutput::ToNetwork(TransportToNetwork::Send(TransportToNetworkSend {
                packet,
                ips,
                proto,
            })) => {
                assert!(
                    proto == self.layer_impl.protocol(),
                    "Tried to send as another transport protocol"
                );
                let net = ctx
                    .node(self.node_id)
                    .network_id_from_ip_addr(ips.remote)
                    .expect("A send event coming should mean the network layer exists");
                EventType::ToNetwork(
                    net,
                    NetworkEvent::FromTransport(
                        self.id,
                        TransportToNetwork::Send(TransportToNetworkSend { packet, ips, proto }),
                    ),
                )
            }

            TransportLayerOutput::ToNetwork(TransportToNetwork::Error(_)) => todo!(),
        };
        Event::new(event_id, ts, event_type)
    }

    fn app_from_application_err(&self, ctx: &SimCtx, err: &ApplicationErr) -> ApplicationLayerId {
        match err {
            ApplicationErr::Bind(id, _) => ctx
                .application_for_bind(*id)
                .expect("Tried to report an error for a bind that is already forgotten"),
            ApplicationErr::Connection(id, _) => ctx
                .application_for_conn(*id)
                .expect("Tried to report an error for a connection that is already forgotten"),
        }
    }
}
