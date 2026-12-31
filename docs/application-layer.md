# Application layer

What `ApplicationLayer` does with each event, what an `ApplicationImpl` can return, and what is checked on
the way out.

The apps that come with simwork are in [Applications](applications/README.md).

Describes the working tree on 2026-12-30. Outcomes marked "run" were checked in a scratch copy, the rest is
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

| Event                         | Calls             | Wrapper also does                     |
| ----------------------------- | ----------------- | ------------------------------------- |
| `FromSim(Start)`              | `on_start`        |                                       |
| `FromSim(Stop)`               | `on_stop`         |                                       |
| `FromTransport(Bound)`        | `on_bound`        |                                       |
| `FromTransport(Connected)`    | `on_connected`    |                                       |
| `FromTransport(Accepted)`     | `on_accepted`     |                                       |
| `FromTransport(Received)`     | `on_receive`      |                                       |
| `FromTransport(Writable)`     | `on_sendable`     | turns the filled buffer into a `Send` |
| `FromTransport(Disconnected)` | `on_disconnected` | then forgets the connection           |
| `FromTransport(Error)`        | `on_error`        |                                       |
| `FromSelf(Callback)`          | `on_callback`     | first forgets the callback            |
| `FromSelf(Error)`             | `on_error`        |                                       |

`FromSelf(Error)` is how the wrapper reports its own errors. It goes through the queue like any other
event, so the app hears about it after the callback that caused it.

## Outputs going out

| Output                     | Check                                         | If it fails                             |
| -------------------------- | --------------------------------------------- | --------------------------------------- |
| `Bind(id)`                 | the node has a transport for the port         | `on_error(NotSupported)`, bind `Failed` |
| `Listen(bind)`             | the bind is `Bound`                           | `on_error(BadBind)`                     |
| `Unbind(bind)`             | the bind is `Bound`                           | `on_error(BadBind)`                     |
| `Connect(conn)`            | the connection exists and its bind is `Bound` | `on_error(BadConnection)`               |
| `Send(conn, data)`         | the connection exists and its bind is `Bound` | `on_error(BadConnection)`               |
| `Disconnect(conn)`         | the connection exists                         | `on_error(BadConnection)`               |
| `Callback(id)`             | the id is not already scheduled               | 💥 panics                               |
| `ApplicationToSelf::Error` | not allowed                                   | 💥 `todo!()`                            |

- `Disconnect` doesn't need a `Bound` bind, so an app can still disconnect after `Unbind`.
- `Send` doesn't check that the connection is connected yet. That is up to the transport impl.

### The check happens early

An output is checked when the app returns it, not when it is delivered. In between, things can change:

| Returned from one callback | Result                                                              |
| -------------------------- | ------------------------------------------------------------------- |
| `Bind`, `Listen`           | `Listen` gets `BadBind`, since nothing is bound yet (run)           |
| `Unbind`, `Unbind`         | both pass, and the second one panics in the transport wrapper (run) |
| `Unbind`, `Listen`         | both pass, and `Listen` panics in the transport wrapper (run)       |

So wait for the reply before using what it gives you: `Listen` from `on_bound`, `Send` from `on_connected`.

## Sending

An app can send in two ways:

- **Push:** return `Send(conn, data)` from any callback.
- **Pull:** the transport says it has room with `Writable(conn, available)`. The wrapper calls
  `on_sendable` with a zeroed buffer of that size, and the app fills it and returns how much it used.

| `on_sendable` returns        | Result                  |
| ---------------------------- | ----------------------- |
| zero                         | nothing is sent         |
| up to the size of the buffer | that part is sent (run) |
| more than the buffer holds   | 💥 panics (run)         |

Returning too much panics because the wrapper can't know which bytes the app meant. Shortening it silently
would send data the app never wrote.

## Open gaps

1. An impl can return `ApplicationToSelf::Error`, which panics. Only the wrapper should be able to create
   it. See `todo.md`.
2. `on_receive_from` is never called. UDP uses connections, so it can go.
