# RequestClientApplication

Sends requests one after the other and measures how long each response takes. In `request_client.rs`. Meant for TCP.

It needs a [`RequestServerApplication`](request-server.md) with the same sizes at the other end.

```rust
// four requests of 50 bytes, 100 kB back each time
let client = RequestClientApplication::new(
    remote,
    Size::from_bytes(50),
    Size::from_kilo_bytes(100),
    Duration::ms(5),
    4,
);
```

| Argument   | Is                                             | Panics if                |
| ---------- | ---------------------------------------------- | ------------------------ |
| `remote`   | the endpoint to connect to                     |                          |
| `request`  | size of one request                            | zero, or not whole bytes |
| `response` | size of one response                           | zero, or not whole bytes |
| `delay`    | from the end of a response to the next request |                          |
| `count`    | how many requests                              | zero                     |

```mermaid
sequenceDiagram
    participant C as RequestClient
    participant S as RequestServer
    C->>S: request
    S-->>C: response, in many pieces
    Note over C: whole response is here: note the time
    Note over C: wait for delay
    C->>S: request
    S-->>C: response
    Note over C: last one: close
```

It uses one connection for all requests, and only one request is open at a time. After the last response it closes and
unbinds by itself.

The time runs from sending the request to the last byte of the response. It doesn't include connecting. With a 2 ms round
trip and a 4000-byte send buffer:

| Response      | Time  | Why                                |
| ------------- | ----- | ---------------------------------- |
| 500 bytes     | 2 ms  | fits the buffer, one round trip    |
| 4001 bytes    | 4 ms  | one byte too many, so a second one |
| 100,000 bytes | 50 ms | 25 buffers                         |

## Good to know

- **Different sizes on the two sides go wrong quietly.** If the server expects a larger request or sends a smaller response,
  the client waits forever. If it sends a larger response, the extra bytes can count towards the next one.
- **It doesn't suit UDP.** A lost message is never sent again, so the client waits forever. A large response doesn't fit
  into one datagram at all.
- **Waiting forever adds no events.** The simulation still ends, just with fewer responses than `count`.
- **`Start` begins again from the first request**, also after it has finished.

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
