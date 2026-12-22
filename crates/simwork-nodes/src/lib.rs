pub mod arp;
pub mod ipv4;
pub mod ipv6;

use crate::{arp::ArpNode, ipv4::Ipv4Node, ipv6::Ipv6Node};
use simwork_core::{
    context::node::NodeCtx,
    node::{events::NodeOutput, interface::NodeImpl},
};
use simwork_packet::{Packet, header::Header};
use simwork_util::{address::IpAddress, duration::Duration};

pub struct DemuxNode {
    ipv4_router: Option<Ipv4Node>,
    ipv6_router: Option<Ipv6Node>,
    arp_node: Option<ArpNode>,
}

impl NodeImpl for DemuxNode {
    fn on_packet_from_socket(
        &mut self,
        ctx: &mut NodeCtx,
        packet: Packet,
        dest_ip: IpAddress,
    ) -> Vec<(Duration, NodeOutput)> {
        match dest_ip {
            IpAddress::Ipv4(ipv4_address) => {
                if let Some(ipv4_impl) = self.ipv4_router.as_mut() {
                    ipv4_impl.on_packet_from_socket(ctx, packet, ipv4_address)
                } else {
                    vec![]
                }
            }
            IpAddress::Ipv6(ipv6_address) => {
                if let Some(ipv6_impl) = self.ipv6_router.as_mut() {
                    ipv6_impl.on_packet_from_socket(ctx, packet, ipv6_address)
                } else {
                    vec![]
                }
            }
        }
    }

    fn on_packet_from_device(
        &mut self,
        ctx: &mut NodeCtx,
        packet: Packet,
    ) -> Vec<(Duration, NodeOutput)> {
        match packet.peek_header() {
            Header::Ipv4(_) => {
                if let Some(ipv4_impl) = self.ipv4_router.as_mut() {
                    ipv4_impl.on_packet_from_device(ctx, packet)
                } else {
                    vec![]
                }
            }
            Header::Iv6(_) => {
                if let Some(ipv6_impl) = self.ipv6_router.as_mut() {
                    ipv6_impl.on_packet_from_device(ctx, packet)
                } else {
                    vec![]
                }
            }
            Header::Arp(_) => {
                if let Some(arp_node) = self.arp_node.as_mut() {
                    arp_node.on_packet_from_device(ctx, packet)
                } else {
                    vec![]
                }
            }
            Header::Ethernet(_) => {
                vec![]
            }
            Header::RawData => {
                vec![]
            }
            Header::Tcp(_) => {
                vec![]
            }
            Header::Udp(_) => {
                vec![]
            }
        }
    }
}
