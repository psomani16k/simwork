use simwork_packet::header::ethernet::EtherType;

pub enum NodeProtocols {
    Ipv4,
    Ipv6,
    Arp,
}

impl Into<EtherType> for NodeProtocols {
    fn into(self) -> EtherType {
        match self {
            NodeProtocols::Ipv4 => EtherType::Ipv4,
            NodeProtocols::Ipv6 => EtherType::Ipv6,
            NodeProtocols::Arp => EtherType::Arp,
        }
    }
}
