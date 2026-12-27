//! Specific AIS message types
use crate::collections::{error_message, extend_from_slice, with_capacity};
use crate::errors::{Error, Result};
use crate::sentence::AisRawData;

pub mod addressed_safety_related;
pub mod aid_to_navigation_report;
pub mod assignment_mode_command;
pub mod base_station_report;
pub mod binary_acknowledge;
pub mod binary_addressed;
pub mod binary_broadcast_message;
mod bits;
pub mod data_link_management_message;
mod datetime;
pub mod dgnss_broadcast_binary_message;
pub mod extended_class_b_position_report;
pub mod group_assignment_command;
pub mod interrogation;
pub mod long_range_ais_broadcast;
pub mod navigation;
pub mod position_report;
pub mod radio_status;
pub mod safety_related_acknowledgment;
pub mod safety_related_broadcast;
pub mod standard_aircraft_position_report;
pub mod standard_class_b_position_report;
pub mod static_and_voyage_related_data;
pub mod static_data_report;
pub mod types;
pub mod utc_date_inquiry;
pub mod utc_date_response;

pub use bits::Bitstream;

macro_rules! ais_messages {
    ($($number:pat => $variant:ident($module:ident::$message:ident), $name:literal;)+) => {
        /// Contains all structured messages recognized by this crate
        #[derive(Debug, PartialEq)]
        pub enum AisMessage {
            $($variant($module::$message),)+
            /// A message of a type that this crate does not decode
            Unsupported(UnsupportedMessage),
        }

        impl AisMessage {
            /// The numeric message type, as transmitted
            pub fn message_type(&self) -> u8 {
                match self {
                    $(Self::$variant(message) => message.message_type,)+
                    Self::Unsupported(message) => message.message_type,
                }
            }

            /// How many times the message has been repeated
            pub fn repeat_indicator(&self) -> u8 {
                match self {
                    $(Self::$variant(message) => message.repeat_indicator,)+
                    Self::Unsupported(message) => message.repeat_indicator,
                }
            }

            /// The MMSI of the station that sent the message
            pub fn mmsi(&self) -> u32 {
                match self {
                    $(Self::$variant(message) => message.mmsi,)+
                    Self::Unsupported(message) => message.mmsi,
                }
            }

            /// The common name for the message type
            pub fn name(&self) -> &'static str {
                match self {
                    $(Self::$variant(_) => $name,)+
                    Self::Unsupported(_) => "Unsupported Message",
                }
            }

            fn from_bits(bits: &Bitstream) -> Result<Self> {
                match bits.reader().u8(6)? {
                    $($number => $module::$message::parse(bits).map(Self::$variant),)+
                    _ => UnsupportedMessage::parse(bits).map(Self::Unsupported),
                }
            }
        }
    };
}

