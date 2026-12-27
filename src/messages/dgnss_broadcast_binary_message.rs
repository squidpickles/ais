//! DGNSS Broadcast Binary Message (type 17)
use super::Bitstream;
use super::bits::BitReader;
use super::navigation::*;
use super::types::BinaryPayload;
use crate::errors::Result;

pub type CorrectionData = BinaryPayload;

#[derive(Debug, PartialEq)]
pub struct DgnssBroadcastBinaryMessage {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub longitude: Option<f64>,
    pub latitude: Option<f64>,
    pub payload: DifferentialCorrectionData,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DifferentialCorrectionData {
    pub message_type: u8,
    pub station_id: u16,
    pub z_count: u16,
    pub sequence_number: u8,
    pub n: u8,
    pub health: u8,
    pub data: CorrectionData,
}

impl DifferentialCorrectionData {
    pub(crate) fn read(bits: &mut BitReader) -> Result<Self> {
        Ok(Self {
            message_type: bits.u8(6)?,
            station_id: bits.u16(10)?,
            z_count: bits.u16(13)?,
            sequence_number: bits.u8(3)?,
            n: bits.u8(5)?,
            health: bits.u8(3)?,
            data: bits.remaining_bytes()?,
        })
    }
}

impl DgnssBroadcastBinaryMessage {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            longitude: parse_longitude_min_10(bits.skip(2)?.i32(18)?),
            latitude: parse_latitude_min_10(bits.i32(17)?),
            payload: DifferentialCorrectionData::read(bits.skip(5)?)?,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;
    use crate::test_helpers::*;

    #[test]
    fn test_message() {
        let bytestream =
            b"A02VqLPA4I6C07h5Ed1h<OrsuBTTwS?r:C?w`?la<gno1RTRwSP9:BcurA8a:Oko02TSwu8<:Jbb";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = DgnssBroadcastBinaryMessage::parse(&bitstream).unwrap();
        assert_eq!(message.message_type, 17);
        assert_eq!(message.repeat_indicator, 0);
        assert_eq!(message.mmsi, 2734450);
        f64_equal_naive(message.longitude.unwrap(), 17_478.0 / 600.0);
        f64_equal_naive(message.latitude.unwrap(), 35_992.0 / 600.0);
        assert_eq!(message.payload.z_count, 2776);
        assert_eq!(message.payload.data.len(), 42);
    }
}
