//! What the program says on screen, in each language: the summary of a crawl
//! and `explain`. Error messages and `--help` are always in English.

use std::path::Path;

use crate::NAME;
use crate::checks::Severity;
use crate::config::{Mode, Settings};
use crate::explanations::Lang;
use crate::report::sitemap_xml::Saved;

/// A noun, for one and for any other number.
pub(super) struct Noun(&'static str, &'static str);

impl Noun {
    pub(super) fn count(&self, n: usize, lang: Lang) -> String {
        let noun = if n == 1 { self.0 } else { self.1 };
        format!("{} {noun}", lang.number(n))
    }
}

pub(super) struct Words {
    // The labels of the summary: 19 characters at most.
    pub urls_crawled: &'static str,
    pub html_pages: &'static str,
    pub redirects: &'static str,
    pub client_errors: &'static str,
    pub server_errors: &'static str,
    pub failed_requests: &'static str,
    pub blocked: &'static str,
    pub external_urls: &'static str,
    pub config_file: &'static str,
    pub mode: &'static str,
    pub own_headers: &'static str,
    pub extracted: &'static str,
    // Their values.
    /// "312 in 9.4 s"
    pub in_time: &'static str,
    pub indexable: Noun,
    pub robots_failed: &'static str,
    pub no_sitemap: &'static str,
    pub files: Noun,
    pub urls: Noun,
    limits_changed: Noun,
    rules_off: Noun,
    exclusions: Noun,
    fields: Noun,
    nothing_changed: &'static str,
    pub interrupted: &'static str,
    pub truncated: &'static str,
    /// The same, when links are not followed.
    pub list_truncated: &'static str,
    pub links_not_followed: &'static str,
    // What was found.
    headings: [&'static str; 3],
    pub errors: Noun,
    pub warnings: Noun,
    pub notices: Noun,
    pub no_issues: &'static str,
    // An explanation.
    pub meaning: &'static str,
    pub why: &'static str,
    pub fix: &'static str,
}

const ENGLISH: Words = Words {
    urls_crawled: "URLs crawled",
    html_pages: "HTML pages",
    redirects: "Redirects (3xx)",
    client_errors: "Client errors (4xx)",
    server_errors: "Server errors (5xx)",
    failed_requests: "Failed requests",
    blocked: "Blocked by robots",
    external_urls: "External URLs",
    config_file: "Settings file",
    mode: "Mode",
    own_headers: "Own headers",
    extracted: "Extracted",
    in_time: "in",
    indexable: Noun("indexable", "indexable"),
    robots_failed: "could not be fetched",
    no_sitemap: "not found",
    files: Noun("file", "files"),
    urls: Noun("URL", "URLs"),
    limits_changed: Noun("limit changed", "limits changed"),
    rules_off: Noun("rule turned off", "rules turned off"),
    exclusions: Noun("URL pattern excluded", "URL patterns excluded"),
    fields: Noun("field to extract", "fields to extract"),
    nothing_changed: "it changes nothing",
    interrupted: "Stopped before the end: the figures below are partial.",
    truncated: "The page limit was reached: raise --max-pages to crawl the whole site.",
    list_truncated: "The page limit was reached: raise --max-pages to crawl all of them.",
    links_not_followed: "Links were not followed, so what needs the whole site was not checked: orphan\n  \
                         pages, clicks from the start, few links in, link score, similar pages, pages\n  \
                         with little text, what a missing page answers, images and files.",
    headings: ["ERRORS", "WARNINGS", "NOTICES"],
    errors: Noun("error", "errors"),
    warnings: Noun("warning", "warnings"),
    notices: Noun("notice", "notices"),
    no_issues: "No issues found.",
    meaning: "What it means",
    why: "Why it matters",
    fix: "How to fix it",
};

const SPANISH: Words = Words {
    urls_crawled: "URL rastreadas",
    html_pages: "Páginas HTML",
    redirects: "Redirecciones (3xx)",
    client_errors: "Errores 4xx",
    server_errors: "Errores 5xx",
    failed_requests: "Sin respuesta",
    blocked: "Bloqueadas (robots)",
    external_urls: "URL externas",
    config_file: "Archivo de ajustes",
    mode: "Modo",
    own_headers: "Cabeceras propias",
    extracted: "Extraído",
    in_time: "en",
    indexable: Noun("indexable", "indexables"),
    robots_failed: "sin respuesta",
    no_sitemap: "no encontrado",
    files: Noun("archivo", "archivos"),
    urls: Noun("URL", "URL"),
    limits_changed: Noun("límite cambiado", "límites cambiados"),
    rules_off: Noun("regla desactivada", "reglas desactivadas"),
    exclusions: Noun("patrón de URL excluido", "patrones de URL excluidos"),
    fields: Noun("campo por extraer", "campos por extraer"),
    nothing_changed: "no cambia nada",
    interrupted: "El rastreo se detuvo antes de terminar: las cifras son parciales.",
    truncated: "Se alcanzó el límite de URL: sube --max-pages para rastrear la web entera.",
    list_truncated: "Se alcanzó el límite de URL: sube --max-pages para rastrearlas todas.",
    links_not_followed: "No se han seguido los enlaces, así que no se ha comprobado lo que necesita la web\n  \
                         entera: páginas huérfanas, clics desde el inicio, pocos enlaces entrantes,\n  \
                         puntuación de enlace, páginas parecidas o con poco texto, qué responde una\n  \
                         página que no existe, imágenes y archivos.",
    headings: ["ERRORES", "AVISOS", "NOTAS"],
    errors: Noun("error", "errores"),
    warnings: Noun("aviso", "avisos"),
    notices: Noun("nota", "notas"),
    no_issues: "No se ha encontrado ningún problema.",
    meaning: "Qué significa",
    why: "Por qué importa",
    fix: "Cómo se arregla",
};

impl Words {
    pub(super) fn of(lang: Lang) -> &'static Words {
        match lang {
            Lang::En => &ENGLISH,
            Lang::Es => &SPANISH,
        }
    }

