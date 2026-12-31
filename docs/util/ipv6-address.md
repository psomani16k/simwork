# Ipv6Address

An IPv6 address, stored as 16 bytes in network order. In `address.rs`. Not the one from `std`.

```rust
let mut octets = [0; 16];
octets[..2].copy_from_slice(&[0xfd, 0x00]);
octets[15] = 1;
let ip = Ipv6Address::new(octets);   // fd00::1
```

| Function           | Does                                   |
| ------------------ | -------------------------------------- |
| `new([u8; 16])`    | build one                              |
| `octets()`         | the 16 bytes, as they go into a header |
| `UNSPECIFIED`      | `::`, any local IPv6 address           |
| `is_unspecified()` | whether it is `::`                     |
| `Display`          | `fd00::1`, shortened as usual          |

Most code should take an [`IpAddress`](ip-address.md) and work for both versions. `Ipv6Address` is for what only exists in
IPv6, such as `Ipv6Header`.

`UNSPECIFIED` covers IPv6 only. Unlike on Linux by default, a bind to `::` doesn't take IPv4 traffic, see
[`IpAddress`](ip-address.md#matching).

## Gaps

- It can't be parsed from `"fd00::1"`.
- Nothing tells link-local (`fe80::/10`) or multicast (`ff00::/8`) addresses apart. Neighbour discovery needs both.
