# SimTime

A point in simulated time, stored as picoseconds since the start of the simulation. In `time.rs`.

An impl gets the current one from `ctx.now()`. It has nothing to do with the real clock.

```rust
let start = SimTime::from_ms(5);
let end = start + Duration::ms(3);
end - start          // Duration::ms(3)
end.to_string()      // "8.000ms since epoch"
```

## API

| Function                                                                        | Does                                              |
| ------------------------------------------------------------------------------- | ------------------------------------------------- |
| `EPOCH`                                                                         | the start of the simulation, also the default     |
| `from_ps`, `from_ns`, `from_us`, `from_ms`, `from_sec`, `from_min`, `from_hour` | time since `EPOCH`                                |
| `as_ps`, `as_ns`, `as_us`, `as_ms`, `as_sec`                                    | the same as a `u128`, rounded down                |
| `since_epoch`                                                                   | the same as a `Duration`                          |
| `checked_duration_since(earlier)`                                               | `None` if `earlier` is later                      |
| `saturating_duration_since(earlier)`                                            | zero if `earlier` is later                        |
| `checked_add`, `checked_sub`                                                    | take a `Duration`, `None` if it doesn't fit       |
| `saturating_add`, `saturating_sub`                                              | take a `Duration`, stop at the maximum or `EPOCH` |
| `is_before`, `is_before_or_at`, `is_after`, `is_after_or_at`                    | the same as `<`, `<=`, `>`, `>=`                  |

| Operator             | Gives                              |
| -------------------- | ---------------------------------- |
| `SimTime + Duration` | `SimTime`; also `+=`               |
| `SimTime - Duration` | `SimTime`; also `-=`               |
| `SimTime - SimTime`  | `Duration`                         |
| `SimTime + SimTime`  | doesn't compile, it has no meaning |

Overflow and rounding work as described in [Rules they share](README.md#rules-they-share).

## Which subtraction

| `earlier` is later than `self`            | Result | Use when                                  |
| ----------------------------------------- | ------ | ----------------------------------------- |
| `self - earlier`                          | panics | it would be a bug                         |
| `self.checked_duration_since(earlier)`    | `None` | you need to tell the cases apart          |
| `self.saturating_duration_since(earlier)` | zero   | "how much longer", such as a busy channel |

## Good to know

- **Store the end, not the length.** `P2PDuplexChannel` in `simwork-physical` keeps `head_busy_till: SimTime` and compares it
  with `ctx.now()`. A stored `Duration` would have to be counted down.
- **It can't change during a callback.** `ctx.now()` is the timestamp of the event being handled, see
  [Simulator](../simulator.md#time).
- There is no `MAX`.
