//! Static Data Report (type 24)
use super::Bitstream;
use super::bits::BitReader;
use super::types::*;
use crate::errors::Result;

const SHIP_MMSIS: core::ops::Range<u32> = 200_000_000..800_000_000;

#[derive(Debug, PartialEq, Eq)]
pub struct StaticDataReport {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub message_part: MessagePart,
}

#[derive(Debug, PartialEq, Eq)]
/// Static Data Report messages have two different sub-message types.
/// The idea is that both get broadcast periodically.
pub enum MessagePart {
    /// Part A contains just the vessel name
    PartA {
        /// Name of the vessel in the report
        vessel_name: AsciiString,
    },
    /// Part B is further split into two parts, depending on whether
    /// the broadcasting entity is an auxiliary craft, or of the main
    /// ship
    PartB {
        ship_type: Option<ShipType>,
        vendor_id: AsciiString,
        model_serial: AsciiString,
        unit_model_code: u8,
        serial_number: u32,
        callsign: AsciiString,
        /// The ship that an auxiliary craft belongs to. This is sent in place of the
        /// dimensions, which are then all 0 (not available).
        mothership_mmsi: Option<u32>,
        dimension_to_bow: u16,
        dimension_to_stern: u16,
        dimension_to_port: u16,
        dimension_to_starboard: u16,
    },
    Unknown(u8),
}

impl MessagePart {
    pub(crate) fn read(bits: &mut BitReader, mmsi: u32) -> Result<Self> {
        let is_auxiliary_craft = (980_000_000..990_000_000).contains(&mmsi);
        Ok(match bits.u8(2)? {
            0 => Self::PartA {
                vessel_name: bits.text(120)?,
            },
            1 => {
                let ship_type = ShipType::parse(bits.u8(8)?);
                let vendor_id = bits.text(18)?;
                let model_serial = bits.clone().text(24)?;
                let unit_model_code = bits.u8(4)?;
                let serial_number = bits.u32(20)?;
                let callsign = bits.text(42)?;
                let mothership_mmsi = Some(bits.clone().u32(30)?)
                    .filter(|mmsi| is_auxiliary_craft && SHIP_MMSIS.contains(mmsi));
                let mut dimension = |count| match mothership_mmsi {
                    Some(_) => Ok(0),
                    None => bits.u16(count),
                };
                Self::PartB {
                    ship_type,
                    vendor_id,
                    model_serial,
                    unit_model_code,
                    serial_number,
                    callsign,
                    mothership_mmsi,
                    dimension_to_bow: dimension(9)?,
                    dimension_to_stern: dimension(9)?,
                    dimension_to_port: dimension(6)?,
                    dimension_to_starboard: dimension(6)?,
                }
            }
            part_number => Self::Unknown(part_number),
        })
    }
}

impl StaticDataReport {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        let message_type = bits.u8(6)?;
        let repeat_indicator = bits.u8(2)?;
        let mmsi = bits.u32(30)?;
        Ok(Self {
            message_type,
            repeat_indicator,
            mmsi,
            message_part: MessagePart::read(&mut bits, mmsi)?,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;

    #[test]
    fn test_part_a_message() {
        let bytestream = b"H6:lEgQL4r1<QDr0P4pN3KSKP00";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = StaticDataReport::parse(&bitstream).unwrap();
        assert_eq!(message.mmsi, 413996478);
        match message.message_part {
            MessagePart::PartA { vessel_name } => {
                assert_eq!(vessel_name, "WAN SHUN HANG 6868");
            }
            _ => panic!("Expected Message Part A"),
        }
    }

    #[test]
    fn test_part_b_main_vessel_message() {
        let bytestream = b"H3mr@L4NC=D62?P<7nmpl00@8220";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = StaticDataReport::parse(&bitstream).unwrap();
        assert_eq!(message.mmsi, 257855600);
        match message.message_part {
            MessagePart::PartB {
                ship_type,
                vendor_id,
                model_serial,
                callsign,
                dimension_to_stern,
                ..
            } => {
                assert_eq!(ship_type, Some(ShipType::Fishing));
                assert_eq!(vendor_id, "SMT");
                assert_eq!(model_serial, "FBO");
                assert_eq!(callsign, "LG6584");
                assert_eq!(dimension_to_stern, 8);
            }
            _ => panic!("Expected Message Part B"),
        }
    }

    #[test]
    fn test_part_b_auxiliary_vessel_message() {
        let bytestream = b"H>cfmI4UFC@0DAN00000000H3110";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = StaticDataReport::parse(&bitstream).unwrap();
        assert_eq!(message.mmsi, 985380196);
        match message.message_part {
            MessagePart::PartB {
                ship_type,
                vendor_id,
                serial_number,
                dimension_to_bow,
                mothership_mmsi,
                ..
            } => {
                assert_eq!(mothership_mmsi, None);
                assert_eq!(ship_type, Some(ShipType::PleasureCraft));
                assert_eq!(vendor_id, "VSP");
                assert_eq!(serial_number, 83038);
                assert_eq!(dimension_to_bow, 3);
            }
            _ => panic!("Expected Message Part B"),
        }
    }

    #[test]
    fn test_part_b_mothership() {
        let bytestream = b"H>cfmI4UFC@0DAN0000000?Ga1h0";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = StaticDataReport::parse(&bitstream).unwrap();
        assert!(matches!(
            message.message_part,
            MessagePart::PartB {
                mothership_mmsi: Some(257855600),
                dimension_to_bow: 0,
                dimension_to_starboard: 0,
                ..
            }
        ));
    }
}
