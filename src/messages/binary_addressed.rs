//! Binary Addressed Message (type 6)
use super::types::BinaryPayload;
use super::Bitstream;
use crate::errors::Result;

pub type MessageData = BinaryPayload;

#[derive(Debug, PartialEq)]
pub struct BinaryAddressedMessage {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub seqno: u8,
    pub dest_mmsi: u32,
    pub retransmit: bool,
    pub dac: u16,
    pub fid: u8,
    pub data: MessageData,
}

impl BinaryAddressedMessage {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            seqno: bits.u8(2)?,
            dest_mmsi: bits.u32(30)?,
            retransmit: bits.bool()?,
            dac: bits.skip(1)?.u16(10)?,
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
    fn test_type6_example_1() {
        let bytestream = b"6B?n;be:cbapalgc;i6?Ow4";
        let bitstream = crate::messages::unarmor(bytestream, 2).unwrap();
        let report = BinaryAddressedMessage::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 6);
        assert_eq!(report.repeat_indicator, 1);
        assert_eq!(report.mmsi, 150834090);
        assert_eq!(report.seqno, 3);
        assert_eq!(report.dest_mmsi, 313240222);
        assert!(!report.retransmit);
        assert_eq!(report.dac, 669);
        assert_eq!(report.fid, 11);

        let expected_data: MessageData = [0xeb, 0x2f, 0x11, 0x8f, 0x7f, 0xf1].into_iter().collect();
        assert_eq!(report.data, expected_data);
    }

    #[test]
    fn test_type6_example_2() {
        let bytestream = b"6>jR0600V:C0>da4P106P00";
        let bitstream = crate::messages::unarmor(bytestream, 2).unwrap();
        let report = BinaryAddressedMessage::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 6);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 992509976);
        assert_eq!(report.seqno, 0);
        assert_eq!(report.dest_mmsi, 2500912);
        assert!(!report.retransmit);
        assert_eq!(report.dac, 235);
        assert_eq!(report.fid, 10);

        let expected_data: MessageData = [0x44, 0x80, 0x10, 0x06, 0x80, 0x00].into_iter().collect();
        assert_eq!(report.data, expected_data);
    }
}
