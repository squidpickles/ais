//! Assignment Mode Command (type 16)

use super::Bitstream;
use crate::errors::Result;

#[derive(Debug, PartialEq, Eq)]
pub struct AssignmentModeCommand {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub mmsi1: u32,
    pub offset1: u16,
    pub increment1: u16,
    pub mmsi2: Option<u32>,
    pub offset2: Option<u16>,
    pub increment2: Option<u16>,
}

impl AssignmentModeCommand {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        let mut command = Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            mmsi1: bits.skip(2)?.u32(30)?,
            offset1: bits.u16(12)?,
            increment1: bits.u16(10)?,
            mmsi2: None,
            offset2: None,
            increment2: None,
        };
        if bits.remaining() >= 52 {
            command.mmsi2 = Some(bits.u32(30)?);
            command.offset2 = Some(bits.u16(12)?);
            command.increment2 = Some(bits.u16(10)?);
        }
        Ok(command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type16_example_1_single_station() {
        let bytestream = b"@01uEO@mMk7P<P00";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = AssignmentModeCommand::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 16);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 2053501);
        assert_eq!(report.mmsi1, 224251000);
        assert_eq!(report.offset1, 200);
        assert_eq!(report.increment1, 0);
        assert_eq!(report.mmsi2, None);
        assert_eq!(report.offset2, None);
        assert_eq!(report.increment2, None);
    }

    #[test]
    fn test_type16_example_2_single_station() {
        let bytestream = b"@01uEO@hsqJ0<P00";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = AssignmentModeCommand::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 16);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 2053501);
        assert_eq!(report.mmsi1, 205252000);
        assert_eq!(report.offset1, 200);
        assert_eq!(report.increment1, 0);
        assert_eq!(report.mmsi2, None);
        assert_eq!(report.offset2, None);
        assert_eq!(report.increment2, None);
    }

    #[test]
    fn test_type16_example_with_two_stations() {
        let bytestream = b"@6STUk004lQ206bCKNOBAb6SJ@5s";
        let bitstream = crate::messages::unarmor(bytestream, 0).unwrap();
        let report = AssignmentModeCommand::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 16);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 439952844);
        assert_eq!(report.mmsi1, 315920);
        assert_eq!(report.offset1, 2049);
        assert_eq!(report.increment1, 681);
        assert_eq!(report.mmsi2, Some(230137673));
        assert_eq!(report.offset2, Some(424));
        assert_eq!(report.increment2, Some(419));
    }
}
