//! Long Range AIS Broadcast message (type 27)
use super::Bitstream;
use super::navigation::*;
use super::position_report::NavigationStatus;
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub struct LongRangeAisBroadcastMessage {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub position_accuracy: Accuracy,
    pub raim: bool,
    pub navigation_status: Option<NavigationStatus>,
    pub longitude: Option<f64>,
    pub latitude: Option<f64>,
    pub speed_over_ground: Option<f32>,
    pub course_over_ground: Option<f32>,
    pub gnss_position_status: bool,
}

impl LongRangeAisBroadcastMessage {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            position_accuracy: Accuracy::parse(bits.u8(1)?),
            raim: bits.bool()?,
            navigation_status: NavigationStatus::parse(bits.u8(4)?),
            longitude: parse_longitude_min_10(bits.i32(18)?),
            latitude: parse_latitude_min_10(bits.i32(17)?),
            speed_over_ground: parse_speed_over_ground_62(bits.u16(6)?),
            course_over_ground: parse_cog_511(bits.u16(9)?),
            gnss_position_status: bits.bool()?,
        })
    }
}

/// Parse the speed over ground for Long Range AIS Broadcast Message (type 27)
fn parse_speed_over_ground_62(data: u16) -> Option<f32> {
    match data {
        63 => None,             // Speed not available
        _ => Some(data as f32), // Speed in knots (0-62)
    }
}

/// Parse the course over ground for Long Range AIS Broadcast Message (type 27)
fn parse_cog_511(data: u16) -> Option<f32> {
    match data {
        511 => None,            // Course not available
        _ => Some(data as f32), // Course in degrees (0-359)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use crate::test_helpers::f64_equal_naive;

    use super::*;
    // use crate::test_helpers::*;
    #[test]
    fn test_type27_example() {
        let bytestream = b"KC5E2b@U19PFdLbMuc5=ROv62<7m";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = LongRangeAisBroadcastMessage::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 27);
        assert_eq!(report.repeat_indicator, 1);
        assert_eq!(report.mmsi, 206914217);
        assert_eq!(report.position_accuracy, Accuracy::Unaugmented);
        assert!(!report.raim);
        assert_eq!(
            report.navigation_status,
            Some(NavigationStatus::NotUnderCommand)
        );
        f64_equal_naive(report.longitude.unwrap(), 82_214.0 / 600.0);
        f64_equal_naive(report.latitude.unwrap(), 2_904.0 / 600.0);
        assert_eq!(report.speed_over_ground, Some(57.0));
        assert_eq!(report.course_over_ground, Some(167.0));
        assert!(!report.gnss_position_status);
    }

    #[test]
    fn test_type27_position_not_available() {
        let bytestream = b"K01;FQh6`>6bT000";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = LongRangeAisBroadcastMessage::parse(&bitstream).unwrap();

        assert_eq!(report.longitude, None);
        assert_eq!(report.latitude, None);
    }

    #[test]
    fn test_type27_signed_example() {
        let bytestream = b"K01;FQh?PbtE3P00";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = LongRangeAisBroadcastMessage::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 27);
        assert_eq!(report.mmsi, 1234567);
        f64_equal_naive(report.longitude.unwrap(), -8_021.0 / 600.0);
        f64_equal_naive(report.latitude.unwrap(), -30_073.0 / 600.0);
    }
}
