//! Static and Voyage Related Data (type 5)
use super::datetime::*;
use super::types::*;
use super::Bitstream;
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub struct StaticAndVoyageRelatedData {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub ais_version: u8,
    pub imo_number: u32,
    pub callsign: AsciiString,
    pub vessel_name: AsciiString,
    pub ship_type: Option<ShipType>,
    pub dimension_to_bow: u16,
    pub dimension_to_stern: u16,
    pub dimension_to_port: u16,
    pub dimension_to_starboard: u16,
    pub epfd_type: Option<EpfdType>,
    pub eta_month_utc: Option<u8>,
    pub eta_day_utc: Option<u8>,
    pub eta_hour_utc: u8,
    pub eta_minute_utc: Option<u8>,
    pub draught: f32,
    pub destination: AsciiString,
    pub dte: Dte,
}

impl StaticAndVoyageRelatedData {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            ais_version: bits.u8(2)?,
            imo_number: bits.u32(30)?,
            callsign: bits.text(42)?,
            vessel_name: bits.text(120)?,
            ship_type: ShipType::parse(bits.u8(8)?),
            dimension_to_bow: bits.u16(9)?,
            dimension_to_stern: bits.u16(9)?,
            dimension_to_port: bits.u16(6)?,
            dimension_to_starboard: bits.u16(6)?,
            epfd_type: EpfdType::parse(bits.u8(4)?),
            eta_month_utc: parse_month(bits.u8(4)?),
            eta_day_utc: parse_day(bits.u8(5)?),
            eta_hour_utc: bits.u8(5)?,
            eta_minute_utc: parse_minsec(bits.u8(6)?),
            draught: f32::from(bits.u8(8)?) / 10.0,
            destination: bits.text(bits.remaining().min(120))?,
            dte: if bits.remaining() > 0 {
                bits.u8(1)?.into()
            } else {
                Dte::default()
            },
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unreadable_literal)]
    use super::*;
    use crate::test_helpers::f32_equal_naive;

    #[test]
    fn test_type5_truncated() {
        let bytestream = b"5341U9`00000uCGCKL0u=@T4000000000000001?<@<47u;b004Sm51DQ0C@";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = StaticAndVoyageRelatedData::parse(&bitstream).unwrap();
        assert_eq!(message.message_type, 5);
        assert_eq!(message.repeat_indicator, 0);
        assert_eq!(message.mmsi, 205546790);
        assert_eq!(message.callsign, "OT5467");
        assert_eq!(
            message.ship_type,
            Some(ShipType::CargoNoAdditionalInformation)
        );
        assert_eq!(message.eta_month_utc, Some(4));
        assert_eq!(message.destination, "ROTTERDAM");
        assert_eq!(message.epfd_type, None);
        assert_eq!(message.dte, Dte::NotReady);
    }

    #[test]
    fn test_type5_multipart() {
        /*
        !AIVDM,2,1,2,A,53`soB8000010KSOW<0P4eDp4l6000000000000U0p<24t@P05H3S833CDP0,0*78
        !AIVDM,2,2,2,A,00000000000,2*26
        TODO: use parser here
        */
        let bytestream = b"53`soB8000010KSOW<0P4eDp4l6000000000000U0p<24t@P05H3S833CDP000000000000";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let message = StaticAndVoyageRelatedData::parse(&bitstream).unwrap();
        assert_eq!(message.message_type, 5);
        assert_eq!(message.repeat_indicator, 0);
        assert_eq!(message.mmsi, 244250440);
        assert_eq!(message.callsign, "PF8793");
        assert_eq!(message.ship_type, Some(ShipType::PleasureCraft));
        f32_equal_naive(message.draught, 2.1);
        assert_eq!(message.eta_month_utc, Some(1));
        assert_eq!(message.destination, "NL LMMR");
        assert_eq!(message.epfd_type, None);
        assert_eq!(message.dte, Dte::Ready);
    }
}
