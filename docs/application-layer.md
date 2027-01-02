# Application layer

What `ApplicationLayer` does with each event, what an `ApplicationImpl` can return, and what is checked on
the way out.

The apps that come with simwork are in [Applications](applications/README.md).

Describes the working tree on 2027-01-01. Outcomes marked "run" were checked in a scratch copy, the rest is
traced from the source.

| Mark | Meaning |
| ---- | ------- |
| ✅   | works   |
| 💥   | panics  |
| ❌   | missing |

All paths are under `crates/simwork-core/src/application/`.

## Overview

```
ApplicationLayer::handle_event                         application.rs
├─ calls the matching ApplicationImpl method           interface.rs
└─ sim_event for each (delay, output) it returned
   ├─ checks the bind or connection
   ├─ finds the transport
   └─ builds the Event
```

`on_start` is where an application begins, and most then follow this path:

```mermaid
flowchart LR
    on_start -->|Bind| on_bound
    on_bound -->|Listen| on_accepted
    on_bound -->|Connect| on_connected
    on_accepted --> data[on_receive, on_sendable]
    on_connected --> data
    data -->|Disconnect| on_disconnected
```

## Events coming in

| Event                         | Calls             | Wrapper also does           |
| ----------------------------- | ----------------- | --------------------------- |
| `FromSim(Start)`              | `on_start`        |                             |
| `FromSim(Stop)`               | `on_stop`         |                             |
| `FromTransport(Bound)`        | `on_bound`        |                             |
| `FromTransport(Connected)`    | `on_connected`    |                             |
| `FromTransport(Accepted)`     | `on_accepted`     |                             |
| `FromTransport(Received)`     | `on_receive`      |                             |
| `FromTransport(Sendable)`     | `on_sendable`     |                             |
| `FromTransport(Disconnected)` | `on_disconnected` | then forgets the connection |
| `FromTransport(Error)`        | `on_error`        |                             |
| `FromSelf(Callback)`          | `on_callback`     | first forgets the callback  |
| `FromSelf(Error)`             | `on_error`        |                             |

`FromSelf(Error)` is how the wrapper reports its own errors. It goes through the queue like any other
event, so the app hears about it after the callback that caused it.

## Outputs going out

| Output                     | Check                                         | If it fails               |
| -------------------------- | --------------------------------------------- | ------------------------- |
| `Bind(id)`                 | the bind exists                               | 💥 panics                 |
| `Listen(bind)`             | the bind is `Bound`                           | `on_error(BadBind)`       |
| `Unbind(bind)`             | the bind is `Bound`                           | `on_error(BadBind)`       |
| `Connect(conn)`            | the connection exists and its bind is `Bound` | `on_error(BadConnection)` |
| `Send(request)`            | the connection exists and its bind is `Bound` | `on_error(BadConnection)` |
| `Disconnect(conn)`         | the connection exists                         | `on_error(BadConnection)` |
| `Callback(id)`             | the id is not already scheduled               | 💥 panics                 |
| `ApplicationToSelf::Error` | not allowed                                   | 💥 `todo!()`              |

- `Bind` needs no check for the transport: `ctx.new_bind` already gave `None` if the node has none. See
  [Bind lifecycle](endpoint-bind-lifecycle.md#bind).
- `Disconnect` doesn't need a `Bound` bind, so an app can still disconnect after `Unbind`.
- `Send` comes from `ctx.send_event`, which gives nothing to return while the send buffer has no free space.
  That covers a connection that isn't connected yet.

### The check happens early

An output is checked when the app returns it, not when it is delivered. In between, things can change:

| Returned from one callback | Result                                                              |
| -------------------------- | ------------------------------------------------------------------- |
| `Bind`, `Listen`           | `Listen` gets `BadBind`, since nothing is bound yet (run)           |
| `Unbind`, `Unbind`         | both pass, and the second one panics in the transport wrapper (run) |
| `Unbind`, `Listen`         | both pass, and `Listen` panics in the transport wrapper (run)       |

So wait for the reply before using what it gives you, such as `Listen` from `on_bound`.

## Sending

An app can't create a `Send` itself. It gets one from the context, from any callback:

```rust
// takes what fits out of `data`, the rest stays there
let send = ctx.send_event(conn, &mut data, Duration::ZERO);
```

- `None` means nothing was taken, usually because the send buffer is full.
- The app keeps what is left and sends it from `on_sendable`, which comes when space is freed.
- `ctx.sendable_space(conn)` tells how much fits now.

The rules, an example and all outcomes are in [Send lifecycle](send-lifecycle.md).

## Open gaps

1. An impl can return `ApplicationToSelf::Error`, which panics. Only the wrapper should be able to create
   it. See `todo.md`.
2. `on_receive_from` is never called. UDP uses connections, so it can go.
