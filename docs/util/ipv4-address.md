# Ipv4Address

An IPv4 address, stored as 4 bytes in network order. In `address.rs`. Not the one from `std`.

```rust
let ip = Ipv4Address::new([10, 0, 0, 1]);
let any: IpAddress = IpAddress::Ipv4(Ipv4Address::UNSPECIFIED);
```

| Function           | Does                                  |
| ------------------ | ------------------------------------- |
| `new([u8; 4])`     | build one                             |
| `octets()`         | the 4 bytes, as they go into a header |
| `UNSPECIFIED`      | `0.0.0.0`: any local address          |
| `is_unspecified()` | whether it is `0.0.0.0`               |
| `Display`          | `10.0.0.1`                            |

Most code should take an [`IpAddress`](ip-address.md) and work for both versions. `Ipv4Address` is for what only exists in
IPv4: `Ipv4Header` and `ArpHeader`.

`UNSPECIFIED` is for binding only. A packet can't be sent from or to it, and `UdpHeader::new` and `TcpHeader::new` panic if
they get it.

## Gaps

- It can't be parsed from `"10.0.0.1"`.
- Nothing tells loopback, multicast or broadcast addresses apart, and there are no prefixes such as `10.0.0.0/24`. The
  network layer needs both, see [Network layer](../network-layer.md).
