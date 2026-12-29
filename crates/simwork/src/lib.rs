//! Facade over the simwork workspace: one dependency that re-exports every
//! crate under the module names the project used before the split.

pub use simwork_applications as application_layer;
pub use simwork_core as core;
pub use simwork_link as link_layer;
pub use simwork_network as network_layer;
pub use simwork_packet as packet;
pub use simwork_physical as physical_layer;
pub use simwork_transport as transport_layer;
pub use simwork_util as util;
