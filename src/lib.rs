//! Crawlroad, an SEO crawler for the command line.
//!
//! The crate is split in three stages:
//!
//! 1. [`crawler`] fetches every URL in scope and records what it saw
//!    ([`model::Page`], [`model::Edge`]).
//! 2. [`checks`] turns that record into a list of [`checks::Issue`]s.
//! 3. [`report`] prints the summary and writes the HTML, CSV and JSON files.
//!
//! [`saved`] is `crawl.json`: what is in it, its format and how to read it
//! again. [`diff`] compares two of them, and [`kept`] is the folder with the ones
//! that are kept. [`whole_file`] writes files that are whole or are not there.
//!
//! [`link_graph`] joins the pages by their links, and has the link score.
//! [`json_ld`] reads the structured data of a page. [`main_text`] is its text
//! without menus nor footer, [`similar`] compares those texts, and
//! [`not_found`] knows how a page says that it is not there.
//!
//! [`config`] has the settings of a crawl, which can come from a file
//! ([`config_file`]). [`explanations`] says what each rule means and how to fix
//! it, and [`limits`] holds the numbers they compare with. [`list`],
//! [`own_headers`] and [`extract`] read what people ask for on top of a normal
//! crawl.

pub mod checks;
pub mod config;
pub mod config_file;
pub mod crawler;
pub mod css;
pub mod detail;
pub mod diff;
pub mod explanations;
pub mod extract;
pub mod headers;
pub mod json_ld;
pub mod kept;
pub mod limits;
pub mod link_graph;
pub mod list;
pub mod loads;
pub mod main_text;
pub mod model;
pub mod not_found;
pub mod own_headers;
pub mod parse;
pub mod report;
pub mod robots;
pub mod saved;
pub mod server;
pub mod similar;
pub mod sitemap;
pub mod suggest;
pub mod text_file;
pub mod urls;
pub mod whole_file;

/// The name of the program, as in `Cargo.toml`: the command, and how it
/// identifies itself to other programs.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// The same name as people read it, in headings and sentences.
pub const BRAND: &str = "Crawlroad";

/// Where the project lives, as in `Cargo.toml`.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brand_is_the_name_of_the_program() {
        assert_eq!(BRAND.to_lowercase(), NAME);
    }
}
