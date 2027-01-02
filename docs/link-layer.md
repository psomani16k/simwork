# Link and physical layers

What `LinkLayer` does with each event, how packets travel between it and the network layer, and how it will share a
channel with other machines.

For the layer above, see [Network layer](network-layer.md).

Describes the working tree on 2027-01-02. Outcomes marked "run" were checked in a scratch copy with test impls, the
rest is traced from the source.

| Mark | Meaning               |
| ---- | --------------------- |
| ✅   | works                 |
| 💥   | panics                |
| ❌   | missing               |
| 💬   | proposed, not decided |

All paths are under `crates/simwork-core/src/`.

## Overview

- Each `LinkLayer` is one network card on one node. A node can have several, and they serve all its network layers.
- Each `PhysicalLayer` is one channel, such as a cable. It connects links on different nodes, so it doesn't belong to a
  `Node`.
- **A link is named by its MAC address.** Impls never see a `LinkLayerId`; the wrapper finds it.

```mermaid
flowchart LR
    subgraph A[Node A]
        NA[NetworkLayer] <-->|packets| LA[LinkLayer]
    end
    subgraph B[Node B]
        LB[LinkLayer] <-->|packets| NB[NetworkLayer]
    end
    LA <-.->|❌| C[PhysicalLayer] <-.->|❌| LB
```

Solid lines work today.

## Events coming in

| Event                           | Calls                     | Status                                     |
| ------------------------------- | ------------------------- | ------------------------------------------ |
| `FromNetwork(Send)`             | `on_packet_from_network`  | ✅ run                                     |
| `FromSelf(Callback)`            | `on_callback`             | ✅ run; the callback is forgotten first    |
| `FromPhysical(Data)`            | `on_packet_from_physical` | handled ✅ run, but no channel sends it ❌ |
| `FromPhysical(ReadyToTransmit)` | `on_physical_free`        | the same                                   |
| `FromPhysical(ChannelBusy)`     | `on_physical_busy`        | the same                                   |

## Outputs going out

| Output                         | Goes to                                    | Status       |
| ------------------------------ | ------------------------------------------ | ------------ |
| `ToSelf(Callback(id))`         | this layer, after the delay                | ✅ run       |
| `ToNetwork(message, protocol)` | the node's network layer for that protocol | ✅ run       |
| `ToPhysical(Send(packet))`     | the link's channel                         | 💥 `todo!()` |

## Packets between network and link

```mermaid
sequenceDiagram
    participant NI as NetworkLayerImpl
    participant NL as NetworkLayer
    participant LL as LinkLayer
    participant LI as LinkLayerImpl

    Note over NI,LI: down
    NI->>NI: ctx.send_to_link(packet, macs, protocol)
    Note over NI: checks that the node has the link macs.local
    NI-->>NL: ToLink(Send(packet, protocol, dest_mac), macs.local)
    Note over NL: asserts that protocol is the impl's own
    NL->>LL: FromNetwork(Send)
    LL->>LI: on_packet_from_network(ctx, packet, protocol, dest_mac)

    Note over NI,LI: up
    LI->>LI: ctx.send_to_network(packet, source, protocol)
    Note over LI: checks that the network layer exists
    LI-->>LL: ToNetwork(Data(packet, macs), protocol)
    LL->>NL: FromLink(Data)
    NL->>NI: on_packet_from_link(ctx, packet, macs)
```

### `MacPair`

```rust
// simwork-util, address.rs
pub struct MacPair {
    pub local: MacAddress,     // our own link
    pub remote: MacAddress,    // the machine at the other end of this hop
}
```

