# Network layer

How the network layer is structured, how it talks to its neighbours, and how network protocols talk to
each other.

For the layers above it, start with the [README](README.md).

This is mostly a design: very little of it is written yet. State of the working tree on 2026-12-31.

| Mark | Meaning               |
| ---- | --------------------- |
| ✅   | written               |
| ❌   | missing               |
| 💬   | proposed, not decided |

All paths are under `crates/simwork-core/src/`.

## Structure

- Each `NetworkLayer` is one protocol: IPv4, IPv6 or ARP. This matches `TransportLayer`.
- `Node` ties a machine's layers together. Wrappers hold a `NodeId` and find their neighbours through
  `Node`, not through maps of their own.
- ARP is a network layer because it arrives like one: the link reads the EtherType and hands the packet
  to the matching protocol. It has no transport above it.

```mermaid
flowchart TB
    subgraph Node
        TCP & UDP --- IPv4 & IPv6
        IPv4 <-->|NetworkToNetwork| ARP
        IPv4 & IPv6 & ARP --- Link
    end
    Link --- Channel[Physical channel]
```

## Finding the next layer

| Hop                 | Lookup on `Node`                       | Status                                                              |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------- |
| transport → network | `network_id_from_ip_addr(remote)`      | lookup ✅, `ToNetwork` arm ❌                                       |
| network → transport | `transport_id_from_protocol(protocol)` | lookup ✅, `sim_event` ❌                                           |
| network → network   | `network_id_from_protocol(protocol)`   | lookup ✅, `NetworkToNetwork` is empty ❌                           |
| network → link      | by MAC                                 | ❌ `Node.links` is a plain set                                      |
| link → network      | `network_id_from_protocol(protocol)`   | lookup ✅, `LinkLayerOutput::ToNetwork` doesn't carry a protocol ❌ |
| link → physical     | none                                   | ❌ `LinkLayer` no longer holds its channel or its MAC               |

`sim_event` is `todo!()` in the network, link and physical wrappers.

If a target is missing:

- **Unknown transport:** drop the packet. Anyone can send UDP to a node that only has TCP.
- **Unknown MAC:** panic. The impl named a link that doesn't exist. 💬

## Transport and network

| Direction | Message                                           | Status                                  |
| --------- | ------------------------------------------------- | --------------------------------------- |
| down      | `TransportToNetwork::Send(packet, remote)`        | needs `local` too 💬                    |
| down      | `TransportToNetwork::Error(PortUnreachable(..))`  | ❌ `todo!()`, part of the error work    |
| up        | `NetworkToTransport::Data(packet, local, remote)` | variant ✅, `handle_event_from_node` ❌ |

`Send` needs `local` because TCP and UDP checksums cover both IP addresses. If the network layer chose a
different source than the transport used, the receiver would drop the packet.

### Where a connection's `local` comes from 💬

| Connection | Set when                                | Source                                                  |
| ---------- | --------------------------------------- | ------------------------------------------------------- |
| accepted   | `TranCtx::new_connection`               | the packet's destination address                        |
| connecting | the transport wrapper handles `Connect` | the bind's IP, or a route lookup if that is unspecified |

With no route, the wrapper can reply `NetworkUnreachable(conn)`. `new_connection` has no way to report
that.

## Data

`NetworkLayerContext` is empty today. Each protocol's context would hold its own: 💬

- **Interfaces:** IP address, prefix length, and the MAC of the link it is on.
- **Routes:** destination prefix, optional gateway, and the interface to use. The longest matching prefix
  wins, so a default route is just a prefix of length 0.

It belongs in the context, not in the impl, because others read it too:

| Reader              | Question                                       |
| ------------------- | ---------------------------------------------- |
| transport `bind`    | is this address mine?                          |
| transport `Connect` | which of my addresses reaches this remote?     |
| ARP                 | is someone asking for one of IPv4's addresses? |

## Between network protocols

IPv4 needs a MAC address before it can send, and ARP is a separate layer that finds it. The work is
split in two: 💬

> **Changed on 2026-12-31:** IPv4 owns the IP → MAC table, the waiting packets and the retries, not `Node` and
> ARP. A shared table would let new packets overtake waiting ones. The rest of this section is the older
> version. See "Finding neighbours" in `temp-transport-network-design.md`.

- **Known addresses** are in an IP → MAC table on `Node`. ARP writes it and IPv4 reads it, with no events.
- **Unknown addresses** go through events, because resolving one takes a real round trip.

```rust
pub enum NetworkToNetwork {
    /// (target, our address, MAC of the link to ask on)
    Resolve(IpAddress, IpAddress, MacAddress),
    /// reply to `Resolve`; (target, its MAC)
    Resolved(IpAddress, MacAddress),
    /// reply to `Resolve`; nobody answered
    ResolveFailed(IpAddress),
}

NetworkLayerOutput::ToNetwork(NetworkToNetwork, NetworkLayerProtocol)  // who to send to
NetworkEvent::FromNetwork(NetworkLayerProtocol, NetworkToNetwork)      // who sent it
```

### Sending to an unknown neighbour

```mermaid
sequenceDiagram
    participant IP as IPv4
    participant Node as Node (IP to MAC table)
    participant ARP
    participant Link

    IP->>Node: look up next hop
    Node-->>IP: not found
    Note over IP: hold the packet
    IP->>ARP: Resolve(next hop, local, link)
    ARP->>Link: broadcast request
    alt a neighbour answers
        Link-->>ARP: reply
        ARP->>Node: store IP and MAC
        ARP->>IP: Resolved(next hop, MAC)
        IP->>Link: send the held packet
    else retries run out
        ARP->>IP: ResolveFailed(next hop)
        Note over IP: drop the packet
    end
```

If the table already has the address, IPv4 sends straight to the link.

### Rules

- IPv4 holds the waiting packets, not ARP.
- Several packets for one address send a single `Resolve`.
- If the node has no ARP, the wrapper answers `ResolveFailed`.
- ARP needs timers to retry, so the network layer needs callbacks. `NetworkToSelf::Callback` exists, but
  handling it is `todo!()`.
- IPv6 doesn't use ARP. It finds neighbours itself and writes to the same table.

## Order of work

1. **Structure:** `node_id` in the network and link wrappers ✅, `sim_event` in all three wrappers,
   links by MAC in `Node`, a protocol on `LinkLayerOutput::ToNetwork`, `protocol()` on
   `NetworkLayerImpl` ✅.
2. **Transport and network:** interfaces and routes, `local` on `Send`, `handle_event_from_node`, and
   `local` in both `new_connection`s.
3. **Network layer callbacks:** the event ✅, handling it, and cancelling.
4. **`NetworkToNetwork`**, then ARP itself.

Steps 2 and 3 only depend on step 1, so they can go in either order. `DemuxNode` in `simwork-network` is
no longer needed: each protocol implements `NetworkLayerImpl` itself.

## Open questions

- How does a `LinkLayer` find its channel? A channel connects links on different nodes, so it doesn't
  belong to a `Node`. `LinkLayerContext` could hold both the channel and the link's MAC.