    pub(super) fn heading(&self, severity: Severity) -> &'static str {
        self.headings[severity as usize]
    }

    pub(super) fn severity(&self, severity: Severity) -> &'static str {
        match severity {
            Severity::Error => self.errors.0,
            Severity::Warning => self.warnings.0,
            Severity::Notice => self.notices.0,
        }
    }
}

pub(super) fn crawl_delay(seconds: &str, lang: Lang) -> String {
    match lang {
        Lang::En => format!(" (asks for {seconds} s between requests)"),
        Lang::Es => format!(" (pide {seconds} s entre peticiones)"),
    }
}

/// Which URLs were asked for, when it was not by following links.
pub(super) fn mode(settings: &Settings, in_sitemaps: usize, lang: Lang) -> Option<String> {
    let urls = |n| Words::of(lang).urls.count(n, lang);
    Some(match (settings.mode, lang) {
        (Mode::Site, _) => return None,
        (Mode::List, Lang::En) => format!("a list of {}", urls(settings.list_urls)),
        (Mode::List, Lang::Es) => format!("una lista de {}", urls(settings.list_urls)),
        (Mode::Sitemap, Lang::En) => format!("only the sitemaps, with {}", urls(in_sitemaps)),
        (Mode::Sitemap, Lang::Es) => format!("solo los sitemaps, con {}", urls(in_sitemaps)),
    })
}

/// "Cookie, X-Preview (only to https://a.com)". Never their values. `elsewhere`
/// counts the URLs of the site that are not on `origin`.
pub(super) fn own_headers(names: &[String], origin: &str, elsewhere: usize, lang: Lang) -> String {
    let names = names.join(", ");
    let urls = Words::of(lang).urls.count(elsewhere, lang);
    match (lang, elsewhere) {
        (Lang::En, 0) => format!("{names} (only to {origin})"),
        (Lang::Es, 0) => format!("{names} (solo a {origin})"),
        (Lang::En, _) => {
            format!("{names} (only to {origin}: {urls} on other origins went without them)")
        }
        (Lang::Es, _) => {
            format!("{names} (solo a {origin}: {urls} de otros orígenes, sin ellas)")
        }
    }
}

/// "price on 120 pages".
pub(super) fn extracted(name: &str, pages: usize, too_long: bool, lang: Lang) -> String {
    let count = lang.number(pages);
    let mut text = match (lang, pages) {
        (Lang::En, 0) => format!("{name} on no page"),
        (Lang::En, 1) => format!("{name} on 1 page"),
        (Lang::En, _) => format!("{name} on {count} pages"),
        (Lang::Es, 0) => format!("{name} en ninguna página"),
        (Lang::Es, 1) => format!("{name} en 1 página"),
        (Lang::Es, _) => format!("{name} en {count} páginas"),
    };
    if too_long {
        text.push_str(match lang {
            Lang::En => " (it took too long and was not looked for on the rest)",
            Lang::Es => " (tardaba demasiado y no se ha buscado en el resto)",
        });
    }
    text
}

/// What the settings file changed: "1 limit changed, 2 rules turned off".
pub(super) fn config_file(settings: &Settings, lang: Lang) -> String {
    let words = Words::of(lang);
    let changes: Vec<String> = [
        (&words.limits_changed, settings.limits.changed().len()),
        (&words.rules_off, settings.disabled_rules.len()),
        (&words.exclusions, settings.exclude.len()),
        (&words.fields, settings.extract.len()),
    ]
    .iter()
    .filter(|(_, n)| *n > 0)
    .map(|(noun, n)| noun.count(*n, lang))
    .collect();
    if changes.is_empty() {
        words.nothing_changed.into()
    } else {
        changes.join(", ")
    }
}

/// What follows "… " when not every URL is shown.
pub(super) fn and_more(n: usize, lang: Lang) -> String {
    match lang {
        Lang::En => format!("and {n} more"),
        Lang::Es => format!("y {} más", lang.number(n)),
    }
}

