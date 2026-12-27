//! Safety-Related Acknowledge (type 13)
use super::Bitstream;
use crate::errors::Result;

pub use super::types::{Acknowledgement, AcknowledgementList};

#[derive(Debug, PartialEq, Eq)]
pub struct SafetyRelatedAcknowledge {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub acks: AcknowledgementList,
}

impl SafetyRelatedAcknowledge {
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
    fn test_type13_example() {
        let bytestream = b"=39UOj0jFs9R";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = SafetyRelatedAcknowledge::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 13);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 211378120);
        assert_eq!(report.acks.len(), 1);
        let ack = &report.acks[0];
        assert_eq!(ack.mmsi, 211217560);
        assert_eq!(ack.seq_num, 2);
    }
}
