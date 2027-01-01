# Core issues

Problems in `simwork-core` found while writing the apps in `simwork-applications`. 2, 3 and 4 are fixed since.

Found on 2026-12-31, at commit `99ffc4b`. Paths are under `crates/simwork-core/src/`. "Run" means I saw it happen,
in the crate itself or in a scratch copy with a loopback transport. The rest is from reading the source.

12 to 19 are from a review on 2027-01-01, of the working tree on top of `0016dfd`. Their suggestions are proposals, nothing
is decided.

| #   | Issue                                                                                | Effect on apps                    | Known before       |
| --- | ------------------------------------------------------------------------------------ | --------------------------------- | ------------------ |
| 1   | [`AppCtx::new_connection` always panics](#1-appctxnew_connection-always-panics)      | **no client can connect**         | partly, `todo.md`  |
| 2   | ✅ ~~`Writable` has no rules~~                                                       | `BulkSend` may never send         | no                 |
| 3   | ✅ ~~`on_sendable` can only send~~                                                   | can't close after the last byte   | no                 |
| 4   | ✅ ~~`NoBufferSpace` loses the data~~                                                | `EchoServer` drops data           | no                 |
| 5   | [Closing with unsent data isn't defined](#5-closing-with-unsent-data-isnt-defined)   | the last bytes may be lost        | no                 |
| 6   | [UDP connections on a server never end](#6-udp-connections-on-a-server-never-end)    | records pile up                   | no                 |
| 7   | [Failed binds are never removed](#7-failed-binds-are-never-removed)                  | small leak                        | yes, bind doc      |
| 8   | [Every app must write every callback](#8-every-app-must-write-every-callback)        | a lot of empty methods            | partly, app doc    |
| 9   | [No random numbers](#9-no-random-numbers)                                            | only fixed timing is possible     | no                 |
| 10  | [Outdated comments](#10-outdated-comments)                                           | misleading                        | mentioned in chat  |
| 11  | [Some datagrams can never be sent](#11-some-datagrams-can-never-be-sent)             | waits forever, no error           | `todo.md`          |
| 12  | [Delays between layers cause reordering](#12-delays-between-layers-cause-reordering) | wrong order, panic on `Stop`      | partly, send doc   |
| 13  | [Stale requests panic](#13-stale-requests-panic)                                     | a normal race can panic           | partly, app doc    |
| 14  | [`is_connected` panics when it isn't](#14-is_connected-panics-when-it-isnt)          | can't ask if a connection is gone | yes, context doc   |
| 15  | [Cancelled events stay in the queue](#15-cancelled-events-stay-in-the-queue)         | none; slow with many TCP timers   | yes, simulator doc |
| 16  | [Some ids have no order](#16-some-ids-have-no-order)                                 | runs may not repeat               | no                 |
| 17  | [`sim_event` repeats itself](#17-sim_event-repeats-itself)                           | none                              | no                 |
| 18  | [The core has no tests and can't be run](#18-the-core-has-no-tests-and-cant-be-run)  | core bugs stay hidden             | yes, docs README   |
| 19  | [`run` may never end](#19-run-may-never-end)                                         | periodic apps run forever         | yes, simulator doc |

## 1. `AppCtx::new_connection` always panics

`context/application.rs:104` has `local: todo!()`, so every client app panics in `on_bound` (run). Servers get as far as
listening, but `TranCtx::new_connection` has the same `todo!()` (`context/transport.rs:37`), so nothing can be accepted.
This part is in `todo.md`.

**New:** the method takes `&self` but changes `binds` and `connections`. It only compiles because `todo!()` never
returns, so the compiler skips the code after it. With a real value for `local` it fails with `E0596` (run).

**Suggestion:** change it to `&mut self` now. `TranCtx::new_connection` already is.

The apps have one ignored test for this, `client_connects_once_bound`. Remove its `#[ignore]` once `local` is filled in.
It passes in the scratch copy.

## 2, 3 and 4: sending

**Fixed.** The core now counts the free send buffer space of each connection:

- `Writable` is now `Sendable`, and its comment says when it comes.
- `on_sendable` returns outputs like the other callbacks, so an app can close or start a timer there.
- `NoBufferSpace` is gone. `AppCtx::send_event` takes only what fits, and the rest stays with the app.

## 5. Closing with unsent data isn't defined

`transport/events.rs:32-35`. The comments on `Disconnect` and `Unbind` say that `Disconnected` must follow, but not what
happens to data the transport has accepted and not delivered yet.

Real TCP does both: `close()` still sends it, and an abort throws it away. The loopback transport throws away what is
still on its way, so a server that answers and closes at once loses its answer (run).

**Suggestion:** decide it in the comments. I'd say TCP sends everything first and then closes, like `close()`.

## 6. UDP connections on a server never end

A UDP server gets a new connection for each remote endpoint. UDP has no closing message, so the server never hears that
a client is gone. Its connection stays until the server stops, and so does its entry in `connections`.

Every client start uses a new port, so many short UDP clients leave many dead connections on the server.

**Suggestion:** nothing now. Later, the UDP impl could end a connection after some idle time, as Linux connection
tracking does.

## 7. Failed binds are never removed

`set_bind_failed` (`context/sim.rs:109`) keeps the entry in `binds`, and nothing calls `forget_bind` for it. One entry is
left for each failed bind (run). `docs/endpoint-bind-lifecycle.md` already lists this.

**Suggestion:** forget it after `on_error` returns, as the wrapper already does for connections after
`on_disconnected`.

## 8. Every app must write every callback

`application/interface.rs`. No method of `ApplicationImpl` has a default, so all 9 apps repeat several methods that only
return `vec![]`. A server never uses `on_connected`, and a client never uses `on_accepted`.

`on_receive_from` (line 58) is never called at all, because UDP uses connections. `docs/application-layer.md` already
says it can go.

**Suggestion:** remove `on_receive_from`, and give the others a default that returns nothing. Keep `on_start`, `on_stop`
and `on_error` required, so that no app ignores an error by accident.

## 9. No random numbers

The context has no source of random numbers. That's why `OnOffSend` has fixed periods, and why there is no app with
random arrivals. An app could bring its own, but then there is no single seed that repeats a whole simulation.

**Suggestion:** one seeded generator in `SimCtx`, available through `ViewCtx` like `next_id`.

## 10. Outdated comments

| Where                         | Says                                              | But                                               |
| ----------------------------- | ------------------------------------------------- | ------------------------------------------------- |
| `application/events.rs:12`    | `(sending socket, event)`                         | it holds only the event                           |
| `application/events.rs:32,34` | `(bind, new conn, remote)`                        | it holds only the `ConnectionId`                  |
| `application/events.rs:47`    | `(bind, sender, data)`                            | it's on `Error`, left over from a removed variant |
| `transport/events.rs:24`      | `None` picks an ephemeral port                    | port 0 does                                       |
| `transport/interface.rs:28`   | mint the new conn with `ctx.next_id()`            | the conn is passed in                             |
| `context/application.rs:24`   | metadata for `conn`, panics if it's another app's | it returns the app's own layer context            |
| `context/transport.rs:20`     | same                                              | it returns the transport's own layer context      |
| `transport/events.rs:32`      | socket must reply `Disconnected`                  | not if the connection is already gone, see 13     |

## 11. Some datagrams can never be sent

`AppCtx::send_event` returns `None` both for "no space now" and for these two, so the app can't tell them apart:

- **A datagram larger than the whole send buffer.** Waiting for `Sendable` doesn't help, it never fits.
- **An empty datagram.** UDP allows it, but `send_event` takes nothing when the data is empty.

**Suggestion:** report the first with `MessageTooBig`. The second is rare enough to leave.

## 12. Delays between layers cause reordering

Every output is a `(Duration, output)`, also between layers. A delay other than zero causes:

- A send or `Disconnect` can overtake an earlier send with a longer delay (run, in `docs/send-lifecycle.md`).
- `Sendable` and `Connected` change the connection when they are returned, not when they arrive. With a delay of 5 s, the
  app sees the space 5 s early (run).
- **New:** an app returns `Connect` with a delay of 1 s, then gets `Stop` and returns `Unbind`. The assert at
  `transport/transport.rs:100` panics (run). Reconnecting after a while is normal, and a `Connect` can't be cancelled.

The apps in `simwork-applications` only use `Duration::ZERO` here. Their delays are all on callbacks.

**Suggestion:** keep the delay on callbacks and on what the physical layer sends, and remove it everywhere else. An app that
wants to wait uses a callback, which it can cancel.

## 13. Stale requests panic

The application wrapper checks a request when it is returned, and the transport wrapper asserts when it arrives
(`transport/transport.rs:85,100,113`). Anything that changes in between panics, but `docs/README.md` says that normal races
don't.

`Disconnect` isn't checked on arrival at all. If the other side closes at the same instant, the connection can be forgotten
by then. An impl that follows the comment and replies `Disconnected` panics at `context/sim.rs:170` (run).
`docs/transport-layer.md` has the right rule: ignore unknown connections.

**Suggestion:** check on arrival. Drop a `Send` or `Disconnect` for a forgotten connection before it reaches the impl, and
answer the others with `BadBind` or `BadConnection`. `FromApplication` already carries the app's id, so the answer works for
a forgotten bind or connection too.

## 14. `is_connected` panics when it isn't

`ConnectionLookup` panics for a forgotten connection, in `AppCtx` and in `TranCtx`. So `is_connected(conn)` panics just when
the answer matters, for example in a timer that fires after the connection closed. `sendable_space` returns zero there.

**Suggestion:** `is_connected` returns `false`, and the other lookups return an `Option`.

## 15. Cancelled events stay in the queue

`EventQueue::cancel_event` only marks the event, and it stays until its time comes. TCP will restart its retransmission timer
for most ACKs, so many dead events will wait in the queue.

**Suggestion:** remove it right away. The stored event has the timestamp, so its key in `queue` can be rebuilt. `cancelled`
isn't needed then.

## 16. Some ids have no order

`BindId`, `ConnectionId`, `NodeId`, `ApplicationLayerId` and `TransportLayerId` don't derive `Ord`, so they can't be keys in a
`BTreeMap`. A transport impl will use a `HashMap`, and its order changes between runs. On `Unbind`, that is the order of the
`Disconnected` replies.

**Suggestion:** derive `PartialOrd` and `Ord` on all of them, like the other ids.

## 17. `sim_event` repeats itself

`ApplicationLayer::sim_event` is 200 lines. Six of its arms do the same: find the transport, then build either the request or
an error for the app.

**Suggestion:** one helper that returns `Result<TransportLayerId, ApplicationErr>`, and one place that builds the event.

## 18. The core has no tests and can't be run

`simwork-core` has no tests. What the docs mark as "run" was run in scratch copies, so it can't be repeated. `todo!()` also
hides compile errors, see 1.

In the other crates, `simwork-link` and `simwork-network` don't compile, and `simwork-transport` only does because both of
its modules are commented out.

**Suggestion:** constructors, a way to queue `Start`, and a loopback transport as a test in the core. Then steps 2 to 7 in
`temp-transport-network-design.md`, up to the first UDP exchange.

## 19. `run` may never end

`Sim::run` stops when the queue is empty. An app that always sets another timer, such as `HeartBeatSend`, keeps it going
forever.

**Suggestion:** add `run_until(time)`.
