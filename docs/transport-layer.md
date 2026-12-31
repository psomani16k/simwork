# Transport layer

What `TransportLayer` does with each event, what a `TransportLayerImpl` has to do, and how replies find
their application.

Describes the working tree on 2026-12-31. Outcomes marked "run" were checked in a scratch copy, the rest is
traced from the source.

| Mark | Meaning |
| ---- | ------- |
| ✅   | works   |
| 💥   | panics  |
| ❌   | missing |

All paths are under `crates/simwork-core/src/transport/`.

## Overview

Each `TransportLayer` is one protocol, TCP or UDP, on one node. It serves every application on that node.

```mermaid
flowchart TB
    Apps[ApplicationLayer] -->|Bind, Listen, Connect, Send, Disconnect, Unbind| TL[TransportLayer]
    TL -->|Bound, Connected, Accepted, Received, Sendable, Disconnected, Error| Apps
    TL -.->|TransportToNetwork ❌| Net[NetworkLayer]
    Net -.->|NetworkToTransport ❌| TL
    TL -->|Callback| TL
```

## Events coming in

| Event                         | Calls         | Wrapper also does                                       |
| ----------------------------- | ------------- | ------------------------------------------------------- |
| `FromApplication(Bind)`       | `bind`        | marks the bind `Bound` or `Failed`, and sends the reply |
| `FromApplication(Listen)`     | `listen`      | asserts the bind is `Bound`; replies only on error      |
| `FromApplication(Connect)`    | `connect`     | asserts the bind is `Bound`                             |
| `FromApplication(Send)`       | `send`        |                                                         |
| `FromApplication(Disconnect)` | `disconnect`  |                                                         |
| `FromApplication(Unbind)`     | `unbind`      | asserts the bind is `Bound`, then marks it `Unbound`    |
| `FromSelf(Callback)`          | `on_callback` | first forgets the callback                              |
| `FromNetwork(Data)`           | `on_receive`  | ❌ `todo!()`                                            |

`bind` and `listen` return a `Result`, because they have exactly one answer and take no time. The others
return a list of outputs, since a reply may come later or not at all.

The two asserts catch requests that were valid when the app returned them but aren't any more. See
[Application layer](application-layer.md).

## Outputs going out

| Output                              | State change                                 | Goes to                         |
| ----------------------------------- | -------------------------------------------- | ------------------------------- |
| `Bound(bind, ep)`                   | done earlier, on `Bind`                      | the bind's application          |
| `Connected(conn)`                   | connection marked connected                  | the connection's application    |
| `Accepted(conn)`                    | connection marked connected                  | the connection's application    |
| `Received(conn, data)`              |                                              | the connection's application    |
| `Sendable { conn, freed, partial }` | `freed` added to the connection's free space | the connection's application    |
| `Disconnected(conn)`                | connection marked disconnected               | the connection's application    |
| `Error(err)`                        |                                              | depends on the error, see below |
| `Callback(id)`                      | callback registered                          | this layer                      |
| `ToNetwork(..)`                     |                                              | ❌ `todo!()`                    |

The application is found through the bind. An output about a connection that was already forgotten panics,
since there is no one left to send it to.

State changes when the impl returns the output, not when the app hears about it. With a delay on
`Connected`, `is_connected` is true before `on_connected` runs. With a delay on `Sendable`, the app can
use the space before `on_sendable` runs.

## What an impl must do

| Method        | Must                                                                                                                    |
| ------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `protocol`    | return the protocol it implements                                                                                       |
| `bind`        | choose the endpoint: resolve port 0, reject a taken one; keep nothing on `Err`                                          |
| `listen`      | remember that the bind is listening; decide what a second `Listen` does                                                 |
| `connect`     | later return `Connected(conn)` and the first `Sendable`, or an error; the connection already exists                     |
| `send`        | take all of the data, or ignore it if the connection is gone; return `Sendable` once space is free again                |
| `disconnect`  | later return `Disconnected(conn)`                                                                                       |
| `unbind`      | forget the bind and return `Disconnected` for each of its open connections                                              |
| `on_receive`  | match the packet to a connection; for a new one, call `new_connection`, then return `Accepted` and the first `Sendable` |
| `on_callback` | ignore ids it doesn't know                                                                                              |

Four rules matter most:

- **`Disconnected` exactly once per connection.** It must also be the last output for that connection. With
  none, the connection and its bind are never removed. With two, `forget_conn` panics (run).
- **Ignore requests for unknown connections.** An app's `Send` or `Disconnect` may already be queued when the
  other side closes. The impl still receives it (run).
- **Check your own state before `ConnectionLookup`.** It panics for a connection that has been forgotten.
- **Without `Sendable`, the app can't send.** A connection starts with no free space. Return the
  whole buffer once it is connected, and then whatever is freed. Never change `partial` on a connection.
  See [Send lifecycle](send-lifecycle.md#for-transports).

## Errors

`ApplicationErr` says what failed: `Bind(BindId, BindErr)` or `Connection(ConnectionId, ConnectionErr)`.
`app_from_application_err` finds the application from that id. It panics if the bind or connection is
already forgotten, so an impl can't report `BadConnection`; only the application wrapper does.

- `bind` and `listen` return a `BindErr`, and the wrapper adds the `BindId`.
- **An error never ends a connection.** If it is over, return the error and then `Disconnected`. The same
  error can mean either: `Refused` ends a TCP connect, but not a UDP connection.

| Impl returns                          | App gets                             | Connection | Status |
| ------------------------------------- | ------------------------------------ | ---------- | ------ |
| `Connection(..)`                      | `on_error`                           | stays      | ✅ run |
| `Connection(..)`, then `Disconnected` | `on_error`, then `on_disconnected`   | removed    | ✅ run |
| `Err(BindErr)` from `bind`            | `on_error`                           |            | ✅ run |
| `Err(BindErr)` from `listen`          | `on_error`, and the bind stays bound |            | ✅ run |

## Open gaps

1. Nothing goes to or comes from the network layer. See [Network layer](network-layer.md).
