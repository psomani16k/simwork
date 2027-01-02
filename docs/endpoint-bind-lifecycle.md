# Bind lifecycle

How an application binds an endpoint and gives it up again: what happens on each branch, and what
state changes. Listening comes after, see [Listen lifecycle](endpoint-listen-lifecycle.md)
and [Connection lifecycle](connection-lifecycle.md). The overview is in [README](README.md).

Describes the working tree on 2027-01-02. The outcomes marked "run" were checked by running them in a
scratch copy with test impls. The rest is traced from the source.

| Mark | Meaning |
| ---- | ------- |
| ✅   | works   |
| 💥   | panics  |

All paths are under `crates/simwork-core/src/`.

## States of a bind

| `BindState` | Meaning                              | Set by                                         |
| ----------- | ------------------------------------ | ---------------------------------------------- |
| `Unbound`   | not bound yet, or given up again     | `AppCtx::new_bind`, `SimCtx::set_bind_unbound` |
| `Bound`     | `assigned` is set                    | `SimCtx::set_bind_bound`                       |
| `Failed`    | the transport impl rejected the bind | `SimCtx::set_bind_failed`                      |

```mermaid
stateDiagram-v2
    state "Unbound (new)" as New
    state "Unbound (closing)" as Closing
    [*] --> New: new_bind
    New --> Bound: on_bind_request Ok
    New --> Failed: on_bind_request Err
    Bound --> Closing: Unbind
    Closing --> [*]: last connection forgotten
```

- A bind only exists if the node has a transport for it. Otherwise `new_bind` gives `None` and creates nothing.
- An id is single use. To retry, create a new one with `new_bind`.
- After `Unbind`, the entry stays until its last connection is forgotten. With no connections it is
  removed at once.
- `Failed` entries are never removed.
- There is no listening state: a listening bind stays `Bound`.

## Data

```rust
// context/bind.rs
pub struct BindMetadata {
    pub id: BindId,
    pub application: ApplicationLayerId,
    pub requested: Endpoint,
    pub state: BindState,
    pub connections: HashSet<ConnectionId>,
    pub transport: TransportLayerId,         // found by new_bind, never changes

    // set by set_bind_bound
    pub assigned: Option<Endpoint>,          // resolved, not the requested one
}

// context/sim.rs
SimCtx { binds: HashMap<BindId, BindMetadata>, .. }
```

Impls can read the requested endpoint with `BindLookup::requested_endpoint(id)`. The assigned one
reaches the app through `on_bound`.

## Bind

`new_bind` checks at once whether the node has a transport for the port's protocol:

```rust
// inside on_start
let Some(bind) = ctx.new_bind(local) else {
    return vec![];    // this node has no such transport
};
vec![(Duration::ZERO, ApplicationOutput::ToTransport(ApplicationToTransport::Bind(bind)))]
```

A node's transports don't change while it runs, so there is no need to wait for an event. Everything else, such as a
taken port, is decided by the transport impl when the request arrives, and comes back through `on_error`.

```mermaid
sequenceDiagram
    participant App as ApplicationImpl
    participant AL as ApplicationLayer
    participant Ctx as SimCtx
    participant TL as TransportLayer
    participant TI as TransportLayerImpl

    App->>Ctx: new_bind(requested)
    alt node has no transport for the port
        Ctx-->>App: None
    else transport found
        Ctx-->>App: Some(id)
        App->>AL: ToTransport(Bind(id))
        AL->>Ctx: transport_for_bind(id)
        AL->>TL: FromApplication(app, Bind(id))
        TL->>TI: on_bind_request(ctx, id, requested)
        alt Ok(assigned)
            TL->>Ctx: set_bind_bound(id, trans, assigned)
            TL->>AL: FromTransport(Bound(id, assigned))
            AL->>App: on_bound(id, assigned)
        else Err(err)
            TL->>Ctx: set_bind_failed(id)
            TL->>AL: FromTransport(Error(err))
            AL->>App: on_error(err)
        end
    end
```

Each hop between layers is a queued event with its own timestamp and `EventId`.

