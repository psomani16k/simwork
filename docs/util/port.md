# Port

A TCP or UDP port. In `address.rs`.

```rust
pub enum Port {
    Tcp(u16),
    Udp(u16),
}
```

| Function               | Does                    |
| ---------------------- | ----------------------- |
| `raw_port()`           | the number              |
| `is_tcp()`, `is_udp()` | which one it is         |
| `is_unspecified()`     | whether the number is 0 |

## Good to know

- **The protocol is part of the port.** `Port::Tcp(80) != Port::Udp(80)`, as on a real host, where both can be in use at
  once. Comparing `raw_port()` loses that.
- **That is how an app chooses its transport.** It binds an [`Endpoint`](endpoint.md) with a `Port::Tcp(..)` or
  `Port::Udp(..)`, and `Node::transport_id_from_port` in `simwork-core` finds the layer. There is no other setting.
- **Port 0 means "choose one for me"** when binding. The transport impl picks a free port, and the app gets it in
  `on_bound`, see [Bind lifecycle](../endpoint-bind-lifecycle.md).
- **Sorting** puts all TCP ports before all UDP ports.
