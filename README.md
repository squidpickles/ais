# AIS parser

This is the beginning of a parser for [AIS](https://en.wikipedia.org/wiki/Automatic_identification_system) messages, written in Rust.

## Documentation

API documentation is available at [https://docs.rs/ais](https://docs.rs/ais)

## Try it out

If you just want to take a bunch of AIS NMEA sentences and see what they mean, you can try running this as a (very rough) command-line utility.

If your NMEA source is sending UDP packets to port 4722, for example:

```bash
nc -u -l 4722 | cargo run
```

You should start seeing messages stream in, each printed after the sentence it came from. For example (sentences omitted here):

```
Some(AidToNavigationReport(AidToNavigationReport { message_type: 21, repeat_indicator: 0, mmsi: 993692028, aid_type: Some(BeaconSpecialMark), name: "SF OAK BAY BR VAIS E", accuracy: Unaugmented, longitude: Some(-122.36986666666667), latitude: Some(37.80562166666667), dimension_to_bow: 0, dimension_to_stern: 0, dimension_to_port: 0, dimension_to_starboard: 0, epfd_type: Some(Surveyed), utc_second: 61, off_position: false, regional_reserved: 0, raim: false, virtual_aid: true, assigned_mode: false }))
Some(BaseStationReport(BaseStationReport { message_type: 4, repeat_indicator: 0, mmsi: 3669145, year: Some(2017), month: Some(11), day: Some(22), hour: 5, minute: Some(52), second: Some(1), fix_quality: Dgps, longitude: Some(-122.46482), latitude: Some(37.7943), epfd_type: None, raim: true, radio_status: Sotdma(SotdmaMessage { sync_state: UtcDirect, slot_timeout: 3, sub_message: ReceivedStations(196) }) }))
Some(PositionReport(PositionReport { message_type: 3, repeat_indicator: 0, mmsi: 305115000, navigation_status: Some(Moored), rate_of_turn: Some(RateOfTurn { raw: 0 }), speed_over_ground: Some(0.0), position_accuracy: Unaugmented, longitude: Some(1.29859), latitude: Some(51.95894333333333), course_over_ground: Some(126.0), true_heading: Some(126), timestamp: 52, maneuver_indicator: None, raim: false, radio_status: Itdma(ItdmaMessage { sync_state: UtcDirect, slot_increment: 3744, num_slots: 6, keep: false }) }))
Some(BaseStationReport(BaseStationReport { message_type: 4, repeat_indicator: 0, mmsi: 3669145, year: Some(2017), month: Some(11), day: Some(22), hour: 5, minute: Some(52), second: Some(31), fix_quality: Dgps, longitude: Some(-122.46480666666666), latitude: Some(37.794315), epfd_type: None, raim: true, radio_status: Sotdma(SotdmaMessage { sync_state: UtcDirect, slot_timeout: 3, sub_message: ReceivedStations(196) }) }))
```

## Use it as a library

Here's an example that parses a single NMEA sentence. In this case, it contains an Aid to Navigation Report:

```rust
use ais::{AisFragments, AisParser};
use ais::messages::AisMessage;

// The line below is an NMEA sentence, much as you'd see coming out of an AIS decoder.
let line = b"!AIVDM,1,1,,B,E>kb9O9aS@7PUh10dh19@;0Tah2cWrfP:l?M`00003vP100,0*01";

let mut parser = AisParser::new();
if let AisFragments::Complete(sentence) = parser.parse(line)? {
   // This sentence is complete, ie unfragmented
   assert_eq!(sentence.num_fragments, 1);
   // The data was transmitted on AIS channel B
   assert_eq!(sentence.channel, Some('B'));

   if let Some(message) = sentence.message {
       match message {
           AisMessage::AidToNavigationReport(report) => {
               assert_eq!(report.mmsi, 993692028);
               assert_eq!(report.name, "SF OAK BAY BR VAIS E");
               // There are a ton more fields available here
           },
           _ => panic!("Unexpected message type"),
       }
   }
}
# Ok::<(), ais::errors::Error>(())
```

### Tag blocks

If a sentence starts with an NMEA 4.0 tag block, its metadata is available as `tag_block`:

```rust
use ais::{AisFragments, AisParser};

let line = br"\s:2573435,c:1699169531*03\!BSVDM,1,1,,B,13md`u0P00PoLB4V`C8=;wvF24r0,0*0F";

let mut parser = AisParser::new();
if let AisFragments::Complete(sentence) = parser.parse(line)? {
    match sentence.tag_block {
        Some(Ok(tag_block)) => {
            assert_eq!(tag_block.source.as_deref(), Some("2573435"));
            assert_eq!(tag_block.timestamp, Some(1699169531));
        }
        Some(Err(err)) => println!("Corrupt tag block: {err}"),
        None => println!("No tag block"),
    }
}
# Ok::<(), ais::errors::Error>(())
```

A corrupt tag block does not prevent the sentence itself from being parsed.

## Supported message types

These message types are decoded:

- Position Report (types 1-3)
- Base Station Report (type 4)
- Static and Voyage Related Data (type 5)
- Binary Addressed Message (type 6)
- Binary Acknowledge (type 7)
- Binary Broadcast Message (type 8)
- Standard SAR Aircraft Position Report (type 9)
- UTC/Date Inquiry (type 10)
- UTC/Date Response (type 11)
- Addressed Safety-Related Message (type 12)
- Safety-Related Acknowledgment (type 13)
- Safety-Related Broadcast Message (type 14)
- Interrogation (type 15)
- Assignment Mode Command (type 16)
- DGNSS Broadcast Binary Message (type 17)
- Standard Class B Position Report (type 18)
- Extended Class B Position Report (type 19)
- Data Link Management Message (type 20)
- Aid to Navigation Report (type 21)
- Group Assignment Command (type 23)
- Static Data Report (type 24)
- Long Range AIS Broadcast Message (type 27)

Messages of any other type are returned as `AisMessage::Unsupported`, which still provides the message type, repeat indicator and MMSI. New types may be added as variants, so include a `_` arm when matching on `AisMessage`.

## `no_std` support

This library has experimental support for `no_std`; add the library like this to your `Cargo.toml`:

```toml
ais = { version = "0.13", default-features = false }
```

Some AIS messages have variable length fields; this is accomplished using [`heapless`](https://crates.io/crates/heapless) `Vec` and `String` types, allocating the maximum possible data size on the stack.

If you have access to an allocator, opting into the `alloc` feature may be more space efficient, as observed messages sizes are often much smaller than the maximum possible.

The `std` feature is the default, and it is more or less identical to the `alloc` version; it's required to build the binary CLI tool.
