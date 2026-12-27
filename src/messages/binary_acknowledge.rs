//! Binary Acknowledge (type 7)
use super::Bitstream;
use crate::errors::Result;

pub use super::types::{Acknowledgement, AcknowledgementList};

#[derive(Debug, PartialEq, Eq)]
pub struct BinaryAcknowledge {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub acks: AcknowledgementList,
}

impl BinaryAcknowledge {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            acks: Acknowledgement::read_list(bits.skip(2)?)?,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;

    #[test]
    fn test_type7_example_1() {
        let bytestream = b"702R5`hwCt40";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = BinaryAcknowledge::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 7);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 2655651);
        assert_eq!(report.acks.len(), 1);
        let ack = &report.acks[0];
        assert_eq!(ack.mmsi, 265547840);
        assert_eq!(ack.seq_num, 0);
    }

    #[test]
    fn test_type7_example_2() {
        let bytestream = b"702R5`hwCjq8";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = BinaryAcknowledge::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 7);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 2655651);
        assert_eq!(report.acks.len(), 1);
        let ack = &report.acks[0];
        assert_eq!(ack.mmsi, 265538450);
        assert_eq!(ack.seq_num, 0);

        // Ensure other MMSIs are not present
        assert!(report.acks.get(1).is_none());
        assert!(report.acks.get(2).is_none());
        assert!(report.acks.get(3).is_none());
    }
}
