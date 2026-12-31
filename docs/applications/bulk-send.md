# BulkSendApplication

Sends zeros as fast as the transport takes them, until it is stopped. In `bulk_send.rs`. Meant for TCP.

Use it to see how much a path can carry, or to compete with other traffic. Pair it with a [sink](sink.md).

```rust
let bulk = BulkSendApplication::new(remote);
```

| Argument | Is                         |
| -------- | -------------------------- |
| `remote` | the endpoint to connect to |

## How it sends

It never decides when to send. The transport reports free space with `Writable`, and the app fills all of it:

```mermaid
sequenceDiagram
    participant App as BulkSend
    participant TCP
    TCP->>App: Connected
    TCP->>App: Writable, 4000 bytes free
    App->>TCP: Send, 4000 bytes
    Note over TCP: sent and acknowledged
    TCP->>App: Writable, 4000 bytes free
    App->>TCP: Send, 4000 bytes
```

So the speed is up to TCP: the send buffer, the window and congestion control. With a 4000-byte buffer and a 2 ms round
trip, it sent 4000 bytes every 2 ms.

## Good to know

- **There is no total size.** `on_sendable` can only return data, so the app couldn't close after the last byte. To
  transfer a fixed amount, use the [request pair](request-client.md) with a large response.
- **It needs a first `Writable` after `Connected`.** The core doesn't say yet that a transport must send one. Without it,
  nothing is ever sent.
- **It doesn't suit UDP.** If the UDP impl never returns `Writable`, the app sends nothing. If it returns one after every
  send, the app loops forever at the same instant. Use [`ConstantRateSendApplication`](constant-rate-send.md) there.

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
