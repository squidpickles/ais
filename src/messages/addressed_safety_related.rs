//! Addressed Safety-Related Message (type 12)
use super::types::Ais6BitText;
use super::Bitstream;
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub struct AddressedSafetyRelatedMessage {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub seqno: u8,
    pub dest_mmsi: u32,
    pub retransmit: bool,
    pub text: Ais6BitText,
}

impl AddressedSafetyRelatedMessage {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            seqno: bits.u8(2)?,
            dest_mmsi: bits.u32(30)?,
            retransmit: bits.bool()?,
            text: bits.skip(1)?.remaining_text()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type12_example_a() {
        let bytestream = b"<5?SIj1;GbD07??4";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = AddressedSafetyRelatedMessage::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 12);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 351853000);
        assert_eq!(report.seqno, 0);
        assert_eq!(report.dest_mmsi, 316123456);
        assert!(!report.retransmit);
        assert_eq!(report.text, "GOOD");
    }

    #[test]
    fn test_type12_example_b() {
        let bytestream = b"<42Lati0W:Ov=C7P6B?=Pjoihhjhqq0";
        let bitstream = crate::messages::unarmor(bytestream, 2).unwrap();
        let report = AddressedSafetyRelatedMessage::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 12);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 271002099);
        assert_eq!(report.seqno, 0);
        assert_eq!(report.dest_mmsi, 271002111);
        assert!(report.retransmit);
        assert_eq!(report.text, "MSG FROM 271002099");
    }
}
