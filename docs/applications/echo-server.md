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

- **It can lose data on TCP.** If the send buffer is full, the transport refuses the data with `NoBufferSpace`, and the app
  doesn't get it back. The client then finds a gap in the stream. Keep the traffic small enough for the send buffer.
- **UDP connections add up.** UDP can't say that a client is gone, so each one stays until the server stops.

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
