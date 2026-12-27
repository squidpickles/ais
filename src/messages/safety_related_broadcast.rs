//! Safety-Related Broadcast Message (type 14)
use super::Bitstream;
use super::types::Ais6BitText;
use crate::errors::Result;

#[derive(Debug, PartialEq)]
pub struct SafetyRelatedBroadcastMessage {
    pub message_type: u8,
    pub repeat_indicator: u8,
    pub mmsi: u32,
    pub text: Ais6BitText,
}

impl SafetyRelatedBroadcastMessage {
    pub fn parse(bits: &Bitstream) -> Result<Self> {
        let mut bits = bits.reader();
        Ok(Self {
            message_type: bits.u8(6)?,
            repeat_indicator: bits.u8(2)?,
            mmsi: bits.u32(30)?,
            text: bits.skip(2)?.remaining_text()?,
        })
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    #[test]
    fn test_type14_example() {
        let bytestream = b">5?Per18=HB1U:1@E=B0m<L";
        let bitstream = crate::messages::unarmor(bytestream, 2).unwrap();
        let report = SafetyRelatedBroadcastMessage::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 14);
        assert_eq!(report.repeat_indicator, 0);
        assert_eq!(report.mmsi, 351809000);
        assert_eq!(report.text, "RCVD YR TEST MSG");
    }

    /// Packs a sequence of `(value, num_bits)` fields, MSB-first, into unarmored
    /// AIS data.
    fn pack_bits(fields: &[(u32, u8)]) -> Bitstream {
        let total_bits: usize = fields.iter().map(|&(_, n)| n as usize).sum();
        let byte_count = total_bits.div_ceil(8);
        let mut out = std::vec![0u8; byte_count];
        let mut offset = 0;
        for &(value, nbits) in fields {
            for i in (0..nbits).rev() {
                if (value >> i) & 1 != 0 {
                    out[offset / 8] |= 0x80u8 >> (offset % 8);
                }
                offset += 1;
            }
        }
        Bitstream::from_bytes(&out, total_bits).unwrap()
    }

    /// Maps an ASCII character to its 6-bit AIS value (inverse of `sixbit_to_ascii`).
    fn ascii_to_sixbit(c: u8) -> u32 {
        match c {
            64..=95 => (c - 64) as u32,
            32..=63 => c as u32,
            _ => panic!("character not representable in 6-bit ASCII: {}", c),
        }
    }

    /// A legitimate safety broadcast whose text far exceeds the old 20-byte buffer must parse
    /// without panicking (regression for the `count` overflow) and round-trip in full.
    #[test]
    fn test_type14_long_text() {
        let text = "THIS IS A LONG SAFETY BROADCAST MESSAGE";
        assert!(text.len() > 20);

        let mut fields = std::vec![
            (14u32, 6u8),    // message_type
            (0, 2),          // repeat_indicator
            (351809000, 30), // mmsi
            (0, 2),          // spare
        ];
        for &c in text.as_bytes() {
            fields.push((ascii_to_sixbit(c), 6));
        }

        let bitstream = pack_bits(&fields);
        let report = SafetyRelatedBroadcastMessage::parse(&bitstream).unwrap();

        assert_eq!(report.message_type, 14);
        assert_eq!(report.mmsi, 351809000);
        assert_eq!(report.text, text);
    }
}
