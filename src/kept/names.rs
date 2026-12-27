//! The names of the folders. The one of a site comes from its address, which
//! is hostile input: whatever it is, it has to give one folder, inside of the
//! one of the crawls, that every system can make and a person can read.

use chrono::{DateTime, Datelike};
use url::{Host, Url};

/// Enough for almost any site, and with it the paths are far from the 260
/// characters that some programs of Windows stop at.
const LONGEST: usize = 60;

/// Windows opens a device instead of a file with these names, whatever comes
/// after a dot.
const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];

/// The site of a crawl as it is told: `example.com`, `localhost:4321`. Two
/// crawls are of the same one when [`crate::diff::check_same_site`] says so.
pub fn site(seed: &str) -> Option<String> {
    let url = Url::parse(seed).ok()?;
    let host = match url.host()? {
        Host::Domain(name) => readable(crate::urls::strip_www(name)),
        address => address.to_string(),
    };
    Some(match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    })
}

/// A name in its own alphabet, `españa.es`, if all of it are letters and
/// numbers. If not, as it travels: `xn--…`.
fn readable(name: &str) -> String {
    let (unicode, result) = idna::domain_to_unicode(name);
    let plain = |c: char| c.is_alphanumeric() || matches!(c, '-' | '.');
    if result.is_ok() && unicode.chars().all(plain) {
        unicode
    } else {
        name.to_string()
    }
}

