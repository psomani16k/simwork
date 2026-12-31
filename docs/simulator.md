# Simulator

How the simulation runs: the event loop, the order events are handled in, simulated time, and ids.

Describes the working tree on 2026-12-31. All paths are under `crates/simwork-core/src/`.

## The parts

```rust
// sim/sim.rs
pub struct Sim {
    ctx: SimCtx,             // shared state, including the clock
    applications: HashMap<ApplicationLayerId, ApplicationLayer>,
    sockets: HashMap<TransportLayerId, TransportLayer>,
    nodes: HashMap<NetworkLayerId, NetworkLayer>,
    devices: HashMap<LinkLayerId, LinkLayer>,
    channels: HashMap<PhysicalLayerId, PhysicalLayer>,
    queue: EventQueue,
}
```

Some fields still have their old names: `sockets` are transport layers, `nodes` are network layers,
`devices` are link layers and `channels` are physical layers. A machine is a `Node`, which lives in
`SimCtx`.

`Sim` holds the layers and `SimCtx` holds the state they share. They are separate so that a layer can be
borrowed mutably while it also gets the context mutably.

## The loop

```mermaid
flowchart TB
    pop[Pop the earliest event] --> empty{queue empty?}
    empty -->|yes| done[Stop]
    empty -->|no| cancelled{cancelled?}
    cancelled -->|yes| pop
    cancelled -->|no| clock[Move the clock to its timestamp]
    clock --> handle[Give it to its layer]
    handle --> push[Push the events it returns]
    push --> cancel[Mark events cancelled by this one]
    cancel --> pop
```

`Sim::run` ends when the queue is empty. The clock jumps from one event to the next, so idle time costs
nothing.

## Events

```rust
// event.rs
pub struct Event {
    id: EventId,
    timestamp: SimTime,
    cancelled: bool,
    pub event_type: EventType,
}

pub enum EventType {
    ToApplication(ApplicationLayerId, ApplicationEvent),
    ToTransport(TransportLayerId, TransportLayerEvent),
    ToNetwork(NetworkLayerId, NetworkEvent),
    ToLink(LinkLayerId, LinkEvent),
    ToPhysical(PhysicalLayerId, PhysicalEvent),
}
```

`EventType` says who receives the event. The enum inside says who sent it, for example
`ApplicationEvent::FromTransport`.

Wrappers create events in their `sim_event`, one per output:

```
sim_event(ctx, delay, output)
├─ id        = ctx.next_id()
├─ timestamp = ctx.now() + delay
└─ type      = the receiver, looked up in the context
```

The wrapper creates the id itself because it has to know it: a callback is stored under its `EventId` so
that it can be cancelled later.

## Order

The queue sorts by timestamp, then by `EventId` (`event_queue.rs`). Ids come from one counter, so events
at the same instant are handled in the order they were created. Two things follow:

- **Outputs keep their order.** An impl that returns `Connected` and then `Sendable`, both without delay,
  has them delivered that way.
- **Runs repeat exactly**, as long as the impls are deterministic. Watch out for iterating over a
  `HashMap` or `HashSet` in an impl: the order changes between runs.

## Time

- [`SimTime`](util/sim-time.md) is a point in time and [`Duration`](util/duration.md) is a length, both in
  `simwork-util`.
- `ctx.now()` is the timestamp of the event being handled. It doesn't change during a callback.
- `SimCtx::forward_clock_to_timestamp` panics if time would go backwards.
- To make something happen later, return it with a delay. There is no other way to wait.

## Ids

One [`IdGenerator`](util/id-generator.md) serves every id type, so an id is unique across all of them. Each type wraps the same
`Id`:

```rust
let conn: ConnectionId = ctx.next_id();
```

The generator uses a `Cell`, which is why `ViewCtx::next_id` only needs `&self`.

## Cancelling

Cancelling doesn't remove an event from the queue. It marks it, and the loop skips it when it comes up.
The check is made before the clock moves, so a cancelled event has no effect at all, not even on when the
simulation ends.

Layers can't reach the queue, so cancelling takes two steps:

1. The context collects ids in `pending_cancellation` while an event is handled.
2. `Sim::cancel_events` marks them in the queue right after.

This happens before the next event is popped, so an event can cancel another one due at the same instant.
Impls cancel by `CallbackId`, see [Callback lifecycle](callback-lifecycle.md).

## Open gaps

1. Nothing queues the first event. `Sim::schedule` was removed when event creation moved to the wrappers,
   and nothing replaced it.
2. `run` only stops when the queue is empty, so an application that always sets another timer never ends.
   There is no way to run until a given time.
3. `Sim::cancel(EventId)` is public, but nothing outside the crate can learn an `EventId`. It also skips
   `SimCtx::callbacks`, so a callback cancelled this way would leave its entry behind.