`local` is always one of our own links, like in an [`IpPair`](network-layer.md#ippair):

|           | `local` is                    | `remote` is                                           |
| --------- | ----------------------------- | ----------------------------------------------------- |
| sending   | the link to send on           | the next hop, or `MacAddress::BROADCAST`              |
| receiving | the link the frame came in on | the sender, which is the source in the frame's header |

To answer on the same link, pass the pair you received to `send_to_link`. This also works for a broadcast (run): the
frame's destination is then `ff:ff:ff:ff:ff:ff`, but `local` is still our own MAC. `send_to_network` makes sure of that.
It only takes the sender's address and fills in `local` itself.

### Sending a packet

| Function                                    | On        | Gives `Err(packet)` if                       |
| ------------------------------------------- | --------- | -------------------------------------------- |
| `send_to_link(packet, macs, protocol)`      | `NetCtx`  | the node has no link `macs.local`            |
| `send_to_network(packet, source, protocol)` | `LinkCtx` | the node has no network layer for `protocol` |

They work like the functions between [transport and network](network-layer.md#sending-a-packet): `Ok(output)` has to be
returned from the callback, and `Err` means nothing was sent. `has_link(mac)` and `has_network(protocol)` only do the
check.

The two errors mean different things:

- **Going up, it is normal.** A node without IPv6 can receive an IPv6 frame. Drop it.
- **Going down, it is most likely a bug**, because a network layer only names its own links. Don't ignore it silently.

The messages have private fields, so an impl can't build one and skip the check.

### Outcomes

| Condition                                                        | Result                                               | Status            |
| ---------------------------------------------------------------- | ---------------------------------------------------- | ----------------- |
| network layer sends on its own link                              | `on_packet_from_network`                             | ✅ run            |
| link passes a frame up                                           | `on_packet_from_link`, with its own MAC as `local`   | ✅ run            |
| network layer answers with the same `macs`, also for a broadcast | the answer goes out on the link the packet came from | ✅ run            |
| `macs.local` is another node's link                              | `Err(packet)`                                        | ✅ run            |
| node has no network layer for the protocol                       | `Err(packet)`                                        | ✅ run            |
| network layer sends with another protocol than its own           | `Tried to send as another network protocol`          | 💥 by design, run |
| link returns `ToPhysical(..)`                                    | `todo!()`                                            | 💥 run            |

## What a link impl must do

| Method                    | Must                                                                                                    |
| ------------------------- | ------------------------------------------------------------------------------------------------------- |
| `on_packet_from_network`  | put its header around the packet, with `ctx.mac()` as the source; send it, or queue it while it is busy |
| `on_packet_from_physical` | check the frame, drop it if it is for someone else, and pass it up with the sender's MAC                |
| `on_physical_free`        | send the next frame from the queue                                                                      |
| `on_physical_busy`        | keep the returned frame and send it again later                                                         |
| `on_callback`             | ignore ids it doesn't know                                                                              |

- **Filtering is up to the impl.** A host keeps frames for `ctx.mac()` and for the broadcast address. A switch port would
  keep everything.
- **Which network layer gets a frame** comes from the frame itself, in Ethernet from the EtherType.
- **There are no errors yet.** `LinkToNetworkErr` has no variants. A full queue just drops the packet, as on real
  hardware.

Timers work as in the other layers, see [Callback lifecycle](callback-lifecycle.md).

## Physical layer

A channel decides how long a frame takes, and whether the sender may send at all. Its trait has one method,
`on_packet_from_link(ctx, source, packet)`, where `source` is the MAC of the sending link. It answers with
`PhysicalLayerOutput::ToLink(mac, message)`:

| Message               | To       | When                                                                   |
| --------------------- | -------- | ---------------------------------------------------------------------- |
| `Data(packet)`        | receiver | the whole frame has arrived: time to send it + travel time             |
| `ReadyToTransmit`     | sender   | the next frame may start: time to send this one + gap between frames   |
| `ChannelBusy(packet)` | sender   | at once, if an earlier frame is still being sent; gives the frame back |

The times are those of the two channels in `simwork-physical`, `P2PDuplexChannel` and `P2PSimplexChannel`. In a duplex
channel both sides can send at the same time.

On a long cable the sender is ready again before its frame has arrived, so several frames can be on the way at once.

After `ChannelBusy` no extra `ReadyToTransmit` follows. The one for the earlier frame is the signal to try again.

## Not built yet

### Link and physical layer

Both wrappers call their impls, but can't pass on what they return:

| Hop             | Missing                                                                                       |
| --------------- | --------------------------------------------------------------------------------------------- |
| link → physical | `LinkLayer` doesn't know its channel, and `ToPhysical` is `todo!()` in `LinkLayer::sim_event` |
| physical → link | `PhysicalLayer::sim_event` is `todo!()`                                                       |

Planned: 💬

- `LinkLayer` gets its channel as a field. Only the wrapper needs it, so it doesn't go in the context.
- The link's wrapper sends `PhysicalEvent::FromLink(mac, ..)` with the MAC from the link's context, not from the frame: a
  switch sends frames that carry someone else's address.
- The channel's wrapper finds the receiver in `PhysicalLayer.devices`. It should also assert that the sender is in there.
  Both channels ignore an unknown sender, which would then wait forever for `ReadyToTransmit`.

With these filled in, a scratch copy sent a packet from one node to another and back through a `P2PDuplexChannel`.

### Creating links

A link's MAC is stored in three places that have to agree, so one function should fill them all:

| Place                                        | Finds      | Filled by      |
| -------------------------------------------- | ---------- | -------------- |
| `LinkLayerContext.mac`                       | link → MAC | nothing yet ❌ |
| `Node.links`, unique on a node               | MAC → link | nothing yet ❌ |
| `PhysicalLayer.devices`, unique on a channel | MAC → link | nothing yet ❌ |

This waits for the code that builds a `Sim`.

### In the other crates

- `EthernetDevice` in `simwork-link` doesn't compile. It still uses the old name `LinkOutput`, has no `on_callback`, and its
  packet methods are `todo!()`.
- Nothing knows a link's MTU. IPv4 will need it to split packets that are too big.
