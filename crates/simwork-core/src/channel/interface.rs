use crate::{channel::events::ChannelOutput, context::channel::ChanCtx};
use simwork_packet::Packet;
use simwork_util::{address::MacAddress, duration::Duration};

pub trait ChannelImpl {
    fn on_packet_from_device(
        &mut self,
        ctx: &mut ChanCtx,
        source: MacAddress,
        packet: Packet,
    ) -> Vec<(Duration, ChannelOutput)>;
}
