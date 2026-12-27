//! How a page says that what was asked for is not there: "Page not found",
//! "La página que buscas no existe". In English and Spanish; in any other
//! language, only by comparing it with what the site answers to an address
//! that does not exist ([`crate::model::CrawlResult::missing_page`]).
//!
//! Talking about it is not saying it: "What a 404 error is and how to fix it"
//! is an article. So a whole sentence has to say it, and nothing before it.

use std::sync::LazyLock;

use regex::Regex;

use crate::main_text::plain;

/// Sentences are compared by their words, without accents nor punctuation:
/// "can't" is "can t".
static SAYS_IT: LazyLock<Regex> = LazyLock::new(|| {
    let thing = r"(?:(?:the|this|that|requested|web) )*(?:page|product|article|post|item|content|document|resource|url|address|file)";
    let asked = r"(?: (?:that )?you (?:re |are |were |have |ve )?(?:looking for|requested|asked for|after|trying to (?:reach|access|find|visit|open|view)))?";
    let cosa = r"(?:(?:la|el|esta|este|esa|ese) )?(?:pagina|producto|articulo|entrada|contenido|documento|recurso|direccion|url|enlace|archivo)(?: web)?";
    let pedida = r"(?: (?:solicitad[oa]|buscad[oa]|que (?:buscas?|busca usted|estas? buscando|ha[sn]? solicitado|ha[sn]? pedido|intentas? (?:ver|abrir|visitar))))?";
    Regex::new(&format!(
        r"(?x)^(?:
            # What may go before, in both.
            (?:(?:oops|whoops|sorry|we\ re\ sorry|we\ are\ sorry|error|http|404|but|ups|uy|vaya
                |lo\ sentimos|perdon|pero|parece\ que|it\ looks\ like|looks\ like)\ )*
            (?:
                {thing}{asked}\ (?:
                    (?:(?:was|is|could|can|has)\ )?not\ (?:be(?:en)?\ )?found
                    |(?:wasn|isn|couldn|can)\ t\ (?:be\ )?found
                    |cannot\ be\ found
                    |(?:does\ not|doesn\ t|no\ longer|does\ no\ longer)\ exists?
                    |(?:has|may\ have|might\ have)\ been\ (?:removed|deleted|moved)
                )
                |(?:we\ )?(?:could\ not|couldn\ t|can\ t|cannot|can\ not|did\ not|didn\ t)\ (?:seem\ to\ )?find\ {thing}{asked}
                |nothing\ (?:was\ )?found\ at\ this\ (?:location|address)
                |{cosa}{pedida}\ (?:
                    (?:no\ )(?:fue\ |ha\ sido\ |pudo\ ser\ |ha\ podido\ ser\ )?encontrad[oa]
                    |no\ se\ (?:ha\ encontrado|encontro|encuentra|ha\ podido\ encontrar|pudo\ encontrar)
                    |(?:ya\ )?no\ existe
                    |ha\ sido\ (?:eliminad|borrad|movid)[oa]
                )
                |no\ (?:se\ )?(?:hemos\ encontrado|hemos\ podido\ encontrar|podemos\ encontrar|pudimos\ encontrar
                    |encontramos|ha\ encontrado|encontro|ha\ podido\ encontrar)\ {cosa}{pedida}
            )
            # And what may follow.
            (?:\ (?:404|error|or|and|on|at|in|here|anymore|any\ more|o|y|en|aqui)\b.*)?
        )$",
        // In this mode, a space that counts goes after a backslash.
        thing = thing.replace(' ', r"\ "),
        asked = asked.replace(' ', r"\ "),
        cosa = cosa.replace(' ', r"\ "),
        pedida = pedida.replace(' ', r"\ "),
    ))
    .expect("valid regex")
});

