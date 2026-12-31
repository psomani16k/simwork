# simwork-core

`simwork-core` is the engine of simwork, an event-driven network simulator. It holds the event loop, the
shared state, and one wrapper per network layer. The protocols themselves (TCP, IPv4, Ethernet and so on)
live in other crates and plug in through traits.

These docs are for people working inside the crate. They describe the working tree on 2026-12-31. All
paths are under `crates/simwork-core/src/`.

## Layers

| Layer       | Wrapper            | Trait to implement   | Status                                     |
| ----------- | ------------------ | -------------------- | ------------------------------------------ |
| application | `ApplicationLayer` | `ApplicationImpl`    | ✅                                         |
| transport   | `TransportLayer`   | `TransportLayerImpl` | ✅ towards the app, ❌ towards the network |
| network     | `NetworkLayer`     | `NetworkLayerImpl`   | ❌ calls the impl, can't send its outputs  |
| link        | `LinkLayer`        | `LinkLayerImpl`      | ❌ same                                    |
| physical    | `PhysicalLayer`    | `PhysicalLayerImpl`  | ❌ same                                    |

## Wrapper and impl

Every layer is split in two:

- The **impl** decides what the protocol does. It gets a callback and returns a list of
  `(Duration, Output)`: what to do, and after how long.
- The **wrapper** does everything else. It receives events, calls the impl, updates the shared state,
  finds out who each output is for, and turns it into an `Event`.

An impl never sees an event, a queue or another layer's id. That keeps protocols small, and it means the
rules every protocol must follow are enforced in one place.

## The path of one event

An application sends data on a connection:

```mermaid
sequenceDiagram
    participant Q as EventQueue
    participant Sim
    participant AL as ApplicationLayer
    participant App as ApplicationImpl
    participant TL as TransportLayer
    participant TI as TransportLayerImpl

    Q->>Sim: earliest event, for the application
    Note over Sim: move the clock to its timestamp
    Sim->>AL: handle_event
    AL->>App: on_connected(ctx, conn)
    Note over App: ctx.send_event(conn, data, delay)
    App-->>AL: [(delay, Send(request))]
    Note over AL: check conn, find its transport
    AL-->>Sim: [Event for the transport]
    Sim->>Q: push
    Note over Q,Sim: next iteration
    Q->>Sim: earliest event, for the transport
    Sim->>TL: handle_event
    TL->>TI: send(ctx, conn, data)
```

Layers never call each other. Everything between them goes through the queue, even with no delay.

## Rules

- **Misuse panics.** A caller that breaks the API, such as unbinding twice at once, should find out
  immediately instead of getting a wrong simulation.
- **Normal races don't.** An app may use a connection that has just closed. It gets an error back.
- **Wrappers own the shared state.** Impls create binds and connections, and only the wrappers change
  their state after that. The one exception is `ctx.send_event`, which uses up buffer space right away.
- **Apps don't know the protocol.** UDP uses the same `Listen`, `Connect`, `Accepted`, `Send` flow as TCP.
- **Protocol choices stay in the impl.** A second `Listen` on one bind, for example, is up to the
  transport impl.

## Where to read next

| Doc                                              | Covers                                         |
| ------------------------------------------------ | ---------------------------------------------- |
| [Simulator](simulator.md)                        | event loop, queue order, time, ids             |
| [Context](context.md)                            | shared state, and what each layer can see      |
| [Application layer](application-layer.md)        | the wrapper, and what an app can do            |
| [Transport layer](transport-layer.md)            | the wrapper, and what a transport must do      |
| [Bind lifecycle](endpoint-bind-lifecycle.md)     | `Bind` and `Unbind`                            |
| [Listen lifecycle](endpoint-listen-lifecycle.md) | `Listen`                                       |
| [Connection lifecycle](connection-lifecycle.md)  | connect, accept, receive, disconnect           |
| [Send lifecycle](send-lifecycle.md)              | sending, and the free space in the send buffer |
| [Callback lifecycle](callback-lifecycle.md)      | timers: schedule, fire, cancel                 |
| [Network layer](network-layer.md)                | design for the network layer, mostly not built |
| [Packets](packets.md)                            | `simwork-packet`: building and reading packets |
| [Basic types](util/README.md)                    | `simwork-util`: time, sizes, addresses, ids    |
| [Applications](applications/README.md)           | `simwork-applications`: the ready-made apps    |

Start with Simulator and Context. The lifecycle docs build on both.

## Not possible yet

A simulation can't be run from outside the crate:

- Nothing builds one. The wrappers have no constructors, and layers can't be added to a `Node` or a `Sim`.
- Nothing queues the first event, so no application receives `Start`.
- Connections can't be created: both `new_connection` methods stop at `local: todo!()`.
- The network, link and physical wrappers can't send, because their `sim_event` is `todo!()`.

Outcomes marked "run" in these docs come from a scratch copy of the crate with these gaps patched, using
test apps and a loopback transport. The crate itself has no tests yet. Smaller open items are in
`todo.md` at the repo root.
