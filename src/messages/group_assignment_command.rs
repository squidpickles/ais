//! Group Assignment Command (type 23)
use core::time::Duration;

use super::navigation::*;
use super::types::*;
use super::Bitstream;
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub enum TransmitMode {
    TxATxBRxARxB,
    TxARxARxB,
    TxBRxaRxB,
    Reserved,
}

impl From<u8> for TransmitMode {
    fn from(data: u8) -> Self {
        match data {
            0 => Self::TxATxBRxARxB,
            1 => Self::TxARxARxB,
            2 => Self::TxBRxaRxB,
            _ => Self::Reserved,
        }
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum StationType {
    AllMobiles,
    Reserved,
    AllClassB,
    SarAirborneMobile,
    AidToNavigation,
    ClassBShipborneMobile,
    RegionalUseAndInlandWaterways,
}

impl From<u8> for StationType {
    fn from(data: u8) -> Self {
        match data {
            0 => Self::AllMobiles,
            2 => Self::AllClassB,
            3 => Self::SarAirborneMobile,
            4 => Self::AidToNavigation,
            5 => Self::ClassBShipborneMobile,
            6..=9 => Self::RegionalUseAndInlandWaterways,
            _ => Self::Reserved,
        }
    }
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum StationInterval {
    AsAutonomousMode,
    Span(Duration),
    NextShorterInterval,
    NextLongerInterval,
    Reserved(u8),
}

impl From<u8> for StationInterval {
    fn from(data: u8) -> Self {
        match data {
            0 => Self::AsAutonomousMode,
            1 => Self::Span(Duration::from_secs(600)),
            2 => Self::Span(Duration::from_secs(360)),
            3 => Self::Span(Duration::from_secs(180)),
            4 => Self::Span(Duration::from_secs(60)),
            5 => Self::Span(Duration::from_secs(30)),
            6 => Self::Span(Duration::from_secs(15)),
            7 => Self::Span(Duration::from_secs(10)),
            8 => Self::Span(Duration::from_secs(5)),
            9 => Self::NextShorterInterval,
            10 => Self::NextLongerInterval,
            _ => Self::Reserved(data),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct GroupAssignmentCommand {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub ne_longitude: Option<f64>,
    pub ne_latitude: Option<f64>,
    pub sw_longitude: Option<f64>,
    pub sw_latitude: Option<f64>,
    pub station_type: StationType,
    pub ship_type: Option<ShipType>,
    pub tx_rx_mode: TransmitMode,
    pub report_interval: StationInterval,
    pub quiet_time: Option<u8>,
}

impl GroupAssignmentCommand {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            ne_longitude: parse_longitude_min_10(bits.skip(2)?.i32(18)?),
            ne_latitude: parse_latitude_min_10(bits.i32(17)?),
            sw_longitude: parse_longitude_min_10(bits.i32(18)?),
            sw_latitude: parse_latitude_min_10(bits.i32(17)?),
            station_type: bits.u8(4)?.into(),
            ship_type: ShipType::parse(bits.u8(8)?),
            tx_rx_mode: bits.skip(22)?.u8(2)?.into(),
            report_interval: bits.u8(4)?.into(),
            quiet_time: Some(bits.u8(4)?).filter(|&minutes| minutes != 0),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::zero_prefixed_literal)]
    #![allow(clippy::unreadable_literal)]
    use super::*;
    use crate::test_helpers::*;

    #[test]
    fn test_type23() {
        let bytestream = b"G02OHAP8aLvg@@b1tF600000;00";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = GroupAssignmentCommand::parse(&bitstream).unwrap();
        assert_eq!(message.message_type, 23);
        assert_eq!(message.repeat_indicator, 0);
        assert_eq!(message.mmsi, 2611270);
        f64_equal_naive(message.ne_longitude.unwrap(), 8_855.0 / 600.0);
        f64_equal_naive(message.ne_latitude.unwrap(), 32_122.0 / 600.0);
        f64_equal_naive(message.sw_longitude.unwrap(), 8_528.0 / 600.0);
        f64_equal_naive(message.sw_latitude.unwrap(), 31_832.0 / 600.0);
        assert_eq!(
            message.station_type,
            StationType::RegionalUseAndInlandWaterways,
        );
        assert_eq!(message.ship_type, None);
        assert_eq!(message.tx_rx_mode, TransmitMode::TxATxBRxARxB);
        assert_eq!(message.report_interval, StationInterval::Reserved(11));
        assert_eq!(message.quiet_time, None);
    }
}
