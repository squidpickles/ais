//! Data Link Management Message (type 20)
use super::bits::BitReader;
use super::Bitstream;
use crate::collections::{push, List};
use crate::errors::Result;

#[derive(Debug, PartialEq, Eq)]
pub struct SlotReservation {
    pub offset: u16,
    pub num_slots: u8,
    pub timeout: u8,
    pub increment: u16,
}

impl SlotReservation {
    const BITS: usize = 30;

    pub(crate) fn read(bits: &mut BitReader) -> Result<Self> {
        Ok(Self {
            offset: bits.u16(12)?,
            num_slots: bits.u8(4)?,
            timeout: bits.u8(3)?,
            increment: bits.u16(11)?,
        })
    }

    fn read_list(bits: &mut BitReader) -> Result<SlotReservationList> {
        let mut reservations = SlotReservationList::default();
        push(&mut reservations, Self::read(bits)?)?;
        while reservations.len() < 4 && bits.remaining() >= Self::BITS {
            push(&mut reservations, Self::read(bits)?)?;
        }
        Ok(reservations)
    }
}

pub type SlotReservationList = List<SlotReservation, 4>;

#[derive(Debug, PartialEq, Eq)]
pub struct DataLinkManagementMessage {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub reservations: SlotReservationList,
}

impl DataLinkManagementMessage {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            reservations: SlotReservation::read_list(bits.skip(2)?)?,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;

    #[test]
    fn test_2_slots() {
        let bytestream = b"D02<HjiUHBfr<`E6D0";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = DataLinkManagementMessage::parse(&bitstream).unwrap();
        assert_eq!(report.message_type, 20);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 2300107);
        assert_eq!(report.reservations.len(), 2);
        assert_eq!(report.reservations[0].num_slots, 1);
        assert_eq!(report.reservations[1].increment, 1125);
    }

    #[test]
    fn test_3_slots() {
        let bytestream = b"D02;bK0RlLfq6DM6DA8u6D0";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = DataLinkManagementMessage::parse(&bitstream).unwrap();
        assert_eq!(report.message_type, 20);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 2288236);
        assert_eq!(report.reservations.len(), 3);
        assert_eq!(report.reservations[1].num_slots, 1);
        assert_eq!(report.reservations[2].increment, 1125);
    }
}
