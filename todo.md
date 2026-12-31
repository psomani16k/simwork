# TODO

- [x] ~~Hide `ConnectionHandle::connect`/`disconnect`~~: obsolete, `ConnectionHandle` was replaced by `ConnectionId`

- [x] ~~Error handling between the application and transport layers~~: `ApplicationErr` is split into `Bind` and `Connection` errors and both are routed
  - `BrokenPipe` was dropped; bring it back with TCP half-close

- [ ] Replace `ConnectionMetadata::connected` with a state enum: a second `Connect` panics, `Send` before connected gives `NotConnected`. Leave room for half-closed states

- [ ] Two connections with the same local and remote endpoint aren't caught (proposed: check in the transport wrapper's `Connect`, where `local` is final)

- [ ] Fill in `local` in both `new_connection` methods (`AppCtx`, `TranCtx`) from the network layer's ctx, with the transport <-> network work

- [ ] Small leak: a connection created with `AppCtx::new_connection` but never sent `Connect` is never forgotten, so its bind isn't either

- [ ] Stop application impls (and other layers' impls) from sending themselves an error; only the layer wrappers should be able to
  - Today `ApplicationOutput::ToSelf(ApplicationToSelf::Error(..))` is public, so an impl can return it

- [x] ~~`simwork-packet` audit~~: header constructors, lengths and checksums in `wrap`, UDP length check, `EtherType` conversion

- [x] ~~Overflow wraps silently in release builds~~: `overflow-checks = true` in `[profile.release]`

- [x] ~~`IpAddress::can_accept` is `todo!()` across IP families~~: returns false, like `conflicts_with`

- [ ] TCP and UDP headers can only be wrapped once: `wrap` turns the pseudo-header sum in `checksum` into the final checksum, so wrapping the same header again gives a wrong one. Retransmissions must build a new header
