# EchoServerApplication

Sends everything it receives back on the same connection. In `echo_server.rs`. Works on TCP and UDP.

It is the other end for [`PingApplication`](ping.md).

```rust
let echo = EchoServerApplication::new(local);
```

| Argument | Is                        |
| -------- | ------------------------- |
| `local`  | the endpoint to listen on |

It answers at once and adds no delay of its own. What comes in as one piece goes out as one piece, so a UDP datagram
becomes one datagram.

## Good to know

- **It keeps what doesn't fit.** If the send buffer is full, the data waits in the app and goes out as space becomes free. On
  TCP nothing is lost or reordered, and on UDP every datagram stays whole.
- **What waits has no limit.** If data arrives faster than it can go back, the app holds more and more of it.
- **It doesn't echo empty datagrams**, because an app can't send one.
- **UDP connections add up.** UDP can't say that a client is gone, so each one stays until the server stops.

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
