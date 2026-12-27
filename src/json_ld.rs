//! Reads the JSON-LD of a page: which types it has, which blocks cannot be
//! read and, for the rules, which properties each item has.
//!
//! The values are not kept, only that they are there: two hundred reviews
//! with the same properties are one [`Item`]. What Google asks of each type is
//! not here, but in `checks/structured_data.rs`.

use std::collections::{HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use url::Url;

/// More JSON-LD than this in a page, in bytes, is not read: once parsed, it
/// can take a hundred times more.
const BYTES_MAX: usize = 1024 * 1024;
/// A page with more different items than this is not judged.
const ITEMS_MAX: usize = 2000;
/// What is kept of a page, whatever it says.
const TYPES_MAX: usize = 100;
const TYPE_LENGTH_MAX: usize = 100;
const INVALID_MAX: usize = 20;
/// Characters quoted before a mistake, and from it on.
const NEAR: (usize, usize) = (30, 20);

/// The properties that some rule looks at. The others are not kept.
const PROPERTIES: &[&str] = &[
    "acceptedAnswer",
    "address",
    "addressCountry",
    "aggregateRating",
    "answerCount",
    "applicantLocationRequirements",
    "author",
    "breadcrumb",
    "datePosted",
    "datePublished",
    "description",
    "hasVariant",
    "hiringOrganization",
    "image",
    "isRelatedTo",
    "isSimilarTo",
    "isVariantOf",
    "item",
    "itemListElement",
    "itemOffered",
    "itemReviewed",
    "jobLocation",
    "location",
    "lowPrice",
    "mainEntity",
    "name",
    "offers",
    "position",
    "price",
    "priceCurrency",
    "priceSpecification",
    "ratingCount",
    "ratingValue",
    "review",
    "reviewCount",
    "reviewRating",
    "startDate",
    "suggestedAnswer",
    "text",
    "thumbnailUrl",
    "title",
    "uploadDate",
    "url",
    "video",
];

/// Why a block is not JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JsonProblem {
    /// Two values with no comma between them. The usual cause is a quotation
    /// mark inside a text, which ends it too soon.
    MissingComma,
    /// A comma with nothing after it.
    TrailingComma,
    MissingColon,
    /// The name of a property is not between double quotes.
    PropertyName,
    /// A line break or a tab inside a text.
    ControlCharacter,
    /// A backslash followed by something that means nothing.
    Escape,
    /// The block ends before its time.
    Unfinished,
    /// There is something else after the end.
    AfterTheEnd,
    /// Something that is not a text, a number, a list…
    Value,
}

/// A JSON-LD block that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvalidBlock {
    /// Its place among the JSON-LD blocks of the page: 1 is the first.
    pub block: usize,
    /// Where it stops making sense. Line 1 is the one of the `<script>` tag;
    /// in it, columns count from the end of the tag.
    pub line: usize,
    pub column: usize,
    pub problem: JsonProblem,
    /// The text around that place.
    pub near: String,
}

/// What the JSON-LD of a page says.
#[derive(Debug, Clone, Default)]
pub struct JsonLd {
    /// Every type, once: first the ones of the main items.
    pub types: Vec<String>,
    pub invalid: Vec<InvalidBlock>,
    /// Blocks too large or too deep to be checked.
    pub unchecked: usize,
    pub items: Items,
}

/// The items of a page and what each one has inside. Two blocks that talk
/// about the same `@id` are talking about the same item.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Items {
    all: Vec<Item>,
    /// The ones that are not inside another.
    roots: Vec<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
struct Item {
    /// The schema.org ones. Of an item in another vocabulary, none.
    types: Vec<String>,
    has_id: bool,
    /// Whether the page says something about it, apart from its `@id` and its
    /// type.
    described: bool,
    /// The [`PROPERTIES`] that are there and are not empty.
    properties: Vec<(&'static str, Vec<(Content, usize)>)>,
}

/// What a property has, without saying what. Several in a row that are the
/// same go together, with how many they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Content {
    /// A text, a number…
    Plain,
    Item(usize),
}

