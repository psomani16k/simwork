use crate::{
    application::{
        events::{
            ApplicationErr, ApplicationEvent, ApplicationOutput, ApplicationToSelf,
            SimToApplication, TransportToApplication,
        },
        id::ApplicationLayerId,
        interface::ApplicationImpl,
    },
    context::{node::NodeId, sim::SimCtx},
    event::EventType,
    transport::events::{ApplicationToTransport, TransportLayerEvent},
};
use simwork_util::{duration::Duration, time::SimTime};

pub struct ApplicationLayer {
    id: ApplicationLayerId,
    node_id: NodeId,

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
            match event {
                ApplicationEvent::FromSim(event) => self.handle_event_from_sim(ctx, event),
                ApplicationEvent::FromTransport(event) => self.handle_event_from_socket(ctx, event),
                ApplicationEvent::FromSelf(event) => self.handle_event_from_application(ctx, event),
            }
        };

        // in order, so a `Bind` is registered before later outputs use its handle
        let mut events = Vec::with_capacity(output_events.len());
        for (delay, data) in output_events {
            let mut transformed = self.sim_event(ctx, delay, data);
            events.append(&mut transformed);
        }
        events
    }

    fn handle_event_from_application(
        &mut self,
        ctx: &mut SimCtx,
        data: ApplicationToSelf,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match data {
            ApplicationToSelf::Callback(callback_id) => self
                .layer_impl
                .on_callback(&mut ctx.view(self.id), callback_id),
            ApplicationToSelf::Error(e) => self.layer_impl.on_error(&mut ctx.view(self.id), e),
        }
    }

    fn handle_event_from_sim(
        &mut self,
        ctx: &mut SimCtx,
        data: SimToApplication,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match data {
            SimToApplication::Start => self.layer_impl.on_start(&mut ctx.view(self.id)),
            SimToApplication::Stop => self.layer_impl.on_stop(&mut ctx.view(self.id)),
        }
    }

    fn handle_event_from_socket(
        &mut self,
        ctx: &mut SimCtx,
        event: TransportToApplication,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match event {
            TransportToApplication::Bound(bind, local) => {
                self.layer_impl
                    .on_bound(&mut ctx.view(self.id), bind, local)
            }
            TransportToApplication::Connected(conn) => {
                self.layer_impl.on_connected(&mut ctx.view(self.id), conn)
            }
            TransportToApplication::Accepted(conn) => {
                self.layer_impl.on_accepted(&mut ctx.view(self.id), conn)
            }
            TransportToApplication::Disconnected(conn) => {
                let e = self
                    .layer_impl
                    .on_disconnected(&mut ctx.view(self.id), conn);
                ctx.forget_conn(conn);
                e
            }
            TransportToApplication::Received(conn, data) => {
                todo!()
            }
            TransportToApplication::Error(err) => {
                self.layer_impl.on_error(&mut ctx.view(self.id), err)
            }
            TransportToApplication::Writable(handle, available) => {
                let mut data: Vec<u8> = vec![0u8; available.as_bytes() as usize];
                let (delay, filled) =
                    self.layer_impl
                        .on_sendable(&mut ctx.view(self.id), handle, &mut data);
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
            ApplicationOutput::ToTransport(ApplicationToTransport::Bind(id)) => {
                let ep = ctx
                    .requested_endpoint_for_bind(id)
                    .expect("Creating a BindId should make it exist");
                match ctx.node(self.node_id).transport_id_from_port(ep.port()) {
                    Some(sock) => EventType::ToTransport(
                        sock,
                        TransportLayerEvent::FromApplication(
                            self.id,
                            ApplicationToTransport::Bind(id),
                        ),
                    ),
                    None => EventType::ToApplication(
                        self.id,
                        ApplicationEvent::FromSelf(ApplicationToSelf::Error(
                            ApplicationErr::NotSupported(id),
                        )),
                    ),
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
            ApplicationOutput::ToTransport(ApplicationToTransport::Connect(bind, ep)) => {
                let trans_id = ctx.transport_for_bind(bind);
                if let Some(trans) = trans_id {
                    EventType::ToTransport(
                        trans,
                        TransportLayerEvent::FromApplication(
                            self.id,
                            ApplicationToTransport::Connect(bind, ep),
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
            ApplicationOutput::ToTransport(ApplicationToTransport::Send(_, _)) => todo!(),
            ApplicationOutput::ToTransport(ApplicationToTransport::Close(_)) => todo!(),
            ApplicationOutput::ToTransport(ApplicationToTransport::Unbind(_)) => todo!(),
            ApplicationOutput::ToSelf(ApplicationToSelf::Callback(_)) => todo!(),
            ApplicationOutput::ToSelf(ApplicationToSelf::Error(e)) => todo!(),
        };
        vec![(ts, event)]
    }
}
