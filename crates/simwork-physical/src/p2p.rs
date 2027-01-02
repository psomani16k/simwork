use simwork_core::{
    context::physical::PhyCtx,
    link::events::PhysicalToLink,
    physical::{events::PhysicalLayerOutput, interface::PhysicalLayerImpl},
};
use simwork_packet::Packet;
use simwork_util::{
    address::MacAddress, bandwidth::Bandwidth, duration::Duration, size::SizeOf, time::SimTime,
};

pub struct P2PDuplexChannel {
    head: MacAddress,
    head_busy_till: SimTime,
    tail: MacAddress,
    tail_busy_till: SimTime,

    inter_frame_delay: Duration,
    delay: Duration,
    bandwidth: Bandwidth,
}

impl PhysicalLayerImpl for P2PDuplexChannel {
    fn on_packet_from_link(
        &mut self,
        ctx: &mut PhyCtx,
        source: MacAddress,
        packet: Packet,
    ) -> Vec<(Duration, PhysicalLayerOutput)> {
        if source != self.head && source != self.tail {
            return vec![];
        }

        let packet_size = packet.size();
        let serialization_delay = packet_size / self.bandwidth;
        let busy_duration = serialization_delay + self.inter_frame_delay;
        let total_delay = self.delay + serialization_delay;
        let mut events = Vec::new();

        let dest;
        if source == self.head && self.head_busy_till <= ctx.now() {
            dest = self.tail;
            self.head_busy_till = ctx.now() + busy_duration;
        } else if source == self.tail && self.tail_busy_till <= ctx.now() {
            dest = self.head;
            self.tail_busy_till = ctx.now() + busy_duration;
        } else {
            events.push((
                Duration::ZERO,
                PhysicalLayerOutput::ToLink(source, PhysicalToLink::ChannelBusy(packet)),
            ));
            return events;
        }

        events.push((
            busy_duration,
            PhysicalLayerOutput::ToLink(source, PhysicalToLink::ReadyToTransmit),
        ));
        events.push((
            total_delay,
            PhysicalLayerOutput::ToLink(dest, PhysicalToLink::Data(packet)),
        ));

        events
    }
}

pub struct P2PSimplexChannel {
    head: MacAddress,
    tail: MacAddress,
    channel_busy_till: SimTime,

    inter_frame_delay: Duration,
    delay: Duration,
    bandwidth: Bandwidth,
}

impl PhysicalLayerImpl for P2PSimplexChannel {
    fn on_packet_from_link(
        &mut self,
        ctx: &mut PhyCtx,
        source: MacAddress,
        packet: Packet,
    ) -> Vec<(Duration, PhysicalLayerOutput)> {
        if source != self.head {
            return vec![];
        }
        let mut events = Vec::new();
        if self.channel_busy_till > ctx.now() {
            events.push((
                Duration::ZERO,
                PhysicalLayerOutput::ToLink(source, PhysicalToLink::ChannelBusy(packet)),
            ));
            return events;
        }
        let packet_size = packet.size();
        let serialization_delay = packet_size / self.bandwidth;
        let busy_duration = serialization_delay + self.inter_frame_delay;
        let total_delay = self.delay + serialization_delay;
        self.channel_busy_till = ctx.now() + busy_duration;
        events.push((
            total_delay,
            PhysicalLayerOutput::ToLink(self.tail, PhysicalToLink::Data(packet)),
        ));
        events.push((
            busy_duration,
            PhysicalLayerOutput::ToLink(self.head, PhysicalToLink::ReadyToTransmit),
        ));
        events
    }
}
