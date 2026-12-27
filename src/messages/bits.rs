//! Bit-level access to unarmored AIS data
use super::types::BinaryPayload;
use crate::collections::{TextBuffer, from_slice, push};
use crate::errors::{Error, Result};
use crate::sentence::AisRawData;

/// Unarmored AIS message data, along with its exact length in bits
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitstream {
    bytes: AisRawData,
    bit_len: usize,
}

impl Bitstream {
    pub(super) fn new(mut bytes: AisRawData, bit_len: usize) -> Result<Self> {
        if bit_len > bytes.len() * 8 {
            return Err(Error::UnexpectedEndOfData);
        }
        let mut unused = bytes.iter_mut().skip(bit_len / 8);
        if let Some(byte) = unused.next() {
            *byte &= !(0xff >> (bit_len % 8));
        }
        unused.for_each(|byte| *byte = 0);
        Ok(Self { bytes, bit_len })
    }

    /// Creates a bitstream from already unarmored data, of which the first `bit_len` bits
    /// are significant. Any bits past that are cleared.
    ///
    /// Returns an error if `bytes` holds fewer than `bit_len` bits.
    pub fn from_bytes(bytes: &[u8], bit_len: usize) -> Result<Self> {
        Self::new(from_slice(bytes)?, bit_len)
    }

    /// The packed data, most significant bit first. Bits past [`Self::bit_len()`] are zero.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The exact number of bits in the message, not counting fill bits or padding
    pub fn bit_len(&self) -> usize {
        self.bit_len
    }

    pub(crate) fn reader(&self) -> BitReader<'_> {
        BitReader {
            data: &self.bytes,
            pos: 0,
            len: self.bit_len,
        }
    }
}

/// A cursor that reads consecutive bit fields from a [`Bitstream`]
#[derive(Clone, Debug)]
pub(crate) struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    len: usize,
}

impl BitReader<'_> {
    /// Returns the next `count` bits at the top of a word. The bits below them are unspecified.
    #[inline]
    fn take(&mut self, count: usize) -> Result<u64> {
        debug_assert!((1..=32).contains(&count));
        if count > self.remaining() {
            return Err(Error::UnexpectedEndOfData);
        }
        let tail = &self.data[self.pos / 8..];
        let window = match tail.first_chunk::<8>() {
            Some(window) => *window,
            None => {
                let mut window = [0; 8];
                window[..tail.len()].copy_from_slice(tail);
                window
            }
        };
        let word = u64::from_be_bytes(window) << (self.pos % 8);
        self.pos += count;
        Ok(word)
    }

    #[inline]
    pub fn u8(&mut self, count: usize) -> Result<u8> {
        debug_assert!(count <= 8);
        Ok(self.u32(count)? as u8)
    }

    #[inline]
    pub fn u16(&mut self, count: usize) -> Result<u16> {
        debug_assert!(count <= 16);
        Ok(self.u32(count)? as u16)
    }

    #[inline]
    pub fn u32(&mut self, count: usize) -> Result<u32> {
        Ok((self.take(count)? >> (64 - count)) as u32)
    }

    /// Reads a two's complement number of `count` bits
    #[inline]
    pub fn i32(&mut self, count: usize) -> Result<i32> {
        Ok((self.take(count)? as i64 >> (64 - count)) as i32)
    }

    #[inline]
    pub fn bool(&mut self) -> Result<bool> {
        Ok(self.u32(1)? != 0)
    }

    /// Skips `count` bits, returning the reader so that the next field can be chained
    #[inline]
    pub fn skip(&mut self, count: usize) -> Result<&mut Self> {
        if count > self.remaining() {
            return Err(Error::UnexpectedEndOfData);
        }
        self.pos += count;
        Ok(self)
    }

    /// The number of bits left to read
    #[inline]
    pub fn remaining(&self) -> usize {
        self.len - self.pos
    }

    /// Reads as many whole 6-bit ASCII characters as fit in `count` bits, and trims padding.
    ///
    /// Characters past the capacity of the target type are discarded.
    pub fn text<T: TextBuffer>(&mut self, count: usize) -> Result<T> {
        let start = self.clone();
        self.skip(count)?;
        Ok(trimmed_text(count / 6, |index| start.char_at(index)))
    }

    /// Reads text like [`Self::text()`], but which continues in the first `extension_count`
    /// bits of `extension`, up to any `@` there
    pub fn extended_text<T: TextBuffer>(
        &mut self,
        count: usize,
        extension: Self,
        extension_count: usize,
    ) -> Result<T> {
        let start = self.clone();
        self.skip(count)?;
        let chars = count / 6;
        let extension_chars = (0..extension_count / 6)
            .take_while(|&index| extension.char_at(index) != b'@')
            .count();
        Ok(trimmed_text(chars + extension_chars, |index| {
            if index < chars {
                start.char_at(index)
            } else {
                extension.char_at(index - chars)
            }
        }))
    }

    #[inline]
    fn char_at(&self, index: usize) -> u8 {
        let mut reader = self.clone();
        reader.pos += index * 6;
        match reader.u8(6) {
            Ok(value @ 0..=31) => value + 64,
            Ok(value) => value,
            Err(_) => b'@',
        }
    }

    /// Reads everything that is left as text
    pub fn remaining_text<T: TextBuffer>(&mut self) -> Result<T> {
        self.text(self.remaining())
    }

    /// Reads everything that is left, packed into bytes. The last byte is padded with zeros.
    pub fn remaining_bytes(&mut self) -> Result<BinaryPayload> {
        let mut bytes = BinaryPayload::default();
        while self.remaining() > 0 {
            let count = self.remaining().min(8);
            push(&mut bytes, self.u8(count)? << (8 - count))?;
        }
        Ok(bytes)
    }
}

