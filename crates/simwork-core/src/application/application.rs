use simwork_util::protocols::SocketProtocol;
use std::collections::HashMap;

use crate::{
    application::{
        events::{
            ApplicationEvent, ApplicationOutput, ApplicationToSelf, SimToApplication,
            SocketToApplication,
        },
        handles::{ConnectionHandle, ConnectionId},
        id::ApplicationId,
        interface::ApplicationImpl,
    },
    context::{application::AppCtx, sim::SimCtx},
    event::EventType,
    socket::{
        events::{ApplicationToSocket, SocketEvent},
        handles::BindId,
        id::SocketId,
    },
};
use simwork_util::{duration::Duration, time::SimTime};

pub struct Application {
    id: ApplicationId,
    socket: HashMap<SocketProtocol, SocketId>,
    socket_by_binds: HashMap<BindId, SocketId>,
    binds_by_connection: HashMap<ConnectionId, BindId>,

    application_impl: Box<dyn ApplicationImpl>,
}

impl Application {
    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: ApplicationEvent,
    ) -> Vec<(SimTime, EventType)> {
        // send incoming requests to `application_impl` and get the subsequent events
        let output_events = {
            // the view must end before the loop below mutates ctx
            let mut app_ctx: AppCtx = ctx.view(self.id);
            match event {
                ApplicationEvent::FromSim(event) => self.handle_event_from_sim(&mut app_ctx, event),
                ApplicationEvent::FromSocket(_, event) => {
                    self.handle_event_from_socket(&mut app_ctx, event)
                }
                ApplicationEvent::FromSelf(event) => {
                    self.handle_event_from_application(&mut app_ctx, event)
                }
            }
        };

        // in order, so a `Bind` is registered before later outputs use its handle
        let mut events = Vec::with_capacity(output_events.len());
        for (delay, data) in output_events {
            let ts = ctx.now() + delay;
            let event = match data {
                ApplicationOutput::ToSocket(socket_event) => {
                    let sock: &SocketId = match &socket_event {
                        ApplicationToSocket::Bind(bind, requested) => {
                            let protocol = SocketProtocol::from(*requested);
                            let sock = self
                                .socket
                                .get(&protocol)
                                .expect("socket type should exist for the application");
                            self.socket_by_binds.insert(bind.id(), *sock);
                            sock
                        }
                        ApplicationToSocket::Listen(bind) => {
                            self.socket_by_binds.get(&bind.id()).expect("Exists")
                        }
                        ApplicationToSocket::Connect(bind, _, _) => {
                            self.socket_by_binds.get(&bind.id()).expect("Exists")
                        }
                        ApplicationToSocket::Unbind(bind) => {
                            &self.socket_by_binds.remove(&bind.id()).expect("Exists")
                        }
                        ApplicationToSocket::Send(conn, _) | ApplicationToSocket::Close(conn) => {
                            let bind_id = self.binds_by_connection.get(&conn.id()).expect("Exists");
                            self.socket_by_binds.get(bind_id).expect("Exists")
                        }
                    };
                    EventType::ToSocket(*sock, SocketEvent::FromApplication(self.id, socket_event))
                }
                ApplicationOutput::ToSelf(self_event) => {
                    EventType::ToApplication(self.id, ApplicationEvent::FromSelf(self_event))
                }
            };
            events.push((ts, event));
        }
        events
    }

    fn handle_event_from_application(
        &mut self,
        app_ctx: &mut AppCtx,
        data: ApplicationToSelf,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match data {
            ApplicationToSelf::Callback(callback_id) => {
                self.application_impl.on_callback(app_ctx, callback_id)
            }
        }
    }

    fn handle_event_from_sim(
        &mut self,
        app_ctx: &mut AppCtx,
        data: SimToApplication,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match data {
            SimToApplication::Start => self.application_impl.on_start(app_ctx),
            SimToApplication::Stop => self.application_impl.on_stop(app_ctx),
        }
    }

    fn handle_event_from_socket(
        &mut self,
        app_ctx: &mut AppCtx,
        event: SocketToApplication,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match event {
            SocketToApplication::Bound(bind, local) => {
                self.application_impl.on_bound(app_ctx, bind, local)
            }
            SocketToApplication::Connected(bind, conn, remote) => {
                self.binds_by_connection.insert(conn.id(), bind.id());
                self.application_impl
                    .on_connected(app_ctx, bind, conn, remote)
            }
            SocketToApplication::Accepted(bind, conn, remote) => {
                self.binds_by_connection.insert(conn.id(), bind.id());
                self.application_impl
                    .on_accepted(app_ctx, bind, conn, remote)
            }
            SocketToApplication::Disconnected(conn) => {
                self.binds_by_connection.remove(&conn.id());
                self.application_impl.on_disconnected(app_ctx, conn)
            }
            SocketToApplication::Received(conn, data) => {
                self.application_impl.on_receive(app_ctx, conn, data)
            }
            SocketToApplication::Error(err) => self.application_impl.on_socket_error(app_ctx, err),
            SocketToApplication::Writable(handle, available) => {
                let mut data: Vec<u8> = vec![0u8; available.as_bytes() as usize];
                let (delay, filled) = self
                    .application_impl
                    .on_sendable(app_ctx, handle, &mut data);
                if filled.is_zero() {
                    return vec![];
                }
                data.truncate(filled.as_bytes() as usize);
                let event_data =
                    ApplicationOutput::ToSocket(ApplicationToSocket::Send(handle, data));
                vec![(delay, event_data)]
            }
        }
    }
}
