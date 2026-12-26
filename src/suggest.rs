//! What someone may have meant by a name that does not exist.

/// The `names` that contain `input` ("canonical") and those spelled almost
/// like it ("broken-pages"). Best match first.
pub fn similar<'a>(input: &str, names: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    const MAX: usize = 5;
    const MIN_SIMILARITY: f64 = 0.7;
    let plain = |name: &str| name.trim().to_ascii_lowercase().replace([' ', '_'], "-");
    let input = plain(input);
    let mut found: Vec<(f64, &str)> = names
        .map(|name| {
            let similarity = strsim::normalized_damerau_levenshtein(&input, &plain(name));
            (similarity, name)
        })
        .filter(|(similarity, name)| {
            *similarity >= MIN_SIMILARITY || (input.len() >= 3 && plain(name).contains(&input))
        })
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().take(MAX).map(|(_, name)| name).collect()
}

/// " Did you mean 'a' or 'b'?", to go after an error; empty when no name is
/// close to `input`.
pub fn did_you_mean<'a>(input: &str, names: impl Iterator<Item = &'a str>) -> String {
    let similar: Vec<String> = similar(input, names)
        .iter()
        .map(|name| format!("'{name}'"))
        .collect();
    match similar.split_last() {
        None => String::new(),
        Some((only, [])) => format!(" Did you mean {only}?"),
        Some((last, rest)) => format!(" Did you mean {} or {last}?", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::RULES;

    #[test]
    fn similar_names_guess_what_was_meant() {
        let codes = |input| similar(input, RULES.iter().map(|rule| rule.code));
        assert_eq!(codes("broken-pages"), vec!["broken-page"]);
        assert_eq!(codes("Missing_Title")[0], "missing-title");
        assert_eq!(codes("canonicalized"), vec!["canonicalised"]);
        assert_eq!(codes("robots"), vec!["no-robots-txt", "blocked-by-robots"]);
        assert!(codes("no such thing").is_empty());
        assert!(codes("").is_empty());
    }

    #[test]
    fn the_question_reads_well() {
        let ask = |input| did_you_mean(input, ["title_min", "title_max"].into_iter());
        assert_eq!(
            ask("title-mix"),
            " Did you mean 'title_min' or 'title_max'?"
        );
        assert_eq!(ask("colour"), "");
    }
}
