# TODO

- [ ] Make `ConnectionHandle::disconnect` and `::connect` inaccessible from `simwork-apps` and other non-context users
  - Today both are `pub`, so an app can call `disconnect()` on a copied `Connected` handle and reuse a live id in `Connect`, or call `connect()` on a dead handle and `Send` on it
  - All current callers are in `crates/simwork-core/src/context/socket.rs`, so `pub(crate)` is enough
