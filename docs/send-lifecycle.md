# Send lifecycle

How an application sends data: who decides how much it may send, when it can send more, and what happens on
each branch. The connection has to exist first, see [Connection lifecycle](connection-lifecycle.md).

Describes the working tree on 2027-01-01. Outcomes marked "run" were checked in a scratch copy with test impls
and `local` filled in. The rest is traced from the source.

| Mark | Meaning      |
| ---- | ------------ |
| ✅   | works        |
| ⚠️   | easy to miss |
| 💥   | panics       |

All paths are under `crates/simwork-core/src/`.

## Overview

Every connection has a send buffer in its transport. The core counts how much of it is free, and an app can
only send what fits:

1. The app calls `ctx.send_event(conn, &mut data, delay)`. It takes what fits out of `data`, uses up that
   space at once, and gives the output to return.
2. The transport impl gets the data in `on_send_request`.
3. When the impl has room again, it returns `Sendable` with the space it freed. The app gets `on_sendable`.

```mermaid
sequenceDiagram
    participant App as ApplicationImpl
    participant AL as ApplicationLayer
    participant Ctx as SimCtx.connections
    participant TL as TransportLayer
    participant TI as TransportLayerImpl

    Note over App,TI: sending
    App->>Ctx: send_event(conn, data, delay)
    Note over Ctx: free space goes down
    Ctx-->>App: Some((delay, Send(request)))
    App->>AL: returns it
    AL->>Ctx: connection exists, bind is Bound?
    AL->>TL: Send(request)
    TL->>TI: on_send_request(ctx, conn, data)

    Note over App,TI: getting space back
    TI-->>TL: Sendable { conn, freed, partial }
    TL->>Ctx: add_buffer_size(conn, freed, partial)
    Note over Ctx: free space goes up
    TL->>AL: Sendable
    AL->>App: on_sendable(conn)
    App->>Ctx: send_event with what is left
```

This is close to ns-3, where an app also asks how much space there is and gets an answer right away. The data
itself still travels as an event.

## Data

```rust
// context/connection.rs, in ConnectionMetadata
pub buffer: ConnectionBuffer,

pub enum ConnectionBuffer {
    Full,                    // nothing can be sent
    PartialAccept(Size),     // free space; may take part of the data (TCP)
    CompleteAccept(Size),    // free space; takes all of it or nothing (UDP)
}
```

It starts as `Full`, so nothing can be sent before the first `Sendable`. The core doesn't know how large the
whole buffer is, only what is free.

| Change    | By                                                    | When                               |
| --------- | ----------------------------------------------------- | ---------------------------------- |
| goes down | `AppCtx::send_event`                                  | at once, during the app's callback |
| goes up   | `SimCtx::add_buffer_size`, from the transport wrapper | when the impl returns `Sendable`   |

**Space is counted before the events arrive, in both directions.** Two sends from one callback can't use the
same space twice, even though the transport hasn't seen either of them yet. So the impl never gets more than it
has room for, and there is no "buffer full" error.

## For applications

| Method on `AppCtx`                   | Does                                                                     |
| ------------------------------------ | ------------------------------------------------------------------------ |
| `send_event(conn, &mut data, delay)` | takes what fits from the front of `data`; `None` if nothing was taken    |
| `sendable_space(conn)`               | the free space now; zero if the buffer is full or the connection is gone |

What `send_event` takes depends on the buffer:

| Buffer           | Data fits | Data is too large             |
| ---------------- | --------- | ----------------------------- |
| `PartialAccept`  | all of it | what fits, the rest stays     |
| `CompleteAccept` | all of it | nothing, a datagram isn't cut |

Whatever stays in `data` is the app's to keep. Send it from `on_sendable`. This works for both kinds, with one
entry per message:

```rust
// self.waiting: VecDeque<VecDeque<u8>>, without empty messages
fn on_sendable(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<(Duration, ApplicationOutput)> {
    let mut out = vec![];
    while let Some(message) = self.waiting.front_mut() {
        let Some(send) = ctx.send_event(conn, message, Duration::ZERO) else { break };
        out.push(send);
        if message.is_empty() {
            self.waiting.pop_front();
        }
    }
    out
}
```

