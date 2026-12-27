//! UTC/Date Response (type 11)
use super::datetime::*;
use super::navigation::*;
use super::radio_status::RadioStatus;
use super::types::*;
use super::Bitstream;
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub struct UtcDateResponse {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub year: Option<u16>,
    pub month: Option<u8>,
    pub day: Option<u8>,
    pub hour: u8,
    pub minute: Option<u8>,
    pub second: Option<u8>,
    pub fix_quality: Accuracy,
    pub longitude: Option<f64>,
    pub latitude: Option<f64>,
    pub epfd_type: Option<EpfdType>,
    pub raim: bool,
    /// `None` if the message was cut short
    pub radio_status: Option<RadioStatus>,
}

impl UtcDateResponse {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        let message_type = bits.u8(6)?;
        Ok(Self {
            message_type,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            year: parse_year(bits.u16(14)?),
            month: parse_month(bits.u8(4)?),
            day: parse_day(bits.u8(5)?),
            hour: bits.u8(5)?,
            minute: parse_minsec(bits.u8(6)?),
            second: parse_minsec(bits.u8(6)?),
            fix_quality: Accuracy::parse(bits.u8(1)?),
            longitude: parse_longitude(bits.i32(28)?),
            latitude: parse_latitude(bits.i32(27)?),
            epfd_type: EpfdType::parse(bits.u8(4)?),
            raim: bits.skip(10)?.bool()?,
            radio_status: RadioStatus::read_for_type(&mut bits, message_type),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::zero_prefixed_literal)]
    #![allow(clippy::unreadable_literal)]
    use super::*;
    use crate::messages::radio_status::{SubMessage, SyncState};
    use crate::test_helpers::*;

    #[test]
    fn test_type11() {
        let bytestream = b";03sl8AvA;5AO7gnf@<FdSA00000";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = UtcDateResponse::parse(&bitstream).unwrap();
        assert_eq!(message.message_type, 11);
        assert_eq!(message.repeat_indicator, 0);
        assert_eq!(message.mmsi, 4125729);
        assert_eq!(message.year, Some(2020));
        assert_eq!(message.month, Some(4));
        assert_eq!(message.day, Some(22));
        assert_eq!(message.hour, 5);
        assert_eq!(message.minute, Some(17));
        assert_eq!(message.second, Some(31));
        assert_eq!(message.fix_quality, Accuracy::Unaugmented);
        f64_equal_naive(message.longitude.unwrap(), 64_992_712.0 / 600_000.0);
        f64_equal_naive(message.latitude.unwrap(), 12_954_765.0 / 600_000.0);
        assert_eq!(message.epfd_type, Some(EpfdType::Gps));
        assert!(!message.raim);
        if let Some(RadioStatus::Sotdma(radio_status)) = message.radio_status {
            assert_eq!(radio_status.sync_state, SyncState::UtcDirect);
            assert_eq!(radio_status.slot_timeout, 0);
            assert_eq!(radio_status.sub_message, SubMessage::SlotOffset(0));
        } else {
            panic!("Expected SOTDMA message");
        }
    }
}
