# IdGenerator

Hands out unique ids of any type. In `id.rs`, together with `Id`.

```rust
let ids = IdGenerator::new();
let conn: ConnectionId = ids.next();
let node = ids.next::<NodeId>();
```

In the simulator, `SimCtx` owns the only one, and impls call `ctx.next_id()`.

| Function      | Does                              |
| ------------- | --------------------------------- |
| `new()`       | a generator that starts at 0      |
| `next::<T>()` | the next id, as any `T: From<Id>` |

## Defining an id type

`Id` is a number that nobody outside `id.rs` can read or make. Wrap it, so that two kinds of id can't be mixed up:

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TimerId(Id);

impl From<Id> for TimerId {
    fn from(id: Id) -> Self {
        Self(id)
    }
}
```

Derive `PartialOrd` and `Ord` as well if the order matters.

## Good to know

- **One counter for all types.** If a `NodeId` got 0, no `ConnectionId` will. An id is easy to find in a log, whatever its
  type.
- **Later ids are greater.** The event queue relies on it: events at the same instant are handled in the order their ids were
  made, see [Simulator](../simulator.md#order).
- **Runs repeat exactly**, because ids count up and aren't random.
- **Two generators give the same ids.** Use only one per simulation. In a test, share one too, or packets get equal ids.
- **`next` takes `&self`**, because the counter is in a `Cell`. That also means a generator can't be shared between threads.
