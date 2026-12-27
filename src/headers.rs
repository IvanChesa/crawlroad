//! What the headers of an answer say about how it travels and how long it can
//! be kept: `Content-Encoding`, `Cache-Control`, `Strict-Transport-Security`.
//!
//! The HTTP library can undo the compression by itself, but then it hides that
//! there was any. So the crawler asks for it and undoes it here.

use std::io::{self, Read};

use brotli_decompressor::Decompressor;
use chrono::DateTime;
use flate2::read::{DeflateDecoder, MultiGzDecoder, ZlibDecoder};

/// The `Accept-Encoding` that is sent: what [`decompress`] can undo.
pub const ACCEPT_ENCODING: &str = "gzip, br, deflate";

/// `body` without its `Content-Encoding`, up to `max` bytes. If something is
/// wrong with it, what could be read comes with the reason.
pub fn decompress(body: Vec<u8>, encoding: &str, max: usize) -> (Vec<u8>, Option<String>) {
    let mut body = body;
    // They were applied in the order they are written.
    for encoding in encoding.rsplit(',').map(str::trim) {
        let mut out = Vec::new();
        let mut read = |from: &mut dyn Read| from.take(max as u64).read_to_end(&mut out);
        let done: io::Result<usize> = match encoding.to_ascii_lowercase().as_str() {
            "" | "identity" => continue,
            "gzip" | "x-gzip" => read(&mut MultiGzDecoder::new(&body[..])),
            "br" => read(&mut Decompressor::new(&body[..], 4096)),
            // It should be zlib, but some servers send it without its header.
            "deflate" if is_zlib(&body) => read(&mut ZlibDecoder::new(&body[..])),
            "deflate" => read(&mut DeflateDecoder::new(&body[..])),
            _ => {
                return (
                    Vec::new(),
                    Some(format!("unknown compression '{encoding}'")),
                );
            }
        };
        if let Err(error) = done {
            return (out, Some(format!("bad {encoding} compression: {error}")));
        }
        body = out;
    }
    (body, None)
}

/// Whether `body` starts with the header of zlib (RFC 1950).
fn is_zlib(body: &[u8]) -> bool {
    matches!(body, [cmf, flg, ..]
        if cmf & 0x0f == 8 && (u16::from(*cmf) << 8 | u16::from(*flg)).is_multiple_of(31))
}

/// The directives of a header such as `max-age=60, public`: names in lower
/// case, and values without quotes.
fn directives(value: &str, separator: char) -> impl Iterator<Item = (String, &str)> {
    value.split(separator).map(|directive| {
        let (name, value) = directive.split_once('=').unwrap_or((directive, ""));
        let value = value.trim().trim_matches('"');
        (name.trim().to_ascii_lowercase(), value)
    })
}

/// Whether `Cache-Control` has this directive.
pub fn cache_says(cache_control: &str, wanted: &str) -> bool {
    directives(cache_control, ',').any(|(name, _)| name == wanted)
}

/// Seconds that a browser can use an answer without asking for it again.
/// `None` when the server does not say, and each browser decides.
pub fn cached_for(
    cache_control: Option<&str>,
    expires: Option<&str>,
    date: Option<&str>,
) -> Option<u64> {
    if let Some(value) = cache_control {
        if cache_says(value, "no-store") || cache_says(value, "no-cache") {
            return Some(0);
        }
        let max_age = directives(value, ',').find(|(name, _)| name == "max-age");
        if let Some((_, seconds)) = max_age {
            // What is not a number counts as expired.
            return Some(seconds.parse().unwrap_or(0));
        }
    }
    let when = |text: &str| DateTime::parse_from_rfc2822(text.trim()).ok();
    let Some(expires) = when(expires?) else {
        // `Expires: 0` is not a date, and means that it already did.
        return Some(0);
    };
    let from = date
        .and_then(when)
        .unwrap_or_else(|| chrono::Utc::now().fixed_offset());
    Some((expires - from).num_seconds().try_into().unwrap_or(0))
}

