use crate::{
    application::{
        events::{ApplicationErr, ApplicationEvent, TransportToApplication},
        id::ApplicationLayerId,
    },
    context::{node::NodeId, sim::SimCtx},
    event::{Event, EventType},
    network::id::NetworkLayerId,
    transport::{
        events::{
            ApplicationToTransport, NetworkToTransport, TransportLayerEvent, TransportOutput,
            TransportToSelf,
        },
        id::TransportLayerId,
        interface::TransportLayerImpl,
    },
};
use simwork_util::duration::Duration;

pub struct TransportLayer {
    id: TransportLayerId,
    node_id: NodeId,

    socket_impl: Box<dyn TransportLayerImpl>,
}

impl TransportLayer {
    pub fn handle_event(&mut self, ctx: &mut SimCtx, event: TransportLayerEvent) -> Vec<Event> {
        // send incoming requests to `socket_impl` and get the subsequent outputs
        let output_events = {
            match event {
                TransportLayerEvent::FromApplication(_, event) => {
                    self.handle_event_from_application(ctx, event)
                }
                TransportLayerEvent::FromNetwork(net, event) => {
                    self.handle_event_from_node(ctx, net, event)
                }
                TransportLayerEvent::FromSelf(event) => self.handle_event_from_self(ctx, event),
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
    ) -> Vec<(Duration, TransportOutput)> {
        match event {
            ApplicationToTransport::Bind(id) => {
                let requested_ep = ctx
                    .requested_endpoint_for_bind(id)
                    .expect("Creating a BindId should make it exist");
                match self
                    .socket_impl
                    .bind(&mut ctx.view(self.id), id, requested_ep)
                {
                    Ok(ep) => {
                        ctx.set_bind_bound(id, self.id, ep);
                        vec![(
                            Duration::ZERO,
                            TransportOutput::ToApplication(TransportToApplication::Bound(id, ep)),
                        )]
                    }
                    Err(err) => {
                        ctx.set_bind_failed(id);
                        vec![(
                            Duration::ZERO,
                            TransportOutput::ToApplication(TransportToApplication::Error(err)),
                        )]
                    }
                }
            }
            ApplicationToTransport::Listen(bind) => {
                assert!(ctx.is_bound(bind), "Listen on a bind that is not bound");
                match self.socket_impl.listen(&mut ctx.view(self.id), bind) {
                    Ok(_) => {
                        vec![]
                    }
                    Err(e) => vec![(
                        Duration::ZERO,
                        TransportOutput::ToApplication(TransportToApplication::Error(e)),
                    )],
                }
            }
            ApplicationToTransport::Connect(conn) => {
                self.socket_impl.connect(&mut ctx.view(self.id), conn)
            }
            ApplicationToTransport::Send(conn, data) => {
                self.socket_impl.send(&mut ctx.view(self.id), conn, data)
            }
            ApplicationToTransport::Disconnect(conn) => {
                self.socket_impl.disconnect(&mut ctx.view(self.id), conn)
            }
            ApplicationToTransport::Unbind(bind) => {
                assert!(ctx.is_bound(bind), "Unbind on a bind that is not bound");
                let e = self.socket_impl.unbind(&mut ctx.view(self.id), bind);
                ctx.set_bind_unbound(bind);
                e
            }
        }
    }

    fn handle_event_from_node(
        &mut self,
        _ctx: &mut SimCtx,
        _node: NetworkLayerId,
        event: NetworkToTransport,
    ) -> Vec<(Duration, TransportOutput)> {
        match event {
            NetworkToTransport::Data(_, _, _) => todo!(),
        }
    }

    fn handle_event_from_self(
        &mut self,
        ctx: &mut SimCtx,
        event: TransportToSelf,
    ) -> Vec<(Duration, TransportOutput)> {
        match event {
            TransportToSelf::Callback(id) => {
                ctx.forget_callback(id);
                self.socket_impl.on_callback(&mut ctx.view(self.id), id)
            }
        }
    }

    fn sim_event(&self, ctx: &mut SimCtx, delay: Duration, event: TransportOutput) -> Event {
        let event_id = ctx.next_id();
        let ts = ctx.now() + delay;
        let event_type = match event {
            TransportOutput::ToApplication(TransportToApplication::Bound(id, ep)) => {
                let app = ctx.application_for_bind(id).expect("No BindMetadata was found for the above BindId, this should not happen as ApplicationLayerId is taken during bind creation");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Bound(id, ep)),
                )
            }
            TransportOutput::ToApplication(TransportToApplication::Error(e)) => {
                let app = self.app_from_application_err(ctx, &e);
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Error(e)),
                )
            }
            TransportOutput::ToApplication(TransportToApplication::Accepted(conn)) => {
                ctx.set_conn_connected(conn);
                let app = ctx.application_for_conn(conn).expect("A newly created ConnectionId should have a corresponding application associated with it");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Accepted(conn)),
                )
            }
            TransportOutput::ToApplication(TransportToApplication::Connected(conn)) => {
                ctx.set_conn_connected(conn);
                let app = ctx.application_for_conn(conn).expect("A newly created ConnectionId should have a corresponding application associated with it");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Connected(conn)),
                )
            }
            TransportOutput::ToApplication(TransportToApplication::Received(conn, data)) => {
                let app = ctx.application_for_conn(conn).expect("A newly created ConnectionId should have a corresponding application associated with it");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Received(conn, data)),
                )
            }
            TransportOutput::ToApplication(TransportToApplication::Writable(conn, size)) => {
                let app = ctx.application_for_conn(conn).expect("A newly created ConnectionId should have a corresponding application associated with it");
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Writable(conn, size)),
                )
            }
            TransportOutput::ToApplication(TransportToApplication::Disconnected(conn)) => {
                ctx.set_conn_disconnected(conn);
                let app = ctx.application_for_conn(conn).expect(
                    "ApplicationLayerId should exist for disconnected call on a ConnectionId",
                );
                EventType::ToApplication(
                    app,
                    ApplicationEvent::FromTransport(TransportToApplication::Disconnected(conn)),
                )
            }
            TransportOutput::ToSelf(TransportToSelf::Callback(id)) => {
                ctx.register_callback(id, event_id);
                EventType::ToTransport(
                    self.id,
                    TransportLayerEvent::FromSelf(TransportToSelf::Callback(id)),
                )
            }
            TransportOutput::ToNetwork(transport_to_network) => todo!(),
        };
        Event::new(event_id, ts, event_type)
    }

    fn app_from_application_err(&self, ctx: &SimCtx, err: &ApplicationErr) -> ApplicationLayerId {
        match err {
            ApplicationErr::BadBind(id)
            | ApplicationErr::NoPortAvailable(id)
            | ApplicationErr::InvalidArgument(id)
            | ApplicationErr::EndpointInUse(id, _)
            | ApplicationErr::AddressNotAvailable(id, _)
            | ApplicationErr::NotSupported(id)=>{
                ctx.application_for_bind(*id).
                    expect("No BindMetadata was found for the above BindId, this should not happen as ApplicationLayerId is taken during bind creation")
            }
            ApplicationErr::BadConnection(_) => todo!(),
            ApplicationErr::DestinationRequired(bind_id) => todo!(),
            ApplicationErr::HostUnreachable(connection_handle) => todo!(),
            ApplicationErr::NetworkUnreachable(connection_handle) => todo!(),
            ApplicationErr::Refused(connection_handle) => todo!(),
            ApplicationErr::Reset(connection_handle) => todo!(),
            ApplicationErr::TimedOut(connection_handle) => todo!(),
            ApplicationErr::BrokenPipe(connection_handle) => todo!(),
            ApplicationErr::NotConnected(connection_handle) => todo!(),
            ApplicationErr::InProgress(connection_handle) => todo!(),
            ApplicationErr::AlreadyConnecting(connection_handle) => todo!(),
            ApplicationErr::AlreadyConnected(connection_handle) => todo!(),
            ApplicationErr::WouldBlock(connection_handle) => todo!(),
            ApplicationErr::MessageTooBig(connection_handle) => todo!(),
            ApplicationErr::NoBufferSpace(connection_handle) => todo!(),
            ApplicationErr::NetworkDown(connection_handle) => todo!(),
            ApplicationErr::Interrupted(connection_handle) => todo!(),
        }
    }
}