#[inline]
fn trimmed_text<T: TextBuffer>(chars: usize, char_at: impl Fn(usize) -> u8) -> T {
    let (mut first, mut last) = (0, chars.min(T::CAPACITY));
    while first < last && char_at(first) == b' ' {
        first += 1;
    }
    while first < last && char_at(last - 1) == b'@' {
        last -= 1;
    }
    while first < last && char_at(last - 1) == b' ' {
        last -= 1;
    }
    (first..last)
        .map(|index| char::from(char_at(index)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_values_are_sign_extended() {
        let bits = Bitstream::from_bytes(&[0b1000_0111, 0xff, 0xff, 0xff, 0xf0], 36).unwrap();
        let mut reader = bits.reader();
        assert_eq!(reader.i32(4).unwrap(), -8);
        assert_eq!(reader.i32(4).unwrap(), 7);
        assert_eq!(reader.i32(28).unwrap(), -1);
    }

    #[test]
    fn reads_cross_byte_boundaries() {
        let data = [0xab, 0xcd, 0xef, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd];
        let bits = Bitstream::from_bytes(&data, 80).unwrap();
        let mut reader = bits.reader();
        assert_eq!(reader.u8(4).unwrap(), 0xa);
        assert_eq!(reader.u32(32).unwrap(), 0xbcde_f012);
        assert_eq!(reader.u16(12).unwrap(), 0x345);
        assert_eq!(reader.u32(32).unwrap(), 0x6789_abcd);
        assert_eq!(reader.remaining(), 0);
    }

    #[test]
    fn reading_past_the_end_is_an_error() {
        let bits = Bitstream::from_bytes(&[0xff, 0xff], 11).unwrap();
        let mut reader = bits.reader();
        assert_eq!(reader.u32(12), Err(Error::UnexpectedEndOfData));
        assert_eq!(reader.u16(10), Ok(0x3ff));
        assert_eq!(reader.clone().remaining_bytes().unwrap()[..], [0x80]);
        assert_eq!(reader.bool(), Ok(true));
        assert_eq!(reader.bool(), Err(Error::UnexpectedEndOfData));
        assert!(reader.skip(1).is_err());
        assert!(reader.skip(usize::MAX).is_err());
    }
}