/// What a `Strict-Transport-Security` header asks for: for how many seconds,
/// and whether also for the subdomains.
pub fn hsts(value: &str) -> (u64, bool) {
    let mut asked = (0, false);
    for (name, value) in directives(value, ';') {
        match name.as_str() {
            "max-age" => asked.0 = value.parse().unwrap_or(0),
            "includesubdomains" => asked.1 = true,
            _ => {}
        }
    }
    asked
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::Compression;
    use flate2::write::{DeflateEncoder, GzEncoder, ZlibEncoder};

    use super::*;

    const TEXT: &[u8] = b"The same text, the same text, the same text.";
    /// `TEXT` with brotli, as one block without compression: there is no
    /// encoder here.
    fn brotli() -> Vec<u8> {
        // Window of 16 bits, one block of `len` bytes, and an empty last one.
        let len = (TEXT.len() - 1) as u32;
        let bits: u32 = len << 4 | 1 << 20;
        let mut out = bits.to_le_bytes()[..3].to_vec();
        out.extend(TEXT);
        out.push(0x03);
        out
    }

    fn gzip(body: &[u8]) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(body).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn every_compression_that_is_asked_for_can_be_undone() {
        let mut zlib = ZlibEncoder::new(Vec::new(), Compression::default());
        zlib.write_all(TEXT).unwrap();
        let mut raw = DeflateEncoder::new(Vec::new(), Compression::default());
        raw.write_all(TEXT).unwrap();
        for (encoding, body) in [
            ("gzip", gzip(TEXT)),
            ("GZIP", gzip(TEXT)),
            ("br", brotli()),
            ("deflate", zlib.finish().unwrap()),
            ("deflate", raw.finish().unwrap()),
            ("identity", TEXT.to_vec()),
            ("gzip, gzip", gzip(&gzip(TEXT))),
            ("br, gzip", gzip(&brotli())),
        ] {
            assert_eq!(
                decompress(body, encoding, 1000),
                (TEXT.to_vec(), None),
                "{encoding}"
            );
        }
        for encoding in ACCEPT_ENCODING.split(", ") {
            assert!(["gzip", "br", "deflate"].contains(&encoding));
        }
    }

    #[test]
    fn a_small_answer_cannot_fill_the_memory() {
        let bomb = gzip(&vec![b'a'; 5_000_000]);
        assert!(bomb.len() < 10_000);
        let (body, error) = decompress(bomb, "gzip", 1000);
        assert_eq!((body.len(), error), (1000, None));
    }

    #[test]
    fn what_cannot_be_undone_says_why() {
        let mut cut = gzip(&TEXT.repeat(100));
        cut.truncate(cut.len() - 12);
        let (body, error) = decompress(cut, "gzip", 100_000);
        assert!(body.starts_with(TEXT));
        assert!(error.unwrap().starts_with("bad gzip compression: "));
        let (body, error) = decompress(TEXT.to_vec(), "zstd", 1000);
        assert_eq!(body, b"");
        assert_eq!(error.unwrap(), "unknown compression 'zstd'");
    }

    #[test]
    fn how_long_an_answer_can_be_kept() {
        let date = Some("Sun, 27 Dec 2026 10:00:00 GMT");
        let later = Some("Sun, 27 Dec 2026 11:00:00 GMT");
        for (cache_control, expires, seconds) in [
            (None, None, None),
            (Some("public"), None, None),
            (
                Some("public, max-age=31536000, immutable"),
                None,
                Some(31_536_000),
            ),
            (Some("Max-Age=\"60\""), later, Some(60)),
            // For the servers in between, not for browsers.
            (Some("s-maxage=600"), None, None),
            (Some("max-age=0, must-revalidate"), None, Some(0)),
            (Some("max-age=600, no-cache"), None, Some(0)),
            (Some("no-store"), later, Some(0)),
            (Some("max-age=soon"), None, Some(0)),
            (None, later, Some(3600)),
            (Some("public"), later, Some(3600)),
            (None, date, Some(0)),
            (None, Some("0"), Some(0)),
            (None, Some("Thu, 01 Jan 1970 00:00:00 GMT"), Some(0)),
        ] {
            assert_eq!(
                cached_for(cache_control, expires, date),
                seconds,
                "{cache_control:?} {expires:?}"
            );
        }
        assert!(cache_says("private, No-Store", "no-store"));
        assert!(!cache_says("max-age=60", "no-store"));
    }

    #[test]
    fn what_hsts_asks_for() {
        for (value, asked) in [
            (
                "max-age=31536000; includeSubDomains; preload",
                (31_536_000, true),
            ),
            ("max-age=\"300\"", (300, false)),
            ("max-age=0", (0, false)),
            ("includeSubDomains", (0, true)),
            ("", (0, false)),
        ] {
            assert_eq!(hsts(value), asked, "{value}");
        }
    }
}