- **`on_sendable` only comes when space is freed.** If the buffer has room and new data turns up, send it from
  that callback. Nothing else will ask for it.
- **`on_sendable` doesn't promise any space.** Another callback may have used it first. `send_event` then gives
  `None`, which is fine.
- **Always return what `send_event` gives.** The space is already used up, so dropping it loses that space for
  good. The compiler warns about this (`#[must_use]`).
- **An app that sends on a timer** can also skip a message that doesn't fit, like
  [Ping](applications/ping.md) does.

## For transports

```rust
TransportToApplication::Sendable { conn, freed, partial }
```

| Field     | Is                                                                    |
| --------- | --------------------------------------------------------------------- |
| `freed`   | the space added since the last one, not the total                     |
| `partial` | `true` for a stream (TCP), `false` for datagrams (UDP); never changes |

- **Return the first one with `Connected` or `Accepted`**, with the whole buffer as `freed`. If both come from
  the same callback, the app can already send in `on_connected`.
- **Return another whenever space is freed**, and only as much as was used. The core doesn't know the buffer's
  size, so it can't notice if you free too much.
- **Return it without a delay.** The space counts as soon as you return it. With a delay, the app can use it
  before `on_sendable` runs.
- **Take everything `on_send_request` gives you.** It always fits.

When is space freed?

| Protocol | When                                  | Why                                                              |
| -------- | ------------------------------------- | ---------------------------------------------------------------- |
| TCP      | when data is acknowledged             | it may have to be sent again until then; SYN and FIN don't count |
| UDP      | for now, at once in `on_send_request` | later when the packet leaves the machine, as on Linux            |

Freeing UDP space at once has a catch: an app that always sends more, like
[BulkSend](applications/bulk-send.md), then loops forever without the clock moving (run).

## Only the core creates a `Send`

`Send` holds a `SendRequest`. Its fields are private to the crate and it isn't `Clone`, so an app can't build
one, change one, or send the same one twice. `send_event` is the only way to get one, which is why the space
count can be trusted. Other crates can read it through `conn()` and `data()`.

## Outcomes

For the app:

| Condition                                       | Result                                                          | Status |
| ----------------------------------------------- | --------------------------------------------------------------- | ------ |
| data fits                                       | all of it reaches `TransportLayerImpl::on_send_request`         | ✅ run |
| stream data larger than the free space          | the first part is sent, the rest stays in `data`                | ✅ run |
| datagram larger than the free space             | `None`, nothing is taken                                        | ✅ run |
| buffer full, or no `Sendable` yet               | `None`                                                          | ✅ run |
| `data` is empty                                 | `None`                                                          | ✅ run |
| after `on_disconnected`                         | `None`                                                          | ✅ run |
| inside `on_disconnected`                        | `Some`, then `on_error(BadConnection)`                          | ⚠️ run |
| while the bind is closing                       | `Some`, then `on_error(BadConnection)`                          | ⚠️ run |
| connection closes while the send is queued      | reaches the impl, which must ignore it                          | ✅ run |
| a delayed send, then one without a delay        | the second one arrives first                                    | ⚠️ run |
| a delayed send, then `Disconnect` without delay | the connection closes first, the data reaches the impl too late | ⚠️ run |

For the transport:

| Condition                                             | Result                                     | Status            |
| ----------------------------------------------------- | ------------------------------------------ | ----------------- |
| several `Sendable`s before the app reacts             | they add up                                | ✅ run            |
| `partial` changes while there is free space           | `add_buffer_size` panics                   | 💥 by design, run |
| `partial` changes while the buffer is `Full`          | not noticed, `Full` doesn't store the kind | ⚠️ run            |
| `Sendable` for a connection that is already forgotten | `add_buffer_size` panics                   | 💥 by design, run |

## Open gaps

1. A datagram larger than the whole buffer can never be sent, but the app only sees `None` each time. It should
   get `MessageTooBig`.
2. An empty datagram can't be sent. UDP allows them.
3. A send, or `Disconnect`, can overtake an earlier one that has a longer delay. For a stream, that puts the
   bytes in the wrong order. Until this is decided, use one delay for everything on a connection.
4. What `Disconnect` does with data the transport hasn't sent yet isn't defined.
