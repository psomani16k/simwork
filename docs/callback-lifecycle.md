# Callback lifecycle

Callbacks are timers. An impl asks to be called back after some time, and can cancel that before it
happens.

Describes the working tree on 2027-01-02. Outcomes marked "run" were checked in a scratch copy.

| Mark | Meaning |
| ---- | ------- |
| ✅   | works   |
| 💥   | panics  |
| ❌   | missing |

All paths are under `crates/simwork-core/src/`.

| Layer       | Schedule                   | Cancel                            |
| ----------- | -------------------------- | --------------------------------- |
| application | ✅                         | ✅                                |
| transport   | ✅                         | ✅                                |
| network     | ✅ run                     | ✅ run                            |
| link        | ✅ run                     | ✅ run                            |
| physical    | ❌ no `Callback` event yet | ✅ but there is nothing to cancel |

## Using them

```rust
// schedule
let id: CallbackId = ctx.next_id();
vec![(delay, ApplicationOutput::ToSelf(ApplicationToSelf::Callback(id)))]

// cancel, needs `use simwork_core::context::callback::CancelCallback`
ctx.cancel_callback(id);
```

The other layers return their own type instead, for example `TransportLayerOutput::ToSelf(TransportToSelf::Callback(id))`
or `LinkLayerOutput::ToSelf(LinkToSelf::Callback(id))`. When the time comes, `on_callback(ctx, id)` runs. The impl
remembers what each id was for.

## How it works

An impl knows a timer by its `CallbackId`, but the queue only knows an `EventId`. `SimCtx` connects the two:

```rust
// context/sim.rs
callbacks: HashMap<CallbackId, EventId>,    // scheduled and not fired yet
pending_cancellation: HashSet<EventId>,     // cancelled while handling the current event
```

```mermaid
sequenceDiagram
    participant Impl
    participant W as Wrapper
    participant Ctx as SimCtx
    participant Sim

    Impl-->>W: (delay, Callback(id))
    W->>Ctx: register_callback(id, event_id)
    W-->>Sim: Event(event_id, now + delay)
    alt the timer fires
        Sim->>W: FromSelf(Callback(id))
        W->>Ctx: forget_callback(id)
        W->>Impl: on_callback(ctx, id)
    else cancelled first
        Impl->>Ctx: cancel_callback(id)
        Note over Ctx: move event_id to pending_cancellation
        Sim->>Ctx: cancel_events, after this event
        Note over Sim: the event is skipped when it comes up
    end
```

The entry is forgotten before `on_callback` runs, so the same id can be scheduled again from inside it.

## Outcomes

Firing, cancelling and scheduling twice were also run for the network and link layers, scheduling again for the network
layer.

| Condition                                                    | Result                                        | Status            |
| ------------------------------------------------------------ | --------------------------------------------- | ----------------- |
| the timer fires                                              | `on_callback(id)`, and no entry is left       | ✅ run            |
| cancel before it fires                                       | never runs, and the clock doesn't move for it | ✅ run            |
| cancel after it fired, or an unknown id                      | nothing happens                               | ✅ run            |
| cancel from another event at the same instant                | never runs                                    | ✅ run            |
| schedule the same id again from `on_callback`                | works, useful for a periodic timer            | ✅ run            |
| cancel, then return the same id again from the same callback | the timer is moved to the new time            | ✅ run            |
| schedule an id that is still scheduled                       | `CallbackId is already scheduled`             | 💥 by design, run |

Scheduling an id twice panics because the second entry would replace the first, which could then no longer
be cancelled.

## A cancel that does nothing

`cancel_callback` only knows timers the wrapper has registered, and that happens after the impl returns. So
this doesn't cancel anything, and the timer still fires (run):

```rust
let id = ctx.next_id();
ctx.cancel_callback(id);              // not registered yet
vec![(delay, ApplicationOutput::ToSelf(ApplicationToSelf::Callback(id)))]
```

If you change your mind before returning, leave the callback out of the list.
