//! ExtendedClass B Position Report (type 19)
use super::Bitstream;
use super::navigation::*;
use super::types::{AsciiString, AssignedMode, Dte, EpfdType, ShipType};
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub struct ExtendedClassBPositionReport {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub speed_over_ground: Option<f32>,
    pub position_accuracy: Accuracy,
    pub longitude: Option<f64>,
    pub latitude: Option<f64>,
    pub course_over_ground: Option<f32>,
    pub true_heading: Option<u16>,
    pub timestamp: u8,
    pub name: AsciiString,
    pub type_of_ship_and_cargo: Option<ShipType>,
    pub dimension_to_bow: u16,
    pub dimension_to_stern: u16,
    pub dimension_to_port: u16,
    pub dimension_to_starboard: u16,
    pub epfd_type: Option<EpfdType>,
    pub raim: bool,
    pub dte: Dte,
    pub assigned_mode: AssignedMode,
}

impl ExtendedClassBPositionReport {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            speed_over_ground: parse_speed_over_ground(bits.skip(8)?.u16(10)?),
            position_accuracy: Accuracy::parse(bits.u8(1)?),
            longitude: parse_longitude(bits.i32(28)?),
            latitude: parse_latitude(bits.i32(27)?),
            course_over_ground: parse_cog(bits.u16(12)?),
            true_heading: parse_heading(bits.u16(9)?),
            timestamp: bits.u8(6)?,
            name: bits.skip(4)?.text(120)?,
            type_of_ship_and_cargo: ShipType::parse(bits.u8(8)?),
            dimension_to_bow: bits.u16(9)?,
            dimension_to_stern: bits.u16(9)?,
            dimension_to_port: bits.u16(6)?,
            dimension_to_starboard: bits.u16(6)?,
            epfd_type: EpfdType::parse(bits.u8(4)?),
            raim: bits.bool()?,
            dte: bits.u8(1)?.into(),
            assigned_mode: AssignedMode::parse(bits.u8(1)?),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;
    use crate::test_helpers::*;

    #[test]
    fn test_position() {
        let bytestream = b"C6:ijoP00:9NNF4TEspILDN0Vc0jNc1WWV0000000000S2<6R20P";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = ExtendedClassBPositionReport::parse(&bitstream).unwrap();
        assert_eq!(report.message_type, 19);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 413954782);
        assert_eq!(report.speed_over_ground, Some(0.0));
        assert_eq!(report.position_accuracy, Accuracy::Dgps);
        f64_equal_naive(report.longitude.unwrap(), 72_077_100.0 / 600_000.0);
        f64_equal_naive(report.latitude.unwrap(), 19_158_974.0 / 600_000.0);
        assert_eq!(report.course_over_ground, Some(40.7));
        assert_eq!(report.true_heading, Some(40));
        assert_eq!(report.timestamp, 60);
        assert_eq!(report.name, "SU YOU 333");
        assert_eq!(report.type_of_ship_and_cargo, Some(ShipType::Cargo));
        assert_eq!(report.dimension_to_bow, 35);
        assert_eq!(report.dimension_to_stern, 13);
        assert_eq!(report.dimension_to_port, 4);
        assert_eq!(report.dimension_to_starboard, 4);
        assert_eq!(report.epfd_type, None);
        assert!(!report.raim);
        assert_eq!(report.dte, Dte::NotReady);
        assert_eq!(report.assigned_mode, AssignedMode::Autonomous);
    }
}
