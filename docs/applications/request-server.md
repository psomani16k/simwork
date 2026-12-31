# RequestServerApplication

Answers every request with a response of a fixed size, like a very simple HTTP server. In `request_server.rs`. Meant for
TCP.

It is the other end for [`RequestClientApplication`](request-client.md).

```rust
let server = RequestServerApplication::new(local, Size::from_bytes(50), Size::from_kilo_bytes(100));
```

| Argument   | Is                        | Panics if                |
| ---------- | ------------------------- | ------------------------ |
| `local`    | the endpoint to listen on |                          |
| `request`  | size of one request       | zero, or not whole bytes |
| `response` | size of one response      | zero, or not whole bytes |

## How it works

It doesn't read requests, it only counts bytes. Each time a connection has received another `request` bytes, it sends
`response` zeros at once. So it doesn't matter how TCP splits the data, and two requests that arrive together get two
responses. Every connection has its own count.

A response is sent in one go if it fits the send buffer. If not, the transport refuses it with `NoBufferSpace`, and the app
sends it in pieces, whenever the transport reports free space with `Writable`.

## Good to know

- **Use the same sizes as the client.** Nothing checks that they match, see
  [`RequestClientApplication`](request-client.md#good-to-know).
- **It has no thinking time.** The response starts at the instant the request is complete.
- **Many clients can share one server.** With 20 clients at once, all of them got every response.

Starting, stopping and errors: [Applications](README.md#start-stop-and-failure).
