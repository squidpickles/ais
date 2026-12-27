//! Standard Class B Position Report (type 18)
use super::navigation::*;
use super::radio_status::RadioStatus;
use super::types::AssignedMode;
use super::Bitstream;
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub struct StandardClassBPositionReport {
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
    pub cs_unit: CarrierSense,
    pub has_display: bool,
    pub has_dsc: bool,
    pub whole_band: bool,
    pub accepts_message_22: bool,
    pub assigned_mode: AssignedMode,
    pub raim: bool,
    /// `None` if the message was cut short
    pub radio_status: Option<RadioStatus>,
}

impl StandardClassBPositionReport {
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
            cs_unit: CarrierSense::parse(bits.skip(2)?.u8(1)?),
            has_display: bits.bool()?,
            has_dsc: bits.bool()?,
            whole_band: bits.bool()?,
            accepts_message_22: bits.bool()?,
            assigned_mode: AssignedMode::parse(bits.u8(1)?),
            raim: bits.bool()?,
            radio_status: RadioStatus::read_with_selector(&mut bits),
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum CarrierSense {
    /// Class B SOTDMA unit
    Sotdma,
    /// Class B Carrier Sense unit
    CarrierSense,
}

impl CarrierSense {
    pub fn parse(val: u8) -> Self {
        match val {
            0 => Self::Sotdma,
            1 => Self::CarrierSense,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;
    use crate::messages::radio_status::SyncState;
    use crate::test_helpers::*;

    #[test]
    fn test_position() {
        let bytestream = b"B6:hQDh0029Pt<4TAS003h6TSP00";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = StandardClassBPositionReport::parse(&bitstream).unwrap();
        assert_eq!(report.message_type, 18);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 413933907);
        assert_eq!(report.speed_over_ground, Some(0.0));
        assert_eq!(report.position_accuracy, Accuracy::Unaugmented);
        f64_equal_naive(report.longitude.unwrap(), 72_097_304.0 / 600_000.0);
        f64_equal_naive(report.latitude.unwrap(), 19_154_480.0 / 600_000.0);
        assert_eq!(report.course_over_ground, Some(0.0));
        assert_eq!(report.true_heading, Some(480));
        assert_eq!(report.timestamp, 13);
        assert_eq!(report.cs_unit, CarrierSense::CarrierSense);
        assert!(!report.has_display);
        assert!(!report.has_dsc);
        assert!(report.whole_band);
        assert_eq!(report.assigned_mode, AssignedMode::Autonomous);
        assert!(!report.raim);
        if let Some(RadioStatus::Itdma(radio_status)) = report.radio_status {
            assert_eq!(radio_status.sync_state, SyncState::NumberOfReceivedStations);
            assert_eq!(radio_status.slot_increment, 0);
            assert_eq!(radio_status.num_slots, 0);
            assert!(!radio_status.keep);
        } else {
            panic!("Expected SOTDMA message");
        }
    }
}
