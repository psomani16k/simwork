# Context

The state all layers share, what each of them can see of it, and who may change it.

Describes the working tree on 2027-01-02. All paths are under `crates/simwork-core/src/context/`.

## Overview

| Type      | Who holds it            | What it is                                    |
| --------- | ----------------------- | --------------------------------------------- |
| `SimCtx`  | `Sim`, lent to wrappers | everything that is shared                     |
| `ViewCtx` | impls, per callback     | a limited view of `SimCtx`, tied to one layer |
| `Node`    | `SimCtx`                | one machine: which layers it has              |

```mermaid
flowchart LR
    Sim --> SimCtx
    SimCtx --> Node["nodes"]
    SimCtx --> binds
    SimCtx --> connections
    SimCtx --> callbacks
    Wrapper -->|full access| SimCtx
    Impl -->|through ViewCtx| SimCtx
```

## `SimCtx`

| Field                                                   | Holds                                                                                  |
| ------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| `id_generator`, `now`                                   | ids and the clock, see [Simulator](simulator.md)                                       |
| `nodes`                                                 | every machine                                                                          |
| `binds`                                                 | every bind, see [Bind lifecycle](endpoint-bind-lifecycle.md)                           |
| `connections`                                           | every connection, see [Connection lifecycle](connection-lifecycle.md)                  |
| `callbacks`, `pending_cancellation`                     | scheduled timers, see [Callback lifecycle](callback-lifecycle.md)                      |
| `app_ctx`, `tran_ctx`, `net_ctx`, `link_ctx`, `phy_ctx` | state per layer: all but the physical one hold their `NodeId`, and a link also its MAC |

Something belongs in `SimCtx` if more than one layer needs it. Anything only one protocol cares about,
such as a TCP window or whether a bind is listening, stays in the impl.

## `ViewCtx`

Impls get a `ViewCtx` instead of `SimCtx`. It carries the id of the layer it was made for:

```rust
pub struct ViewCtx<'a, I> {
    id: I,
    pub(crate) sim_ctx: &'a mut SimCtx,
}
```

Each layer has its own alias: `AppCtx`, `TranCtx`, `NetCtx`, `LinkCtx` and `PhyCtx`. Because `sim_ctx` is
`pub(crate)`, an impl in another crate can only use the public methods:

| Method or trait                                            | `AppCtx` | `TranCtx` | `NetCtx` | `LinkCtx` | `PhyCtx` |
| ---------------------------------------------------------- | -------- | --------- | -------- | --------- | -------- |
| `now()`, `next_id()`                                       | ✅       | ✅        | ✅       | ✅        | ✅       |
| `new_bind(requested)`                                      | ✅       |           |          |           |          |
| `new_connection(bind, remote)`                             | ✅       | ✅        |          |           |          |
| `send_event`, `sendable_space`                             | ✅       |           |          |           |          |
| `remote_for_conn(conn)`                                    |          | ✅        |          |           |          |
| `send_to_network_for_conn`, `send_to_network_with_ip_pair` |          | ✅        |          |           |          |
| `has_transport`, `send_to_transport`                       |          |           | ✅       |           |          |
| `has_link`, `send_to_link`                                 |          |           | ✅       |           |          |
| `has_network`                                              |          | ✅        |          | ✅        |          |
| `mac()`, `send_to_network`                                 |          |           |          | ✅        |          |
| `BindLookup`                                               | ✅       | ✅        |          |           |          |
| `ConnectionLookup`                                         | ✅       | ✅        |          |           |          |
| `CancelCallback`                                           | ✅       | ✅        | ✅       | ✅        | ✅       |

The last three are traits, so an impl has to import them before it can call their methods.
`CancelCallback` is explained in [Callback lifecycle](callback-lifecycle.md).

The functions that send to another layer are explained in [Network layer](network-layer.md#sending-a-packet) and
[Link and physical layers](link-layer.md#sending-a-packet).

A view lives for one callback. The wrapper creates it with `ctx.view(self.id)` and gets `SimCtx` back when
the impl returns.

## `Node`

A `Node` is one machine. It maps protocols and MAC addresses to layers, so a wrapper only needs its `NodeId` to find
its neighbours:

| Method                       | Finds                                         | Used by                                                                                         |
| ---------------------------- | --------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| `transport_id_from_port`     | the transport for a TCP or UDP port           | `AppCtx::new_bind`                                                                              |
| `transport_id_from_protocol` | the same, by protocol                         | `NetCtx`, and the network wrapper going up                                                      |
| `network_id_from_ip_addr`    | the network layer for an IPv4 or IPv6 address | the transport wrapper, going down                                                               |
| `network_id_from_protocol`   | the same, by protocol                         | `TranCtx`, `LinkCtx`, the link wrapper going up, and the network wrapper between network layers |
| `link_id_from_mac`           | the node's link with this MAC                 | `NetCtx`, and the network wrapper going down                                                    |

Between applications and transports, only `new_bind` asks `Node`. The bind then remembers its transport.
Packets go through `Node` every time.

## Binds and connections

```mermaid
flowchart LR
    C[ConnectionMetadata] -->|bind| B[BindMetadata]
    B -->|connections| C
    B -->|application| A[ApplicationLayerId]
    B -->|transport| T[TransportLayerId]
```

A connection doesn't store its application or transport. Both are looked up through its bind, so the
answer exists in one place only. This is why **a bind must outlive its connections**: without it, their
events could no longer be delivered.

| Lookup on `SimCtx`                             | Gives                             |
| ---------------------------------------------- | --------------------------------- |
| `application_for_bind`, `application_for_conn` | who to send a reply to            |
| `transport_for_bind`, `transport_for_conn`     | who to send a request to          |
| `requested_endpoint_for_bind`                  | the endpoint the app asked for    |
| `is_bound`                                     | whether the bind accepts requests |

## Who changes what

| Change                                        | Made by                                               |
| --------------------------------------------- | ----------------------------------------------------- |
| create a bind                                 | application impl, `new_bind`                          |
| `set_bind_bound`                              | transport wrapper                                     |
| `set_bind_failed`                             | transport wrapper                                     |
| `set_bind_unbound`                            | transport wrapper                                     |
| create a connection                           | application impl to connect, transport impl to accept |
| `set_conn_connected`, `set_conn_disconnected` | transport wrapper                                     |
| use up buffer space                           | application impl, `send_event`                        |
| `add_buffer_size`                             | transport wrapper, on `Sendable`                      |
| `forget_conn`                                 | application wrapper, after `on_disconnected`          |
| `forget_bind`                                 | `SimCtx` itself, with the last connection             |
| `register_callback`, `forget_callback`        | the wrapper that owns the timer                       |
| `cancel_callback`                             | any impl, through `CancelCallback`                    |

Most of these check the state they start from and panic if it is wrong. For example, `set_bind_bound`
only accepts a bind that was never bound. The buffer space is explained in [Send lifecycle](send-lifecycle.md).

## Lookups that panic

`ConnectionLookup` panics on a connection that has been forgotten. A transport impl can run into this,
because a request may still be in the queue when its connection goes away. Check your own state before
using the lookup, see [Connection lifecycle](connection-lifecycle.md).

## Open gaps

1. Both `new_connection` methods stop at `local: todo!()`. See [Network layer](network-layer.md).
2. `AppCtx::new_connection` takes `&self` but changes the context. It only compiles because of that
   `todo!()`, and will need `&mut self`.
3. A `Node` can be given transports and network layers, with `add_transport` and `add_network`. Both panic on a second
   layer for the same protocol. There is no method for links yet, so `link_id_from_mac` never finds one.