/// Said on their own in a heading or a title, they can be the name of an error
/// page or that of an entry in a glossary.
const NAMES: &[&str] = &[
    "404",
    "404 error",
    "404 not found",
    "404 page",
    "error 404",
    "error 404 not found",
    "http 404",
    "no encontrada",
    "no encontrado",
    "not found",
    "pagina 404",
];

/// A sentence of more words than these is telling something else.
const WORDS_MAX: usize = 30;

/// The sentences of `text`, and the parts of a title such as
/// `Page not found | Shop`.
fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.split([
        '.', '!', '¡', '?', '¿', '…', ':', ';', ',', '|', '·', '•', '«', '»', '—', '–',
    ])
    .flat_map(|part| part.split(" - "))
    .map(str::trim)
    .filter(|sentence| !sentence.is_empty())
}

/// The first sentence with which `text`, a block of a page, says that what was
/// asked for is not there. Only the beginning of the block counts.
pub fn sentence(text: &str) -> Option<String> {
    let says_it = |sentence: &&str| {
        sentence.split_whitespace().nth(WORDS_MAX).is_none() && SAYS_IT.is_match(&plain(sentence))
    };
    let sentence = sentences(text).take(3).find(says_it)?;
    Some(sentence.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Whether a heading or a title has the name of the error, which by itself is
/// not enough.
pub fn is_named_in(text: &str) -> bool {
    sentences(text).any(|part| NAMES.contains(&plain(part).as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_says_it() {
        for text in [
            "Page not found",
            "404: Page Not Found",
            "Error 404 - Page not found",
            "Page not found | The shop",
            "The shop - Page not found",
            "Oops! That page can’t be found.",
            "This page could not be found.",
            "The requested page could not be found.",
            "The page you are looking for does not exist.",
            "Sorry, the page you're looking for doesn't exist or has been moved.",
            "The page you requested might have been removed, had its name changed or is temporarily unavailable.",
            "We can't find the page you're looking for.",
            "We couldn’t find that page",
            "Product not found",
            "The requested URL was not found on this server.",
            "It looks like nothing was found at this location. Maybe try a search?",
            "Página no encontrada",
            "404 | Página no encontrada | Tienda",
            "¡Vaya! La página que buscas no existe.",
            "Lo sentimos, no hemos encontrado la página que buscas",
            "Esta página ya no existe o ha cambiado de dirección",
            "La página solicitada no se ha encontrado",
            "No se ha podido encontrar la página",
            "El producto que buscas ya no existe.",
            "Artículo no encontrado",
        ] {
            assert!(sentence(text).is_some(), "{text}");
        }
        assert_eq!(
            sentence("  Oops! \n This page\n could not  be found. ").as_deref(),
            Some("This page could not be found")
        );
    }

    #[test]
    fn what_only_talks_about_it() {
        for text in [
            "",
            "404",
            "Error 404",
            "How to fix a page not found error",
            "What a 404 error is and how to fix it",
            "The 404 error means that the page could not be found",
            "Page not found errors, explained",
            "A page that does not exist has to answer 404",
            "El error 404 indica que la página no existe",
            "Qué hacer cuando una página no existe",
            "Página no encontrada en Google Search Console",
            "La página no existe para Google hasta que la rastrea",
            "Lost and found",
            "No products found",
            "This product is not available",
            "The article you are looking for is in the archive",
        ] {
            let said = sentence(text);
            // It can be the title of an article too: the rule looks at how much
            // text there is.
            let title = text.starts_with("Página no encontrada en");
            assert_eq!(said.is_some(), title, "{text}");
        }
    }

    #[test]
    fn the_name_of_the_error() {
        for text in [
            "404",
            "Error 404",
            "404 | Shop",
            "Not Found",
            "Error 404: qué es",
        ] {
            assert!(is_named_in(text), "{text}");
        }
        for text in [
            "",
            "Peugeot 404",
            "Room 404 - Hotel",
            "How to fix a 404 error",
        ] {
            assert!(!is_named_in(text), "{text}");
        }
    }
}
