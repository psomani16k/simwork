# Bind and listen lifecycle

How an application binds an endpoint and listens on it: what happens on each branch, and what state
changes.

Describes the working tree on 2026-12-30. `simwork-core` compiles. This is traced from the source,
not from a run.

| Mark | Meaning |
|---|---|
| ✅ | written |
| 💥 | reachable code that panics (`todo!` or `assert!`) |
| ❌ | missing |

All paths are under `crates/simwork-core/src/`.

## States of a bind

| `BindState` | Meaning | Entered by |
|---|---|---|
| `Created` | the id exists; not bound yet | `AppCtx::new_bind_handle` |
| `Bound` | `transport` and `assigned` are set | `SimCtx::bind_register` |
| `Failed` | the impl rejected the bind; the entry is kept | `SimCtx::bind_failed` |
| `Unbound` | ❌ never set | |

There is no listening state: a listening bind stays `Bound`.

```mermaid
stateDiagram-v2
    [*] --> Created: new_bind_handle
    Created --> Bound: impl.bind Ok
    Created --> Failed: impl.bind Err
```

An id is single use. A second `Bind` on a `Bound` or `Failed` id panics, so a retry needs a new id.

## Data

```rust
// context/bind.rs
pub struct BindId(Id);

pub struct BindMetadata {
    pub id: BindId,
    pub application: ApplicationLayerId,
    pub requested: Endpoint,
    pub state: BindState,

    // set by bind_register
    pub transport: Option<TransportLayerId>,
    pub assigned: Option<Endpoint>,          // resolved, not the requested one
}

// context/sim.rs
SimCtx { binds: HashMap<BindId, BindMetadata>, .. }
```

`AppCtx` and `TranCtx` can read the requested endpoint through `BindLookup::requested_endpoint(id)`.
Neither can read the assigned one.

## Bind

```mermaid
sequenceDiagram
    participant App as ApplicationImpl
    participant AL as ApplicationLayer
    participant Ctx as SimCtx.binds
    participant TL as TransportLayer
    participant TI as TransportLayerImpl

    App->>Ctx: new_bind_handle(requested) gives BindId
    App->>AL: ToTransport(Bind(id))
    AL->>TL: ToTransport(trans, FromApplication(app, Bind(id)))
    TL->>Ctx: requested_endpoint_for_bind(id)
    TL->>TI: bind(view, id, requested)
    alt Ok(assigned)
        TL->>Ctx: bind_register(id, trans, assigned)
        TL->>AL: ToApplication(app, FromTransport(Bound(id, assigned)))
        AL->>App: on_bound(id, assigned)
    else Err(err)
        TL->>Ctx: bind_failed(id)
        TL->>AL: ToApplication(app, FromTransport(Error(err)))
        AL->>App: on_error(err)
    end
```

Each hop between layers is a queued event with its own timestamp and `EventId`.

### Call tree

```
1. ApplicationImpl callback                            ✅
   ├─ AppCtx::new_bind_handle(requested)               context/application.rs
   └─ returns [(delay, ToTransport(Bind(id)))]

2. ApplicationLayer::sim_event, arm Bind               application/application.rs:127
   ├─ requested_endpoint_for_bind(id)                  unknown id: unreachable!
   └─ Node::transport_id_from_port(port)               context/node.rs
      ├─ Some(trans) -> ToTransport(trans, ..)         ✅
      └─ None -> FromSelf(Error(NotSupported))         💥 application.rs:68

3. TransportLayer, arm Bind                            transport/transport.rs:74
   ├─ TransportLayerImpl::bind(view, id, requested)    transport/interface.rs
   ├─ Ok  -> SimCtx::bind_register, then Bound         ✅
   └─ Err -> SimCtx::bind_failed, then Error(err)      ✅

4. TransportLayer::sim_event                           transport/transport.rs:138
   ├─ Bound -> app = application_for_bind(id)          ✅
   └─ Error -> app_from_application_err(err)           ✅ / 💥 by variant

5. ApplicationLayer::handle_event_from_socket          application/application.rs:83
   ├─ Bound -> ApplicationImpl::on_bound               ✅
   └─ Error -> ApplicationImpl::on_error               ✅
```

### What the impl does

`bind` picks the endpoint: resolve port 0, check the IP is local, and reject a taken endpoint. It
gets the `BindId` so it can find its own record later, in `listen`. On `Err` it must keep no state.
The impl does not register the bind; the layer does.

### Outcomes

