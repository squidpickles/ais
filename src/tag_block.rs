//! NMEA 4.0 tag blocks, which carry metadata such as the source and receive time
//! of the sentence that follows them

use crate::collections::{Text, TextBuffer};
use crate::errors::{Error, Result};
use crate::sentence::check_checksum;
use core::str::{FromStr, from_utf8};

/// Metadata from the tag block in front of a sentence. Fields that are missing or
/// have an invalid value are `None`, and unrecognized fields are ignored.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TagBlock {
    /// UNIX time (`c`), as sent. The unit is usually seconds, but some senders use
    /// milliseconds.
    pub timestamp: Option<u64>,
    /// Station the sentence came from (`s`), up to 15 characters without `alloc`
    pub source: Option<Text<15>>,
    /// Intended recipient (`d`), up to 15 characters without `alloc`
    pub destination: Option<Text<15>>,
    /// Line count (`n`)
    pub line_count: Option<u32>,
    /// Relative time (`r`), in a unit defined by the sender
    pub relative_time: Option<u64>,
    /// Free-form text (`t`), up to 80 characters without `alloc`
    pub text: Option<Text<80>>,
    /// Position of the sentence in a group of related sentences (`g`)
    pub group: Option<TagGroup>,
}

/// Position of a sentence in a group of related sentences
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TagGroup {
    /// Number of this sentence in the group, starting at 1
    pub sentence_number: u8,
    /// Total number of sentences in the group
    pub num_sentences: u8,
    /// Identifier shared by all sentences in the group
    pub id: u32,
}

impl TagBlock {
    /// Parses the contents of a tag block, without the enclosing backslashes
    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        let separator = data
            .iter()
            .rposition(|&byte| byte == b'*')
            .ok_or_else(|| Error::from("Tag block missing checksum"))?;
        let (fields, checksum) = (&data[..separator], &data[separator + 1..]);
        check_checksum(fields, parse_checksum(checksum)?)?;

        let mut block = Self::default();
        for field in fields.split(|&byte| byte == b',') {
            let [code, b':', value @ ..] = field else {
                continue;
            };
            match code {
                b'c' => block.timestamp = parse_number(value),
                b's' => block.source = parse_text(value),
                b'd' => block.destination = parse_text(value),
                b'n' => block.line_count = parse_number(value),
                b'r' => block.relative_time = parse_number(value),
                b't' => block.text = parse_text(value),
                b'g' => block.group = TagGroup::parse(value),
                _ => {}
            }
        }
        Ok(block)
    }
}

impl TagGroup {
    fn parse(value: &[u8]) -> Option<Self> {
        let mut parts = value.split(|&byte| byte == b'-');
        let group = Self {
            sentence_number: parse_number(parts.next()?)?,
            num_sentences: parse_number(parts.next()?)?,
            id: parse_number(parts.next()?)?,
        };
        parts.next().is_none().then_some(group)
    }
}

fn parse_checksum(value: &[u8]) -> Result<u8> {
    from_utf8(value)
        .ok()
        .filter(|text| text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .and_then(|text| u8::from_str_radix(text, 16).ok())
        .ok_or_else(|| Error::from("Invalid tag block checksum"))
}

fn parse_number<T: FromStr>(value: &[u8]) -> Option<T> {
    from_utf8(value)
        .ok()
        .filter(|text| text.bytes().all(|byte| byte.is_ascii_digit()))?
        .parse()
        .ok()
}

fn parse_text<T: TextBuffer>(value: &[u8]) -> Option<T> {
    from_utf8(value)
        .ok()
        .filter(|text| !text.is_empty() && text.len() <= T::CAPACITY)
        .map(|text| text.chars().collect())
}
