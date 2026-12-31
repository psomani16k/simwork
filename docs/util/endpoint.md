# Endpoint

An IP address and a port: one end of a connection. In `address.rs`.

```rust
let server = Endpoint::new(IpAddress::Ipv4(Ipv4Address::new([10, 0, 0, 2])), Port::Tcp(80));
```

| Function                                       | Does                             |
| ---------------------------------------------- | -------------------------------- |
| `new(ip, port)`                                | build one                        |
| `ip()`                                         | the [`IpAddress`](ip-address.md) |
| `port()`                                       | the [`Port`](port.md)            |
| `unspecified_tcp_v4()`, `unspecified_udp_v4()` | `0.0.0.0`, port 0                |
| `unspecified_tcp_v6()`, `unspecified_udp_v6()` | `::`, port 0                     |

Binding to an unspecified endpoint means "any address, any free port". That is what a client usually wants.

## Good to know

- **It says who, not how.** This is all an application knows about a peer. MAC addresses, routes and links stay below it.
- **It also says which protocol**, through the port: `TransportLayerProtocol::from(endpoint)`, see
  [`TransportLayerProtocol`](transport-layer-protocol.md).
- **Two endpoints of one connection must match**, both in IP version and in TCP or UDP. `Endpoint` can't check that.
  `UdpHeader::new` and `TcpHeader::new` panic if they don't.
- **`==` is exact.** `0.0.0.0:80` and `10.0.0.1:80` aren't equal, but they do conflict. For binds, use
  [`IpAddress::conflicts_with`](ip-address.md#matching) and compare the ports.
