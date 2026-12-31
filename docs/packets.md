# Packets

`simwork-packet` holds the `Packet` type and the protocol headers that go around it. It only knows bytes and
formats: no layers, no events, no time. It depends on `simwork-util` alone, and every layer uses it.

Describes the working tree on 2026-12-31. The examples and outcomes were run against the public API. All paths
are under `crates/simwork-packet/src/`.

## Structure

A `Packet` is one header around some data. The data is either plain bytes or another packet, so a frame is a set of
nested packets:

```mermaid
flowchart LR
    subgraph E["Packet: Ethernet header, trailer (padding, FCS)"]
        subgraph I["Packet: IPv4 header"]
            subgraph U["Packet: UDP header"]
                subgraph R["Packet: RawData, no header"]
                    D["Data: hello"]
                end
            end
        end
    end
```

```rust
pub struct Packet {
    header: Header,      // enum, one variant per protocol
    data: PacketData,    // Data(Vec<u8>) or Packet(Box<Packet>)
    trailer: Trailer,    // None, or Ethernet's padding and FCS
    id: PacketId,
}
```

- **Each nested packet has its own id.** A router puts new outer headers around the same inner packet, so the inner
  id can be followed across the network.
- **Headers are structs of bytes in network order**, laid out as on the wire. `header/<protocol>.rs` starts with the
  diagram from the RFC.
- **`Packet` isn't `Clone`.** A header is `Copy`.

| File                                         | Holds                                                |
| -------------------------------------------- | ---------------------------------------------------- |
| `lib.rs`                                     | `Packet`, `Wrap`, the iterators                      |
| `data.rs`                                    | `PacketData`                                         |
| `trailer.rs`                                 | `Trailer`, `EthernetPaddingFcs`                      |
| `id.rs`                                      | `PacketId`                                           |
| `header/mod.rs`                              | the `Header` enum, `ProtocolHeader`                  |
| `header/{ethernet,arp,ipv4,ipv6,tcp,udp}.rs` | one header each, with its `wrap`                     |
| `header/ip_protocol.rs`                      | `IpProtocol`, the protocol number in both IP headers |
| `header/icmp.rs`                             | `IcmpHeader`, not usable yet                         |
| `checksum.rs`                                | the internet checksum, private                       |

## Building a packet

Start with the data and wrap it from the inside out:

```rust
use simwork_packet::{Packet, Wrap};

let packet = Packet::from_raw_data(b"hello".to_vec(), ctx.next_id())
    .wrap(UdpHeader::new(src, dst), ctx.next_id())
    .wrap(Ipv4Header::new(src_ip, dst_ip, IpProtocol::Udp), ctx.next_id())
    .wrap(EthernetHeader::new(src_mac, dst_mac, EtherType::Ipv4), ctx.next_id());
```

In the simulator each layer does one of these steps. `wrap` also fills in what depends on the payload:

| Header     | `new` takes                             | `wrap` fills in                                    |
| ---------- | --------------------------------------- | -------------------------------------------------- |
| `Udp`      | two UDP `Endpoint`s                     | length, checksum                                   |
| `Tcp`      | two TCP `Endpoint`s                     | checksum                                           |
| `Ipv4`     | source, destination, `IpProtocol`       | total length, header checksum                      |
| `Ipv6`     | source, destination, `IpProtocol`       | payload length                                     |
| `Ethernet` | source, destination, `EtherType`        | padding up to 46 bytes of payload, FCS             |
| `Arp`      | operation, sender and target MAC and IP | nothing; wrap an empty `from_raw_data(vec![], id)` |

- **TCP and UDP need the final IP addresses**, because their checksum covers them. The network layer must not change
  the source address afterwards.
- **Set other fields before `wrap`**, such as `set_syn` or `set_ttl`. `wrap` computes the checksum over them.
- **`from_header` skips all of this.** Lengths and checksums stay as they are in the header, so prefer `wrap`.

## Reading a packet

A received packet keeps all its headers. Each layer finds its own by type:

| Function            | Returns                                                      |
| ------------------- | ------------------------------------------------------------ |
| `header::<H>()`     | `Option<H>`: a copy of the outermost `H`                     |
| `layer::<H>()`      | `Option<&Packet>`: the packet from the outermost `H` inwards |
| `into_layer::<H>()` | `Option<Packet>`: the same, and drops everything outside it  |

```rust
// UDP receives a whole frame
let udp = packet.header::<UdpHeader>()?;
let segment = packet.layer::<UdpHeader>()?;
if !udp.verify(remote_ip, local_ip, segment.peek_data()) {
    return None; // corrupted
}

// what the application gets
let (_, data, _) = packet.into_layer::<UdpHeader>()?.unwrap();
let bytes: Vec<u8> = data.into();
```

This works the same with or without Ethernet around it. It also only looks inwards: `segment.header::<Ipv4Header>()` is
`None`.

### Two rules

**Measure a `layer`, not the whole packet.** `size`, `bytes` and indexing cover everything from the outermost header. For
the "hello" frame above:

| Packet    | `size()` in bytes        |
| --------- | ------------------------ |
| Ethernet  | 64, with padding and FCS |
| IPv4      | 33                       |
| UDP       | 13                       |
| `RawData` | 5                        |