/// The folder of a site: `example.com`, `localhost_4321`, `[2001-db8--1]`.
pub fn site_folder(seed: &str) -> String {
    let site = site(seed).unwrap_or_default();
    // The port goes after an underscore, that no host has at its end.
    let (host, port) = match Url::parse(seed).ok().and_then(|url| url.port()) {
        Some(port) => (site.trim_end_matches(&format!(":{port}")), Some(port)),
        None => (&*site, None),
    };
    let allowed = |c: char| match c {
        ':' => '-',
        '-' | '.' | '[' | ']' => c,
        c if c.is_alphanumeric() => c,
        _ => '_',
    };
    let mut name: String = host.chars().map(allowed).collect();
    if let Some(port) = port {
        name.push_str(&format!("_{port}"));
    }
    // Windows takes away the dots at the end, and at the beginning they hide
    // the folder in the other systems.
    let mut name = name.trim_matches('.').to_string();
    if name.chars().count() > LONGEST {
        let short: String = name.chars().take(LONGEST - 9).collect();
        name = format!("{short}~{:08x}", fingerprint(&name) as u32);
    }
    if name.is_empty() || is_device(&name) {
        name.insert(0, '_');
    }
    name
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().to_lowercase();
    let numbered = ["com", "lpt"].iter().any(|device| {
        stem.strip_prefix(device).is_some_and(|rest| {
            matches!(
                rest,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    });
    numbered || DEVICES.contains(&&*stem)
}

/// The folder of a crawl, from when it started: `2026-12-27 12.30.05`. They
/// are in order by name, and it has no colon, that Windows does not allow.
pub fn crawl_folder(started: &str) -> String {
    match DateTime::parse_from_rfc3339(started) {
        Ok(at) if (0..=9999).contains(&at.year()) => at.format("%Y-%m-%d %H.%M.%S").to_string(),
        _ => "undated".into(),
    }
}

/// The second one with the same name is `… (2)`.
pub fn numbered(name: &str, n: u32) -> String {
    match n {
        0 | 1 => name.to_string(),
        n => format!("{name} ({n})"),
    }
}

/// What the name of a folder ends in while it is being written.
pub const PART: &str = ".part";

/// Whether [`crawl_folder`] gave this name, while the crawl was being written.
pub fn is_part(name: &str) -> bool {
    let Some(name) = name.strip_suffix(PART) else {
        return false;
    };
    let name = match name.rsplit_once(" (") {
        Some((name, n)) => match n.strip_suffix(')') {
            Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => name,
            _ => return false,
        },
        None => name,
    };
    let shape = "0000-00-00 00.00.00";
    name == "undated"
        || name.len() == shape.len()
            && name.bytes().zip(shape.bytes()).all(|(b, like)| match like {
                b'0' => b.is_ascii_digit(),
                _ => b == like,
            })
}

/// A number that is always the same for the same text, in any version
/// (FNV-1a). It is not a secret.
pub fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_has_a_folder_that_can_be_read() {
        for (seed, name, folder) in [
            ("https://example.com/", "example.com", "example.com"),
            ("http://WWW.Example.com/a?b", "example.com", "example.com"),
            ("http://localhost:4321/", "localhost:4321", "localhost_4321"),
            ("https://example.com:443/", "example.com", "example.com"),
            ("http://127.0.0.1:80/", "127.0.0.1", "127.0.0.1"),
            ("https://españa.es/", "españa.es", "españa.es"),
            ("https://xn--espaa-rta.es/", "españa.es", "españa.es"),
            ("https://例え.テスト/", "例え.テスト", "例え.テスト"),
            // A drawing is not a letter.
            ("https://☃.net/", "xn--n3h.net", "xn--n3h.net"),
            ("http://[2001:db8::1]/", "[2001:db8::1]", "[2001-db8--1]"),
            ("http://[::1]:8080/", "[::1]:8080", "[--1]_8080"),
        ] {
            assert_eq!(site(seed).as_deref(), Some(name), "{seed}");
            assert_eq!(site_folder(seed), folder, "{seed}");
        }
    }

    #[test]
    fn no_address_gives_a_name_that_is_more_than_a_name() {
        let long = format!("https://{}example.com/", "a.".repeat(100));
        let label = format!("https://{}.com:8080/", "b".repeat(63));
        for seed in [
            "https://con/",
            "https://NUL.com/",
            "https://com1.example.org/",
            "https://lpt9/",
            "https://aux:81/",
            "https://com%C2%B9.net/",
            "https://a.com./",
            "https://.../",
            "https://..%2f..%2fetc/",
            "https://a_b.com/",
            "https://-a-.com/",
            "https://a$b'c.com/",
            "https://a~1.com/",
            "https://a%20b.com/",
            "file:///etc/passwd",
            "https://",
            "../../etc",
            "C:\\Windows",
            "",
            &long,
            &label,
        ] {
            let name = site_folder(seed);
            assert!(!name.is_empty(), "{seed}");
            assert!(name.chars().count() <= LONGEST + 1, "{seed}: {name}");
            assert!(!name.starts_with('.') && !name.ends_with('.'), "{name}");
            assert!(!name.ends_with(' ') && !is_device(&name), "{name}");
            let fine = |c: char| c.is_alphanumeric() || "-_.[]~".contains(c);
            assert!(name.chars().all(fine), "{seed}: {name}");
            let path = std::path::Path::new(&name);
            assert_eq!(path.components().count(), 1, "{name}");
            assert_eq!(path.file_name().unwrap(), &*name);
        }
        assert_eq!(site_folder("https://con/"), "_con");
        assert_eq!(site_folder("https://nul.com/"), "_nul.com");
        assert_eq!(site_folder("https://aux:81/"), "aux_81");
        assert_eq!(site_folder("https://console.com/"), "console.com");
        assert_eq!(site_folder(""), "_");
        // What is cut is still another site.
        let other = long.replace("https://a", "https://a.a");
        assert_ne!(site_folder(&long), site_folder(&other));
    }

    #[test]
    fn a_crawl_has_the_time_of_the_computer_that_made_it() {
        assert_eq!(
            crawl_folder("2026-12-27T12:30:05+01:00"),
            "2026-12-27 12.30.05"
        );
        for strange in ["", "yesterday", "../../x", "+12026-12-27T12:30:05+01:00"] {
            assert_eq!(crawl_folder(strange), "undated");
        }
        assert_eq!(numbered("a", 1), "a");
        assert_eq!(numbered("a", 2), "a (2)");
    }

    #[test]
    fn only_a_folder_that_was_half_written_is_one() {
        for name in [
            "2026-12-27 12.30.05.part",
            "2026-12-27 12.30.05 (12).part",
            "undated.part",
        ] {
            assert!(is_part(name), "{name}");
        }
        for name in [
            "2026-12-27 12.30.05",
            "holidays.part",
            "2026-12-27 12.30.05 (a).part",
            "2026-12-27 12.30.05 ().part",
            "2026-12-27.part",
            ".part",
        ] {
            assert!(!is_part(name), "{name}");
        }
    }
}
