# Listen lifecycle

How an application listens on a bound endpoint: what happens on each branch, and what state changes.
Binding comes first, see [Bind lifecycle](endpoint-bind-lifecycle.md).

Describes the working tree on 2026-12-30. `simwork-core` compiles. This is traced from the source,
not from a run.

| Mark | Meaning |
|---|---|
| ✅ | written |
| 💥 | reachable code that panics (`todo!`) |

All paths are under `crates/simwork-core/src/`.

## Overview

```mermaid
sequenceDiagram
    participant App as ApplicationImpl
    participant AL as ApplicationLayer
    participant Ctx as SimCtx.binds
    participant TL as TransportLayer
    participant TI as TransportLayerImpl

    App->>AL: ToTransport(Listen(id))
    AL->>Ctx: transport_for_bind(id)
    alt no transport (unknown, Created or Failed)
        AL->>AL: ToApplication(app, FromSelf(Error(BadHandle(id))))
        AL->>App: on_error(BadHandle(id))
    else Bound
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

## State

The shared layer records nothing: a listening bind stays `BindState::Bound`. Whether a socket is
listening is known only to the `TransportLayerImpl`.

So the impl decides:

- what a second `Listen` on the same bind does (Linux allows it)
- whether to reject `Connect` on a listening bind, once `Connect` is written

## Call tree

### 1. The app asks to listen ✅

```
ApplicationImpl callback, usually on_bound
└─ returns [(delay, ToTransport(Listen(id)))]
```

### 2. The application layer finds the transport ✅

```
ApplicationLayer::sim_event, arm Listen              application/application.rs:148
├─ ts = now + delay
└─ SimCtx::transport_for_bind(id)                    context/sim.rs
   ├─ Some(trans) -> ToTransport(trans, FromApplication(self.id, Listen(id)))
   └─ None        -> ToApplication(self.id, FromSelf(Error(BadHandle(id))))
                     └─ handle_event_from_application   application/application.rs:68
                        └─ ApplicationImpl::on_error
```

The check runs when the app returns the output, not when the event is delivered. So `Bind` and
`Listen` returned from the same callback get `BadHandle`, even if `Listen` has a longer delay. Send
`Listen` from `on_bound`.

### 3. The transport listens ✅

```
TransportLayer::handle_event_from_application, arm Listen    transport/transport.rs:84
└─ TransportLayerImpl::listen(view, id)                      transport/interface.rs
   ├─ Ok(())   -> no outputs
   └─ Err(err) -> [(0, ToApplication(Error(err)))]
```

The impl finds the socket by the `BindId` it was given in `bind`.

### 4. An error goes back ✅

```
TransportLayer::sim_event, arm Error                 transport/transport.rs:142
└─ app_from_application_err(err)                     transport/transport.rs:160
   └─ application_for_bind(id)
ApplicationLayer::handle_event_from_socket           application/application.rs:104
└─ ApplicationImpl::on_error
```

The error must carry the `BindId`, which is how the app is found.

## All branches

| # | Condition | Result | Status |
|---|---|---|---|
| 1 | bound, impl accepts | impl starts listening, no reply | ✅ |
| 2 | id is unknown, `Created` or `Failed` | `on_error(BadHandle)` | ✅ |
| 3 | impl returns `BadHandle`, `InvalidArgument` or `NotSupported` (such as for UDP) | `on_error(err)` | ✅ |
| 4 | impl returns a variant `app_from_application_err` does not route | panic | 💥 |
| 5 | `Listen` again on a listening bind | up to the impl | ✅ |

## Not covered

Incoming connections. `Accepted` is not wired: both layers have `todo!()` for it, and the variant
carries no connection handle although `ApplicationImpl::on_accepted` expects one.
