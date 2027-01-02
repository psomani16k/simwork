# Network layer

What `NetworkLayer` does with each event, how packets travel between it and the transport layer, and what is
still missing.

For the layer above, see [Transport layer](transport-layer.md). Packets to and from a link are explained in
[Link and physical layers](link-layer.md#packets-between-network-and-link).

Describes the working tree on 2027-01-02. Outcomes marked "run" were checked in a scratch copy with test impls, the
rest is traced from the source.

| Mark | Meaning               |
| ---- | --------------------- |
| ✅   | works                 |
| ⚠️   | easy to miss          |
| 💥   | panics                |
| ❌   | missing               |
| 💬   | proposed, not decided |

All paths are under `crates/simwork-core/src/`.

## Overview

- Each `NetworkLayer` is one protocol on one node: IPv4, IPv6 or ARP. This matches `TransportLayer`.
- `Node` ties a machine's layers together. Wrappers hold a `NodeId` and find their neighbours through `Node`, not
  through maps of their own.
- ARP is a network layer because it arrives like one: the link reads the EtherType and hands the packet to the
  matching protocol. It has no transport above it.

```mermaid
flowchart TB
    subgraph Node
        TCP & UDP <-->|packets| IPv4 & IPv6
        IPv4 <-.->|NetworkToNetwork ❌| ARP
        IPv4 & IPv6 & ARP <-->|packets| Link
    end
    Link -.-|❌| Channel[Physical channel]
```

Solid lines work today.

## Events coming in

| Event                  | Calls                      | Status                                  |
| ---------------------- | -------------------------- | --------------------------------------- |
| `FromTransport(Send)`  | `on_packet_from_transport` | ✅ run                                  |
| `FromTransport(Error)` | `on_error_from_transport`  | handled, but nothing can send it yet ❌ |
| `FromLink(Data)`       | `on_packet_from_link`      | ✅ run                                  |
| `FromLink(Error)`      | `on_error_from_link`       | `LinkToNetworkErr` has no variants yet  |
| `FromSelf(Callback)`   | `on_callback`              | ✅ run; the callback is forgotten first |
| `FromNetwork(..)`      | nothing yet                | `NetworkToNetwork` has no variants yet  |

Every method returns a list of `(Duration, NetworkLayerOutput)`.

## Outputs going out

| Output                           | Goes to                                         | Status |
| -------------------------------- | ----------------------------------------------- | ------ |
| `ToSelf(Callback(id))`           | this layer, after the delay                     | ✅ run |
| `ToTransport(message, protocol)` | the node's transport for that protocol          | ✅ run |
| `ToNetwork(message, protocol)`   | the node's network layer for that protocol      | ✅     |
| `ToLink(message, mac)`           | the link with that MAC, which is one of our own | ✅ run |

An impl names a protocol or one of its links' MAC addresses, never a layer id. The wrapper finds the layer through
`Node`.

## Packets between transport and network

A packet goes down with the transport's request and comes up after the network layer has read its header:

```mermaid
sequenceDiagram
    participant TI as TransportLayerImpl
    participant TL as TransportLayer
    participant NL as NetworkLayer
    participant NI as NetworkLayerImpl

    Note over TI,NI: down
    TI->>TI: ctx.send_to_network_for_conn(packet, conn)
    Note over TI: checks that the network layer exists
    TI-->>TL: ToNetwork(Send(packet, ips, proto))
    TL->>NL: FromTransport(Send)
    NL->>NI: on_packet_from_transport(ctx, packet, ips, proto)

    Note over TI,NI: up
    NI->>NI: ctx.send_to_transport(packet, ips, proto)
    Note over NI: checks that the transport exists
    NI-->>NL: ToTransport(Data(packet, ips), proto)
    NL->>TL: FromNetwork(Data)
    TL->>TI: on_receive(ctx, ips, packet)
```

### `IpPair`

Both directions carry the two addresses:

```rust
// simwork-util, address.rs
pub struct IpPair {
    pub local: IpAddress,     // this node's address
    pub remote: IpAddress,    // the other side's address
}
```

**`local` is always our own address**, for sent and received packets alike. So going up, `local` is the packet's
destination. A transport can answer with the pair it received, without swapping anything.

Why does the transport send `local` too, and not only the destination?

- **The checksum needs it.** TCP and UDP checksums cover both addresses. If the network layer then used another source,
  the receiver would drop the packet.
- **A server has to answer from the address it was asked on.** A node can have several, and only the transport knows
  which one this connection uses.
- **It must not change during a connection.** The best route can change, but the other side knows the connection by our
  address.

The network layer still decides the address in the first place, once per connection. See
[Where `local` comes from](#where-local-comes-from).

### Sending a packet

The context has the only functions that create these messages:

| Function                                           | On        | Use it for                                          |
| -------------------------------------------------- | --------- | --------------------------------------------------- |
| `send_to_network_for_conn(packet, conn)`           | `TranCtx` | a packet on a connection; takes the rest from there |
| `send_to_network_with_ip_pair(packet, ips, proto)` | `TranCtx` | a packet without a connection, such as a TCP reset  |
| `send_to_transport(packet, ips, proto)`            | `NetCtx`  | a received packet                                   |

`proto` is the transport protocol. Going down, IPv4 and IPv6 write it into their header. Going up, it says who gets the
packet.

All three return a `Result`:

- **`Ok(output)`**: return it from the callback, with a delay.
- **`Err(packet)`**: the node has no such layer. Nothing was sent and you get the packet back.

```rust
match ctx.send_to_transport(packet, ips, proto) {
    Ok(output) => vec![(Duration::ZERO, output)],
    Err(packet) => self.protocol_unreachable(ctx, packet),    // the impl's own function
}
```

The answer comes at once because a node's layers don't change while it runs. An error event would arrive later, when the
impl has already moved on. Giving the packet back matters for IP: an ICMP error quotes the packet that caused it.

`has_network(protocol)` and `has_transport(protocol)` only do the check.

The transport wrapper also asserts that `proto` is the protocol of the impl that sends. Otherwise a UDP packet could go
out labelled as TCP, and only fail on the receiving machine.

### Only the core creates them

`TransportToNetworkSend` and `NetworkToTransportSend` have fields that are private to the crate, so an impl can't build
one and skip the check. That is why the wrappers may use `expect` when they look the layer up again: a miss there is a
bug in the core. An app's [`Send`](send-lifecycle.md#only-the-core-creates-a-send) works the same way.

### Outcomes

| Condition                                                     | Result                                                     | Status            |
| ------------------------------------------------------------- | ---------------------------------------------------------- | ----------------- |
| transport sends on a connection                               | `on_packet_from_transport` with its addresses              | ✅ run            |
| transport sends with an `IpPair`                              | the same                                                   | ✅ run            |
| network layer sends up                                        | `on_receive` with the same addresses                       | ✅ run            |
| node has no network layer for the remote address              | `Err(packet)`                                              | ✅ run            |
| node has no transport for the protocol                        | `Err(packet)`                                              | ✅ run            |
| `local` is IPv6 and `remote` is IPv4, or the other way around | not noticed; `remote` decides which layer gets it          | ⚠️ run            |
| `send_to_network_for_conn` on a connection that is forgotten  | panics, like every [lookup](context.md#lookups-that-panic) | 💥 run            |
| transport returns `ToNetwork(Error(..))`                      | `todo!()`                                                  | 💥 run            |
| transport sends with another protocol than its own            | `Tried to send as another transport protocol`              | 💥 by design, run |

## What an impl must do

| Method                     | Must                                                                                                              |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `protocol`                 | return the protocol it implements                                                                                 |
| `on_packet_from_transport` | put its header around the packet, with `ips.local` as the source, and send it to the next hop with `send_to_link` |
| `on_packet_from_link`      | read its own header, then pass the packet up, forward it or drop it; `macs` says which link it came in on         |
| `on_error_from_transport`  | tell the sender, with an ICMP message                                                                             |
| `on_error_from_link`       | nothing to handle yet                                                                                             |
| `on_callback`              | ignore ids it doesn't know                                                                                        |

A received packet keeps all its headers, see [Packets](packets.md).

Timers work as in the other layers, see [Callback lifecycle](callback-lifecycle.md).

## Errors

The path for errors exists in both directions, but it doesn't carry anything yet:

| Direction | Message                                            | Missing                                                |
| --------- | -------------------------------------------------- | ------------------------------------------------------ |
| down      | `TransportToNetwork::Error(PortUnreachable(..))`   | sending it is `todo!()` in `TransportLayer::sim_event` |
| up        | `NetworkToTransport::Error(NetworkToTransportErr)` | the enum has no variants                               |

Planned: 💬

- **Down:** `PortUnreachable` carries the packet and its `IpPair` instead of two endpoints.
- **Up:** the reason, the `IpPair` and the first 8 bytes of the lost packet. Those hold both ports, which is how a
  transport finds the connection. It ignores an error that fits none of them.

A missing layer needs no event, see [Sending a packet](#sending-a-packet).

## Not built yet

### Where `local` comes from

Both `new_connection` methods stop at `local: todo!()`. The plan: 💬

| Connection | `local` is                                                                               |
| ---------- | ---------------------------------------------------------------------------------------- |
| accepted   | `ips.local` of the packet that opened it                                                 |
| connecting | the bind's address, or the network layer's choice for this remote if that is unspecified |

The network layer is asked once per connection, through the context and without an event. If it has no route, the app
should get `NetworkUnreachable`. `new_connection` can't report that today.

### Addresses, routes and neighbours

`NetworkLayerContext` only holds the `NodeId` today. The tables are postponed until the network protocols are written:

| Table          | Answers                                   | Who asks                                       | Lives in        |
| -------------- | ----------------------------------------- | ---------------------------------------------- | --------------- |
| **Addresses**  | is this address mine, and on which link?  | transport when binding, IP when receiving, ARP | the context 💬  |
| **Routes**     | which link, and who gets the packet next? | IP when sending; transport, for `local`        | open, see below |
| **Neighbours** | which MAC does the next hop have?         | IPv4 only, for its own table                   | the impl        |

- An address needs its prefix length: `10.0.0.5/24` also says that `10.0.0.0/24` is on the same link.
- For routes the longest matching prefix wins, so a default route is just a prefix of length 0.

**Open: where routes live.** The transport can only reach the context, and `local` at `Connect` depends on the route:

| Routes in                       | For                                     | Against                                      |
| ------------------------------- | --------------------------------------- | -------------------------------------------- |
| the impl                        | every impl can route its own way        | `local` has to be guessed from the addresses |
| the context                     | `local` is exact, "no route" is instant | one way of routing for everyone              |
| a routing trait, in the context | both                                    | one more trait to design                     |

### Between network protocols

IPv4 needs a MAC address before it can send, and ARP finds it. Decided so far:

- **IPv4 owns the table** of known addresses, the packets that wait for an answer, and the retries. If the table were
  shared, new packets could overtake the waiting ones.
- **They talk through `NetworkToNetwork`.** The wrapper already delivers it, but what the messages are is still open.
- **Only the core will create those messages**, like the ones to and from the transport.
- IPv6 doesn't use ARP. It finds its neighbours itself.

## Order of work

1. **Link and physical layer**, see [what is missing](link-layer.md#link-and-physical-layer).
2. **IPv4**, with addresses and routes, then `local` in both `new_connection` methods.
3. **Errors** between transport and network.
4. **`NetworkToNetwork`**, then ARP.

`DemuxNode` in `simwork-network` is no longer needed: each protocol implements `NetworkLayerImpl` itself.
