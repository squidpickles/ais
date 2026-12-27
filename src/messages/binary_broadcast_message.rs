//! Binary Broadcast Message (type 8)
use super::Bitstream;
use super::types::BinaryPayload;
use crate::errors::Result;

pub type MessageData = BinaryPayload;

#[derive(Debug, PartialEq, Eq)]
pub struct BinaryBroadcastMessage {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    /// Designated area code
    pub dac: u16,
    /// Functional ID
    pub fid: u8,
    pub data: MessageData,
}

impl BinaryBroadcastMessage {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            dac: bits.skip(2)?.u16(10)?,
            fid: bits.u8(6)?,
            data: bits.remaining_bytes()?,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;

    #[test]
    fn test_meteorological_hydrological_old() {
        // !AIVDM,1,1,,A,8@2<HW@0BkdhF0dcH5R`Q@kDJjD;WwfRwwwwwwwwwwwwwwwwwwwwwwwwwt0,2*60
        let bytestream = b"8@2<HW@0BkdhF0dcH5R`Q@kDJjD;WwfRwwwwwwwwwwwwwwwwwwwwwwwwwt0";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = BinaryBroadcastMessage::parse(&bitstream).unwrap();
        assert_eq!(report.message_type, 8);
        assert_eq!(report.repeat_indicator, 1);
        assert_eq!(report.mmsi, 2300061);
        assert_eq!(report.dac, 1);
        assert_eq!(report.fid, 11);
    }

    #[test]
    fn test_meteorological_hydrological_new() {
        // !AIVDM,1,1,,A,8@2R5Ph0GhEa?1bGBviEOwvlFR06EuOwgqriwnSwe7wvlOwwsAwwnSGmwvwt,0*64
        let bytestream = b"8@2R5Ph0GhEa?1bGBviEOwvlFR06EuOwgqriwnSwe7wvlOwwsAwwnSGmwvwt";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = BinaryBroadcastMessage::parse(&bitstream).unwrap();
        assert_eq!(report.message_type, 8);
        assert_eq!(report.repeat_indicator, 1);
        assert_eq!(report.mmsi, 2655619);
        assert_eq!(report.dac, 1);
        assert_eq!(report.fid, 31);
    }
}
