use ais::sentence::{AisFragments, AisParser, MAX_SENTENCE_LINE_BYTES};
use std::io::{self, BufRead, ErrorKind, Read, Write};

fn read_line(input: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<bool> {
    line.clear();
    let limit = MAX_SENTENCE_LINE_BYTES + 1;
    input.by_ref().take(limit as u64).read_until(b'\n', line)?;
    if line.is_empty() {
        return Ok(false);
    }
    if line.last() == Some(&b'\n') {
        line.pop();
    } else if line.len() == limit {
        input.skip_until(b'\n')?;
    }
    Ok(true)
}

fn run() -> io::Result<()> {
    let mut parser = AisParser::new();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut errors = io::stderr().lock();
    let mut line = Vec::new();

    while read_line(&mut input, &mut line)? {
        let text = String::from_utf8_lossy(&line);
        match parser.parse(&line) {
            Ok(AisFragments::Complete(sentence)) => {
                writeln!(output, "{:?}\t{:?}", text, sentence.message)?;
            }
            Ok(AisFragments::Incomplete(_)) => {}
            Err(err) => writeln!(errors, "{:?}\t{:?}", text, err)?,
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    match run() {
        Err(err) if err.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}
