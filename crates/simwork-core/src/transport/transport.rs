use crate::{
    application::{
        events::{ApplicationErr, ApplicationEvent, TransportToApplication},
        id::ApplicationLayerId,
    },
    context::{node::NodeId, sim::SimCtx},
    event::EventType,
    network::{events::NetworkEvent, id::NetworkLayerId},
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

enum Requester {
    Application(ApplicationLayerId),
    Network(NetworkLayerId),
    None,
}

pub struct TransportLayer {
    id: TransportLayerId,
    node_id: NodeId,

    requester: Requester,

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
                    self.requester = Requester::Application(app);
                    self.handle_event_from_application(ctx, app, event)
                }
                TransportLayerEvent::FromNetwork(net, event) => {
                    self.requester = Requester::Network(net);
                    self.handle_event_from_node(ctx, net, event)
                }
                TransportLayerEvent::FromSelf(event) => {
                    self.requester = Requester::None;
                    self.handle_event_from_self(ctx, event)
                }
            }
        };

        let mut events = Vec::new();
        for (delay, data) in output_events {
            let mut transformed = self.sim_event(ctx, delay, data);
            events.append(&mut transformed);
        }

        // in order, so a conn is registered before later outputs refer to it
        // for (delay, output) in outputs {
        //     let ts = ctx.now() + delay;
        //     let event = match output {
        //         TransportOutput::ToSelf(event) => {
        //             EventType::ToTransport(self.id, TransportLayerEvent::FromSelf(event))
        //         }
        //         TransportOutput::ToNetwork(event) => {
        //             EventType::ToNetwork(self.node, NetworkEvent::FromTransport(event))
        //         }
        //         TransportOutput::ToApplication(event) => {
        //             let app = match &event {
        //                 TransportToApplication::Bound(bind, _) => {
        //                     self.app_bounds.get(&bind.id).expect("Exists")
        //                 }
        //                 TransportToApplication::Connected(bind, _, _) => {
        //                     self.app_bounds.get(&bind.id()).expect("Exists")
        //                 }
        //                 TransportToApplication::Accepted(bind, conn, _) => {
        //                     let app = self.app_bounds.get(&bind.id()).expect("Exists");
        //                     self.app_connections.insert(conn.id(), *app);
        //                     app
        //                 }
        //                 TransportToApplication::Disconnected(conn) => {
        //                     &self.app_connections.remove(&conn.id()).expect("Exists")
        //                 }
        //                 TransportToApplication::Writable(conn, _) => {
        //                     self.app_connections.get(&conn.id()).expect("Exists")
        //                 }
        //                 TransportToApplication::Received(conn, _) => {
        //                     self.app_connections.get(&conn.id()).expect("Exists")
        //                 }
        //                 TransportToApplication::Error(err) => match err {
        //                     ApplicationErr::EndpointInUse(bind, _)
        //                     | ApplicationErr::NoPortAvailable(bind)
        //                     | ApplicationErr::AddressNotAvailable(bind, _)
        //                     | ApplicationErr::PermissionDenied(bind, _)
        //                     | ApplicationErr::TooManyOpenFiles(bind)
        //                     | ApplicationErr::FileTableFull(bind) => {
        //                         self.app_bounds.get(&bind.id()).expect("Exists")
        //                     }
        //                     ApplicationErr::ConnectionAborted(bind)
        //                     | ApplicationErr::DestinationRequired(bind)
        //                     | ApplicationErr::BadHandle(bind)
        //                     | ApplicationErr::NotSocket(bind)
        //                     | ApplicationErr::InvalidArgument(bind)
        //                     | ApplicationErr::NotSupported(bind) => {
        //                         self.app_bounds.get(&bind.id()).expect("Exists")
        //                     }
        //                     // conn is dead, drop its routing entry
        //                     ApplicationErr::HostUnreachable(conn)
        //                     | ApplicationErr::NetworkUnreachable(conn)
        //                     | ApplicationErr::Refused(conn)
        //                     | ApplicationErr::Reset(conn)
        //                     | ApplicationErr::TimedOut(conn)
        //                     | ApplicationErr::BrokenPipe(conn)
        //                     | ApplicationErr::NotConnected(conn) => {
        //                         &self.app_connections.remove(&conn.id()).expect("Exists")
        //                     }
        //                     ApplicationErr::InProgress(conn)
        //                     | ApplicationErr::AlreadyConnecting(conn) => {
        //                         self.app_connections.get(&conn.id()).expect("Exists")
        //                     }
        //                     ApplicationErr::AlreadyConnected(conn)
        //                     | ApplicationErr::WouldBlock(conn)
        //                     | ApplicationErr::MessageTooBig(conn)
        //                     | ApplicationErr::NoBufferSpace(conn)
        //                     | ApplicationErr::NetworkDown(conn)
        //                     | ApplicationErr::Interrupted(conn) => {
        //                         self.app_connections.get(&conn.id()).expect("Exists")
        //                     }
        //                 },
        //             };
        //             EventType::ToApplication(*app, ApplicationEvent::FromTransport(event))
        //         }
        //     };
        //     events.push((ts, event));
        // }
        events
    }

    fn handle_event_from_application(
        &mut self,
        ctx: &mut SimCtx,
        app: ApplicationLayerId,
        event: ApplicationToTransport,
    ) -> Vec<(Duration, TransportOutput)> {
        let mut sock_ctx = ctx.view(self.id);
        match event {
            ApplicationToTransport::Bind(endpoint) => {
                match self.socket_impl.bind(&mut sock_ctx, endpoint) {
                    Ok(ep) => {
                        let bind_id = ctx.register_bind(self.id, app, ep);
                        vec![(
                            Duration::ZERO,
                            TransportOutput::ToApplication(TransportToApplication::Bound(
                                bind_id, ep,
                            )),
                        )]
                    }
                    Err(err) => {
                        vec![(
                            Duration::ZERO,
                            TransportOutput::ToApplication(TransportToApplication::Error(
                                None, err,
                            )),
                        )]
                    }
                }
            }
            ApplicationToTransport::Listen(bind) => {
                match self.socket_impl.listen(&mut sock_ctx, bind) {
                    Ok(_) => {
                        vec![]
                    }
                    Err(e) => vec![(
                        Duration::ZERO,
                        TransportOutput::ToApplication(TransportToApplication::Error(
                            Some(bind),
                            e,
                        )),
                    )],
                }
            }
            ApplicationToTransport::Connect(bind, conn, remote) => {
                todo!()
            }
            ApplicationToTransport::Send(conn, data) => {
                todo!()
            }
            ApplicationToTransport::Close(conn) => self.socket_impl.close(&mut sock_ctx, conn),
            ApplicationToTransport::Unbind(bind) => self.socket_impl.unbind(&mut sock_ctx, bind),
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
        ctx: &SimCtx,
        delay: Duration,
        event: TransportOutput,
    ) -> Vec<(SimTime, EventType)> {
        let ts = ctx.now() + delay;
        let event = match event {
            TransportOutput::ToApplication(TransportToApplication::Bound(id, ep)) => {
                match ctx.application_for_bind(id) {
                    Some(app) => EventType::ToApplication(
                        app,
                        ApplicationEvent::FromTransport(TransportToApplication::Bound(id, ep)),
                    ),
                    None => unreachable!(
                        "No BindMetadata was found for the above BindId, this should not happen as registration happend 1 step ago."
                    ),
                }
            }
            TransportOutput::ToApplication(TransportToApplication::Error(_, e)) => {
                todo!()
            }
            TransportOutput::ToApplication(TransportToApplication::Received(_, _)) => todo!(),
            TransportOutput::ToApplication(TransportToApplication::Writable(_, _)) => todo!(),
            TransportOutput::ToApplication(TransportToApplication::Disconnected(_)) => todo!(),
            TransportOutput::ToApplication(TransportToApplication::Connected(_, _)) => todo!(),
            TransportOutput::ToApplication(TransportToApplication::Accepted(_, _)) => todo!(),
            TransportOutput::ToSelf(TransportToSelf::Callback(_)) => todo!(),
            TransportOutput::ToNetwork(transport_to_network) => todo!(),
        };
        vec![(ts, event)]
    }
}