/// One of the [`Items`], to look at it.
#[derive(Clone, Copy)]
pub struct ItemRef<'a> {
    items: &'a Items,
    index: usize,
}

impl Items {
    /// The items that are not inside another, with how many are the same.
    pub fn roots(&self) -> Vec<(ItemRef<'_>, usize)> {
        let mut places: HashMap<usize, usize> = HashMap::new();
        let mut roots: Vec<(ItemRef, usize)> = Vec::new();
        for &index in &self.roots {
            let place = *places.entry(index).or_insert_with(|| {
                roots.push((ItemRef { items: self, index }, 0));
                roots.len() - 1
            });
            roots[place].1 += 1;
        }
        roots
    }

    /// The items with an `@id` that others name in one of `properties`.
    pub fn named_in(&self, properties: &[&str]) -> HashSet<usize> {
        let all = self.all.iter().flat_map(|item| &item.properties);
        all.filter(|(name, _)| properties.contains(name))
            .flat_map(|(_, contents)| contents)
            .filter_map(|(content, _)| match content {
                Content::Item(index) if self.all[*index].has_id => Some(*index),
                _ => None,
            })
            .collect()
    }
}

impl<'a> ItemRef<'a> {
    fn item(self) -> &'a Item {
        &self.items.all[self.index]
    }

    pub fn index(self) -> usize {
        self.index
    }

    pub fn types(self) -> &'a [String] {
        &self.item().types
    }

    pub fn is_a(self, types: &[&str]) -> bool {
        self.types().iter().any(|t| types.contains(&t.as_str()))
    }

    pub fn has_id(self) -> bool {
        self.item().has_id
    }

    /// Whether the page gives its `@id` and nothing else: what it is like is
    /// said in another place, if it is.
    pub fn is_only_named(self) -> bool {
        self.item().has_id && !self.item().described
    }

    fn contents(self, property: &str) -> &'a [(Content, usize)] {
        debug_assert!(PROPERTIES.contains(&property), "{property} is not kept");
        let mut properties = self.item().properties.iter();
        properties
            .find(|(name, _)| *name == property)
            .map_or(&[], |(_, contents)| contents)
    }

    pub fn has(self, property: &str) -> bool {
        !self.contents(property).is_empty()
    }

    /// Whether `property` has something that is not an item: a text, a URL.
    pub fn has_plain(self, property: &str) -> bool {
        let mut contents = self.contents(property).iter();
        contents.any(|(content, _)| *content == Content::Plain)
    }

    /// The items in `property`, in order, each with how many are the same.
    pub fn inside(self, property: &str) -> impl Iterator<Item = (ItemRef<'a>, usize)> {
        let items = self.items;
        self.contents(property)
            .iter()
            .filter_map(move |(content, count)| match *content {
                Content::Item(index) => Some((ItemRef { items, index }, *count)),
                Content::Plain => None,
            })
    }
}

/// Read the JSON-LD `blocks` of a page. `base` is the URL that a relative
/// `@id` starts from.
pub fn read(blocks: &[String], base: &Url) -> JsonLd {
    let mut found = JsonLd::default();
    let mut values = Vec::new();
    let mut reader = Reader::new(base);
    let mut room = BYTES_MAX;
    for (i, text) in blocks.iter().enumerate() {
        // Some templates leave it empty when there is nothing to say.
        if text.trim().is_empty() {
            continue;
        }
        if text.len() > room {
            found.unchecked += 1;
            continue;
        }
        room -= text.len();
        match serde_json::from_str::<Value>(text) {
            Ok(value) => {
                reader.block = i;
                reader.roots(&value, false);
                values.push(value);
            }
            Err(error) => match problem(&error) {
                Some(problem) if found.invalid.len() < INVALID_MAX => {
                    found.invalid.push(locate(text, i + 1, &error, problem));
                }
                Some(_) => {}
                None => found.unchecked += 1,
            },
        }
    }
    found.types = types_in(&values);
    if reader.is_full {
        found.unchecked = blocks.len();
    } else {
        found.items = reader.items;
    }
    found
}

