# ConstantRateSendApplication

Sends messages of zeros at a constant rate, until it is stopped. In `constant_rate_send.rs`. Meant for UDP.

Use it to put a known load on a link. Pair it with a [sink](sink.md).

```rust
// 1000 bytes every 1 ms
let sender = ConstantRateSendApplication::new(
    remote,
    Size::from_bytes(1000),
    Bandwidth::from_mega_bits_per_sec(8),
);
```

| Argument  | Is                          | Panics if                                           |
| --------- | --------------------------- | --------------------------------------------------- |
| `remote`  | the endpoint to connect to  |                                                     |
| `message` | size of each message        | zero, or not whole bytes                            |
| `rate`    | application data per second | zero, or so high that messages are under 1 ps apart |

The first message goes out as soon as it is connected. The time between two messages is `message / rate`. The example sends
1000 messages in the first second, which is 1,000,000 bytes or exactly 8 Mbit.

## Good to know

- **The rate is without headers.** With UDP over IPv4, each message is 28 bytes larger on the network layer, and the link
  adds its own. The example puts 8.224 Mbit/s into IPv4.
- **It doesn't slow down.** If the link is slower than the rate, queues fill up and packets are dropped. That is usually the
  point.
- **UDP limits the message size.** Over IPv4 at most 65507 bytes fit. Anything larger than the path allows should get
  `MessageTooBig` from the transport, and the app keeps trying. A message larger than the whole send buffer is never sent,
  and nothing reports it.
- **On TCP it isn't constant.** TCP sends when it can, and a message that doesn't fit the send buffer is skipped, not sent
  later.

For traffic with pauses, see [`OnOffSendApplication`](on-off-send.md).

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