### Call tree

```
1. ApplicationImpl callback
   ├─ AppCtx::new_bind(requested)                      context/application.rs
   │  └─ Node::transport_id_from_port(port)            context/node.rs
   │     ├─ Some(trans) -> stored in the new bind
   │     └─ None        -> None, and nothing is created
   └─ returns [(delay, ToTransport(Bind(id)))]

2. ApplicationLayer::sim_event, arm Bind               application/application.rs
   └─ transport_for_bind(id) -> ToTransport(trans, ..) context/sim.rs

3. TransportLayer, arm Bind                            transport/transport.rs
   └─ TransportLayerImpl::on_bind_request(ctx, id, requested)   transport/interface.rs
      ├─ Ok  -> set_bind_bound, then Bound
      └─ Err -> set_bind_failed, then Error(err)

4. TransportLayer::sim_event
   ├─ Bound -> application_for_bind(id)
   └─ Error -> app_from_application_err(err)

5. ApplicationLayer
   ├─ Bound -> ApplicationImpl::on_bound
   └─ Error -> ApplicationImpl::on_error
```

### What the impl does

`on_bind_request` picks the endpoint: it resolves port 0, checks that the IP is local, and rejects a taken
endpoint. It keeps the `BindId` so it can find its record in later calls. On `Err` it must keep
nothing. The wrapper updates the shared state, not the impl.

### Outcomes

| Condition                                                               | Result                                      | Status            |
| ----------------------------------------------------------------------- | ------------------------------------------- | ----------------- |
| impl returns `Ok`                                                       | `Bound`, `on_bound(id, ep)`                 | ✅ run            |
| impl returns `EndpointInUse`                                            | `Failed`, `on_error(err)`                   | ✅ run            |
| impl returns `NoPortAvailable`, `AddressNotAvailable` or `NotSupported` | `Failed`, `on_error(err)`                   | ✅                |
| node has no transport for the protocol                                  | `new_bind` gives `None`, no bind is created | ✅ run            |
| `Bind` again on a `Bound` or `Failed` id                                | misuse, the transport wrapper asserts       | 💥 by design, run |
| another transport answers the `Bind`                                    | a bug in the core, `set_bind_bound` asserts | 💥 by design, run |

## Unbind

```
1. ApplicationLayer::sim_event, arm Unbind
   └─ transport_for_bind(id), only if is_bound(id)
      ├─ Some(trans) -> ToTransport(trans, ..)
      └─ None        -> FromSelf(Error(BadBind(id)))

2. TransportLayer, arm Unbind
   ├─ assert is_bound(id)
   ├─ TransportLayerImpl::on_unbind_request(ctx, id)   returns Disconnected for each connection
   └─ SimCtx::set_bind_unbound(id)                     removes the bind if it has no connections

3. ApplicationLayer, arm Disconnected, per connection
   ├─ ApplicationImpl::on_disconnected
   └─ SimCtx::forget_conn(conn)                        the last one also removes the bind
```

There is no reply to `Unbind` itself. The app gets one `on_disconnected` per open connection.

| Condition                                             | Result                                           | Status            |
| ----------------------------------------------------- | ------------------------------------------------ | ----------------- |
| no connections                                        | bind removed at once                             | ✅ run            |
| open connections                                      | bind removed after the last `on_disconnected`    | ✅ run            |
| `Listen`, `Connect`, `Send` or `Unbind` while closing | `on_error(BadBind)` or `on_error(BadConnection)` | ✅ run            |
| two `Unbind`s from one callback                       | misuse                                           | 💥 by design, run |

The last one gets past step 1 because both checks run before either event is delivered. The assert in
step 2 catches it.

## Open gaps

1. `Failed` entries stay in `binds` for the whole run. So does a bind that was created but never sent as `Bind`.
2. The impl can't check whether an IP is local yet. That needs the network layer's addresses, see
   [Network layer](network-layer.md#addresses-routes-and-neighbours).
3. Nothing can queue the first event, so `Start` never reaches an application.