ais_messages! {
    1..=3 => PositionReport(position_report::PositionReport), "Position Report Class A";
    4 => BaseStationReport(base_station_report::BaseStationReport), "Base Station Report";
    5 => StaticAndVoyageRelatedData(static_and_voyage_related_data::StaticAndVoyageRelatedData), "Static and Voyage Related Data";
    6 => BinaryAddressedMessage(binary_addressed::BinaryAddressedMessage), "Binary Addressed Message";
    7 => BinaryAcknowledgeMessage(binary_acknowledge::BinaryAcknowledge), "Binary Acknowledge";
    8 => BinaryBroadcastMessage(binary_broadcast_message::BinaryBroadcastMessage), "Binary Broadcast Message";
    9 => StandardAircraftPositionReport(standard_aircraft_position_report::SARPositionReport), "Standard SAR Aircraft Position Report";
    10 => UtcDateInquiry(utc_date_inquiry::UtcDateInquiry), "UTC/Date Inquiry";
    11 => UtcDateResponse(utc_date_response::UtcDateResponse), "UTC/Date Response";
    12 => AddressedSafetyRelatedMessage(addressed_safety_related::AddressedSafetyRelatedMessage), "Addressed Safety-Related Message";
    13 => SafetyRelatedAcknowledgment(safety_related_acknowledgment::SafetyRelatedAcknowledge), "Safety-Related Acknowledge";
    14 => SafetyRelatedBroadcastMessage(safety_related_broadcast::SafetyRelatedBroadcastMessage), "Safety-Related Broadcast Message";
    15 => Interrogation(interrogation::Interrogation), "Interrogation";
    16 => AssignmentModeCommand(assignment_mode_command::AssignmentModeCommand), "Assignment Mode Command";
    17 => DgnssBroadcastBinaryMessage(dgnss_broadcast_binary_message::DgnssBroadcastBinaryMessage), "DGNSS Broadcast Binary Message";
    18 => StandardClassBPositionReport(standard_class_b_position_report::StandardClassBPositionReport), "Standard Class B Position Report";
    19 => ExtendedClassBPositionReport(extended_class_b_position_report::ExtendedClassBPositionReport), "Extended Class B Position Report";
    20 => DataLinkManagementMessage(data_link_management_message::DataLinkManagementMessage), "Data Link Management Message";
    21 => AidToNavigationReport(aid_to_navigation_report::AidToNavigationReport), "Aid to Navigation Report";
    23 => GroupAssignmentCommand(group_assignment_command::GroupAssignmentCommand), "Group Assignment Command";
    24 => StaticDataReport(static_data_report::StaticDataReport), "Static Data Report";
    27 => LongRangeAisBroadcastMessage(long_range_ais_broadcast::LongRangeAisBroadcastMessage), "Long Range AIS Broadcast message";
}

/// The fields common to all messages, for a message type that this crate does not decode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsupportedMessage {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
}

impl UnsupportedMessage {
    fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
        })
    }
}

/// Given an unarmored bitstream (see [`unarmor()`](fn.unarmor.html) for details), this
/// will return a message type object, if the message is valid. Message types that this
/// library does not support are returned as [`AisMessage::Unsupported`].
pub fn parse(bits: &Bitstream) -> Result<AisMessage> {
    AisMessage::from_bits(bits)
}

pub(crate) const fn dearmor(byte: u8) -> Option<u8> {
    match byte {
        48..=87 => Some(byte - 48),
        96..=119 => Some(byte - 56),
        _ => None,
    }
}

const DEARMOR: [u8; 256] = {
    let mut table = [0xff; 256];
    let mut i = 0;
    while i < 256 {
        if let Some(v) = dearmor(i as u8) {
            table[i] = v;
        }
        i += 1;
    }
    table
};

#[cold]
fn invalid(chunk: &[u8]) -> Error {
    let byte = chunk
        .iter()
        .copied()
        .find(|&b| dearmor(b).is_none())
        .unwrap_or(0);
    error_message(
        "Armored byte value out of range",
        format_args!("Value out of range: {byte}"),
    )
    .into()
}