/// What `error` is about; `None` when the block is JSON, but too deep or with
/// a number that does not fit.
///
/// The library only says it as a phrase. A test checks that they are the ones
/// expected here.
fn problem(error: &serde_json::Error) -> Option<JsonProblem> {
    let said = error.to_string();
    let says = |words: &[&str]| words.iter().any(|word| said.starts_with(word));
    Some(if error.is_eof() {
        JsonProblem::Unfinished
    } else if says(&["recursion limit", "number out of range"]) {
        return None;
    } else if says(&["expected `,`"]) {
        JsonProblem::MissingComma
    } else if says(&["trailing comma"]) {
        JsonProblem::TrailingComma
    } else if says(&["expected `:`"]) {
        JsonProblem::MissingColon
    } else if says(&["key must be a string"]) {
        JsonProblem::PropertyName
    } else if says(&["control character"]) {
        JsonProblem::ControlCharacter
    } else if says(&[
        "invalid escape",
        "invalid unicode",
        "lone leading surrogate",
        "unexpected end of hex escape",
    ]) {
        JsonProblem::Escape
    } else if says(&["trailing characters"]) {
        JsonProblem::AfterTheEnd
    } else {
        JsonProblem::Value
    })
}

/// Where in `text` the `error` is.
fn locate(
    text: &str,
    block: usize,
    error: &serde_json::Error,
    problem: JsonProblem,
) -> InvalidBlock {
    let line = error.line().max(1);
    let start = match line {
        1 => 0,
        _ => text
            .match_indices('\n')
            .nth(line - 2)
            .map_or(text.len(), |(at, _)| at + 1),
    };
    // The library counts bytes.
    let mut at = (start + error.column().saturating_sub(1)).min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    let before: Vec<char> = text[..at].chars().rev().take(NEAR.0).collect();
    let around: String = before
        .into_iter()
        .rev()
        .chain(text[at..].chars().take(NEAR.1))
        .collect();
    InvalidBlock {
        block,
        line,
        column: text[start.min(at)..at].chars().count() + 1,
        problem,
        near: around.split_whitespace().collect::<Vec<_>>().join(" "),
    }
}

/// `Product` in `https://schema.org/Product` and `schema:Product`.
fn short_name(name: &str) -> &str {
    let name = name.trim();
    ["https://schema.org/", "http://schema.org/", "schema:"]
        .into_iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .unwrap_or(name)
}

/// The names in an `@type`, which can be a text or a list.
fn types_of(map: &Map<String, Value>) -> impl Iterator<Item = String> {
    let types = match map.get("@type") {
        Some(Value::Array(types)) => types.as_slice(),
        Some(one) => std::slice::from_ref(one),
        None => &[],
    };
    types
        .iter()
        .filter_map(Value::as_str)
        .map(|name| short_name(name).chars().take(TYPE_LENGTH_MAX).collect())
        .filter(|name: &String| !name.is_empty())
}

/// The types in `values`, level by level.
fn types_in(values: &[Value]) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut queue: VecDeque<&Value> = values.iter().collect();
    while let Some(value) = queue.pop_front() {
        match value {
            Value::Array(values) => queue.extend(values),
            Value::Object(map) => {
                for name in types_of(map) {
                    if found.len() < TYPES_MAX && seen.insert(name.clone()) {
                        found.push(name);
                    }
                }
                // A context has an `@type` of its own, which is something else.
                queue.extend(map.iter().filter(|(k, _)| *k != "@context").map(|(_, v)| v));
            }
            _ => {}
        }
    }
    found
}

/// Whether a `@context` says that the names are the ones of schema.org.
fn is_schema_org(context: &Value) -> bool {
    match context {
        Value::String(url) => url.to_ascii_lowercase().contains("schema.org"),
        Value::Array(contexts) => contexts.iter().any(is_schema_org),
        Value::Object(terms) => ["@vocab", "schema"]
            .iter()
            .filter_map(|term| terms.get(*term))
            .any(is_schema_org),
        _ => false,
    }
}

struct Reader<'a> {
    base: &'a Url,
    /// The block being read.
    block: usize,
    items: Items,
    /// Where each item without an `@id` is, to have the ones that are the
    /// same only once.
    same: HashMap<Item, usize>,
    by_id: HashMap<String, usize>,
    roots_with_id: HashSet<usize>,
    is_full: bool,
}

