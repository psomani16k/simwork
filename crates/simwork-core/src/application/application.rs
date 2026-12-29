use std::collections::HashMap;

use crate::{
    application::{
        events::{
            ApplicationErr, ApplicationEvent, ApplicationOutput, ApplicationToSelf,
            SimToApplication, TransportToApplication,
        },
        id::ApplicationLayerId,
        interface::ApplicationImpl,
    },
    context::{application::AppCtx, node::NodeId, sim::SimCtx},
    event::EventType,
    transport::{
        events::{ApplicationToTransport, TransportLayerEvent},
        id::TransportLayerId,
    },
};
use simwork_util::{duration::Duration, protocols::TransportLayerProtocol, time::SimTime};

pub struct ApplicationLayer {
    id: ApplicationLayerId,
    node_id: NodeId,
    socket: HashMap<TransportLayerProtocol, TransportLayerId>,

    layer_impl: Box<dyn ApplicationImpl>,
}

impl ApplicationLayer {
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
                ApplicationEvent::FromTransport(event) => {
                    self.handle_event_from_socket(&mut app_ctx, event)
                }
                ApplicationEvent::FromSelf(event) => {
                    self.handle_event_from_application(&mut app_ctx, event)
                }
            }
        };

        // in order, so a `Bind` is registered before later outputs use its handle
        let mut events = Vec::with_capacity(output_events.len());
        // for (delay, data) in output_events {
        //     let ts = ctx.now() + delay;
        //     let event = match data {
        //         ApplicationOutput::ToTransport(socket_event) => {
        //             let sock: &TransportLayerId = match &socket_event {
        //                 ApplicationToTransport::Bind(bind, requested) => {
        //                     let protocol = TransportLayerProtocol::from(*requested);
        //                     let sock = self
        //                         .socket
        //                         .get(&protocol)
        //                         .expect("socket type should exist for the application");
        //                     self.socket_by_binds.insert(bind.id(), *sock);
        //                     sock
        //                 }
        //                 ApplicationToTransport::Listen(bind) => {
        //                     self.socket_by_binds.get(&bind.id()).expect("Exists")
        //                 }
        //                 ApplicationToTransport::Connect(bind, _, _) => {
        //                     self.socket_by_binds.get(&bind.id()).expect("Exists")
        //                 }
        //                 ApplicationToTransport::Unbind(bind) => {
        //                     &self.socket_by_binds.remove(&bind.id()).expect("Exists")
        //                 }
        //                 ApplicationToTransport::Send(conn, _)
        //                 | ApplicationToTransport::Close(conn) => {
        //                     let bind_id = self.binds_by_connection.get(&conn.id()).expect("Exists");
        //                     self.socket_by_binds.get(bind_id).expect("Exists")
        //                 }
        //             };
        //             EventType::ToTransport(
        //                 *sock,
        //                 TransportLayerEvent::FromApplication(self.id, socket_event),
        //             )
        //         }
        //         ApplicationOutput::ToSelf(self_event) => {
        //             EventType::ToApplication(self.id, ApplicationEvent::FromSelf(self_event))
        //         }
        //     };
        //     events.push((ts, event));
        // }
        for (delay, data) in output_events {
            let mut transformed = self.sim_event(ctx, delay, data);
            events.append(&mut transformed);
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
                self.layer_impl.on_callback(app_ctx, callback_id)
            }
            ApplicationToSelf::Error(_) => todo!(),
        }
    }

    fn handle_event_from_sim(
        &mut self,
        app_ctx: &mut AppCtx,
        data: SimToApplication,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match data {
            SimToApplication::Start => self.layer_impl.on_start(app_ctx),
            SimToApplication::Stop => self.layer_impl.on_stop(app_ctx),
        }
    }

    fn handle_event_from_socket(
        &mut self,
        app_ctx: &mut AppCtx,
        event: TransportToApplication,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match event {
            TransportToApplication::Bound(bind, local) => {
                self.layer_impl.on_bound(app_ctx, bind, local)
            }
            TransportToApplication::Connected(bind, remote) => {
                todo!()
            }
            TransportToApplication::Accepted(_, _) => {
                todo!()
            }
            TransportToApplication::Disconnected(conn) => {
                self.layer_impl.on_disconnected(app_ctx, conn)
            }
            TransportToApplication::Received(conn, data) => {
                self.layer_impl.on_receive(app_ctx, conn, data)
            }
            TransportToApplication::Error(err) => self.layer_impl.on_socket_error(app_ctx, err),
            TransportToApplication::Writable(handle, available) => {
                let mut data: Vec<u8> = vec![0u8; available.as_bytes() as usize];
                let (delay, filled) = self.layer_impl.on_sendable(app_ctx, handle, &mut data);
                if filled.is_zero() {
                    return vec![];
                }
                data.truncate(filled.as_bytes() as usize);
                let event_data =
                    ApplicationOutput::ToTransport(ApplicationToTransport::Send(handle, data));
                vec![(delay, event_data)]
            }
        }
    }

    fn sim_event(
        &self,
        ctx: &SimCtx,
        delay: Duration,
        event: ApplicationOutput,
    ) -> Vec<(SimTime, EventType)> {
        let ts = ctx.now() + delay;
        let event = match event {
            ApplicationOutput::ToTransport(ApplicationToTransport::Bind(ep)) => {
                let trans_id = ctx.node(self.node_id).transport_id_from_port(ep.port());
                if let Some(trans) = trans_id {
                    EventType::ToTransport(
                        trans,
                        TransportLayerEvent::FromApplication(
                            self.id,
                            ApplicationToTransport::Bind(ep),
                        ),
                    )
                } else {
                    EventType::ToApplication(
                        self.id,
                        ApplicationEvent::FromSelf(ApplicationToSelf::Error(
                            ApplicationErr::NotSupported,
                        )),
                    )
                }
            }
            ApplicationOutput::ToTransport(ApplicationToTransport::Listen(bind)) => {
                let trans_id = ctx.transport_for_bind(bind);
                if let Some(trans) = trans_id {
                    EventType::ToTransport(
                        trans,
                        TransportLayerEvent::FromApplication(
                            self.id,
                            ApplicationToTransport::Listen(bind),
                        ),
                    )
                } else {
                    EventType::ToApplication(
                        self.id,
                        ApplicationEvent::FromSelf(ApplicationToSelf::Error(
                            ApplicationErr::BadHandle(bind),
                        )),
                    )
                }
            }
            ApplicationOutput::ToTransport(ApplicationToTransport::Connect(_, _, _)) => todo!(),
            ApplicationOutput::ToTransport(ApplicationToTransport::Send(_, _)) => todo!(),
            ApplicationOutput::ToTransport(ApplicationToTransport::Close(_)) => todo!(),
            ApplicationOutput::ToTransport(ApplicationToTransport::Unbind(_)) => todo!(),
            ApplicationOutput::ToSelf(ApplicationToSelf::Callback(_)) => todo!(),
            ApplicationOutput::ToSelf(ApplicationToSelf::Error(e)) => todo!(),
        };
        vec![(ts, event)]
    }
}
