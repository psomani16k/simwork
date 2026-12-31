# HeartBeatSendApplication

Sends a short message at regular times. In `heart_beat_send.rs`. Works on TCP and UDP.

Use it for light traffic, or to keep a connection in use. Pair it with a [sink](sink.md).

```rust
let heart_beat = HeartBeatSendApplication::new(remote, Duration::sec(1));
```

| Argument | Is                         | Panics if |
| -------- | -------------------------- | --------- |
| `remote` | the endpoint to connect to |           |
| `delay`  | time between two messages  | zero      |

The first message goes out as soon as it is connected, and then one after every `delay` until it is stopped. The message is
always `Hello! Are you alive?`, 21 bytes.

## Good to know

- **It doesn't look at answers.** To find out whether the other side replies, use [`PingApplication`](ping.md).
- **A message that doesn't fit the send buffer is skipped.** The next one still comes at its normal time.

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