impl<'a> Reader<'a> {
    fn new(base: &'a Url) -> Self {
        Self {
            base,
            block: 0,
            items: Items::default(),
            same: HashMap::new(),
            by_id: HashMap::new(),
            roots_with_id: HashSet::new(),
            is_full: false,
        }
    }

    /// The main items of a block. `schema_org` is what the context around it
    /// says.
    fn roots(&mut self, value: &Value, schema_org: bool) {
        match value {
            Value::Array(values) => {
                for value in values {
                    self.roots(value, schema_org);
                }
            }
            Value::Object(map) => {
                let schema_org = map.get("@context").map_or(schema_org, is_schema_org);
                if let Some(graph) = map.get("@graph") {
                    self.roots(graph, schema_org);
                }
                if map.keys().all(|key| key == "@context" || key == "@graph") {
                    return;
                }
                if let Some(index) = self.item(map, schema_org)
                    && (!self.items.all[index].has_id || self.roots_with_id.insert(index))
                {
                    self.items.roots.push(index);
                }
            }
            _ => {}
        }
    }

    /// The place of an item, which is added if it is new; `None` when there
    /// are too many. The parser has a limit of depth, so this has it too.
    fn item(&mut self, map: &Map<String, Value>, schema_org: bool) -> Option<usize> {
        if self.is_full {
            return None;
        }
        let schema_org = map.get("@context").map_or(schema_org, is_schema_org);
        let mut item = Item::default();
        if schema_org {
            item.types = types_of(map).take(TYPES_MAX).collect();
        }
        for (name, value) in map.iter().filter(|(name, _)| !name.starts_with('@')) {
            item.described = true;
            // What is not kept is read too: it may describe an item that is
            // named in another place.
            let contents = self.contents(name, value, schema_org);
            let name = short_name(name);
            if let Some(name) = PROPERTIES.iter().find(|known| **known == name)
                && schema_org
                && !contents.is_empty()
            {
                item.properties.push((name, contents));
            }
        }

        let index = match map.get("@id").and_then(Value::as_str).map(str::trim) {
            Some(id) if !id.is_empty() => {
                let id = self.full_id(id);
                match self.by_id.get(&id) {
                    Some(&index) => {
                        self.items.all[index].merge(item);
                        return Some(index);
                    }
                    None => {
                        item.has_id = true;
                        self.by_id.insert(id, self.items.all.len());
                    }
                }
                self.items.all.len()
            }
            _ => match self.same.get(&item) {
                Some(&index) => return Some(index),
                None => {
                    self.same.insert(item.clone(), self.items.all.len());
                    self.items.all.len()
                }
            },
        };
        if index >= ITEMS_MAX {
            self.is_full = true;
            return None;
        }
        self.items.all.push(item);
        Some(index)
    }

    fn full_id(&self, id: &str) -> String {
        // These names only mean something in their own block.
        if id.starts_with("_:") {
            return format!("{} {id}", self.block);
        }
        self.base.join(id).map_or_else(|_| id.into(), String::from)
    }

    /// What `value` has, leaving out what is empty.
    fn contents(&mut self, name: &str, value: &Value, schema_org: bool) -> Vec<(Content, usize)> {
        let mut contents = Vec::new();
        let mut pending = vec![value];
        while let Some(value) = pending.pop() {
            let content = match value {
                Value::Null => continue,
                Value::String(text) if text.trim().is_empty() => continue,
                Value::Array(values) if short_name(name) == "itemListElement" => {
                    pending.extend(by_position(values).into_iter().rev());
                    continue;
                }
                Value::Array(values) => {
                    pending.extend(values.iter().rev());
                    continue;
                }
                Value::Object(map) if map.is_empty() => continue,
                Value::Object(map) => {
                    let wrapped = ["@value", "@list", "@set"];
                    if let Some(value) = wrapped.iter().find_map(|key| map.get(*key)) {
                        pending.push(value);
                        continue;
                    }
                    match self.item(map, schema_org) {
                        Some(index) => Content::Item(index),
                        None => continue,
                    }
                }
                _ => Content::Plain,
            };
            match contents.last_mut() {
                Some((last, count)) if *last == content => *count += 1,
                _ => contents.push((content, 1)),
            }
        }
        contents
    }
}

