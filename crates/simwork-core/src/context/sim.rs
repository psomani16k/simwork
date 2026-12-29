use simwork_util::{address::Endpoint, id::Id};
use std::collections::HashMap;

use simwork_util::{duration::Duration, id::IdGenerator, time::SimTime};

use crate::{
    application::id::ApplicationLayerId,
    context::{
        application::ApplicationLayerContext,
        bind::BindId,
        bind::BindMetadata,
        link::LinkLayerContext,
        network::NetworkLayerContext,
        node::{Node, NodeId},
        physical::ChannelContext,
        transport::TransportLayerContext,
    },
    link::id::LinkLayerId,
    network::id::NetworkLayerId,
    physical::id::PhysicalLayerId,
    transport::id::TransportLayerId,
};

#[derive(Default)]
pub struct SimCtx {
    pub id_generator: IdGenerator,
    pub now: SimTime,

    pub nodes: HashMap<NodeId, Node>,

    pub binds: HashMap<BindId, BindMetadata>,

    pub app_ctx: HashMap<ApplicationLayerId, ApplicationLayerContext>,
    pub tran_ctx: HashMap<TransportLayerId, TransportLayerContext>,
    pub net_ctx: HashMap<NetworkLayerId, NetworkLayerContext>,
    pub link_ctx: HashMap<LinkLayerId, LinkLayerContext>,
    pub phy_ctx: HashMap<PhysicalLayerId, ChannelContext>,
}

impl SimCtx {
    pub(crate) fn next_id<T: From<Id>>(&mut self) -> T {
        self.id_generator.next()
    }

    pub fn now(&self) -> SimTime {
        self.now
    }

    pub fn forward_clock_by_duration(&mut self, duration: Duration) {
        self.now += duration
    }

    /// panics if provided timestamp is strictly in the past
    pub fn forward_clock_to_timestamp(&mut self, timestamp: SimTime) {
        assert!(
            self.now <= timestamp,
            "tried to take timestamp to a past value!"
        );
        self.now = timestamp;
    }

    pub fn node(&self, id: NodeId) -> &Node {
        // this invariance should be held. There should be no way of creating a node without it
        // being registered in the ctx.
        self.nodes.get(&id).expect("Node for a given id exists")
    }

    pub fn register_bind(
        &mut self,
        trans: TransportLayerId,
        app: ApplicationLayerId,
        ep: Endpoint,
    ) -> BindId {
        let bind = self.next_id();
        let md = BindMetadata {
            id: bind,
            transport: trans,
            application: app,
            endpoint: ep,
        };
        self.binds.insert(bind, md);
        bind
    }

    pub fn unregister_bind(&mut self, id: BindId) {
        assert!(self.binds.contains_key(&id));
        self.binds.remove(&id);
    }

    pub fn transport_for_bind(&self, id: BindId) -> Option<TransportLayerId> {
        self.binds.get(&id).map(|md| md.transport)
    }

    pub fn application_for_bind(&self, id: BindId) -> Option<ApplicationLayerId> {
        self.binds.get(&id).map(|md| md.application)
    }
}
