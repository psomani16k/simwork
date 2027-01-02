use std::collections::HashMap;

use crate::{
    application::{application::ApplicationLayer, id::ApplicationLayerId},
    context::sim::SimCtx,
    event::{Event, EventId, EventType},
    event_queue::EventQueue,
    link::{id::LinkLayerId, link::LinkLayer},
    network::{id::NetworkLayerId, network::NetworkLayer},
    physical::{id::PhysicalLayerId, physical::PhysicalLayer},
    transport::{id::TransportLayerId, transport::TransportLayer},
};
use simwork_util::time::SimTime;

#[derive(Default)]
pub struct Sim {
    ctx: SimCtx,

    /// Application layer
    applications: HashMap<ApplicationLayerId, ApplicationLayer>,

    /// Transport layer
    transport_layers: HashMap<TransportLayerId, TransportLayer>,

    /// Network layer, also represents individual nodes
    network_layers: HashMap<NetworkLayerId, NetworkLayer>,

    /// Link layer
    link_layers: HashMap<LinkLayerId, LinkLayer>,

    /// Physical layer
    physical_layers: HashMap<PhysicalLayerId, PhysicalLayer>,

    queue: EventQueue,
}

impl Sim {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&mut self, event: EventId) {
        self.queue.cancel_event(event);
    }

    pub fn now(&self) -> SimTime {
        self.ctx.now()
    }

    pub fn run(&mut self) {
        while let Some(event) = self.queue.pop_event() {
            if event.is_cancelled() {
                continue;
            }
            self.ctx.forward_clock_to_timestamp(event.timestamp());
            self.handle_event(event);
            self.cancel_events();
        }
    }

    fn handle_event(&mut self, event: Event) {
        let event_type = event.event_type;
        match event_type {
            EventType::ToApplication(application, event) => {
                let app = self.applications.get_mut(&application).expect("Exists");
                let new_events = app.handle_event(&mut self.ctx, event);
                self.queue.push_events(new_events);
            }
            EventType::ToTransport(transport, event) => {
                let socket = self.transport_layers.get_mut(&transport).expect("Exists");
                let new_events = socket.handle_event(&mut self.ctx, event);
                self.queue.push_events(new_events);
            }
            EventType::ToNetwork(network, event) => {
                let node = self.network_layers.get_mut(&network).expect("Exists");
                let new_events = node.handle_event(&mut self.ctx, event);
                self.queue.push_events(new_events);
            }
            EventType::ToLink(link, event) => {
                let device = self.link_layers.get_mut(&link).expect("Exists");
                let new_events = device.handle_event(&mut self.ctx, event);
                self.queue.push_events(new_events);
            }
            EventType::ToPhysical(physical, event) => {
                let channel = self.physical_layers.get_mut(&physical).expect("Exists");
                let new_events = channel.handle_event(&mut self.ctx, event);
                self.queue.push_events(new_events);
            }
        }
    }

    fn cancel_events(&mut self) {
        self.ctx.pending_cancellation.drain().for_each(|id| {
            self.queue.cancel_event(id);
        });
    }
}
