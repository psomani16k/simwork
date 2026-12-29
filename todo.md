# TODO

- [ ] Make `ConnectionHandle::disconnect` and `::connect` inaccessible from `simwork-apps` and other non-context users
  - Today both are `pub`, so an app can call `disconnect()` on a copied `Connected` handle and reuse a live id in `Connect`, or call `connect()` on a dead handle and `Send` on it
  - All current callers are in `crates/simwork-core/src/context/socket.rs`, so `pub(crate)` is enough

- [ ] Drop `binds_by_connection` entry in `ApplicationLayer` on terminal socket errors (`HostUnreachable`, `NetworkUnreachable`, `Refused`, `Reset`, `TimedOut`, `BrokenPipe`, `NotConnected`)

- [ ] Stop application impls (and other layers' impls) from sending themselves an error; only the layer wrappers should be able to
  - Today `ApplicationOutput::ToSelf(ApplicationToSelf::Error(..))` is public, so an impl can return it
