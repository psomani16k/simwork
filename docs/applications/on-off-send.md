# OnOffSendApplication

Sends at a constant rate for a while, then nothing for a while, and repeats that until it is stopped. In `on_off_send.rs`.
Meant for UDP.

Use it for traffic that comes in bursts, for example to see how a queue copes. Pair it with a [sink](sink.md).

```rust
// 20 messages in 20 ms, then 80 ms of silence
let sender = OnOffSendApplication::new(
    remote,
    Size::from_bytes(1000),
    Bandwidth::from_mega_bits_per_sec(8),
    Duration::ms(20),
    Duration::ms(80),
);
```

| Argument  | Is                                          | Panics if                                           |
| --------- | ------------------------------------------- | --------------------------------------------------- |
| `remote`  | the endpoint to connect to                  |                                                     |
| `message` | size of each message                        | zero, or not whole bytes                            |
| `rate`    | application data per second, while it is on | zero, or so high that messages are under 1 ps apart |
| `on`      | how long it sends                           | shorter than `message / rate`                       |
| `off`     | how long it is silent                       |                                                     |

The first on period starts as soon as it is connected.

## How many messages fit

Each message takes `message / rate` of the on period, and is only sent if all of that fits. The rest of the period isn't
used and isn't saved for the next one.

| 1 ms per message    | Sent at                                    |
| ------------------- | ------------------------------------------ |
| on 3 ms, off 10 ms  | 0, 1, 2, then 13, 14, 15, then 26          |
| on 2.5 ms, off 1 ms | 0, 1, then 3.5, 4.5, then 7                |
| on 2 ms, off 0      | 0, 1, 2, 3, 4: the same as a constant rate |

So the average rate is `messages per period * message / (on + off)`. The example has 20 messages in 100 ms, which is
1.6 Mbit/s.

## Good to know

- **The periods are fixed.** The core has no random numbers yet, so two of these with equal periods that start together stay
  in step. Start them at different times to avoid that.
- **The rate is without headers**, UDP limits the message size, and it isn't constant on TCP. See
  [`ConstantRateSendApplication`](constant-rate-send.md#good-to-know).

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
