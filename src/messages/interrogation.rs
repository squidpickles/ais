//! Interrogation (type 15)
use super::bits::BitReader;
use super::Bitstream;
use crate::collections::{push, List};
use crate::errors::Result;

#[derive(Debug, PartialEq, Eq)]
pub struct Message {
    pub message_type: u8,
    pub slot_offset: Option<u16>,
}

impl Message {
    pub(crate) fn read(bits: &mut BitReader) -> Result<Self> {
        Ok(Self {
            message_type: bits.u8(6)?,
            slot_offset: if bits.remaining() >= 12 {
                Some(bits.u16(12)?).filter(|&offset| offset != 0)
            } else {
                None
            },
        })
    }
}

pub type MessageList = List<Message, 3>;

#[derive(Debug, PartialEq, Eq)]
pub struct Station {
    pub mmsi: u32,
    pub messages: MessageList,
}

impl Station {
    pub(crate) fn read(bits: &mut BitReader) -> Result<Self> {
        let mut station = Self::read_single(bits)?;
        if bits.remaining() >= 8 {
            let message = Message::read(bits.skip(2)?)?;
            if message.message_type != 0 || message.slot_offset.is_some() {
                push(&mut station.messages, message)?;
            }
        }
        Ok(station)
    }

    fn read_single(bits: &mut BitReader) -> Result<Self> {
        let mmsi = bits.u32(30)?;
        let mut messages = MessageList::default();
        push(&mut messages, Message::read(bits)?)?;
        Ok(Self { mmsi, messages })
    }
}

pub type StationList = List<Station, 2>;

#[derive(Debug, PartialEq, Eq)]
pub struct Interrogation {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub stations: StationList,
}

impl Interrogation {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        let mut interrogation = Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            stations: StationList::default(),
        };
        push(&mut interrogation.stations, Station::read(bits.skip(2)?)?)?;
        if bits.remaining() >= 38 {
            push(
                &mut interrogation.stations,
                Station::read_single(bits.skip(2)?)?,
            )?;
        }
        Ok(interrogation)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;

    #[test]
    fn test_type15_short() {
        let bytestream = b"?03Owo@nwsI0D00";
        let bitstream = crate::messages::unarmor(bytestream, 2).unwrap();
        let message = Interrogation::parse(&bitstream).unwrap();
        assert_eq!(message.message_type, 15);
        assert_eq!(message.repeat_indicator, 0);
        assert_eq!(message.mmsi, 3669981);
        assert_eq!(message.stations.len(), 1);
        let station = &message.stations[0];
        assert_eq!(station.mmsi, 230682000);
        assert_eq!(station.messages.len(), 1);
        let submessage = &station.messages[0];
        assert_eq!(submessage.message_type, 5);
        assert!(submessage.slot_offset.is_none());
    }

    #[test]
    fn test_type15_busy() {
        let bytestream = b"?>eq`dAh3`TQP00";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = Interrogation::parse(&bitstream).unwrap();
        assert_eq!(message.message_type, 15);
        assert_eq!(message.repeat_indicator, 0);
        assert_eq!(message.mmsi, 987654321);
        assert_eq!(message.stations.len(), 1);
        let station = &message.stations[0];
        assert_eq!(station.mmsi, 470000200);
        assert_eq!(station.messages.len(), 1);
        let submessage = &station.messages[0];
        assert_eq!(submessage.message_type, 24);
        assert!(submessage.slot_offset.is_none());
    }

    #[test]
    fn test_type15_two_stations() {
        let bytestream = b"?03Owo@nwsI0D000001mg=5@p:P";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = Interrogation::parse(&bitstream).unwrap();
        assert_eq!(message.stations.len(), 2);
        let station = &message.stations[1];
        assert_eq!(station.mmsi, 123456789);
        assert_eq!(station.messages.len(), 1);
        assert_eq!(station.messages[0].message_type, 3);
        assert_eq!(station.messages[0].slot_offset, Some(2090));
    }

    #[test]
    fn test_type15_longer() {
        let bytestream = b"?04759iVhc2lD003000";
        let bitstream = crate::messages::unarmor(bytestream, 2).unwrap();
        let message = Interrogation::parse(&bitstream).unwrap();
        assert_eq!(message.message_type, 15);
        assert_eq!(message.repeat_indicator, 0);
        assert_eq!(message.mmsi, 4310311);
        assert_eq!(message.stations.len(), 1);
        let station = &message.stations[0];
        assert_eq!(station.mmsi, 431008813);
        assert_eq!(station.messages.len(), 2);
        let submessage = &station.messages[0];
        assert_eq!(submessage.message_type, 5);
        assert!(submessage.slot_offset.is_none());
        let submessage = &station.messages[1];
        assert_eq!(submessage.message_type, 3);
        assert!(submessage.slot_offset.is_none());
    }
}
