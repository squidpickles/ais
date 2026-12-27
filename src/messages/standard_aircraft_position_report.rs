//! Standard SAR Aircraft Position Report (type 9)
use super::Bitstream;
use super::navigation::*;
use super::radio_status::RadioStatus;
use super::types::{AssignedMode, Dte};
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub struct SARPositionReport {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub altitude: Option<u16>,
    pub speed_over_ground: Option<f32>,
    pub position_accuracy: Accuracy,
    pub longitude: Option<f64>,
    pub latitude: Option<f64>,
    pub course_over_ground: Option<f32>,
    pub timestamp: u8,
    pub dte: Dte,
    pub assigned_mode: AssignedMode,
    pub raim: bool,
    /// `None` if the message was cut short
    pub radio_status: Option<RadioStatus>,
}

impl SARPositionReport {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            altitude: parse_altitude(bits.u16(12)?),
            speed_over_ground: parse_speed_over_ground_sar(bits.u16(10)?),
            position_accuracy: Accuracy::parse(bits.u8(1)?),
            longitude: parse_longitude(bits.i32(28)?),
            latitude: parse_latitude(bits.i32(27)?),
            course_over_ground: parse_cog(bits.u16(12)?),
            timestamp: bits.u8(6)?,
            dte: bits.skip(8)?.u8(1)?.into(),
            assigned_mode: AssignedMode::parse(bits.skip(3)?.u8(1)?),
            raim: bits.bool()?,
            radio_status: RadioStatus::read_with_selector(&mut bits),
        })
    }
}

/// Parse the altitude field
fn parse_altitude(data: u16) -> Option<u16> {
    match data {
        4095 => None,       // Altitude not available
        4094 => Some(4094), // 4094 meters or higher
        _ => Some(data),
    }
}

/// Parse the speed over ground for SAR Position Report (type 9)
fn parse_speed_over_ground_sar(data: u16) -> Option<f32> {
    match data {
        1023 => None,         // Speed not available
        1022 => Some(1022.0), // 1022 knots or higher
        _ => Some(data as f32),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;
    use crate::messages::radio_status::{SubMessage, SyncState};
    use crate::test_helpers::*;

    #[test]
    fn test_type9_example() {
        let bytestream = b"91b55wi;hbOS@OdQAC062Ch2089h";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = SARPositionReport::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 9);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 111232511);
        assert_eq!(report.altitude, Some(303));
        assert_eq!(report.speed_over_ground, Some(42.0));
        assert_eq!(report.position_accuracy, Accuracy::Unaugmented);
        f64_equal_naive(report.longitude.unwrap(), -3_767_306.0 / 600_000.0);
        f64_equal_naive(report.latitude.unwrap(), 34_886_400.0 / 600_000.0);
        assert_eq!(report.course_over_ground, Some(154.5));
        assert_eq!(report.timestamp, 15);
        assert_eq!(report.dte, Dte::NotReady);
        if let Some(RadioStatus::Sotdma(radio_status)) = report.radio_status {
            assert_eq!(radio_status.sync_state, SyncState::UtcDirect);
            assert_eq!(radio_status.slot_timeout, 2);
            assert_eq!(radio_status.sub_message, SubMessage::SlotNumber(624));
        } else {
            panic!("Expected SOTDMA message");
        }
        assert!(!report.raim);
    }
}
