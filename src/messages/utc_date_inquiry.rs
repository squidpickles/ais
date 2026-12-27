//! UTC/Date Inquiry (type 10)
use super::Bitstream;
use crate::errors::Result;

#[derive(Debug, PartialEq, Eq)]
pub struct UtcDateInquiry {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub dest_mmsi: u32,
}

impl UtcDateInquiry {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            dest_mmsi: bits.skip(2)?.u32(30)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type10_example_a() {
        let bytestream = b":5MlU41GMK6@";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = UtcDateInquiry::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 10);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 366814480);
        assert_eq!(report.dest_mmsi, 366832740);
    }

    #[test]
    fn test_type10_example_b() {
        let bytestream = b":6TMCD1GOS60";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = UtcDateInquiry::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 10);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 440882000);
        assert_eq!(report.dest_mmsi, 366972000);
    }
}
