# Core issues

Problems in `simwork-core` found while writing the apps in `simwork-applications`. Nothing here has been fixed.

Found on 2026-12-31, at commit `99ffc4b`. Paths are under `crates/simwork-core/src/`. "Run" means I saw it happen,
in the crate itself or in a scratch copy with a loopback transport. The rest is from reading the source.

| #   | Issue                                                                              | Effect on apps                  | Known before      |
| --- | ---------------------------------------------------------------------------------- | ------------------------------- | ----------------- |
| 1   | [`AppCtx::new_connection` always panics](#1-appctxnew_connection-always-panics)    | **no client can connect**       | partly, `todo.md` |
| 2   | [`Writable` has no rules](#2-writable-has-no-rules)                                | `BulkSend` may never send       | no                |
| 3   | [`on_sendable` can only send](#3-on_sendable-can-only-send)                        | can't close after the last byte | no                |
| 4   | [`NoBufferSpace` loses the data](#4-nobufferspace-loses-the-data)                  | `EchoServer` drops data         | no                |
| 5   | [Closing with unsent data isn't defined](#5-closing-with-unsent-data-isnt-defined) | the last bytes may be lost      | no                |
| 6   | [UDP connections on a server never end](#6-udp-connections-on-a-server-never-end)  | records pile up                 | no                |
| 7   | [Failed binds are never removed](#7-failed-binds-are-never-removed)                | small leak                      | yes, bind doc     |
| 8   | [Every app must write every callback](#8-every-app-must-write-every-callback)      | a lot of empty methods          | partly, app doc   |
| 9   | [No random numbers](#9-no-random-numbers)                                          | only fixed timing is possible   | no                |
| 10  | [Outdated comments](#10-outdated-comments)                                         | misleading                      | mentioned in chat |

## 1. `AppCtx::new_connection` always panics

`context/application.rs:54` has `local: todo!()`, so every client app panics in `on_bound` (run). Servers get as far as
listening, but `TranCtx::new_connection` has the same `todo!()` (`context/transport.rs:35`), so nothing can be accepted.
This part is in `todo.md`.

**New:** the method takes `&self` but changes `binds` and `connections`. It only compiles because `todo!()` never
returns, so the compiler skips the code after it. With a real value for `local` it fails with `E0596` (run).

**Suggestion:** change it to `&mut self` now. `TranCtx::new_connection` already is.

The apps have one ignored test for this, `client_connects_once_bound`. Remove its `#[ignore]` once `local` is filled in.
It passes in the scratch copy.

## 2. `Writable` has no rules

`application/events.rs:38`. Nothing says when a transport must send it. An app needs to know:

- **After `Connected` and `Accepted`?** `BulkSend` has no other way to start. Without it, `BulkSend` never sends
  anything (run).
- **After `on_sendable` returned zero?** The app had nothing to send then, but may have later.
- **After `NoBufferSpace`?** The comment on that error says to wait for `Writable`, so it has to come. The request apps
  rely on this.

UDP needs its own answer. If it returned `Writable` after every send, `BulkSend` would loop forever at one instant.

**Suggestion:** write the rules on the `Writable` variant, for example: "sent after `Connected` or `Accepted`, and again
whenever space becomes free. UDP never sends it."

## 3. `on_sendable` can only send

`application/interface.rs:45`. Every other callback returns a list of outputs, but this one returns `(Duration, Size)`.
An app that has just written its last byte can't return `Disconnect`, and can't start a timer.

This is why `BulkSend` has no total size.

**Suggestion:** return outputs as well, for example `(Duration, Size, Vec<(Duration, ApplicationOutput)>)`. The wrapper
would add them after the `Send`.

## 4. `NoBufferSpace` loses the data

`application/events.rs:84`. The `Vec<u8>` is moved into `Send`. If the transport refuses it, the app gets only the
`ConnectionId`, not the data and not which `Send` it was. To send it again, an app must keep a copy of everything it
sends.

- `EchoServer`, `HeartBeatSend` and `Ping` don't keep copies, so they lose that message. On TCP, `EchoServer` can lose
  part of a message, and then `Ping` no longer recognises the replies after it.
- The request apps only send zeros, so they just count the bytes that are left. That works because every refused `Send`
  has the same size.

**Suggestion:** give the data back: `NoBufferSpace(Vec<u8>)`.

## 5. Closing with unsent data isn't defined

`transport/events.rs:32-35`. The comments on `Disconnect` and `Unbind` say that `Disconnected` must follow, but not what
happens to data the transport has accepted and not delivered yet.

Real TCP does both: `close()` still sends it, and an abort throws it away. In the loopback transport it was still
delivered, but only because I wrote it that way.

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

`on_receive_from` (line 59) is never called at all, because UDP uses connections. `docs/application-layer.md` already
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
| `application/events.rs:40`    | `(bind, sender, data)`                            | it's on `Error`, left over from a removed variant |
| `transport/events.rs:24`      | `None` picks an ephemeral port                    | port 0 does                                       |
| `transport/interface.rs:28`   | mint the new conn with `ctx.next_id()`            | the conn is passed in                             |
| `context/application.rs:23`   | metadata for `conn`, panics if it's another app's | it returns the app's own layer context            |
| `context/transport.rs:18`     | same                                              | it returns the transport's own layer context      |
