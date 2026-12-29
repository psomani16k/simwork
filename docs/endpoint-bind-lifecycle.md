# Endpoint bind lifecycle

How an application gets an endpoint, what happens on each branch, and what state changes.

Describes the working tree on 2026-12-29. It is mid-refactor and `simwork-core` does not compile
(see [Compile errors](#compile-errors)), so this is traced from the source, not from a run.

| Mark | Meaning |
|---|---|
| ✅ | written |
| 💥 | reachable code that panics (`todo!`) |
| ❌ | missing: the chain stops or the state never changes |

All paths are under `crates/simwork-core/src/`.

## Overview

```mermaid
sequenceDiagram
    participant App as ApplicationImpl
    participant AL as ApplicationLayer
    participant Q as Sim / EventQueue
    participant TL as TransportLayer
    participant TI as TransportLayerImpl
    participant Ctx as SimCtx.binds

    App->>AL: Bind(requested)
    AL->>Q: ToTransport(trans, FromApplication(app, Bind))
    Q->>TL: handle_event
    TL->>TI: bind(view, requested)
    TI-->>TL: Ok(endpoint)
    TL->>Ctx: register_bind(trans, app, endpoint)
    Ctx-->>TL: BindId
    TL--xQ: Bound(BindId, endpoint) (not scheduled yet)
    Q-->>AL: FromTransport(Bound)
    AL-->>App: on_bound(BindId, endpoint)
```

Today the chain ends after `register_bind`: the bind is recorded, and the app never hears about it.

## States of a bind

| State | How you can tell | Entered by |
|---|---|---|
| Requested | a `Bind(Endpoint)` event is queued; no id exists | the app returns `ToTransport(Bind)` |
| Active | `SimCtx.binds` has the `BindId` | `register_bind` |
| Gone | `SimCtx.binds` has no entry | `unregister_bind` (❌ never called) |

A failed bind goes straight from Requested to nothing. It never gets an id.

## Data

```rust
// context/bind.rs
pub(crate) struct BindId(Id);

pub struct BindMetadata {
    pub id: BindId,
    pub transport: TransportLayerId,
    pub application: ApplicationLayerId,
    pub endpoint: Endpoint,          // resolved, not the requested one
}

// context/sim.rs
SimCtx { binds: HashMap<BindId, BindMetadata>, .. }
```

`AppCtx` and `TranCtx` can both read it through `BindLookup::connected_endpoint(id)`, which returns
`None` once the bind is gone.

## Call tree

### 1. The app asks to bind ✅

```
Sim::run                                             sim/sim.rs:50
├─ EventQueue::pop_event          earliest timestamp, then lowest EventId
├─ (skip if cancelled)
├─ SimCtx::forward_clock_to_timestamp
└─ Sim::handle_event                                 sim/sim.rs:60
   └─ EventType::ToApplication(app, FromSim(Start))
      ├─ applications.get_mut(app).expect()
      └─ ApplicationLayer::handle_event              application/application.rs:30
         ├─ ctx.view(self.id) -> AppCtx
         ├─ handle_event_from_sim
         │  └─ ApplicationImpl::on_start(app_ctx)
         │     └─ returns [(delay, ToTransport(Bind(requested)))]
         └─ sim_event(ctx, delay, output)            application/application.rs:159
```

`on_start` is the usual source, but any callback that returns outputs can emit `Bind`. Nothing
schedules `Start` yet.

### 2. The application layer picks a transport ✅

```
sim_event, arm Bind(ep)                              application/application.rs:167
├─ ts = now + delay
├─ ctx.node(self.node_id)                 panics if the node isn't registered
└─ Node::transport_id_from_port(ep.port())           context/node.rs:44
   ├─ Port::Tcp -> Tcp, Port::Udp -> Udp
   ├─ Some(trans)  ── branch 2A
   │  └─ (ts, ToTransport(trans, FromApplication(self.id, Bind(ep))))
   └─ None         ── branch 2B
      └─ (ts, ToApplication(self.id, FromSelf(Error(NotSupported))))
```

The returned events go to `Sim::schedule_raw_events`, then `Sim::schedule`, which takes an
`EventId` from the shared counter and pushes onto the queue.

State change: the queue and the id counter only.

### 2B. No transport for the protocol 💥

```
Sim::handle_event
└─ ApplicationLayer::handle_event
   └─ FromSelf(Error(NotSupported))
      └─ handle_event_from_application               application/application.rs:99
         └─ ApplicationToSelf::Error(_) => todo!()   application/application.rs:108
```

Intended: call `ApplicationImpl::on_socket_error(app_ctx, err)`. Queueing the error, rather than
calling the app from inside `sim_event`, is what prevents recursion when the app retries at once.

### 3. The transport binds

```
Sim::handle_event
└─ EventType::ToTransport(trans, FromApplication(app, Bind(ep)))
   ├─ sockets.get_mut(trans).expect()     panics if the node lists a transport Sim lacks
   └─ TransportLayer::handle_event                   transport/transport.rs:28
      └─ handle_event_from_application               transport/transport.rs:129
         ├─ ctx.view(self.id) -> TranCtx
         └─ TransportLayerImpl::bind(view, ep)       transport/interface.rs:26
            ├─ Ok(resolved)   ── branch 3A ✅
            │  ├─ SimCtx::register_bind(self.id, app, resolved)   context/sim.rs:68
            │  │  ├─ id = next_id()
            │  │  └─ binds.insert(id, BindMetadata { .. })
            │  └─ returns [(0, ToApplication(Bound(id, resolved)))]
            └─ Err(err)       ── branch 3B ✅
               └─ returns [(0, ToApplication(Error(err)))]
```

The impl's job is to choose the endpoint: resolve port 0, check the IP is local, and reject a
taken endpoint. On `Err` it must keep no state.

State change:

| Branch | `SimCtx.binds` | id counter | impl's own state |
|---|---|---|---|
| 3A | +1 entry | +1 | whatever it records for the port |
| 3B | none | none | none |

### 4. The reply goes back ❌

`handle_event` receives the outputs from step 3, but the loop that turns them into events is
commented out (`transport/transport.rs:49`). It returns an empty `Vec`.

```
TransportLayer::handle_event
├─ outputs = handle_event_from_application(..)
├─ (outputs dropped)                                  ❌
└─ returns []

TransportLayer::sim_event                             transport/transport.rs:185
└─ never called; every arm is todo!()                 💥 once wired up
```

Intended:

```
for each (delay, output)
└─ sim_event
   ├─ Bound(id, _) -> app = ctx.binds[id].application
   ├─ Error(_)     -> app = the sender of the request (no id to look up)
   └─ (now + delay, ToApplication(app, FromTransport(output)))
```

`sim_event` currently receives only the output, so it has no way to address an `Error`. The `app`
from step 3 has to be passed in or carried with the output.

### 5. The app gets the result ✅ (unreachable until step 4 exists)

```
ApplicationLayer::handle_event
└─ FromTransport(event)
   └─ handle_event_from_socket                       application/application.rs:123
      ├─ Bound(id, local) ── ApplicationImpl::on_bound(app_ctx, id, local)
      └─ Error(err)       ── ApplicationImpl::on_socket_error(app_ctx, err)
```

Outputs from either go back through `sim_event`. What an app can do next:

| Next output | `sim_event` today |
|---|---|
| `Listen` (TCP server) | 💥 `todo!` |
| `Connect` | 💥 `todo!` |
| `Unbind` | 💥 `todo!` |
| `Bind` again (retry, or a second endpoint) | ✅ back to step 2 |
| nothing (UDP receiver) | ✅ |

### 6. Unbind

```
ApplicationImpl returns ToTransport(Unbind(bind))
└─ ApplicationLayer::sim_event, arm Unbind           💥 application/application.rs:190
   intended: trans = ctx.binds[id].transport
└─ TransportLayer::handle_event_from_application, arm Unbind
   ├─ TransportLayerImpl::unbind(view, bind)         transport/transport.rs:160
   └─ SimCtx::unregister_bind(id)                    ❌ never called
      ├─ assert!(binds.contains_key(id))   unbinding twice panics
      └─ binds.remove(id)
```

Call `unregister_bind` **after** `impl.unbind`, so the impl can still look up the endpoint and free
its port.

## All branches

| # | Condition | Result | Status |
|---|---|---|---|
| 1 | node has no transport for the protocol | `on_socket_error(NotSupported)` | 💥 step 2B |
| 2 | impl rejects the bind | `on_socket_error(err)`, no state | ❌ reply dropped |
| 3 | impl accepts | entry added, `on_bound(id, ep)` | ❌ entry added, reply dropped |
| 4 | app unbinds an active bind | entry removed | 💥 step 6 |

## Open gaps

In the order the request hits them:

1. `ApplicationToSelf::Error` handling is `todo!()`.
2. Transport outputs are never scheduled, and `sim_event` has no `app` for errors.
3. `BindId` is `pub(crate)`, but `ApplicationImpl::on_bound` exposes it. Apps in other crates can't
   name it, so it needs to be `pub` (field still private).
4. `BindHandle` is gone, but these still use it: `ApplicationToTransport::{Listen, Connect, Unbind}`,
   `TransportToApplication::{Connected, Accepted}`, the `ApplicationErr` variants, and the
   `TransportLayerImpl::{listen, connect, unbind}` signatures.
5. `ApplicationErr` bind variants carry `BindHandle<Unbound>`. With no id before success, they can
   carry the requested `Endpoint` instead.
6. Two port-0 binds of one protocol can't be told apart: `Bound` returns only the new id and the
   resolved endpoint, and errors like `NotSupported` carry nothing.
7. Nothing enforces unique endpoints in the shared layer. Each impl must track its own ports, keyed
   by endpoint, because it never sees the `BindId` during `bind`.
8. `unregister_bind` is never called.
9. `simwork-applications` still uses the old `Bind(handle, endpoint)` and `BindHandle`.

Leftovers: `ApplicationLayer.socket` is no longer read on this path, and the comment on
`TransportLayerImpl::bind` still refers to a `bind` argument.

## Compile errors

`cargo check -p simwork-core` reports 5:

- unresolved `BindHandle`, `Bound`, `Unbound` imports in `application/events.rs`,
  `transport/events.rs` and `transport/interface.rs` (`transport/handles.rs` is now empty of types)
- the empty `Connect` and `Send` arms in `transport/transport.rs:157-158` return `()`

More errors are likely to surface once these are fixed.
