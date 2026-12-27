//! The text files that people write by hand: a list of URLs, some headers.

use std::path::Path;

use anyhow::{Context, Result};
use encoding_rs::UTF_8;

/// The text of `bytes`. A byte-order mark says the encoding, and without one it
/// is UTF-8: `>` in Windows PowerShell writes UTF-16.
pub fn decode(bytes: &[u8]) -> String {
    UTF_8.decode(bytes).0.into_owned()
}

pub fn read(path: &Path) -> Result<String> {
    let bytes =
        std::fs::read(path).with_context(|| format!("could not read {}", path.display()))?;
    Ok(decode(&bytes))
}

/// The lines that say something, with their number: neither empty nor a comment
/// that starts with `#`.
pub fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_written_in_any_way() {
        let utf16: Vec<u8> = "\u{feff}/a\r\n/ñ\r\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        for bytes in [
            &b"/a\n/\xc3\xb1"[..],
            b"\xef\xbb\xbf/a\r\n/\xc3\xb1",
            &utf16,
        ] {
            let text = decode(bytes);
            assert_eq!(lines(&text).collect::<Vec<_>>(), [(1, "/a"), (2, "/ñ")]);
        }
    }

    #[test]
    fn only_lines_that_say_something() {
        let text = "# mine\n\n  /a  \n#/b\n/c#d";
        assert_eq!(lines(text).collect::<Vec<_>>(), [(3, "/a"), (5, "/c#d")]);
    }
}
