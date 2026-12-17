use crate::{
    application::{events::ApplicationEvent, id::ApplicationId},
    context::SimCtx,
    event::EventType,
    node::{events::NodeEvent, id::NodeId},
    socket::{
        events::{ApplicationToSocket, NodeToSocket, SocketEvent, SocketOutput},
        id::SocketId,
        interface::SocketImpl,
    },
};
use simwork_util::{address::Port, duration::Duration, time::SimTime};

pub struct Socket {
    id: SocketId,
    application: ApplicationId,
    node: NodeId,
    port: Port,

    socket_impl: Box<dyn SocketImpl>,
}

impl Socket {
    pub fn port(&self) -> Port {
        self.port
    }

    pub fn connected_application(&self) -> ApplicationId {
        self.application
    }

    pub fn handle_event(&mut self, ctx: &SimCtx, event: SocketEvent) -> Vec<(SimTime, EventType)> {
        let event_data = match event {
            SocketEvent::FromApplication(events) => self.handle_event_from_application(ctx, events),
            SocketEvent::FromNode(events) => self.handle_event_from_node(ctx, events),
        };

        let events = event_data
            .into_iter()
            .map(|(delay, data)| -> (SimTime, EventType) {
                let ts = ctx.now() + delay;
                let event = match data {
                    SocketOutput::ToSelf(to_self) => {
                        EventType::ToSocket(self.id, SocketEvent::FromSelf(to_self))
                    }
                    SocketOutput::ToApplication(socket_to_application) => EventType::ToApplication(
                        self.application,
                        ApplicationEvent::FromSocket(self.id, socket_to_application),
                    ),
                    SocketOutput::ToNode(socket_to_node) => {
                        EventType::ToNode(self.node, NodeEvent::FromSocket(socket_to_node))
                    }
                };
                (ts, event)
            })
            .collect();
        events
    }

    fn handle_event_from_application(
        &mut self,
        ctx: &SimCtx,
        data: ApplicationToSocket,
    ) -> Vec<(Duration, SocketOutput)> {
        let ctx = &mut ctx.view(self.id);
        match data {
            ApplicationToSocket::Close(handle) => self.socket_impl.close(ctx, handle),
            ApplicationToSocket::Bind(local) => self.socket_impl.bind(ctx, local),
            ApplicationToSocket::Connect(remote) => self.socket_impl.connect(ctx, remote),
            ApplicationToSocket::Send(data, handle) => self.socket_impl.on_send(ctx, handle, data),
            ApplicationToSocket::Unbind(endpoint) => todo!(),
            ApplicationToSocket::BindAndConnect(bind, connect) => {
                let mut e = self.socket_impl.bind(ctx, bind);
                e.append(&mut self.socket_impl.connect(ctx, connect));
                return e;
            }
        }
    }

    fn handle_event_from_node(
        &mut self,
        ctx: &SimCtx,
        data: NodeToSocket,
    ) -> Vec<(Duration, SocketOutput)> {
        let ctx = &mut ctx.view(self.id);
        match data {
            NodeToSocket::Data(packet, remote, local) => {
                self.socket_impl.on_receive(ctx, local, remote, packet)
            }
        }
    }
}
