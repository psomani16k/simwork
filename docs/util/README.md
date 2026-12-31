# simwork-util

The basic types every other crate uses: time, amounts of data, addresses, protocols and ids. It depends on nothing, not
even another simwork crate.

These docs describe the working tree on 2026-12-31. The examples and panics were run against the public API. All paths
are under `crates/simwork-util/src/`.

| Type                                                    | Is                                         | File           |
| ------------------------------------------------------- | ------------------------------------------ | -------------- |
| [`Duration`](duration.md)                               | a length of time                           | `duration.rs`  |
| [`SimTime`](sim-time.md)                                | a point in simulated time                  | `time.rs`      |
| [`Size`](size.md)                                       | an amount of data; also the `SizeOf` trait | `size.rs`      |
| [`Bandwidth`](bandwidth.md)                             | data per second                            | `bandwidth.rs` |
| [`Ipv4Address`](ipv4-address.md)                        | 4 bytes                                    | `address.rs`   |
| [`Ipv6Address`](ipv6-address.md)                        | 16 bytes                                   | `address.rs`   |
| [`IpAddress`](ip-address.md)                            | either of the two                          | `address.rs`   |
| [`MacAddress`](mac-address.md)                          | 6 bytes, names a link                      | `address.rs`   |
| [`Port`](port.md)                                       | a TCP or UDP port                          | `address.rs`   |
| [`Endpoint`](endpoint.md)                               | IP address and port                        | `address.rs`   |
| [`TransportLayerProtocol`](transport-layer-protocol.md) | TCP or UDP                                 | `protocols.rs` |
| [`NetworkLayerProtocol`](network-layer-protocol.md)     | IPv4, IPv6 or ARP                          | `protocols.rs` |
| [`IdGenerator`](id-generator.md)                        | hands out unique ids; also `Id`            | `id.rs`        |

All of them except `IdGenerator` are small `Copy` values.

## The four quantities

`Duration`, `SimTime`, `Size` and `Bandwidth` are separate types around one integer, so mixing them up doesn't compile.
The operators between them give the type you would expect:

```mermaid
flowchart LR
    S[Size] -->|"/ Bandwidth"| D[Duration]
    B[Bandwidth] -->|"* Duration"| S
    D -->|"added to SimTime"| T[SimTime]
    T -->|"- SimTime"| D
```

```rust
// when does a frame that starts now arrive?
let arrival = ctx.now() + packet.size() / bandwidth + propagation_delay;
```

| Type        | Stored as              |
| ----------- | ---------------------- |
| `Duration`  | picoseconds, `u128`    |
| `SimTime`   | picoseconds, `u128`    |
| `Size`      | bits, `u64`            |
| `Bandwidth` | bits per second, `u64` |

A bit takes 1000 ps at 1 Gbit/s but only 2.5 ps at 400 Gbit/s, so nanoseconds would be too coarse.

### Rules they share

**Operators panic when the result doesn't fit**: below zero, above the maximum, or a division by zero. That is also true
in release builds, because the workspace sets `overflow-checks = true`. A wrong time would otherwise spread through the
simulation unnoticed.

If that can happen in normal use, pick another variant:

| Variant        | Doesn't fit                     |
| -------------- | ------------------------------- |
| `a - b`        | panics                          |
| `checked_*`    | `None`                          |
| `saturating_*` | stops at zero or at the maximum |

Which operations exist differs a little per type, see their docs.

**Everything rounds down.** `as_*` conversions, divisions and transmission times all cut off the rest:

```rust
Duration::ns(1500).as_us()       // 1
Size::from_bits(15).as_bytes()   // 1
```

Do the arithmetic on the types themselves and convert only at the end.

**`scale(factor)`** multiplies by an `f64`, for example `delay.scale(0.5)`. `Duration`, `Size` and `Bandwidth` have it.

- It panics if the factor is negative, NaN or infinite.
- Unlike `*`, it stops at the maximum when the result is too large.
- An `f64` is exact up to about 9 * 10^15. Use `*` and `/` when the result has to be exact.

**`Display` chooses the unit**, with three decimals: `1.500us`, `12.000kb`, `1.000Gbps`. `{:#}` on a `Size` gives the exact number of bits, `12000 bits`. `Debug` shows the raw number, such
as `Duration(1500000)`.
