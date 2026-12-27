//! The main text of a page: what it says once its menus, its footer and its
//! sidebars are left out.
//!
//! The words are kept as numbers, block by block (a paragraph, a heading, an
//! item of a list), so that the pages of a site can be compared with each
//! other: see [`crate::similar`].

use ego_tree::iter::Edge;
use scraper::node::Element;
use scraper::{ElementRef, Node};

use crate::not_found;

/// The words that are read of each page. What goes on after them is not going
/// to change what is said of it.
const WORDS_MAX: usize = 20_000;

/// The main text of a page: each word is the hash of its letters and digits,
/// in lower case.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MainText {
    words: Box<[u32]>,
    /// Where each block ends, in `words`.
    ends: Box<[u32]>,
}

impl MainText {
    pub fn blocks(&self) -> impl Iterator<Item = &[u32]> {
        let mut start = 0;
        self.ends.iter().map(move |end| {
            let block = &self.words[start..*end as usize];
            start = *end as usize;
            block
        })
    }

    #[cfg(test)]
    pub(crate) fn of(blocks: &[&str]) -> Self {
        let mut text = Builder::default();
        blocks.iter().for_each(|block| text.add(block));
        text.done()
    }
}

#[derive(Default)]
struct Builder {
    words: Vec<u32>,
    ends: Vec<u32>,
}

impl Builder {
    fn add(&mut self, block: &str) {
        let start = self.words.len();
        for word in words(block) {
            if self.words.len() == WORDS_MAX {
                break;
            }
            self.words.push(word);
        }
        if self.words.len() > start {
            self.ends.push(self.words.len() as u32);
        }
    }

    fn done(self) -> MainText {
        MainText {
            words: self.words.into(),
            ends: self.ends.into(),
        }
    }
}

/// Read the main text of a page from its `<body>` and, if a block of it says
/// that what was asked for is not there, that sentence.
pub fn read(body: ElementRef) -> (MainText, Option<String>) {
    let mut text = Builder::default();
    let mut not_found = None;
    let mut block = String::new();
    let mut end = |block: &mut String| {
        if !block.trim().is_empty() {
            text.add(block);
            if not_found.is_none() {
                not_found = not_found::sentence(block);
            }
        }
        block.clear();
    };
    // How many elements that are left out we are in.
    let mut out = 0usize;
    for edge in body.traverse() {
        let (Edge::Open(node) | Edge::Close(node)) = edge;
        match node.value() {
            Node::Text(text) if out == 0 && matches!(edge, Edge::Open(_)) => block.push_str(text),
            Node::Element(el) => {
                if !is_inline(el.name()) {
                    end(&mut block);
                } else if el.name() == "br" {
                    block.push(' ');
                }
                if is_left_out(el) {
                    match edge {
                        Edge::Open(_) => out += 1,
                        Edge::Close(_) => out -= 1,
                    }
                }
            }
            _ => {}
        }
    }
    end(&mut block);
    (text.done(), not_found)
}

/// Whether what is inside goes on in the same line as what is around it.
fn is_inline(tag: &str) -> bool {
    matches!(
        tag,
        "a" | "abbr"
            | "b"
            | "bdi"
            | "bdo"
            | "br"
            | "cite"
            | "code"
            | "data"
            | "del"
            | "dfn"
            | "em"
            | "font"
            | "i"
            | "img"
            | "ins"
            | "kbd"
            | "label"
            | "mark"
            | "q"
            | "s"
            | "samp"
            | "small"
            | "span"
            | "strong"
            | "sub"
            | "sup"
            | "svg"
            | "time"
            | "u"
            | "var"
            | "wbr"
    )
}

/// Whether what is inside is not the text of the page: code, what surrounds
/// it on every page, or what can be chosen in a form.
fn is_left_out(el: &Element) -> bool {
    let role = el.attr("role").unwrap_or_default().trim();
    matches!(
        el.name(),
        "script"
            | "style"
            | "noscript"
            | "template"
            | "svg"
            | "nav"
            | "footer"
            | "aside"
            | "dialog"
            | "select"
            | "datalist"
            | "textarea"
    ) || matches!(
        role.to_ascii_lowercase().as_str(),
        "navigation" | "contentinfo" | "complementary" | "search" | "dialog" | "alertdialog"
    )
}

