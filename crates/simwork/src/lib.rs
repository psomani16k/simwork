//! Facade over the simwork workspace: one dependency that re-exports every
//! crate under the module names the project used before the split.

pub use simwork_apps as applications;
pub use simwork_channels as channels;
pub use simwork_core as core;
pub use simwork_devices as devices;
pub use simwork_nodes as nodes;
pub use simwork_packet as packet;
pub use simwork_sockets as sockets;
pub use simwork_util as util;