| Condition | Result | Status |
|---|---|---|
| impl returns `Ok` | `Bound`, `on_bound(id, ep)` | ✅ |
| impl returns `EndpointInUse`, `NoPortAvailable`, `AddressNotAvailable` or `PermissionDenied` | `Failed`, `on_error(err)` | ✅ |
| impl returns `NotSupported` | it carries no id to route by | 💥 `app_from_application_err` |
| node has no transport for the protocol | stays `Created`, never reaches the app | 💥 `application.rs:68` |
| `Bind` again on a `Bound` id | `bind_register` or `bind_failed` asserts | 💥 by design |
| `Bind` again on a `Failed` id | `bind_register` or `bind_failed` asserts | 💥 by design |

The asserts run after `impl.bind`, so a repeated fixed-port bind panics instead of delivering
`EndpointInUse`.

## Listen

```mermaid
sequenceDiagram
    participant App as ApplicationImpl
    participant AL as ApplicationLayer
    participant TL as TransportLayer
    participant TI as TransportLayerImpl

    App->>AL: ToTransport(Listen(id))
    alt bind has no transport
        AL-->>AL: FromSelf(Error(BadHandle)), which panics
    else bound
        AL->>TL: ToTransport(trans, FromApplication(app, Listen(id)))
        TL->>TI: listen(view, id)
        alt Ok
            Note over TL,TI: no reply
        else Err(err)
            TL->>AL: ToApplication(app, FromTransport(Error(err)))
            AL->>App: on_error(err)
        end
    end
```

Success is silent, like Linux `listen()`. The app hears nothing unless it fails.

### Call tree

```
1. ApplicationImpl callback, usually on_bound          ✅
   └─ returns [(delay, ToTransport(Listen(id)))]

2. ApplicationLayer::sim_event, arm Listen             application/application.rs:148
   └─ SimCtx::transport_for_bind(id)
      ├─ Some(trans) -> ToTransport(trans, ..)         ✅
      └─ None -> FromSelf(Error(BadHandle(id)))        💥 application.rs:68

3. TransportLayer, arm Listen                          transport/transport.rs:95
   └─ TransportLayerImpl::listen(view, id)
      ├─ Ok  -> nothing                                ✅
      └─ Err -> Error(err)                             ✅ / 💥 by variant
```

The check in step 2 runs when the app returns the output, not when the event is delivered. So `Bind`
and `Listen` returned from the same callback always fail, even if `Listen` has a longer delay. Send
`Listen` from `on_bound`.

### Outcomes

| Condition | Result | Status |
|---|---|---|
| bound, impl returns `Ok` | impl starts listening | ✅ |
| impl returns `BadHandle` or `InvalidArgument` | `on_error(err)` | ✅ |
| impl returns `NotSupported`, such as for UDP | it carries no id to route by | 💥 `app_from_application_err` |
| id is unknown, `Created` or `Failed` | never reaches the app | 💥 `application.rs:68` |
| `Listen` again on a listening bind | passed to the impl; the layer cannot tell | ❌ |

## Open gaps

### Panics

1. `ApplicationToSelf::Error` is `todo!()` (`application.rs:68`). It should call
   `ApplicationImpl::on_error`. For a failed `Bind` it should also call `bind_failed`, which needs
   `sim_event` to take `&mut SimCtx`.
2. `app_from_application_err` is `todo!()` for `NotSupported`. `TransportLayer.requester` already
   holds the sender of the request, so matching on it first would cover this.

### State

3. Listening is not recorded. The proposal, not yet decided: add `BindState::Listening`, set it when
   `impl.listen` returns `Ok`, let `unregister_bind` accept it, and check for `Bound` in the
   transport layer before calling the impl.
4. `unregister_bind` is never called, so `Failed` entries stay. That is also what catches a reused id.

### Smaller

5. The comment on `ApplicationErr::EndpointInUse` says the app can retry with the returned id, but a
   retry needs a new one.
6. The comment on `TransportLayerImpl::bind` says the impl "must not keep `bind`" on `Err`, which now
   reads as the method rather than the id.
7. `bind_register` and `bind_failed` are `pub`; only the layers need them (`pub(crate)`).
8. `simwork-applications` still uses `BindHandle`.

## Not covered

- **Incoming connections.** `Accepted` is not wired: both layers have `todo!()` for it, and the variant
  carries no connection handle although `ApplicationImpl::on_accepted` expects one.
- **Connect and unbind.** Both are still `todo!()`.
- **Start.** Nothing schedules it yet.
