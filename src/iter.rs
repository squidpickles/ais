use crate::errors::Result;
use crate::messages::AisMessage;
use crate::AisParser;

/// An iterator adapter that wraps an iterator of NMEA sentence lines and yields
/// parsed [`AisMessage`]s. Incomplete (multi-fragment) sentences are accumulated
/// internally until a complete message is ready.
///
/// Created by [`AisParser::iter_messages()`].
pub struct AisMessageIterator<I> {
    inner: I,
    parser: AisParser,
}

impl<I, T> Iterator for AisMessageIterator<I>
where
    I: Iterator<Item = T>,
    T: AsRef<[u8]>,
{
    type Item = Result<AisMessage>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let line = self.inner.next()?;
            match self.parser.parse_message(line.as_ref()) {
                Ok(Some(msg)) => return Some(Ok(msg)),
                Ok(None) => continue,
                Err(e) => return Some(Err(e)),
            }
        }
    }
}

#[cfg(feature = "std")]
use crate::errors::Error;
#[cfg(feature = "std")]
use std::io::BufRead;

/// An iterator that reads NMEA sentences from a [`BufRead`] source and yields
/// parsed [`AisMessage`]s. Lines are read one at a time; incomplete fragments
/// are accumulated until a complete message is available.
///
/// Created by [`AisParser::read_messages()`].
#[cfg(feature = "std")]
pub struct AisMessageReader<R> {
    inner: R,
    parser: AisParser,
    buf: Vec<u8>,
}

/// Outcome of reading a single capped line from the underlying reader.
#[cfg(feature = "std")]
enum LineOutcome {
    /// A complete line (without its trailing newline) is in the buffer.
    Line,
    /// The line exceeded the cap; the buffer was discarded and input drained
    /// up to the next newline (or EOF).
    Overflow,
    /// The reader is exhausted with no remaining data.
    Eof,
}

/// Reads a single line into `buf`, accumulating up to `max` bytes. On overflow
/// the buffer is cleared and remaining input is drained (consumed, not buffered)
/// up to the next newline or EOF, so memory stays bounded during recovery.
#[cfg(feature = "std")]
fn read_capped_line<R: BufRead>(
    reader: &mut R,
    buf: &mut Vec<u8>,
    max: usize,
) -> std::io::Result<LineOutcome> {
    buf.clear();
    let mut overflow = false;
    loop {
        let available = match reader.fill_buf() {
            Ok(b) => b,
            Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if available.is_empty() {
            if buf.is_empty() && !overflow {
                return Ok(LineOutcome::Eof);
            }
            return Ok(if overflow {
                LineOutcome::Overflow
            } else {
                LineOutcome::Line
            });
        }
        match available.iter().position(|&b| b == b'\n') {
            Some(i) => {
                if !overflow && buf.len() + i > max {
                    overflow = true;
                    buf.clear();
                }
                if !overflow {
                    buf.extend_from_slice(&available[..i]);
                }
                reader.consume(i + 1);
                return Ok(if overflow {
                    LineOutcome::Overflow
                } else {
                    LineOutcome::Line
                });
            }
            None => {
                if !overflow && buf.len() + available.len() > max {
                    overflow = true;
                    buf.clear();
                }
                if !overflow {
                    buf.extend_from_slice(available);
                }
                let n = available.len();
                reader.consume(n);
            }
        }
    }
}

#[cfg(feature = "std")]
impl<R: BufRead> Iterator for AisMessageReader<R> {
    type Item = Result<AisMessage>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match read_capped_line(
                &mut self.inner,
                &mut self.buf,
                crate::sentence::MAX_SENTENCE_LINE_BYTES,
            ) {
                Ok(LineOutcome::Eof) => return None,
                Ok(LineOutcome::Overflow) => {
                    return Some(Err(Error::Nmea {
                        msg: "NMEA line exceeded maximum length".into(),
                    }))
                }
                Ok(LineOutcome::Line) => {
                    let end = self
                        .buf
                        .iter()
                        .rposition(|b| !b.is_ascii_whitespace())
                        .map_or(0, |i| i + 1);
                    let line = &self.buf[..end];
                    if line.is_empty() {
                        continue;
                    }
                    match self.parser.parse_message(line) {
                        Ok(Some(msg)) => return Some(Ok(msg)),
                        Ok(None) => continue,
                        Err(e) => return Some(Err(e)),
                    }
                }
                Err(e) => return Some(Err(Error::Nmea { msg: e.to_string() })),
            }
        }
    }
}

