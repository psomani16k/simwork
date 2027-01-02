# TODO

- [x] ~~Hide `ConnectionHandle::connect`/`disconnect`~~: obsolete, `ConnectionHandle` was replaced by `ConnectionId`

- [x] ~~Error handling between the application and transport layers~~: `ApplicationErr` is split into `Bind` and `Connection` errors and both are routed
  - `BrokenPipe` was dropped; bring it back with TCP half-close

- [ ] Replace `ConnectionMetadata::connected` with a state enum: a second `Connect` panics, `Send` before connected gives `NotConnected`. Leave room for half-closed states

- [ ] Two connections with the same local and remote endpoint aren't caught (proposed: check in the transport wrapper's `Connect`, where `local` is final)

- [ ] Fill in `local` in both `new_connection` methods (`AppCtx`, `TranCtx`) from the network layer's ctx, with the transport <-> network work

- [ ] Addresses, routes and neighbours in the network layer: postponed until the network protocols are written (2027-01-02), and `local` above with them
  - Open: where routes live. `local` at `Connect` needs them, and the transport only reaches `ctx`
  - The seven lookups: is it mine, route, source address, neighbour MAC, link MAC/MTU, fragments, transport

- [ ] Small leak: a connection created with `AppCtx::new_connection` but never sent `Connect` is never forgotten, so its bind isn't either

- [ ] Stop application impls (and other layers' impls) from sending themselves an error; only the layer wrappers should be able to
  - Today `ApplicationOutput::ToSelf(ApplicationToSelf::Error(..))` is public, so an impl can return it

- [x] ~~`simwork-packet` audit~~: header constructors, lengths and checksums in `wrap`, UDP length check, `EtherType` conversion

- [x] ~~Overflow wraps silently in release builds~~: `overflow-checks = true` in `[profile.release]`

- [x] ~~`IpAddress::can_accept` is `todo!()` across IP families~~: returns false, like `conflicts_with`

- [ ] TCP and UDP headers can only be wrapped once: `wrap` turns the pseudo-header sum in `checksum` into the final checksum, so wrapping the same header again gives a wrong one. Retransmissions must build a new header

- [ ] App sending with tracked buffer space (agreed 2026-12-31), like ns-3: the app asks `ctx` and gets an immediate answer
  - [x] ~~A way to give buffer space back~~: the impl returns `Sendable(conn, freed, partial)`, the transport wrapper adds it with `SimCtx::add_buffer_size`
  - [x] ~~`Send(SendRequest)`~~: only the core can create or change one; no `Clone`
  - [x] ~~`AppCtx::send_event(conn, &mut data, delay)`~~: takes what fits and uses up that space
  - [x] ~~A way for apps to ask how much space is free~~: `AppCtx::sendable_space(conn)`
  - [x] ~~`on_sendable(ctx, conn)` returns outputs like the other callbacks~~, `Writable` is now `Sendable(conn)`
  - [x] ~~Write down when `Sendable` comes~~: once with `Connected`/`Accepted`, then whenever space is freed; see `docs/send-lifecycle.md`
  - [x] ~~Remove `NoBufferSpace`~~
  - [x] ~~Move the apps over~~: streams keep their own leftovers, timed senders skip a message that doesn't fit
  - [x] ~~Update the core docs in `docs/`~~: new `docs/send-lifecycle.md`, the rest links to it
  - A datagram larger than the whole buffer should get `MessageTooBig`; `send_event` only returns `None`, forever
  - Not decided: `send_event` never schedules a send before an earlier one on the same connection (nor `Disconnect` before a send)

- [ ] With the `Sim` builders (2027-01-02): creating a link has to fill everything that holds its MAC, in one place
  - `LinkLayerContext { node, mac }`, `Node::add_link(mac, id)` and `PhysicalLayer::add_device(mac, id)`; the last two are missing and should panic on a duplicate

- [ ] Link <-> physical, once network <-> link is finished
  - `LinkLayer` gets a `channel: PhysicalLayerId`; the `ToPhysical` arm sends `FromLink(ctx.mac(), ..)`
  - `PhysicalLayer::sim_event` finds the link by MAC in `devices`; assert that the sender is in `devices`, otherwise it waits forever for `ReadyToTransmit`

- [ ] Lock `NetworkToNetwork` sends like the transport <-> network ones: a struct with `pub(crate)` fields, and a `NetCtx` function that checks the other layer exists as the only way to create one. Later, once it's clear what ARP and IPv4 send each other
  - Until then the network wrapper's `expect` catches a missing layer

- [x] ~~`CancelCallback` for `NetCtx`~~: implemented once for every `ViewCtx`

- [ ] Move the apps to the new `new_bind`, which gives `None` if the node has no such transport. `simwork-applications` doesn't compile until then
  - `Binding::request` returns no outputs on `None`; the test harness needs a node with both transports (`Node::add_transport`, `ApplicationLayerContext::new`)

- [ ] Transport <-> network errors: `IpPair` in `PortUnreachable` and its `todo!()` in the transport wrapper; reasons, `IpPair` and the quoted bytes in `NetworkToTransport::Error`

- [ ] From the review on 2027-01-01, in this order; details and suggestions in `core-issues.md`. Proposals, not decided yet
  - [ ] Remove the delay from outputs between layers, keep it on callbacks and the physical layer (12). Would also settle the "not decided" point above
  - [ ] Check requests when they arrive, and don't panic on stale ones (13)
  - [ ] Make the core runnable: constructors, a way to queue `Start`, a loopback transport as a test (18)
  - [ ] Make the whole workspace compile again: `simwork-link`, `simwork-network`, and the modules in `simwork-transport` (18)
  - [ ] First UDP exchange: steps 2 to 7 in `temp-transport-network-design.md` (18)
  - [ ] `run_until(time)` (19) and a seeded random generator (9)
  - [ ] `is_connected` returns `false` for a forgotten connection, other lookups return an `Option` (14)
  - [ ] Remove cancelled events from the queue right away (15)
  - [ ] Derive `Ord` on every id (16)
  - [ ] One helper for the repeated arms in `ApplicationLayer::sim_event` (17)