/// Whether the languages written with this character do without spaces between
/// words. Each one counts as a word: it is not exact, but a sentence is not
/// one word either.
fn is_unspaced(c: char) -> bool {
    matches!(
        u32::from(c),
        // Thai and Lao, Burmese, Khmer; kana and Chinese characters.
        0x0E00..=0x0EFF | 0x1000..=0x109F | 0x1780..=0x17FF
            | 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF
            | 0x20000..=0x3FFFF
    )
}

/// The words of `text`, without punctuation nor capitals.
fn words(text: &str) -> impl Iterator<Item = u32> {
    // FNV-1a.
    const EMPTY: u64 = 0xcbf2_9ce4_8422_2325;
    let hash = |hash: u64, c: char| (hash ^ u64::from(c)).wrapping_mul(0x0100_0000_01b3);
    let word = |hash: u64| (mix(hash) >> 32) as u32;

    let mut now = EMPTY;
    // The space at the end closes the last one.
    let chars = text.chars().chain([' ']).flat_map(char::to_lowercase);
    chars.flat_map(move |c| {
        let unspaced = is_unspaced(c) && c.is_alphanumeric();
        let mut ended = None;
        if unspaced || c.is_whitespace() || matches!(c, '/' | '|' | '—' | '–' | '…') {
            ended = (now != EMPTY).then(|| word(now));
            now = EMPTY;
        } else if c.is_alphanumeric() {
            now = hash(now, c);
        }
        ended
            .into_iter()
            .chain(unspaced.then(|| word(hash(EMPTY, c))))
    })
}

/// Spread the bits of `x`: the end of SplitMix64.
pub(crate) fn mix(x: u64) -> u64 {
    let x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A number that stands for all of `words`, in their order.
pub(crate) fn hash_of(words: &[u32]) -> u64 {
    let start = words.len() as u64;
    words.iter().fold(start, |hash, word| {
        mix(hash.wrapping_mul(31) ^ u64::from(*word))
    })
}

/// `text` to compare it as a phrase: its words, in lower case and without
/// accents nor punctuation.
pub(crate) fn plain(text: &str) -> String {
    let plain: String = text
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use scraper::{Html, Selector};

    use super::*;

    fn read_html(html: &str) -> (MainText, Option<String>) {
        let doc = Html::parse_document(html);
        let body = Selector::parse("body").unwrap();
        read(doc.select(&body).next().unwrap())
    }

    #[test]
    fn blocks_without_what_surrounds_them() {
        let (text, not_found) = read_html(
            r##"<body><header><a href="/">Shop</a><nav><ul><li>Shoes</li></ul></nav></header>
            <div role="Navigation">You are here</div><div role="search">Search the shop</div>
            <main><h1>Red <em>shoe</em>s</h1>
            <p>They are<br>red, <a href="/x">and</a> only 12,50 €.<div>Buy</div> now
            <select><option>Size 40</option></select></p>
            <aside>Other shoes</aside><script>var x = "code";</script>
            <article><header>By Ana</header><footer>Shared 3 times</footer></article></main>
            <dialog>Accept cookies</dialog><footer><p>Legal notice</p></footer></body>"##,
        );
        let expected = [
            "shop",
            "red shoes",
            "they are red and only 1250",
            "buy",
            "now",
            "by ana",
        ];
        assert_eq!(text, MainText::of(&expected));
        assert_eq!(text.blocks().count(), 6);
        assert_eq!(not_found, None);
    }

    #[test]
    fn a_page_says_that_it_is_not_there() {
        let (_, not_found) = read_html(
            "<nav>Page not found</nav><h1>Oops</h1><p>Sorry! That page can’t be found.</p>",
        );
        assert_eq!(not_found.as_deref(), Some("That page can’t be found"));
    }

    #[test]
    fn what_a_word_is() {
        let count = |text: &str| words(text).count();
        assert_eq!(count(""), 0);
        assert_eq!(count(" — · ! "), 0);
        assert_eq!(count("Don't stop: 3.50 €/month"), 4);
        assert_eq!(count("¿Qué tal, señor?"), 3);
        // Neither Chinese nor Japanese put spaces between words.
        assert_eq!(count("我们没有找到。"), 6);
        assert_eq!(count("iPhone の価格"), 4);
        assert!(words("RED, shoes!").eq(words("red shoes")));
        assert!(!words("red shoes").eq(words("shoes red")));
    }

    #[test]
    fn only_so_much_is_read() {
        let long = "word ".repeat(WORDS_MAX - 1);
        let text = MainText::of(&[&long, "one two", "three"]);
        let blocks: Vec<_> = text.blocks().map(<[u32]>::len).collect();
        assert_eq!(blocks, [WORDS_MAX - 1, 1]);
    }
}