Passing the frame's `peek_data()` to `UdpHeader::verify` fails for the same reason.

**Call `into_layer` before wrapping a received packet.** Otherwise the new Ethernet header goes around the old one.
A router also replaces the IP header:

```rust
let (Header::Ipv4(mut ip), PacketData::Packet(inner), _) =
    packet.into_layer::<Ipv4Header>()?.unwrap()
else {
    return None;
};
ip.set_ttl(ip.ttl() - 1);               // the checksum is now stale
let packet = inner.wrap(ip, ctx.next_id()); // and correct again
```

### Checking for corruption

| Header     | Check                                                  | Covers                             |
| ---------- | ------------------------------------------------------ | ---------------------------------- |
| `Udp`      | `verify(source, destination, payload)`                 | addresses, length, header, payload |
| `Tcp`      | the same                                               | addresses, header, payload         |
| `Ipv4`     | `verify()`                                             | its own header only                |
| `Ipv6`     | none, the protocol has no checksum                     |                                    |
| `Ethernet` | `crc32(&frame) == 0x2144_DF1C`, no function for it yet | the whole frame                    |

An intact frame always gives that number, because the CRC runs over its own FCS too.

A UDP checksum of 0 means "not computed". `verify` accepts it over IPv4 and rejects it over IPv6.

## The rest of `Packet`

| Function                        | Does                                                                      |
| ------------------------------- | ------------------------------------------------------------------------- |
| `unwrap()`                      | takes it apart into `(Header, PacketData, Trailer)`, one level only       |
| `id()`                          | the id of the outermost packet                                            |
| `peek_data()`, `peek_trailer()` | borrow one part                                                           |
| `layers()`                      | every nested packet, outermost first, including the `RawData` one         |
| `headers()`                     | every header, outermost first, without `RawData`                          |
| `header_at(index)`              | the header at a depth; `Some(RawData)` for the innermost, then `None`     |
| `bytes()`, `for b in &packet`   | the bytes as sent                                                         |
| `packet[i]`, `packet[i] = b`    | one byte; writing doesn't update checksums, so it can simulate corruption |
| `size()`                        | a [`Size`](util/size.md); needs `use simwork_util::size::SizeOf`          |
| `Into<Vec<u8>>`                 | all bytes, and consumes the packet                                        |
| `peek_header()`                 | deprecated, use `header::<H>()`                                           |

Prefer `header::<H>()` to `header_at`: UDP is at depth 2 in an Ethernet frame, but at 1 in a looped back packet.

## Protocol numbers

`EtherType`, `IpProtocol`, `ArpOperation` and `HardwareType` turn raw numbers into enums. Values they don't know become
`Unknown(..)` and convert back unchanged. `EtherType::from(NetworkLayerProtocol)` and
`IpProtocol::from(TransportLayerProtocol)` convert from the simulator's own enums. There is no conversion back yet.

## Panics

All of these are misuse, so check first:

| Condition                                                          | Message                                                |
| ------------------------------------------------------------------ | ------------------------------------------------------ |
| UDP header with a TCP port, or the reverse                         | `UDP header for non-UDP endpoints ..`                  |
| TCP or UDP header with an unspecified IP                           | `UDP header needs specified IPs, got ..`               |
| TCP or UDP header, or `verify`, with one IPv4 and one IPv6 address | `.. across IP families`                                |
| more than 65527 bytes in a UDP datagram                            | `udp datagram does not fit in the 16-bit length field` |
| more than 65535 bytes in a TCP segment, header included            | `tcp segment does not fit in an IP packet`             |
| more than 65535 bytes in an IPv4 packet, header included           | `ipv4 packet does not fit in the 16-bit length field`  |
| more than 65535 bytes of IPv6 payload                              | `ipv6 payload does not fit in the 16-bit length field` |
| an index past the end                                              | `index .. out of bounds for packet of size ..`         |

Over IPv4 the UDP limit is lower, 65507 bytes: larger datagrams are wrapped fine by UDP and then panic in IPv4.
Ethernet doesn't check its MTU of 1500, so the network layer has to.

## Adding a header

1. Write the struct in `header/<name>.rs`, with byte fields in wire order. Derive `Copy`.
2. Implement `SizeOf`, `Index`, `IndexMut` and `Into<Vec<u8>>`. They must agree on every byte;
   `assert_layout` in `header/mod.rs` tests that.
3. Add a variant to `Header` and to the matches in `header/mod.rs`.
4. Implement `Wrap<NameHeader> for Packet`, and compute lengths and checksums there.
5. Implement `ProtocolHeader`, so `header`, `layer` and `into_layer` can find it.

## Gaps

- **A TCP or UDP header can only be wrapped once.** Until `wrap`, `checksum` holds the sum of the addresses, and then the
  real checksum. Wrapping it again gives a wrong one, so a retransmission needs a new header.
- **ICMP isn't usable.** `IcmpHeader` has no constructor and no `Header` variant.
- **Bytes can't be parsed into headers.** Reassembled IP fragments and the bytes quoted in ICMP errors will need it.
- **TCP** has no RST flag, no options and no way to set the window.
- **IPv4** has no options and no way to set the fragmentation or type of service fields. IPv6 has no extension headers.