impl Item {
    /// Add what another place of the page says about the same item.
    fn merge(&mut self, other: Item) {
        self.described |= other.described;
        for name in other.types {
            if self.types.len() < TYPES_MAX && !self.types.contains(&name) {
                self.types.push(name);
            }
        }
        for (name, contents) in other.properties {
            match self.properties.iter_mut().find(|(known, _)| *known == name) {
                // The same thing, said again.
                Some((_, known)) if *known == contents => {}
                Some((_, known)) => known.extend(contents),
                None => self.properties.push((name, contents)),
            }
        }
    }
}

/// The elements of a list in the order of their `position`, which is the one
/// that counts. If some have none, as they are.
fn by_position(values: &[Value]) -> Vec<&Value> {
    let position = |value: &Value| match value.get("position")? {
        Value::String(text) => text.trim().parse().ok(),
        number => number.as_f64(),
    };
    let positions: Option<Vec<f64>> = values.iter().map(position).collect();
    let mut sorted: Vec<usize> = (0..values.len()).collect();
    if let Some(positions) = positions {
        sorted.sort_by(|a, b| positions[*a].total_cmp(&positions[*b]));
    }
    sorted.into_iter().map(|i| &values[i]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_all(blocks: &[&str]) -> JsonLd {
        let blocks: Vec<String> = blocks.iter().map(ToString::to_string).collect();
        read(&blocks, &Url::parse("https://a.com/shoes").unwrap())
    }

    /// Where a block fails: line, column, problem and text around.
    fn failure(text: &str) -> (usize, usize, JsonProblem, String) {
        let found = read_all(&[text]);
        assert_eq!((found.invalid.len(), found.unchecked), (1, 0), "{text}");
        let failed = found.invalid.into_iter().next().unwrap();
        (failed.line, failed.column, failed.problem, failed.near)
    }

    #[test]
    fn types_wherever_they_are() {
        for (block, types) in [
            (r#"{"@type":"Product"}"#, "Product"),
            (r#"{"@type":["Product","Car"]}"#, "Product Car"),
            (r#"[{"@type":"Event"},{"@type":"Event"}]"#, "Event"),
            // The main ones go first.
            (
                r#"{"@graph":[{"@type":"Product","offers":[[{"@type":"Offer"}]]},{"@type":"WebPage"}]}"#,
                "Product WebPage Offer",
            ),
            (
                r#"{"@type":"https://schema.org/Product","schema:offers":{"@type":"schema:Offer"}}"#,
                "Product Offer",
            ),
            (
                r#"{"@context":{"image":{"@id":"schema:image","@type":"@id"}},"@type":"Thing"}"#,
                "Thing",
            ),
            (r#"{"@type":["",null,7,{"a":1}]}"#, ""),
            ("7", ""),
            ("  ", ""),
        ] {
            let found = read_all(&[block]);
            assert_eq!(found.types.join(" "), types, "{block}");
            assert!(found.invalid.is_empty() && found.unchecked == 0, "{block}");
        }
    }

    #[test]
    fn where_a_block_fails() {
        use JsonProblem::*;
        for (block, line, column, problem, near) in [
            (
                "{\"a\": 1,\n \"b\": 2,\n}",
                3,
                1,
                TrailingComma,
                r#"{"a": 1, "b": 2, }"#,
            ),
            ("[1, 2,]", 1, 7, TrailingComma, "[1, 2,]"),
            (
                r#"{"a": 1 "b": 2}"#,
                1,
                9,
                MissingComma,
                r#"{"a": 1 "b": 2}"#,
            ),
            // Characters, not bytes.
            (
                r#"{"ñandú": "El "gran" pájaro"}"#,
                1,
                16,
                MissingComma,
                r#"{"ñandú": "El "gran" pájaro"}"#,
            ),
            (r#"{"a" 1}"#, 1, 6, MissingColon, r#"{"a" 1}"#),
            ("{a: 1}", 1, 2, PropertyName, "{a: 1}"),
            ("{“a”: 1}", 1, 2, PropertyName, "{“a”: 1}"),
            (
                "{\"a\": \"one\ntwo\"}",
                2,
                1,
                ControlCharacter,
                r#"{"a": "one two"}"#,
            ),
            (r#"{"a": "\d"}"#, 1, 9, Escape, r#"{"a": "\d"}"#),
            (r#"{"a": "b"};"#, 1, 11, AfterTheEnd, r#"{"a": "b"};"#),
            ("<!-- {} -->", 1, 1, Value, "<!-- {} -->"),
            (r#"{"a": undefined}"#, 1, 7, Value, r#"{"a": undefined}"#),
        ] {
            assert_eq!(
                failure(block),
                (line, column, problem, near.into()),
                "{block}"
            );
        }
        for block in ["{", r#"{"a": "b"#, "[1,", r#"{"a": [1, 2"#, r#"{"a": tr"#] {
            assert_eq!(failure(block).2, Unfinished, "{block}");
        }
        for block in [r#"["\ud83d"]"#, r#"["\ud83d\u0041"]"#, r#"["\u12"]"#] {
            assert_eq!(failure(block).2, Escape, "{block}");
        }
    }

    #[test]
    fn a_block_that_fails_does_not_stop_the_others() {
        let found = read_all(&["", r#"{"@type":"Event"}"#, "{,}", r#"{"@type":"Recipe"}"#]);
        assert_eq!(found.types, ["Event", "Recipe"]);
        assert_eq!(found.invalid.len(), 1);
        assert_eq!(found.invalid[0].block, 3);
    }

    #[test]
    fn only_a_short_piece_is_quoted() {
        let long = format!(r#"{{"a": "{}" "b" {}"#, "ñ".repeat(9000), "x".repeat(9000));
        let near = failure(&long).3;
        assert!(near.chars().count() <= NEAR.0 + NEAR.1, "{near}");
        assert!(near.contains(r#"ñ" "b" x"#), "{near}");
    }

    #[test]
    fn equal_items_are_kept_once() {
        let review = r#"{"@type":"Review","author":"A"}"#;
        let block = format!(
            r#"{{"@context":"https://schema.org","@type":"Product","color":"red","name":" ",
            "review":[{review},{review},{{"@type":"Review"}},{review}]}}"#
        );
        let items = read_all(&[&block]).items;
        assert_eq!(items.all.len(), 3);
        let (product, count) = items.roots()[0];
        assert_eq!((product.types(), count), (&["Product".to_string()][..], 1));
        assert!(product.has("review") && !product.has("name") && !product.has("offers"));
        let reviews: Vec<_> = product
            .inside("review")
            .map(|(review, count)| (review.has_plain("author"), count))
            .collect();
        assert_eq!(reviews, [(true, 2), (false, 1), (true, 1)]);
    }

    /// Two blocks can describe the same thing, and each one name what the
    /// other has.
    #[test]
    fn the_same_id_is_the_same_item() {
        let found = read_all(&[
            r##"{"@context":"https://schema.org","@graph":[
                {"@type":"WebPage","@id":"https://a.com/shoes","mainEntity":{"@id":"#p"}},
                {"@type":"Product","@id":"#p","name":"Shoe","review":{"@id":"_:r"}},
                {"@type":"Review","@id":"_:r","text":"Good"}]}"##,
            r#"{"@context":"https://schema.org","@id":"https://a.com/shoes#p","offers":{"price":1}}"#,
            r#"{"@context":"https://schema.org","@id":"_:r","name":"Another one"}"#,
        ]);
        let roots = found.items.roots();
        assert_eq!(roots.len(), 4);
        let (page, product) = (roots[0].0, roots[1].0);
        let (main, _) = page.inside("mainEntity").next().unwrap();
        assert_eq!(main.index(), product.index());
        assert!(main.has("name") && main.has("offers"));
        let (review, _) = main.inside("review").next().unwrap();
        assert!(review.has("text") && !review.has("name"));
        assert!(found.items.named_in(&["review"]).contains(&review.index()));
    }

    #[test]
    fn only_the_names_of_schema_org() {
        let types = |context: &str| {
            let block = format!(r#"{{{context}"@type":"Product","name":"Shoe"}}"#);
            let items = read_all(&[&block]).items;
            let (root, _) = items.roots()[0];
            assert_eq!(root.has("name"), !root.types().is_empty(), "{context}");
            root.types().len()
        };
        for ours in [
            r#""@context":"https://schema.org","#,
            r#""@context":"http://schema.org/","#,
            r#""@context":["https://schema.org",{"x":"https://x.com/"}],"#,
            r#""@context":{"@vocab":"https://schema.org/"},"#,
            r#""@context":{"schema":"http://schema.org/"},"#,
        ] {
            assert_eq!(types(ours), 1, "{ours}");
        }
        for other in [
            "",
            r#""@context":"https://x.com/","#,
            r#""@context":{"a":1},"#,
        ] {
            assert_eq!(types(other), 0, "{other}");
        }
    }

    /// Whatever a page says, reading it takes a while that nobody notices, and
    /// little of it is kept.
    #[test]
    fn hostile_blocks() {
        let types: Vec<String> = (0..50_000)
            .map(|i| format!(r#"{{"@type":"T{i}"}}"#))
            .collect();
        let ids: Vec<String> = (0..40_000).map(|i| format!(r#"{{"@id":"{i}"}}"#)).collect();
        let of_schema = |types: &[String]| {
            let types = types.join(",");
            format!(r#"{{"@context":"https://schema.org","@graph":[{types}]}}"#)
        };
        for (name, block, unchecked) in [
            ("deep lists", "[".repeat(500_000), 1),
            ("deep items", r#"{"a":"#.repeat(100_000), 1),
            ("huge", format!(r#"{{"a":"{}"}}"#, "x".repeat(BYTES_MAX)), 1),
            ("huge number", format!("1{}", "0".repeat(400)), 1),
            ("many types", of_schema(&types), 1),
            ("many items", format!("[{}]", ids.join(",")), 1),
            (
                "the same",
                format!("[{}1]", r#"{"a":[]},"#.repeat(100_000)),
                0,
            ),
            (
                "long type",
                format!(r#"{{"@type":"{}"}}"#, "x".repeat(900_000)),
                0,
            ),
        ] {
            let found = read_all(&[&block]);
            assert_eq!(found.unchecked, unchecked, "{name}");
            assert!(found.invalid.is_empty(), "{name}");
            assert!(found.types.len() <= TYPES_MAX, "{name}");
            assert!(
                found.types.iter().all(|t| t.len() <= TYPE_LENGTH_MAX),
                "{name}"
            );
            assert!(found.items.all.len() <= ITEMS_MAX, "{name}");
        }
        // Not even with many blocks.
        let half = format!(r#"{{"@type":"Event","a":"{}"}}"#, "x".repeat(BYTES_MAX / 2));
        assert_eq!(read_all(&[&half, &half, "{}", &half]).unchecked, 2);
        assert_eq!(read_all(&["{,}"; 5000]).invalid.len(), INVALID_MAX);
        // An item that has itself inside.
        let found = read_all(&[
            r##"{"@context":"https://schema.org","@id":"#a","item":{"@id":"#a","name":"A"}}"##,
        ]);
        let (item, _) = found.items.roots()[0];
        assert_eq!(item.inside("item").next().unwrap().0.index(), item.index());
    }

    #[test]
    fn the_order_of_a_list_is_its_position() {
        let positions = |list: &str| {
            let list: Vec<Value> = serde_json::from_str(list).unwrap();
            let sorted = by_position(&list).into_iter();
            sorted.map(|v| v["n"].to_string()).collect::<String>()
        };
        assert_eq!(
            positions(r#"[{"position":"10","n":1},{"position":2,"n":2},{"position":1.0,"n":3}]"#),
            "321"
        );
        assert_eq!(positions(r#"[{"position":2,"n":1},{"n":2}]"#), "12");
    }
}
