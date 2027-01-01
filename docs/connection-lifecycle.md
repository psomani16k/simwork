# Connection lifecycle

How a connection is created on either side, used, and closed, and when its record is removed.

It starts from a bound endpoint, see [Bind lifecycle](endpoint-bind-lifecycle.md). Accepting also needs
[`Listen`](endpoint-listen-lifecycle.md).

Describes the working tree on 2027-01-01. Outcomes marked "run" were checked in a scratch copy with a
loopback transport and `local` filled in. The rest is traced from the source.

| Mark | Meaning |
| ---- | ------- |
| ✅   | works   |
| 💥   | panics  |

All paths are under `crates/simwork-core/src/`.

**In the crate itself this can't run yet:** both `new_connection` methods stop at `local: todo!()`.

## Data

```rust
// context/connection.rs
pub struct ConnectionMetadata {
    pub id: ConnectionId,
    pub local: Endpoint,
    pub remote: Endpoint,
    pub bind: BindId,
    pub connected: bool,
    pub buffer: ConnectionBuffer,    // free space in the send buffer
}
```

Each side has its own record and its own `ConnectionId`, even when both ends are on the same node. TCP and
UDP both work this way, so an application doesn't depend on the protocol.

Impls read a record through `ConnectionLookup`. `buffer` is explained in [Send lifecycle](send-lifecycle.md).

## States

```mermaid
stateDiagram-v2
    state "created, not connected" as Created
    state "connected" as Connected
    state "disconnected, app not told yet" as Closing
    [*] --> Created: new_connection
    Created --> Connected: impl returns Connected or Accepted
    Connected --> Closing: impl returns Disconnected
    Created --> Closing: impl returns Disconnected
    Closing --> [*]: after on_disconnected
```

`connected` is a plain `bool`. The other states are only shown here to explain the order.

## Opening

```mermaid
sequenceDiagram
    participant App as ApplicationImpl
    participant AL as ApplicationLayer
    participant Ctx as SimCtx
    participant TL as TransportLayer
    participant TI as TransportLayerImpl

    Note over App,TI: connecting
    App->>Ctx: new_connection(bind, remote) gives conn
    App->>AL: Connect(conn)
    AL->>TL: Connect(conn)
    TL->>TI: on_connect_request(ctx, conn)
    TI-->>TL: Connected(conn)
    TL->>Ctx: set_conn_connected(conn)
    TL->>AL: Connected(conn)
    AL->>App: on_connected(conn)

    Note over App,TI: accepting, usually on another node
    TI->>Ctx: new_connection(bind, remote) gives conn
    TI-->>TL: Accepted(conn)
    TL->>Ctx: set_conn_connected(conn)
    TL->>AL: Accepted(conn)
    AL->>App: on_accepted(conn)
```

The impl also returns the first `Sendable` here. Until then, the app can't send.

The side that starts creates the connection: the application when connecting, the transport impl when
accepting. After that both sides work the same.

`new_connection` checks its caller and panics on misuse:

| Check                              | `AppCtx` | `TranCtx` |
| ---------------------------------- | -------- | --------- |
| the bind exists and is `Bound`     | ✅       | ✅        |
| the bind belongs to this transport |          | ✅ run    |

## Sending and receiving

```
Send      ctx.send_event -> ApplicationLayer: connection exists, bind is Bound? -> TransportLayerImpl::on_send_request
Sendable  TransportLayerImpl -> ApplicationImpl::on_sendable
Received  TransportLayerImpl -> ApplicationImpl::on_receive
```

`send_event` takes only what fits the send buffer, and `Sendable` says that there is room again. See
[Send lifecycle](send-lifecycle.md).

## Closing

```mermaid
sequenceDiagram
    participant App as ApplicationImpl
    participant AL as ApplicationLayer
    participant Ctx as SimCtx
    participant TL as TransportLayer
    participant TI as TransportLayerImpl

    App->>AL: Disconnect(conn)
    AL->>TL: Disconnect(conn)
    TL->>TI: on_disconnect_request(ctx, conn)
    TI-->>TL: Disconnected(conn)
    TL->>Ctx: set_conn_disconnected(conn)
    TL->>AL: Disconnected(conn)
    AL->>App: on_disconnected(conn)
    AL->>Ctx: forget_conn(conn)
```

Closing can start in three ways, and they all end with `Disconnected`:

- the app returns `Disconnect(conn)`
- the app returns `Unbind(bind)`, which closes every connection of that bind
- the other side closes, and the impl returns `Disconnected` without being asked

The record is removed after `on_disconnected` returns, so the app can still look the connection up inside
it. If the bind is already `Unbound` and this was its last connection, the bind is removed too.

## Outcomes

| Condition                                          | Result                                   | Status            |
| -------------------------------------------------- | ---------------------------------------- | ----------------- |
| connect, exchange data, disconnect, unbind         | nothing left in `connections` or `binds` | ✅ run            |
| both sides disconnect at the same time             | each app gets one `on_disconnected`      | ✅ run            |
| `send_event` after `on_disconnected`               | `None`                                   | ✅ run            |
| `Send` while the bind is closing                   | `on_error(BadConnection)`                | ✅ run            |
| `Unbind` and `Connect` from one callback           | transport wrapper asserts                | 💥 by design, run |
| `Send` already queued when the connection closes   | reaches the impl, which must ignore it   | ✅ run            |
| impl returns `Disconnected` twice                  | `forget_conn` asserts                    | 💥 by design, run |
| impl returns any output for a forgotten connection | no application to send it to             | 💥 by design      |
| impl returns an error, such as `Refused`           | `on_error`, the connection stays         | ✅ run            |
| impl returns an error, then `Disconnected`         | `on_error`, then `on_disconnected`       | ✅ run            |

## Open gaps

1. `local` isn't filled in. It needs the network layer's addresses, see
   [Network layer](network-layer.md#where-local-comes-from).
2. A connection the app creates but never sends `Connect` for is never removed, and neither is its bind.
   The leak is small, so it is accepted for now.
3. What `Disconnect` does with data that hasn't been sent yet isn't defined. The rest about sending is in
   [Send lifecycle](send-lifecycle.md#open-gaps).
