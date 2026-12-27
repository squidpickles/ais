use super::bits::BitReader;
use crate::errors::Result;

#[derive(Debug, PartialEq, Eq)]
pub enum RadioStatus {
    Sotdma(SotdmaMessage),
    Itdma(ItdmaMessage),
}

impl RadioStatus {
    pub(crate) fn read_for_type(bits: &mut BitReader, message_type: u8) -> Option<Self> {
        match message_type {
            3 => ItdmaMessage::read(bits).map(Self::Itdma).ok(),
            _ => SotdmaMessage::read(bits).map(Self::Sotdma).ok(),
        }
    }

    pub(crate) fn read_with_selector(bits: &mut BitReader) -> Option<Self> {
        if bits.bool().ok()? {
            ItdmaMessage::read(bits).map(Self::Itdma).ok()
        } else {
            SotdmaMessage::read(bits).map(Self::Sotdma).ok()
        }
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum SyncState {
    UtcDirect,
    UtcIndirect,
    BaseStation,
    NumberOfReceivedStations,
    Unknown(u8),
}

impl SyncState {
    pub fn parse(data: u8) -> Self {
        match data {
            0 => SyncState::UtcDirect,
            1 => SyncState::UtcIndirect,
            2 => SyncState::BaseStation,
            3 => SyncState::NumberOfReceivedStations,
            // TODO: maybe this should panic?
            _ => Self::Unknown(data),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SubMessage {
    SlotOffset(i16),
    UtcHourAndMinute(u8, u8),
    SlotNumber(u16),
    ReceivedStations(u16),
}

impl SubMessage {
    fn read(bits: &mut BitReader, slot_timeout: u8) -> Result<Self> {
        Ok(match slot_timeout {
            0 => Self::SlotOffset(bits.u16(14)? as i16),
            1 => {
                let hour = bits.u8(5)?;
                let minute = bits.skip(1)?.u8(6)?;
                bits.skip(2)?;
                Self::UtcHourAndMinute(hour, minute)
            }
            2 | 4 | 6 => Self::SlotNumber(bits.u16(14)?),
            _ => Self::ReceivedStations(bits.u16(14)?),
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct SotdmaMessage {
    pub sync_state: SyncState,
    pub slot_timeout: u8,
    pub sub_message: SubMessage,
}

impl SotdmaMessage {
    pub(crate) fn read(bits: &mut BitReader) -> Result<Self> {
        let sync_state = SyncState::parse(bits.u8(2)?);
        let slot_timeout = bits.u8(3)?;
        Ok(Self {
            sync_state,
            slot_timeout,
            sub_message: SubMessage::read(bits, slot_timeout)?,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ItdmaMessage {
    pub sync_state: SyncState,
    pub slot_increment: i16,
    pub num_slots: u8,
    pub keep: bool,
}

impl ItdmaMessage {
    pub(crate) fn read(bits: &mut BitReader) -> Result<Self> {
        Ok(Self {
            sync_state: SyncState::parse(bits.u8(2)?),
            slot_increment: bits.u16(13)? as i16,
            num_slots: bits.u8(3)?,
            keep: bits.bool()?,
        })
    }
}
