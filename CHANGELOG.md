# Changelog

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.13.0] - Unreleased
### Added
- Support for message type 23 (Group Assignment Command)
- `AisMessage::message_type()`, `repeat_indicator()`, `mmsi()` and `name()`
- `AisMessage::Unsupported` and `UnsupportedMessage`, for messages of a type that is not decoded
- `messages::Bitstream`, which holds unarmored data and its exact length in bits
- `types::AsciiString`, `Ais6BitText` and `BinaryPayload`
- `navigation::parse_longitude_min_10()` and `parse_latitude_min_10()`
- NMEA tag blocks are parsed, and available as `AisSentence::tag_block` ([#15](https://github.com/squidpickles/ais/issues/15))

### Changed
- **Breaking:** longitude and latitude are now `f64`, including the return types of `navigation::parse_longitude()` and `parse_latitude()`
- **Breaking:** `messages::unarmor()` returns a `Bitstream`
- **Breaking:** `messages::parse()` and each message type's `parse()` take a `&Bitstream`; `parse()` is now an inherent method
- **Breaking:** message lengths are now exact. A message missing required fields is an error rather than being completed from padding bits, while unused trailing spare bits may be omitted
- **Breaking:** `radio_status` is now an `Option`, and is `None` when a message is too short to hold it
- **Breaking:** `u8` to `ShipType` conversion is now `TryFrom` instead of `From`, which panicked on 0 and values over 99
- **Breaking:** Static Data Report (type 24) part B has a new `mothership_mmsi` field for auxiliary craft, whose dimensions are 0 when it is set
- **Breaking:** `AidToNavigationReport::name` is now an `AidName`, which holds up to 34 characters without `alloc`
- **Breaking:** `AisSentence` has a new `tag_block` field
- Edition 2024
- **Breaking:** binary data (types 6, 8 and 17) no longer includes extra padding bytes; a final partial byte is padded with zeros
- **Breaking:** unsupported message types are returned as `AisMessage::Unsupported`, and `Error::UnsupportedMessageType` is removed
- **Breaking:** `Error` is now `#[non_exhaustive]`, has a new `UnexpectedEndOfData` variant, and is no longer `Copy` without `alloc`
- `messages::unarmor()` is faster, decoding four characters at a time with a lookup table ([#27](https://github.com/squidpickles/ais/pull/27), thanks [@henrikholm](https://github.com/henrikholm))
- Types 7 and 13 share one `Acknowledgement` type, still exported from both modules
- Text in all messages is decoded without intermediate allocations, and message decoding no longer uses `nom`
- The `std` feature now enables the `alloc` feature
- Default features of `heapless` are disabled
- **Breaking:** `nom` is updated to 8 and `heapless` to 0.9; both appear in the public API (`From<nom::Err<E>>` for `Error`, and collection types without `alloc`)

### Fixed
- `AisSentence::message_type` is now decoded from the armored payload, and fragments report the type of the first fragment
- Interrogation (type 15) second station is no longer misaligned
- Standard SAR Aircraft Position Report (type 9) now reads the communication state selector, fixing `radio_status`
- Long Range AIS Broadcast (type 27) "not available" longitude and latitude are now `None`
- Binary Acknowledge (type 7) and Safety-Related Acknowledge (type 13) no longer report an extra acknowledgement read from padding
- Static and Voyage Related Data (type 5) messages cut short before the DTE flag now report `Dte::NotReady`
- Addressed Safety-Related Messages (type 12) with no text are accepted
- Aid to Navigation Report (type 21) names longer than 20 characters are no longer cut off
- `aisparser` no longer panics on input that is not UTF-8

### Removed
- **Breaking:** the `AisMessageType` trait, along with the `name()` method it gave each message type; use `AisMessage::name()`
- **Breaking:** `messages::message_type()`
- **Breaking:** the `parse()` functions of sub-structures (`radio_status::parse_radio()`, `SotdmaMessage`, `ItdmaMessage`, `Acknowledgement`, `SlotReservation`, and the interrogation `Station` and `Message`)
- **Breaking:** the unused `CarrierSense` and `AssignedMode` enums in `binary_broadcast_message`; use `standard_class_b_position_report::CarrierSense` and `types::AssignedMode`
- **Breaking:** the hidden `ais::lib` module

## [0.12.0] - 2024-10-07
### Added
- Support for message type 6 (Binary Addressed Message) (thanks [@salsabiljb](https://github.com/salsabiljb))
- Support for message type 7 (Binary Acknowledge) (thanks [@salsabiljb](https://github.com/salsabiljb))
- Support for message type 9 (Standard SAR Aircraft Position Report) (thanks [@salsabiljb](https://github.com/salsabiljb))
- Support for message type 10 (UTC/Date Inquiry) (thanks [@salsabiljb](https://github.com/salsabiljb))
- Support for message type 12 (Addressed Safety-Related Message) (thanks [@salsabiljb](https://github.com/salsabiljb))
- Support for message type 13 (Safety-Related Acknowledgment) (thanks [@salsabiljb](https://github.com/salsabiljb))
- Support for message type 14 (Safety-Related Broadcast Message) (thanks [@salsabiljb](https://github.com/salsabiljb))
- Support for message type 16 (Assignment Mode Command) (thanks [@salsabiljb](https://github.com/salsabiljb))
- Support for message type 27 (Long-Range AIS Broadcast Message) (thanks [@salsabiljb](https://github.com/salsabiljb))

## [0.11.0] - 2023-11-05
### Added
- NMEA tag blocks are now accepted, but currently ignored (thanks [@jkr78](https://github.com/jkr78))
### Changed
- `radio_status` and `navigation` modules are now `pub` (thanks [@ebuckley](https://github.com/ebuckley))

## [0.10.0] - 2023-02-17
### Added
- `From<u8> for ShipType` and `From<ShipType> for u8` implementations (thanks [@keesverruijt](https://github.com/keesverruijt))
### Changed
- `types` module is now `pub` (thanks [@keesverruijt](https://github.com/keesverruijt))
- `ShipType` reserved fields are included as data in the enum (thanks [@keesverruijt](https://github.com/keesverruijt))

## [0.9.0] - 2022-09-17
### Added
- Support for message type 11 (UTC/Date Response)
- `no_std` support

## [0.8.0] - 2021-11-13
### Added
- Support for message type 19 (Extended Class B Position Report)
### Changed
- Edition 2021
- Updated Nom dependency to v7
- `AssignedMode` moved into `messages.types`

## [0.7.0] - 2021-03-11
### Added
- Support for message type 17 (DGNSS Broadcast Binary Message).

## [0.6.0] - 2020-05-02
### Added
- Support for message type 8 (Binary Broadcast Message). Note, the binary payload is not decoded yet.
- Support for message type 20 (Data Link Management Message)
- Support for message type 15 (Interrogation)

## [0.5.0] - 2020-05-01
### Added
- Support for message type 18 (Static Class B Position Report)
### Changed
- Utility renamed from `nmea` to `ais`

## [0.4.0] - 2020-04-28
### Changed
- Many internal types with restricted inputs panic rather than returning errors
- Out-of-range values coming from parsed data now get passed through as unknown, rather than returning errors
- UTC hour is no longer Option

## [0.3.0] - 2020-04-28
### Added
- Support for type 24 messages
- Export `AisParser` and `AisFragments` at crate level

### Changed
- Channel returns an `Option` to support missing channels (seen in real-world)
- Maneuverability and date indices out of spec no longer throw an error

## [0.2.0] - 2020-04-26
### Added
- Support for type 5 messages
- Support for fragmented sentences

### Changed
- Top level interface now involves using an `AisParser` object
- Message parsing happens at the same time as NMEA sentence parsing, if enabled
- Updated Nom dependency to v5
- Replaced error-chain with thiserror

## [0.1.1] - 2020-04-18
### Added
- Link to documentation at https://docs.rs/ais

## [0.1.0] - 2020-04-18
### Added
- Initial release
