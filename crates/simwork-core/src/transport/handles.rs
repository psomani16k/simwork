use std::marker::PhantomData;

use simwork_util::{address::Endpoint, id::Id};

use crate::{application::id::ApplicationLayerId, transport::id::TransportLayerId};
/// Registry key for a bind handle; the same for every state of one handle.
