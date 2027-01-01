# NetworkLayerProtocol

Which network layer is meant. In `protocols.rs`.

```rust
pub enum NetworkLayerProtocol {
    Ipv4,
    Ipv6,
    Arp,
}
```

ARP is in here because it sits directly on a link, with its own EtherType. Each variant is its own `NetworkLayer` on a
node, see [Network layer](../network-layer.md). ICMP isn't one: it travels inside IP.

## Where it is used

| Where                                              | For                                                  |
| -------------------------------------------------- | ---------------------------------------------------- |
| `NetworkLayerImpl::protocol()`                     | an impl says what it is                              |
| `Node::network_id_from_protocol` in `simwork-core` | finds the layer; a node has at most one per protocol |
| `TranCtx::has_network(protocol)` in `simwork-core` | whether the node has that layer                      |
| `NetworkToLink::Send`                              | tells the link which EtherType to write              |
| `EtherType::from(protocol)` in `simwork-packet`    | that number                                          |

It has no functions of its own. `IpAddress::network_layer_protocol()` gives the protocol for an
[`IpAddress`](ip-address.md), and `Node::network_id_from_ip_addr` the layer.
