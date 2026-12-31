# Bandwidth

A data rate, stored in **bits per second** as a `u64`. In `bandwidth.rs`. The physical layer uses it to work out how long
a frame occupies the channel.

```rust
let link = Bandwidth::from_giga_bits_per_sec(1);
Size::from_bytes(1500) / link        // Duration::us(12)
link * Duration::us(12)              // Size::from_bytes(1500)
link.to_string()                     // "1.000Gbps"
```

## API

Constructors and conversions follow one pattern:

| Pattern                                           | Factor | Note                      |
| ------------------------------------------------- | ------ | ------------------------- |
| `from_bits_per_sec`, `from_bytes_per_sec`         |        | take a `u64`              |
| `from_{kilo,mega,giga,tera}_{bits,bytes}_per_sec` | 1000   | take a `u32`              |
| `from_{kibi,mebi,gibi,tebi}_{bits,bytes}_per_sec` | 1024   | take a `u32`              |
| `as_..`, with the same names                      |        | a `u64`, rounded down     |
| `as_{mega,giga}_bits_per_sec_f64`                 |        | with decimals, for output |

Link speeds use the factor 1000: "1 Gbit/s" is `from_giga_bits_per_sec(1)`.

| Function                                                | Does                                                      |
| ------------------------------------------------------- | --------------------------------------------------------- |
| `ZERO`, `MAX`, `is_zero`                                | `ZERO` is also the default                                |
| `transmission_time(bits)`                               | how long sending takes; `None` at zero bandwidth          |
| `transmission_time_bytes(bytes)`                        | the same; also `None` if `bytes` doesn't fit as bits      |
| `bits_in(duration)`, `bytes_in(duration)`               | how much gets through, a `u128`; `None` if it doesn't fit |
| `unchecked_..` of these four                            | panics instead of `None`                                  |
| `checked_{add,sub,mul,div}`, `saturating_{add,sub,mul}` | arithmetic without panics                                 |
| `scale`                                                 | multiply by an `f64`, such as `link.scale(0.9)`           |

| Operator                        | Gives                                       |
| ------------------------------- | ------------------------------------------- |
| `Bandwidth + Bandwidth`, `-`    | `Bandwidth`; also `+=` and `-=`             |
| `Bandwidth * u64`, either order | `Bandwidth`                                 |
| `Bandwidth * Duration`          | [`Size`](size.md); panics if it doesn't fit |
| `Bandwidth / u64`               | `Bandwidth`                                 |
| `Bandwidth / Bandwidth`         | `u64`: how often it fits, rounded down      |
| `iter.sum()`                    | `Bandwidth`                                 |

Overflow, rounding and `scale` work as described in [Rules they share](README.md#rules-they-share).

## Good to know

- **Prefer `size / bandwidth`** to `transmission_time(bits)`: a plain number doesn't say whether it is bits or bytes.
- **Zero bandwidth never finishes sending**, so `size / Bandwidth::ZERO` panics. If a link can be down, check `is_zero` or use `transmission_time`.
- **Rounding can lose a bit.** One bit at 3 bit/s takes 333.333.. ms, rounded down. In that time the link carries 0 whole
  bits, so converting back and forth isn't exact.
- **Very large constructors panic**, with the same limits as for [`Size`](size.md#good-to-know). `from_bytes_per_sec` takes a
  `u64`, so it can overflow too.
