use std::collections::HashMap;

use crate::{
    application::{
        events::{
            ApplicationEvent, ApplicationOutput, ApplicationToSelf, ConnectionStatus,
            SimToApplication, SocketToApplication,
        },
        id::ApplicationId,
        interface::ApplicationImpl,
    },
    context::{SimCtx, application::AppCtx},
    event::EventType,
    socket::{
        events::{ApplicationToSocket, SocketEvent},
        id::SocketId,
        protocols::SocketProtocol,
    },
};
use simwork_util::{duration::Duration, time::SimTime};

pub struct Application {
    id: ApplicationId,
    socket: HashMap<SocketProtocol, SocketId>,

    application_impl: Box<dyn ApplicationImpl>,
}

impl Application {
    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: ApplicationEvent,
    ) -> Vec<(SimTime, EventType)> {
        // bookkeeping needs &mut; the impl only ever gets a read-only AppCtx
        let mut disconnected = None;
        if let ApplicationEvent::FromSocket(
            socket_id,
            SocketToApplication::ConnectionStatus(handle, status, local, remote),
        ) = &event
        {
            match *status {
                ConnectionStatus::Connected => {
                    // before the impl runs, so it can Send/Close on it right away
                    ctx.register_connection_handle(self.id, *handle, *socket_id, *local, *remote)
                }
                ConnectionStatus::Disconnected => disconnected = Some(*handle),
            }
        }

        let events = self.dispatch(ctx, event);

        // after routing, since outputs may still use the handle
        if let Some(handle) = disconnected {
            ctx.unregister_connection_handle(handle);
        }
        events
    }

    /// Runs the impl for `event` and turns its outputs into sim events.
    fn dispatch(&mut self, ctx: &SimCtx, event: ApplicationEvent) -> Vec<(SimTime, EventType)> {
        let app_ctx: AppCtx = ctx.view(self.id);
        let event_data = match event {
            ApplicationEvent::FromSim(event) => self.handle_event_from_sim(&app_ctx, event),
            ApplicationEvent::FromSocket(sock_id, event) => {
                self.handle_event_from_socket(&app_ctx, event)
            }
            ApplicationEvent::FromSelf(event) => {
                self.handle_event_from_application(&app_ctx, event)
            }
        };

        let events = event_data
            .into_iter()
            .map(|(delay, data)| -> (SimTime, EventType) {
                let ts = ctx.now() + delay;
                let event = match data {
                    ApplicationOutput::ToSocket(socket_event) => {
                        let sock = match &socket_event {
                            ApplicationToSocket::Close(handle)
                            | ApplicationToSocket::Send(_, handle) => {
                                app_ctx.socket_id_for_handle(*handle)
                            }
                            ApplicationToSocket::Connect(endpoint)
                            | ApplicationToSocket::Bind(endpoint)
                            | ApplicationToSocket::Unbind(endpoint)
                            | ApplicationToSocket::BindAndConnect(endpoint, _) => {
                                self.socket.get(&SocketProtocol::from(*endpoint)).copied()
                            }
                        };
                        let sock = sock.expect(
                            "Socket id should exist for a given connection handle/endpoint",
                        );
                        EventType::ToSocket(sock, SocketEvent::FromApplication(socket_event))
                    }
                    ApplicationOutput::ToSelf(self_event) => {
                        EventType::ToApplication(self.id, ApplicationEvent::FromSelf(self_event))
                    }
                };
                (ts, event)
            })
            .collect();
        events
    }

    fn handle_event_from_application(
        &mut self,
        app_ctx: &AppCtx,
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
        app_ctx: &AppCtx,
        data: SimToApplication,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match data {
            SimToApplication::Start => self.application_impl.on_start(app_ctx),
            SimToApplication::Stop => self.application_impl.on_stop(app_ctx),
        }
    }

    fn handle_event_from_socket(
        &mut self,
        app_ctx: &AppCtx,
        event: SocketToApplication,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match event {
            SocketToApplication::ConnectionStatus(handle, status, _, _) => self
                .application_impl
                .on_connection_status_update(app_ctx, handle, status),
            SocketToApplication::Data(handle, data) => {
                self.application_impl.on_receive(app_ctx, handle, data)
            }
            SocketToApplication::Error(handle, err) => {
                self.application_impl.on_socket_error(app_ctx, handle, err)
            }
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
                    ApplicationOutput::ToSocket(ApplicationToSocket::Send(data, handle));
                vec![(delay, event_data)]
            }
        }
    }
}
