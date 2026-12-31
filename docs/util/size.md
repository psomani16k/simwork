# Size

An amount of data, stored in **bits** as a `u64`. In `size.rs`, together with the `SizeOf` trait.

```rust
let mtu = Size::from_bytes(1500);
mtu.as_bits()                        // 12000
mtu / Bandwidth::from_giga_bits_per_sec(1)   // Duration::us(12)
mtu.to_string()                      // "12.000kb", bits
```

## API

Constructors and conversions follow one pattern:

| Pattern                                               | Factor | Example                                |
| ----------------------------------------------------- | ------ | -------------------------------------- |
| `from_bits`, `from_bytes`                             |        | `Size::from_bytes(1500)`               |
| `from_{kilo,mega,giga,tera}_{bits,bytes}`             | 1000   | `Size::from_kilo_bytes(1)`: 1000 bytes |
| `from_{kibi,mebi,gibi,tebi}_{bits,bytes}`             | 1024   | `Size::from_kibi_bytes(1)`: 1024 bytes |
| `as_..`, with the same names                          |        | a `u64`, rounded down                  |
| `as_{mega,giga}_bits_f64`, `as_{mebi,gibi}_bytes_f64` |        | with decimals, for output              |

| Function                                                | Does                                                |
| ------------------------------------------------------- | --------------------------------------------------- |
| `ZERO`, `MAX`, `is_zero`                                | `ZERO` is also the default                          |
| `transmission_time(bandwidth)`                          | how long sending it takes; `None` at zero bandwidth |
| `unchecked_transmission_time(bandwidth)`                | the same, panics at zero bandwidth                  |
| `Size::carried_in(bandwidth, duration)`                 | how much gets through; `None` if it doesn't fit     |
| `Size::unchecked_carried_in(bandwidth, duration)`       | the same, panics if it doesn't fit                  |
| `checked_{add,sub,mul,div}`, `saturating_{add,sub,mul}` | arithmetic without panics                           |
| `scale`                                                 | multiply by an `f64`                                |

| Operator                   | Gives                                             |
| -------------------------- | ------------------------------------------------- |
| `Size + Size`, `-`         | `Size`; also `+=` and `-=`                        |
| `Size * u64`, either order | `Size`                                            |
| `Size / u64`               | `Size`                                            |
| `Size / Size`              | `u64`: how often it fits, rounded down            |
| `Size / Bandwidth`         | `Duration`, same as `unchecked_transmission_time` |
| `iter.sum()`               | `Size`                                            |

Overflow, rounding and `scale` work as described in [Rules they share](README.md#rules-they-share).

## SizeOf

```rust
pub trait SizeOf {
    fn size(&self) -> Size;
}
```

For anything with a size on the wire. `Packet`, `PacketData`, and every header and trailer implement it, see
[Packets](../packets.md). Import the trait to call `size()`.

## Good to know

- **`Display` shows bits**, never bytes, and rounds to three decimals: `Size::from_bytes(1500)` prints `12.000kb`. Use
  `{:#}` for the exact number, `12000 bits`, and `as_bytes()` for bytes.
- **How many segments does this need?** `/` rounds down, so 3000 bytes / 1460 bytes is 2, and 80 bytes are left over.
- **Very large constructors panic**, because the result has to fit in 2^64 bits, about 2.3 million terabytes. The largest
  arguments:

  | Constructor       | Largest argument |
  | ----------------- | ---------------- |
  | `from_tera_bits`  | 18,446,744       |
  | `from_tebi_bits`  | 16,777,215       |
  | `from_giga_bytes` | 2,305,843,009    |
  | `from_gibi_bytes` | 2,147,483,647    |
  | `from_tera_bytes` | 2,305,843        |
  | `from_tebi_bytes` | 2,097,151        |

  The others accept every `u32`.

- **`from_bits` takes a `u64`, the others a `u32`**, so a `usize` such as `data.len()` needs a cast.
