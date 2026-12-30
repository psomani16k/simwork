use crate::{
    application::{
        events::{ApplicationErr, ApplicationEvent, TransportToApplication},
        id::ApplicationLayerId,
    },
    context::{node::NodeId, sim::SimCtx},
    event::EventType,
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
use simwork_util::{duration::Duration, time::SimTime};

pub struct TransportLayer {
    id: TransportLayerId,
    node_id: NodeId,

    socket_impl: Box<dyn TransportLayerImpl>,
}

impl TransportLayer {
    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: TransportLayerEvent,
    ) -> Vec<(SimTime, EventType)> {
        // send incoming requests to `socket_impl` and get the subsequent outputs
        let output_events = {
            match event {
                TransportLayerEvent::FromApplication(app, event) => {
                    self.handle_event_from_application(ctx, app, event)
                }
                TransportLayerEvent::FromNetwork(net, event) => {
                    self.handle_event_from_node(ctx, net, event)
                }
                TransportLayerEvent::FromSelf(event) => self.handle_event_from_self(ctx, event),
            }
        };

        let mut events = Vec::new();
        for (delay, data) in output_events {
            let mut transformed = self.sim_event(ctx, delay, data);
            events.append(&mut transformed);
        }
        events
    }

    fn handle_event_from_application(
        &mut self,
        ctx: &mut SimCtx,
        app: ApplicationLayerId,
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
            ApplicationToTransport::Connect(bind, remote) => {
                self.socket_impl
                    .connect(&mut ctx.view(self.id), bind, remote)
            }
            ApplicationToTransport::Send(conn, data) => {
                todo!()
            }
            ApplicationToTransport::Close(conn) => todo!(),
            ApplicationToTransport::Unbind(bind) => todo!(),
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
        _ctx: &mut SimCtx,
        event: TransportToSelf,
    ) -> Vec<(Duration, TransportOutput)> {
        match event {
            TransportToSelf::Callback(_) => todo!(),
        }
    }

    fn sim_event(
        &self,
        ctx: &mut SimCtx,
        delay: Duration,
        event: TransportOutput,
    ) -> Vec<(SimTime, EventType)> {
        let ts = ctx.now() + delay;
        let event = match event {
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
            TransportOutput::ToApplication(TransportToApplication::Received(_, _)) => todo!(),
            TransportOutput::ToApplication(TransportToApplication::Writable(_, _)) => todo!(),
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
            TransportOutput::ToSelf(TransportToSelf::Callback(_)) => todo!(),
            TransportOutput::ToNetwork(transport_to_network) => todo!(),
        };
        vec![(ts, event)]
    }

    fn app_from_application_err(&self, ctx: &SimCtx, err: &ApplicationErr) -> ApplicationLayerId {
        match err {
            ApplicationErr::BadHandle(id)
            | ApplicationErr::NoPortAvailable(id)
            | ApplicationErr::InvalidArgument(id)
            | ApplicationErr::EndpointInUse(id, _)
            | ApplicationErr::AddressNotAvailable(id, _)
            | ApplicationErr::PermissionDenied(id, _)
            | ApplicationErr::NotSupported(id)=>{
                ctx.application_for_bind(*id).
                    expect("No BindMetadata was found for the above BindId, this should not happen as ApplicationLayerId is taken during bind creation")
            }
            ApplicationErr::ConnectionAborted(bind_id) => todo!(),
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
