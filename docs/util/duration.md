# Duration

A length of time, stored in picoseconds as a `u128`. In `duration.rs`. Not the one from `std`.

Every output an impl returns has one: how long until it takes effect. For a point in time, see [`SimTime`](sim-time.md).

```rust
let delay = Duration::us(1) + Duration::ns(500);
delay.as_ns()        // 1500
delay.as_us()        // 1, rounded down
delay.to_string()    // "1.500us"
```

## API

| Function                                             | Does                              |
| ---------------------------------------------------- | --------------------------------- |
| `ps`, `ns`, `us`, `ms`, `sec`, `min`, `hour`         | build one from a whole number     |
| `as_ps`, `as_ns`, `as_us`, `as_ms`, `as_sec`         | convert to a `u128`, rounded down |
| `as_sec_f64`                                         | seconds with decimals, for output |
| `ZERO`, `MAX`, `is_zero`                             | `ZERO` is also the default        |
| `checked_add`, `checked_sub`, `checked_mul`          | `None` if it doesn't fit          |
| `saturating_add`, `saturating_sub`, `saturating_mul` | stop at `MAX` or `ZERO`           |
| `scale`                                              | multiply by an `f64`              |

| Operator                        | Gives                                   |
| ------------------------------- | --------------------------------------- |
| `Duration + Duration`, `-`      | `Duration`; also `+=` and `-=`          |
| `Duration * u128`, either order | `Duration`                              |
| `Duration / u128`               | `Duration`                              |
| `Duration / Duration`           | `u128`: how often it fits, rounded down |
| `iter.sum()`                    | `Duration`                              |

Overflow, rounding and `scale` work as described in [Rules they share](README.md#rules-they-share).

## Good to know

- **There is no negative duration.** `Duration::ms(1) - Duration::ms(2)` panics. Use `saturating_sub` for "time left", which
  may already be over.
- **`Duration::ZERO` still goes through the event queue.** It means "at this instant", not "immediately". See
  [Simulator](../simulator.md#order).
- **`Display` stops at seconds**: an hour is `3600.000s`.
- **`MAX` is about 10^19 years**, but adding anything to it panics. Don't use it for "never"; leave the event out.
