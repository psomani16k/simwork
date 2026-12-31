# Applications

The ready-made apps in `simwork-applications`: servers that wait for connections, and clients that create traffic. Each one
implements `ApplicationImpl`, see [Application layer](../application-layer.md).

These docs describe the working tree on 2026-12-31. The numbers come from runs in a scratch copy of the workspace, with
a loopback transport that takes 1 ms each way and has a 4000-byte send buffer per TCP connection. All paths are under
`crates/simwork-applications/src/`.

⚠️ **Clients can't connect yet.** `AppCtx::new_connection` stops at `local: todo!()`, so a client panics once its bind
succeeds. The scratch copy had that filled in. See `core-issues.md` in the repo root.

## Servers

| App                                             | Does                                 | Meant for   |
| ----------------------------------------------- | ------------------------------------ | ----------- |
| [`SinkApplication`](sink.md)                    | throws away what it receives         | TCP and UDP |
| [`EchoServerApplication`](echo-server.md)       | sends back what it receives          | TCP and UDP |
| [`RequestServerApplication`](request-server.md) | answers each request with a response | TCP         |

## Clients

| App                                                    | Sends                               | Pair with      | Meant for   |
| ------------------------------------------------------ | ----------------------------------- | -------------- | ----------- |
| [`HeartBeatSendApplication`](heart-beat-send.md)       | a short message, regularly          | sink           | TCP and UDP |
| [`PingApplication`](ping.md)                           | numbered messages, measures replies | echo server    | TCP and UDP |
| [`BulkSendApplication`](bulk-send.md)                  | as much as it can                   | sink           | TCP         |
| [`ConstantRateSendApplication`](constant-rate-send.md) | at a constant rate                  | sink           | UDP         |
| [`OnOffSendApplication`](on-off-send.md)               | in bursts                           | sink           | UDP         |
| [`RequestClientApplication`](request-client.md)        | requests, one after the other       | request server | TCP         |

"Meant for" is advice. Nothing stops you from using the other protocol, and each doc says what happens then.

## Setting one up

A server takes the endpoint to listen on, a client the endpoint to connect to. The port decides the protocol:

```rust
let server = Endpoint::new(IpAddress::Ipv4(Ipv4Address::new([10, 0, 0, 2])), Port::Udp(9000));

let sink = SinkApplication::new(server);
let sender = HeartBeatSendApplication::new(server, Duration::sec(1));
```

A client picks its own address and port. It binds to the unspecified endpoint of the same protocol and IP version as the
remote, such as `0.0.0.0` with port 0.

Constructors panic on values that can't work, such as a delay of zero. Each doc lists them.

## Start, stop and failure

These are the same for every app:

| Event                                  | Servers                               | Clients                             |
| -------------------------------------- | ------------------------------------- | ----------------------------------- |
| `Start`                                | bind, then listen                     | bind, then connect                  |
| `Stop`                                 | unbind, which closes every connection | same, and cancel the timer          |
| `Stop` before the bind is done         | unbind as soon as it is               | same                                |
| `Start` after `Stop`                   | bind again                            | bind and connect again              |
| `Start` while running                  | 💥 panics                             | 💥 panics                           |
| the bind fails                         | stay idle                             | stay idle                           |
| the connection ends                    | keep serving the others               | cancel the timer, unbind, stay idle |
| a connection error, not `Disconnected` | carry on                              | carry on                            |

- **Clients never reconnect.** Send `Start` again for a new connection.
- **An error alone changes nothing**, because only `Disconnected` ends a connection. A heartbeat to a closed UDP port gets
  `Refused` for each message and keeps sending. On TCP the first `Refused` is followed by `Disconnected`, and it stops.

### Does the simulation end?

`Sim::run` returns when no events are left. These four schedule their own next event, so they keep it running until they
are stopped or disconnected: `HeartBeatSend`, `Ping`, `ConstantRateSend` and `OnOffSend`. `BulkSend` does the same through
the transport, since each acknowledgement makes room for more data.

`RequestClient` ends by itself. Servers only react, so they never keep a simulation running.

## Results

What an app measures, such as bytes received or round-trip times, is in private fields and can't be read from outside
yet. That waits for the observability work.

## How they are built

`common.rs` holds what the apps share. It is private to the crate.

| Type         | Used by                                      | Does                                                       |
| ------------ | -------------------------------------------- | ---------------------------------------------------------- |
| `Server`     | the servers                                  | bind, listen, stop                                         |
| `Client`     | the clients                                  | bind, connect, stop, and recognise its own connection      |
| `Timer`      | clients that wait                            | one callback at a time: start, recognise, cancel           |
| `ZeroSender` | both request apps                            | messages of zeros; sends what doesn't fit later, in pieces |
| `send_whole` | heartbeat, ping, bulk, constant rate, on/off | sends a message if all of it fits, otherwise nothing       |

Replies can arrive after an app has moved on, such as `Connected` after `Stop`. `Server`, `Client` and `Timer` compare the
id in each reply with the one they are waiting for, and the app ignores the rest.
