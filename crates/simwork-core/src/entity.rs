use crate::{
    application::id::ApplicationLayerId, link::id::LinkLayerId, network::id::NetworkLayerId,
    physical::id::PhysicalLayerId, transport::id::TransportLayerId,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entity {
    Application(ApplicationLayerId),
    Socket(TransportLayerId),
    Node(NetworkLayerId),
    Device(LinkLayerId),
    Channel(PhysicalLayerId),
    Sim,
}
