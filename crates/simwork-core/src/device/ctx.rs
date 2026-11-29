use crate::sim::ctx::SimCtx;
use simwork_util::address::MacAddress;

pub struct DeviceCtx<'a> {
    pub sim_ctx: &'a SimCtx,
    pub mac_addr: MacAddress,
}
