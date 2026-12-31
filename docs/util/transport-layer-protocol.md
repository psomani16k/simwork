# TransportLayerProtocol

Which transport is meant, without a port number. In `protocols.rs`.

```rust
pub enum TransportLayerProtocol {
    Tcp,
    Udp,
}
```

It follows from an [`Endpoint`](endpoint.md):

```rust
TransportLayerProtocol::from(Endpoint::unspecified_tcp_v4())   // Tcp
```

There is no conversion from a [`Port`](port.md) alone.

## Where it is used

| Where                                                | For                                                  |
| ---------------------------------------------------- | ---------------------------------------------------- |
| `TransportLayerImpl::protocol()`                     | an impl says what it is                              |
| `Node::transport_id_from_protocol` in `simwork-core` | finds the layer; a node has at most one per protocol |
| `NetworkLayerOutput::ToTransport(event, protocol)`   | the network layer says who gets a packet             |
| `IpProtocol::from(protocol)` in `simwork-packet`     | the number in the IP header                          |

Apps don't need it: they choose a protocol through the port, and the flow is the same for both.