pub(super) fn explain_hint(lang: Lang) -> String {
    match lang {
        Lang::En => {
            format!("Run '{NAME} explain <RULE>' to see what one means and how to fix it.")
        }
        Lang::Es => format!(
            "Ejecuta '{NAME} explain <REGLA> --lang es' para ver qué significa una y cómo se \
             arregla."
        ),
    }
}

/// Where the files are or, without a folder, how to get them.
pub(super) fn output(dir: Option<&Path>, extracted: bool, lang: Lang) -> String {
    let extracted = if extracted { "extracted.csv, " } else { "" };
    match (dir.map(Path::display), lang) {
        (Some(dir), Lang::En) => format!(
            "Full report in {dir}: open report.html (pages.csv, links.csv, {extracted}issues.csv \
             and crawl.json have the data)"
        ),
        (Some(dir), Lang::Es) => format!(
            "Informe completo en {dir}: abre report.html (los datos están en pages.csv, \
             links.csv, {extracted}issues.csv y crawl.json)"
        ),
        (None, Lang::En) => {
            "Add --output DIR to save the full report as HTML, CSV and JSON.".into()
        }
        (None, Lang::Es) => {
            "Añade --output CARPETA para guardar el informe completo en HTML, CSV y JSON.".into()
        }
    }
}

/// What `--save-sitemap` wrote, and what is not in it.
pub(super) fn sitemap_saved(path: &Path, saved: &Saved, lang: Lang) -> String {
    let words = Words::of(lang);
    let urls = |n| words.urls.count(n, lang);
    let Saved {
        parts,
        origin,
        elsewhere,
        too_long,
        failed,
        ..
    } = saved;
    let path = path.display();
    let count = urls(saved.urls);
    let mut text = match (lang, parts.first(), parts.last()) {
        (Lang::En, Some(first), Some(last)) => format!(
            "Sitemap in {path}: {count}, in {} files from {} to {}. {path} is the index, and it \
             expects them in {origin}/.",
            parts.len(),
            first.display(),
            last.display()
        ),
        (Lang::Es, Some(first), Some(last)) => format!(
            "Sitemap en {path}: {count}, en {} archivos, de {} a {}. {path} es el índice, y los \
             espera en {origin}/.",
            parts.len(),
            first.display(),
            last.display()
        ),
        (Lang::En, ..) => format!("Sitemap in {path}: {count}."),
        (Lang::Es, ..) => format!("Sitemap en {path}: {count}."),
    };
    let mut note = |said: bool, english: String, spanish: String| {
        if said {
            text.push_str("\n  ");
            text.push_str(match lang {
                Lang::En => &english,
                Lang::Es => &spanish,
            });
        }
    };
    note(
        *failed > 0,
        format!(
            "{} gave no answer, a server error or an answer that cannot be read, so it does \
             not have them: crawl again when the site is well.",
            urls(*failed)
        ),
        format!(
            "Sin contar {}, por falta de respuesta, error del servidor o respuesta que no se \
             puede leer: repite el rastreo cuando la web vaya bien.",
            urls(*failed)
        ),
    );
    note(
        *elsewhere > 0,
        format!(
            "{} not on {origin} left out: they need a sitemap of their own.",
            urls(*elsewhere)
        ),
        format!(
            "Sin contar {} de fuera de {origin}: necesitan su propio sitemap.",
            urls(*elsewhere)
        ),
    );
    note(
        *too_long > 0,
        format!("{} left out for being too long.", urls(*too_long)),
        format!("Sin contar {}, por ser demasiado largas.", urls(*too_long)),
    );
    note(
        saved.ignored_robots,
        "robots.txt was ignored: it may have URLs that search engines cannot read.".into(),
        "Se ha ignorado robots.txt: puede tener URL que los buscadores no pueden leer.".into(),
    );
    text
}

/// How the crawl is going: what is done and what is waiting.
pub fn progress(done: usize, queued: usize, lang: Lang) -> String {
    match lang {
        Lang::En => format!("{done:>6} done {queued:>6} queued"),
        Lang::Es => format!("{done:>6} hechas {queued:>6} en cola"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values of the summary start at column 20.
    #[test]
    fn labels_fit_in_their_column() {
        for &lang in Lang::ALL {
            let words = Words::of(lang);
            for label in [
                words.urls_crawled,
                words.html_pages,
                words.redirects,
                words.client_errors,
                words.server_errors,
                words.failed_requests,
                words.blocked,
                words.external_urls,
                words.config_file,
                words.mode,
                words.own_headers,
                words.extracted,
            ] {
                assert!(label.chars().count() < 20, "{lang:?}: {label}");
            }
        }
    }

    #[test]
    fn nouns_agree_with_their_number() {
        let words = Words::of(Lang::Es);
        assert_eq!(words.errors.count(1, Lang::Es), "1 error");
        assert_eq!(words.errors.count(0, Lang::Es), "0 errores");
        assert_eq!(words.urls.count(12_345, Lang::Es), "12.345 URL");
        assert_eq!(words.heading(Severity::Notice), "NOTAS");
        assert_eq!(words.severity(Severity::Warning), "aviso");
    }
}
