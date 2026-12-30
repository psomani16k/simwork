# TODO

- [x] ~~Hide `ConnectionHandle::connect`/`disconnect`~~: obsolete, `ConnectionHandle` was replaced by `ConnectionId`

- [ ] Error handling between the application and transport layers
  - Connection errors in `TransportLayer::app_from_application_err` are `todo!()`; route them with `application_for_conn`
  - Terminal errors (`HostUnreachable`, `NetworkUnreachable`, `Refused`, `Reset`, `TimedOut`, `BrokenPipe`) must also forget the connection (was: drop `binds_by_connection`)

- [ ] Fill in `local` in both `new_connection` methods (`AppCtx`, `TranCtx`) from the network layer's ctx, with the transport <-> network work

- [ ] Small leak: a connection created with `AppCtx::new_connection` but never sent `Connect` is never forgotten, so its bind isn't either

- [ ] Stop application impls (and other layers' impls) from sending themselves an error; only the layer wrappers should be able to
  - Today `ApplicationOutput::ToSelf(ApplicationToSelf::Error(..))` is public, so an impl can return it
