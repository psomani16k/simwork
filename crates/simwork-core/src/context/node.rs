use std::collections::{HashMap, HashSet};

use simwork_util::{
    address::{IpAddress, MacAddress, Port},
    id::Id,
    protocols::{NetworkLayerProtocol, TransportLayerProtocol},
};

use crate::{
    application::id::ApplicationLayerId, link::id::LinkLayerId, network::id::NetworkLayerId,
    transport::id::TransportLayerId,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct NodeId(Id);

pub struct Node {
    id: NodeId,
    applications: HashSet<ApplicationLayerId>,
    transports: HashMap<TransportLayerProtocol, TransportLayerId>,
    networks: HashMap<NetworkLayerProtocol, NetworkLayerId>,
    links: HashMap<MacAddress, LinkLayerId>,
}

impl From<Id> for Node {
    fn from(value: Id) -> Self {
        Self {
            id: NodeId(value),
            applications: HashSet::new(),
            transports: HashMap::new(),
            networks: HashMap::new(),
            links: HashMap::new(),
        }
    }
}

impl Node {
    pub fn id(&self) -> NodeId {
        self.id
    }

    /// panics if the node already has a transport for `proto`
    pub fn add_transport(&mut self, proto: TransportLayerProtocol, id: TransportLayerId) {
        let old = self.transports.insert(proto, id);
        assert!(old.is_none(), "Node already has this transport protocol");
    }

    pub fn add_network(&mut self, proto: NetworkLayerProtocol, id: NetworkLayerId) {
        let old = self.networks.insert(proto, id);
        assert!(old.is_none(), "Node already has this network protocol");
    }

    pub fn transport_id_from_port(&self, port: Port) -> Option<TransportLayerId> {
        let proto = match port {
            Port::Tcp(_) => TransportLayerProtocol::Tcp,
            Port::Udp(_) => TransportLayerProtocol::Udp,
        };
        self.transport_id_from_protocol(proto)
    }

    pub fn transport_id_from_protocol(
        &self,
        proto: TransportLayerProtocol,
    ) -> Option<TransportLayerId> {
        self.transports.get(&proto).copied()
    }

    pub fn network_id_from_ip_addr(&self, ip: IpAddress) -> Option<NetworkLayerId> {
        let proto = match ip {
            IpAddress::Ipv4(_) => NetworkLayerProtocol::Ipv4,
            IpAddress::Ipv6(_) => NetworkLayerProtocol::Ipv6,
        };
        self.network_id_from_protocol(proto)
    }

    pub fn network_id_from_protocol(&self, proto: NetworkLayerProtocol) -> Option<NetworkLayerId> {
        self.networks.get(&proto).copied()
    }

    pub fn link_id_from_mac(&self, mac: MacAddress) -> Option<LinkLayerId> {
        self.links.get(&mac).copied()
    }
}
