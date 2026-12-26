use std::collections::HashMap;

use crate::{
    application::{
        events::{ApplicationEvent, SocketToApplication, SocketToApplicationErr},
        handles::ConnectionId,
        id::ApplicationId,
    },
    context::{SimCtx, socket::SocketContext},
    event::EventType,
    node::{events::NodeEvent, id::NodeId},
    socket::{
        events::{ApplicationToSocket, NodeToSocket, SocketEvent, SocketOutput, SocketToSelf},
        handles::BindId,
        id::SocketId,
        interface::SocketImpl,
    },
};
use simwork_util::{duration::Duration, time::SimTime};

pub struct Socket {
    app_bounds: HashMap<BindId, ApplicationId>,
    app_connections: HashMap<ConnectionId, ApplicationId>,
    id: SocketId,
    node: NodeId,

    socket_impl: Box<dyn SocketImpl>,
}

impl Socket {
    /// Mints the id and registers its `SocketContext`, so the two can't drift apart
    pub fn new(ctx: &mut SimCtx, node: NodeId, socket_impl: Box<dyn SocketImpl>) -> Self {
        let id: SocketId = ctx.next_id();
        let protocol = socket_impl.protocol();
        let prev = ctx.sock_ctx.insert(id, SocketContext::new(protocol));
        assert!(prev.is_none(), "socket {id:?} already has a context");
        Self {
            app_bounds: HashMap::new(),
            app_connections: HashMap::new(),
            id,
            node,
            socket_impl,
        }
    }

    pub fn id(&self) -> SocketId {
        self.id
    }

    pub fn handle_event(
        &mut self,
        ctx: &mut SimCtx,
        event: SocketEvent,
    ) -> Vec<(SimTime, EventType)> {
        let mut events = Vec::new();

        // send incoming requests to `socket_impl` and get the subsequent outputs
        let outputs = {
            match event {
                SocketEvent::FromApplication(app, event) => {
                    self.handle_event_from_application(ctx, app, event)
                }
                SocketEvent::FromNode(node, event) => self.handle_event_from_node(ctx, node, event),
                SocketEvent::FromSelf(event) => self.handle_event_from_self(ctx, event),
            }
        };

        // in order, so a conn is registered before later outputs refer to it
        for (delay, output) in outputs {
            let ts = ctx.now() + delay;
            let event = match output {
                SocketOutput::ToSelf(event) => {
                    EventType::ToSocket(self.id, SocketEvent::FromSelf(event))
                }
                SocketOutput::ToNode(event) => {
                    EventType::ToNode(self.node, NodeEvent::FromSocket(event))
                }
                SocketOutput::ToApplication(event) => {
                    let app = match &event {
                        SocketToApplication::Bound(bind, _) => {
                            self.app_bounds.get(&bind.id()).expect("Exists")
                        }
                        SocketToApplication::Connected(bind, _, _) => {
                            self.app_bounds.get(&bind.id()).expect("Exists")
                        }
                        SocketToApplication::Accepted(bind, conn, _) => {
                            let app = self.app_bounds.get(&bind.id()).expect("Exists");
                            self.app_connections.insert(conn.id(), *app);
                            app
                        }
                        SocketToApplication::Disconnected(conn) => {
                            &self.app_connections.remove(&conn.id()).expect("Exists")
                        }
                        SocketToApplication::Writable(conn, _) => {
                            self.app_connections.get(&conn.id()).expect("Exists")
                        }
                        SocketToApplication::Received(conn, _) => {
                            self.app_connections.get(&conn.id()).expect("Exists")
                        }
                        SocketToApplication::Error(err) => match err {
                            SocketToApplicationErr::EndpointInUse(bind, _) => {
                                self.app_bounds.get(&bind.id()).expect("Exists")
                            }
                            SocketToApplicationErr::NoPortAvailable(bind) => {
                                self.app_bounds.get(&bind.id()).expect("Exists")
                            }
                            // failed connect: conn never existed, drop its routing entry
                            SocketToApplicationErr::Unreachable(conn) => {
                                &self.app_connections.remove(&conn.id()).expect("Exists")
                            }
                        },
                    };
                    EventType::ToApplication(*app, ApplicationEvent::FromSocket(self.id, event))
                }
            };
            events.push((ts, event));
        }
        events
    }

    fn handle_event_from_application(
        &mut self,
        ctx: &mut SimCtx,
        app: ApplicationId,
        event: ApplicationToSocket,
    ) -> Vec<(Duration, SocketOutput)> {
        let mut sock_ctx = ctx.view(self.id);
        match event {
            ApplicationToSocket::Bind(handle, endpoint) => {
                self.app_bounds.insert(handle.id(), app);
                match self.socket_impl.bind(&mut sock_ctx, handle, endpoint) {
                    Ok((bound, ep)) => {
                        vec![(
                            Duration::ZERO,
                            SocketOutput::ToApplication(SocketToApplication::Bound(bound, ep)),
                        )]
                    }
                    Err(err) => {
                        vec![(
                            Duration::ZERO,
                            SocketOutput::ToApplication(SocketToApplication::Error(err)),
                        )]
                    }
                }
            }
            ApplicationToSocket::Listen(bind) => self.socket_impl.listen(&mut sock_ctx, bind),
            ApplicationToSocket::Connect(bind, conn, remote) => {
                self.app_connections.insert(conn.id(), app);
                self.socket_impl.connect(&mut sock_ctx, bind, remote, conn)
            }
            ApplicationToSocket::Send(conn, data) => {
                self.socket_impl.send(&mut sock_ctx, conn, data)
            }
            ApplicationToSocket::Close(conn) => self.socket_impl.close(&mut sock_ctx, conn),
            ApplicationToSocket::Unbind(bind) => self.socket_impl.unbind(&mut sock_ctx, bind),
        }
    }

    fn handle_event_from_node(
        &mut self,
        _ctx: &mut SimCtx,
        _node: NodeId,
        event: NodeToSocket,
    ) -> Vec<(Duration, SocketOutput)> {
        match event {
            NodeToSocket::Data(_, _, _) => todo!(),
        }
    }

    fn handle_event_from_self(
        &mut self,
        _ctx: &mut SimCtx,
        event: SocketToSelf,
    ) -> Vec<(Duration, SocketOutput)> {
        match event {
            SocketToSelf::Callback(_) => todo!(),
        }
    }
}
