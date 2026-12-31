# PingApplication

Sends numbered messages and measures how long each takes to come back. In `ping.rs`. Works on TCP and UDP.

It needs an [`EchoServerApplication`](echo-server.md) at the other end.

```rust
let ping = PingApplication::new(remote, Size::from_bytes(64), Duration::ms(10));
```

| Argument  | Is                         | Panics if                         |
| --------- | -------------------------- | --------------------------------- |
| `remote`  | the endpoint to connect to |                                   |
| `message` | size of each message       | under 8 bytes, or not whole bytes |
| `delay`   | time between two messages  | zero                              |

The first message goes out as soon as it is connected, and then one after every `delay`, whether or not the last one has
come back.

## How it matches replies

Each message starts with an 8-byte sequence number, big-endian, and the rest is zeros. The app remembers when it sent each
number, and looks it up when a reply arrives.

| What happens               | Result                                                      |
| -------------------------- | ----------------------------------------------------------- |
| a message or reply is lost | no round-trip time for that one, the others are still right |
| replies change places      | each still gets its own time                                |
| a reply arrives twice      | the second is ignored                                       |
| TCP splits or joins them   | it collects bytes until it has a whole message              |

With 1 ms each way, every round trip was 2 ms, on both protocols.

## Good to know

- **It is not ICMP.** The round trip includes the transport, so on TCP a lost packet shows up as slow pings, not as a missing
  one.
- **On TCP it relies on getting whole messages back.** If the echo server's send buffer is full, it loses the piece it wanted
  to send. When TCP has split or joined messages, that piece can end in the middle of one. The numbers are then no longer
  where the app expects them, and later replies aren't recognised.
- **A restart forgets pings that are still open**, but keeps the times it has measured. Numbers continue where they were.

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
