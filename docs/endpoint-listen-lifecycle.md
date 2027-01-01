# Listen lifecycle

How an application listens on a bound endpoint: what happens on each branch, and what state changes.
Binding comes first, see [Bind lifecycle](endpoint-bind-lifecycle.md).

Describes the working tree on 2027-01-01. The outcomes marked "run" were checked by running them in a
scratch copy with test impls. The rest is traced from the source.

| Mark | Meaning |
| ---- | ------- |
| ✅   | works   |
| 💥   | panics  |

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
    AL->>Ctx: transport_for_bind(id), is_bound(id)
    alt not bound
        AL->>AL: FromSelf(Error(BadBind(id)))
        AL->>App: on_error(BadBind(id))
    else bound
        AL->>TL: FromApplication(app, Listen(id))
        TL->>TI: on_listen_request(ctx, id)
        alt Ok
            Note over TL,TI: no reply
        else Err(err)
            TL->>AL: FromTransport(Error(err))
            AL->>App: on_error(err)
        end
    end
```

Success is silent, like Linux `listen()`. The app hears nothing unless it fails.

## State

The shared state records nothing: a listening bind stays `BindState::Bound`. Only the
`TransportLayerImpl` knows whether a bind is listening.

So the impl decides:

- what a second `Listen` on the same bind does (Linux allows it)
- whether to reject `Connect` on a listening bind

UDP supports `Listen` too. It uses the same `Listen`, `Accepted`, `Send` flow as TCP, so applications
don't depend on the transport protocol.

## Call tree

```
1. ApplicationImpl callback, usually on_bound
   └─ returns [(delay, ToTransport(Listen(id)))]

2. ApplicationLayer::sim_event, arm Listen             application/application.rs
   └─ transport_for_bind(id), only if is_bound(id)     context/sim.rs
      ├─ Some(trans) -> ToTransport(trans, ..)
      └─ None        -> FromSelf(Error(BadBind(id))) -> ApplicationImpl::on_error

3. TransportLayer, arm Listen                          transport/transport.rs
   ├─ assert is_bound(id)
   └─ TransportLayerImpl::on_listen_request(ctx, id)   transport/interface.rs
      ├─ Ok(())   -> nothing
      └─ Err(err) -> ToApplication(Error(err))

4. TransportLayer::sim_event, arm Error
   └─ app_from_application_err(err)                    finds the app by the BindId in the error
      └─ ApplicationImpl::on_error
```

The check in step 2 runs when the app returns the output, not when the event is delivered. So `Bind`
and `Listen` returned from the same callback get `BadBind`, even if `Listen` has a longer delay. Send
`Listen` from `on_bound`.

## Outcomes

| Condition                                  | Result                                | Status            |
| ------------------------------------------ | ------------------------------------- | ----------------- |
| bound, impl accepts                        | impl starts listening, no reply       | ✅ run            |
| `Bind` and `Listen` from one callback      | `on_error(BadBind)`, then `on_bound`  | ✅ run            |
| id is unknown, `Failed` or `Unbound`       | `on_error(BadBind)`                   | ✅                |
| impl returns a `BindErr`                   | `on_error(err)`, the bind stays bound | ✅ run            |
| `Listen` again on a listening bind         | up to the impl                        | ✅                |
| `Unbind`, then `Listen`, from one callback | misuse                                | 💥 by design, run |

## Incoming connections

The first packet reaches the impl in `on_receive`, with both addresses. The impl calls
`TranCtx::new_connection(bind, remote)` and returns `Accepted(conn)`. The wrapper marks the connection as
connected, and the app gets `on_accepted(conn)`. See [Connection lifecycle](connection-lifecycle.md) for
the rest.

**This can't run yet:** `new_connection` panics on `local: todo!()`. For an accepted connection, `local` will come from
the packet, see [Network layer](network-layer.md#where-local-comes-from).