/// Converts 8-bit ASCII (armored) into packed 6-bit (unarmored) sequences.
///
/// AIS data is bit-, not byte-oriented. AIS data is split into 6-bit chunks,
/// which are then represented in ASCII as 8-bit characters. That process
/// is called "armoring"
///
/// The `fill_bits` parameter is a count of bits needed to pad
/// the complete message out to a 6-bit boundary. It should be supplied
/// as part of the main sentence.
///
/// The fill bits are not part of the returned [`Bitstream`]'s length.
///
/// Returns an error if any of the individual bytes cannot be converted
/// to a valid 6-bit chunk. Also returns an error if `fill_bits >= 6`, or if
/// `data` is empty with a non-zero `fill_bits`.
///
/// Uses lookup-based four-to-three packing. Algorithm developed by Henrik Holm.
/// Described in Holm and Mellegård,
/// *Fast Decoding of Automatic Identification Systems (AIS) Data*, COMPIT 2018:
/// <https://www.researchgate.net/publication/325301032>.
///
/// See <https://gpsd.gitlab.io/gpsd/AIVDM.html> for more details.
pub fn unarmor(data: &[u8], fill_bits: usize) -> Result<Bitstream> {
    if fill_bits >= 6 {
        return Err("fill_bits out of range (must be < 6)".into());
    }
    let armored_bits = data.len() * 6;
    let bit_len = armored_bits
        .checked_sub(fill_bits)
        .ok_or_else(|| Error::from("fill_bits specified with no data"))?;

    let mut bytes: AisRawData = with_capacity(armored_bits.div_ceil(8));
    let (chunks, remainder) = data.as_chunks::<4>();
    for chunk in chunks {
        let [a, b, c, d] = chunk.map(|x| DEARMOR[x as usize]);
        if (a | b | c | d) & 0xc0 != 0 {
            return Err(invalid(chunk));
        }
        let packed = u32::from(a) << 18 | u32::from(b) << 12 | u32::from(c) << 6 | u32::from(d);
        extend_from_slice(&mut bytes, &packed.to_be_bytes()[1..])?;
    }
    let mut packed = 0u32;
    for (i, &byte) in remainder.iter().enumerate() {
        let value = DEARMOR[byte as usize];
        if value == 0xff {
            return Err(invalid(remainder));
        }
        packed |= u32::from(value) << (18 - 6 * i);
    }
    let tail = (remainder.len() * 6).div_ceil(8);
    extend_from_slice(&mut bytes, &packed.to_be_bytes()[1..1 + tail])?;
    Bitstream::new(bytes, bit_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unarmor_single_byte() {
        let input = b"9";
        let result = unarmor(input, 0).unwrap();
        assert_eq!([0b0010_0100,], result.as_bytes());
    }

    #[test]
    fn unarmor_single_byte_fill() {
        let input = b"9";
        let result = unarmor(input, 4).unwrap();
        assert_eq!([0b0000_0000,], result.as_bytes());
    }

    #[test]
    fn unarmor_multi_bytes_unaligned() {
        let input = b"9q";
        let result = unarmor(input, 0).unwrap();
        assert_eq!([0b0010_0111, 0b1001_0000,], result.as_bytes());
    }

    #[test]
    fn unarmor_multi_bytes_aligned() {
        let input = b"9qKr";
        let result = unarmor(input, 0).unwrap();
        assert_eq!([0b0010_0111, 0b1001_0110, 0b0_1111_1010], result.as_bytes());
    }

    #[test]
    fn unarmor_multi_bytes_long() {
        let input = b"E>kb9O9aS@7PUh";
        let result = unarmor(input, 4).unwrap();
        assert_eq!(
            [
                0b0101_0100,
                0b1110_1100,
                0b1110_1010,
                0b0010_0101,
                0b1111_0010,
                0b0110_1001,
                0b1000_1101,
                0b0000_0001,
                0b1110_0000,
                0b1001_0111,
                0b0000_0000,
            ],
            result.as_bytes()
        );
    }

    #[test]
    fn unarmor_multi_bytes_aligned_fill() {
        let input = b"9qWr";
        let result = unarmor(input, 4).unwrap();
        assert_eq!([0b0010_0111, 0b1001_1001, 0b1111_0000], result.as_bytes());
    }

    #[test]
    fn unarmor_multi_bytes_unaligned_fill() {
        let input = b"9qW";
        let result = unarmor(input, 3).unwrap();
        assert_eq!([0b0010_0111, 0b1001_1000, 0b0000_0000], result.as_bytes());
    }

    #[test]
    fn unarmor_empty_no_fill() {
        let result = unarmor(b"", 0).unwrap();
        assert_eq!(0, result.bit_len());
    }

    #[test]
    fn unarmor_empty_with_fill_errors() {
        assert!(unarmor(b"", 3).is_err());
    }

    #[test]
    fn unarmor_fill_bits_out_of_range_errors() {
        assert!(unarmor(b"9", 7).is_err());
        assert!(unarmor(b"9", 8).is_err());
    }

    #[test]
    fn unarmor_fill_bits_boundary_ok() {
        assert!(unarmor(b"9", 5).is_ok());
    }

    #[test]
    fn unarmor_bit_len_is_exact() {
        assert_eq!(unarmor(b"9qW", 0).unwrap().bit_len(), 18);
        assert_eq!(unarmor(b"9qW", 5).unwrap().bit_len(), 13);
        assert_eq!(unarmor(b"9qKr", 2).unwrap().bit_len(), 22);
    }
}
