# IpAddress

An IPv4 or an IPv6 address. In `address.rs`.

```rust
pub enum IpAddress {
    Ipv4(Ipv4Address),
    Ipv6(Ipv6Address),
}
```

It holds an [`Ipv4Address`](ipv4-address.md) or an [`Ipv6Address`](ipv6-address.md).

| Function                   | Does                                                          |
| -------------------------- | ------------------------------------------------------------- |
| `is_ipv4()`, `is_ipv6()`   | which one it is                                               |
| `is_unspecified()`         | whether it is `0.0.0.0` or `::`                               |
| `as_unspecified()`         | `0.0.0.0` or `::`, whichever has the same version             |
| `a.conflicts_with(b)`      | whether two binds on the same port can't have these addresses |
| `a.can_accept(b)`          | whether a bind on `a` takes a packet sent to `b`              |
| `network_layer_protocol()` | `NetworkLayerProtocol::Ipv4` or `Ipv6`                        |
| `Display`                  | `10.0.0.1` or `fd00::1`                                       |

## Matching

| `a`        | `b`        | `a.conflicts_with(b)` | `a.can_accept(b)` |
| ---------- | ---------- | --------------------- | ----------------- |
| `10.0.0.1` | `10.0.0.1` | yes                   | yes               |
| `10.0.0.1` | `10.0.0.2` | no                    | no                |
| `0.0.0.0`  | `10.0.0.1` | yes                   | yes               |
| `10.0.0.1` | `0.0.0.0`  | yes                   | **no**            |
| `::`       | `10.0.0.1` | no                    | no                |
| `::`       | `0.0.0.0`  | no                    | no                |

- **`conflicts_with` works both ways**, `can_accept` doesn't. The bind's address goes first: `bind_ip.can_accept(packet_dest)`.
- **Never across versions.** A server that wants IPv4 and IPv6 makes two binds.
- **They only look at the address.** Compare the [`Port`](port.md) as well.

These are meant for transport impls, in `on_bind_request` and when looking for the bind a packet belongs to. Nothing calls them yet.

## `IpPair`

The two addresses of a packet, seen from one machine. Both fields are public:

| Field    | Is                                                   |
| -------- | ---------------------------------------------------- |
| `local`  | our own address, for sent and received packets alike |
| `remote` | the other side's address                             |

Nothing checks that both have the same version. See [Network layer](../network-layer.md#ippair) for how it is used.

## Good to know

- All IPv4 addresses sort before all IPv6 ones.
- `network_layer_protocol()` only says which protocol fits. `Node::network_id_from_ip_addr` in `simwork-core` finds the
  layer itself.
