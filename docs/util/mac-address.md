# MacAddress

A link's hardware address, stored as 6 bytes in network order. In `address.rs`.

```rust
let mac = MacAddress::new([0x02, 0, 0, 0, 0, 0x01]);
```

| Function       | Does                                      |
| -------------- | ----------------------------------------- |
| `new([u8; 6])` | build one                                 |
| `octets()`     | the 6 bytes, as they go into a header     |
| `BROADCAST`    | `ff:ff:ff:ff:ff:ff`, everyone on the link |
| `Display`      | `02:00:00:00:00:01`                       |

For made-up addresses, start with `0x02`. That marks them as locally assigned, so they can't be a real vendor's.

## It names links

Besides being in Ethernet and ARP headers, a MAC address says which link is meant inside the simulator. Impls never see a
`LinkLayerId`:

- a network impl names the link to send on: `NetworkLayerOutput::ToLink(event, mac)`
- a physical impl names the link that receives: `PhysicalLayerOutput::ToDevice(mac, event)`

So the MAC addresses on one node must differ, and so must those on one channel. Nothing checks this yet.

## Gaps

- It can't be parsed from `"02:00:00:00:00:01"`.
- There is no `is_broadcast` or `is_multicast`. Compare with `BROADCAST`.
