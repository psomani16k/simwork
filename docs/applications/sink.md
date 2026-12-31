# SinkApplication

Accepts every connection and throws away what it receives. In `sink.rs`. Works on TCP and UDP.

Use it as the other end for an app that only sends: [heartbeat](heart-beat-send.md), [bulk](bulk-send.md),
[constant rate](constant-rate-send.md) or [on/off](on-off-send.md).

```rust
let sink = SinkApplication::new(local);
```

| Argument | Is                        |
| -------- | ------------------------- |
| `local`  | the endpoint to listen on |

It counts the bytes it receives, over all connections together. The count goes on after a restart.

## Good to know

- **It counts application data only**, without any headers.
- **Data still on its way when it stops isn't counted.** Stop the sender first, and the sink a little later.
- **It never sends**, not even an answer. On TCP, acknowledgements come from the transport.

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