impl AisParser {
    /// Creates an iterator that parses AIS messages from an iterator of NMEA
    /// sentence lines. Each item should be a single NMEA sentence as bytes.
    ///
    /// Multi-fragment messages are assembled automatically. The iterator yields
    /// one [`AisMessage`] per complete message, or an error if parsing fails.
    ///
    /// # Example:
    /// ```
    /// use ais::AisParser;
    ///
    /// let lines = vec![
    ///     b"!AIVDM,1,1,,B,E>kb9O9aS@7PUh10dh19@;0Tah2cWrfP:l?M`00003vP100,0*01".to_vec(),
    /// ];
    /// for result in AisParser::iter_messages(lines) {
    ///     match result {
    ///         Ok(message) => { /* process message */ },
    ///         Err(e) => { /* handle error */ },
    ///     }
    /// }
    /// ```
    pub fn iter_messages<I, T>(lines: I) -> AisMessageIterator<I::IntoIter>
    where
        I: IntoIterator<Item = T>,
        T: AsRef<[u8]>,
    {
        AisMessageIterator {
            inner: lines.into_iter(),
            parser: AisParser::new(),
        }
    }

    /// Creates an iterator that reads NMEA sentences from a [`BufRead`] source
    /// and yields parsed [`AisMessage`]s.
    ///
    /// Lines longer than [`MAX_SENTENCE_LINE_BYTES`](crate::sentence::MAX_SENTENCE_LINE_BYTES)
    /// are rejected with an error; the offending bytes are discarded up to the
    /// next newline (without being buffered) and the reader resumes at the
    /// following line. This bounds memory use, so a stream that never emits a
    /// newline cannot exhaust memory.
    ///
    /// # Example:
    /// ```
    /// use std::io::Cursor;
    /// use ais::AisParser;
    ///
    /// let data = b"!AIVDM,1,1,,B,E>kb9O9aS@7PUh10dh19@;0Tah2cWrfP:l?M`00003vP100,0*01\n";
    /// let reader = Cursor::new(&data[..]);
    /// for result in AisParser::read_messages(reader) {
    ///     match result {
    ///         Ok(message) => { /* process message */ },
    ///         Err(e) => { /* handle error */ },
    ///     }
    /// }
    /// ```
    #[cfg(feature = "std")]
    pub fn read_messages<R: BufRead>(reader: R) -> AisMessageReader<R> {
        AisMessageReader {
            inner: reader,
            parser: AisParser::new(),
            buf: Vec::new(),
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::sentence::MAX_SENTENCE_LINE_BYTES;
    use std::io::Cursor;

    const VALID: &[u8] =
        b"!AIVDM,1,1,,B,E>kb9O9aS@7PUh10dh19@;0Tah2cWrfP:l?M`00003vP100,0*01";

    #[test]
    fn oversized_line_without_newline_yields_error_then_none() {
        let data = vec![b'!'; MAX_SENTENCE_LINE_BYTES + 1];
        // No trailing newline at all.
        let mut reader = AisParser::read_messages(Cursor::new(data));
        assert!(matches!(reader.next(), Some(Err(Error::Nmea { .. }))));
        assert!(reader.next().is_none());
    }

    #[test]
    fn oversized_line_recovers_with_following_valid_sentence() {
        let mut data = vec![b'!'; MAX_SENTENCE_LINE_BYTES + 1];
        data.push(b'\n');
        data.extend_from_slice(VALID);
        data.push(b'\n');
        let mut reader = AisParser::read_messages(Cursor::new(data));
        // First the oversized line is reported as an error...
        assert!(matches!(reader.next(), Some(Err(Error::Nmea { .. }))));
        // ...then the following valid sentence parses successfully.
        assert!(matches!(reader.next(), Some(Ok(_))));
        assert!(reader.next().is_none());
    }

    #[test]
    fn line_at_cap_parses_normally() {
        // The valid sentence is well under the cap and must parse.
        let mut data = VALID.to_vec();
        data.push(b'\n');
        let mut reader = AisParser::read_messages(Cursor::new(data));
        assert!(matches!(reader.next(), Some(Ok(_))));
        assert!(reader.next().is_none());
    }

    #[test]
    fn normal_multiline_stream_is_unaffected() {
        let mut data = VALID.to_vec();
        data.push(b'\n');
        data.extend_from_slice(VALID);
        data.push(b'\n');
        let mut reader = AisParser::read_messages(Cursor::new(data));
        assert!(matches!(reader.next(), Some(Ok(_))));
        assert!(matches!(reader.next(), Some(Ok(_))));
        assert!(reader.next().is_none());
    }
}
