//! What is said of a comparison, on screen and in `changes.html`, in each
//! language. The words that only the page uses are in `assets/changes.en.js`
//! and `assets/changes.es.js`.

use std::collections::HashSet;

use crate::checks::{Need, Severity, limits, rule_for};
use crate::config::Mode;
use crate::diff::{
    Counts, Diff, Difference, Doubt, Fate, Outcome, Step, Unseen, Value, Verdict, Which,
};
use crate::explanations::Lang;
use crate::limits::Unit;

/// The words of one language, and how it counts.
#[derive(Clone, Copy)]
pub struct Words(pub Lang);

/// A sentence about how the crawls differ.
pub struct Told {
    /// What is not the same.
    pub what: String,
    /// What this comparison does about it. It can be empty.
    pub so: String,
    /// Its name and its two values, when it is a setting or a limit.
    pub row: Option<[String; 3]>,
}

impl Words {
    fn pick<T>(self, english: T, spanish: T) -> T {
        match self.0 {
            Lang::En => english,
            Lang::Es => spanish,
        }
    }

    /// A number with its thousands apart, as the page writes them.
    pub fn number(self, n: impl TryInto<u64>) -> String {
        let n = n.try_into().unwrap_or(u64::MAX);
        if self.0 == Lang::Es {
            return self.0.number(n);
        }
        let digits = n.to_string();
        let mut grouped = String::new();
        for (i, digit) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                grouped.push(',');
            }
            grouped.push(digit);
        }
        grouped
    }

    fn count(self, n: usize, english: [&str; 2], spanish: [&str; 2]) -> String {
        let [one, many] = self.pick(english, spanish);
        format!("{} {}", self.number(n), if n == 1 { one } else { many })
    }

    pub fn pages(self, n: usize) -> String {
        self.count(n, ["page", "pages"], ["página", "páginas"])
    }

    pub fn urls(self, n: usize) -> String {
        self.count(n, ["URL", "URLs"], ["URL", "URL"])
    }

    pub fn severity(self, n: usize, severity: Severity) -> String {
        match severity {
            Severity::Error => self.count(n, ["error", "errors"], ["error", "errores"]),
            Severity::Warning => self.count(n, ["warning", "warnings"], ["aviso", "avisos"]),
            Severity::Notice => self.count(n, ["notice", "notices"], ["nota", "notas"]),
        }
    }

    // ------------------------------------------------------ the answer

    /// The answer in one sentence. It only speaks for what both crawls looked
    /// at.
    pub fn verdict(self, diff: &Diff) -> String {
        let said = match diff.verdict {
            Verdict::Same => self.pick("Nothing has changed", "No ha cambiado nada"),
            Verdict::Worse => self.pick("Worse than before", "Peor que antes"),
            Verdict::Better => self.pick("Better than before", "Mejor que antes"),
            Verdict::Mixed => self.pick(
                "Worse in some things, better in others",
                "Peor en unas cosas y mejor en otras",
            ),
            Verdict::Calm => self.pick(
                "Something has changed, but nothing broke",
                "Algo ha cambiado, pero no se ha roto nada",
            ),
        };
        let part = if diff.looked_alike() {
            ""
        } else {
            self.pick(
                ", in what both crawls looked at",
                ", en lo que miraron los dos rastreos",
            )
        };
        format!("{said}{part}.")
    }

    /// The facts behind it.
    pub fn facts(self, diff: &Diff) -> String {
        if diff.verdict == Verdict::Same {
            return self.the_same(diff);
        }
        let Counts {
            lost,
            redirected,
            back,
            added,
            changed,
            errors_new,
            errors_solved,
            ..
        } = diff.counts;
        let mut said = Vec::new();
        if lost == 0 && errors_new == 0 {
            said.push(self.pick(
                "No page was lost and there are no new errors.".to_string(),
                "No se ha perdido ninguna página y no hay errores nuevos.".to_string(),
            ));
        }
        let one = |n: usize, one: &'static str, many: &'static str| if n == 1 { one } else { many };

        let pages = self.pages(lost);
        let more = self.number(redirected);
        said.push(match (self.0, lost, redirected) {
            (_, 0, 0) => String::new(),
            (Lang::En, _, 0) => format!("{pages} can no longer be indexed."),
            (Lang::Es, _, 0) => {
                format!("{pages} ya no se {} indexar.", one(lost, "puede", "pueden"))
            }
            (_, 0, _) => format!("{}.", self.step(Step::Redirect, redirected)),
            (Lang::En, ..) => format!(
                "{pages} can no longer be indexed, and {more} more now {}.",
                one(redirected, "redirects", "redirect")
            ),
            (Lang::Es, ..) => format!(
                "{pages} ya no se {} indexar, y {} ahora.",
                one(lost, "puede", "pueden"),
                match redirected {
                    1 => "otra redirige".to_string(),
                    _ => format!("otras {more} redirigen"),
                }
            ),
        });

        let errors = |n| self.severity(n, Severity::Error);
        let (new, solved) = (errors(errors_new), errors(errors_solved));
        said.push(match (self.0, errors_new, errors_solved) {
            (_, 0, 0) => String::new(),
            (Lang::En, _, 0) => format!("{new} {} new.", one(errors_new, "is", "are")),
            (Lang::En, 0, _) => format!("{solved} {} solved.", one(errors_solved, "was", "were")),
            (Lang::En, ..) => format!(
                "{new} {} new and {} {} solved.",
                one(errors_new, "is", "are"),
                self.number(errors_solved),
                one(errors_solved, "was", "were")
            ),
            (Lang::Es, _, 0) => format!("Hay {new} {}.", one(errors_new, "nuevo", "nuevos")),
            (Lang::Es, 0, _) => format!(
                "Se {} {solved}.",
                one(errors_solved, "ha resuelto", "han resuelto")
            ),
            (Lang::Es, ..) => format!(
                "Hay {new} {} y se {} {}.",
                one(errors_new, "nuevo", "nuevos"),
                one(errors_solved, "ha resuelto", "han resuelto"),
                self.number(errors_solved)
            ),
        });

        let pages = self.pages(back);
        let new = self.number(added);
        said.push(match (self.0, back, added) {
            (_, 0, 0) => String::new(),
            (_, 0, _) => format!("{}.", self.step(Step::Added, added)),
            (Lang::En, _, 0) => format!("{pages} that could not be indexed now can."),
            (Lang::En, ..) => format!(
                "{pages} that could not be indexed now can, and {new} {} new.",
                one(added, "is", "are")
            ),
            (Lang::Es, _, _) => format!(
                "{pages} que no se {} indexar ahora sí se {}{}.",
                one(back, "podía", "podían"),
                one(back, "puede", "pueden"),
                match added {
                    0 => String::new(),
                    1 => ", y hay 1 nueva".into(),
                    _ => format!(", y hay {new} nuevas"),
                }
            ),
        });
        if changed > 0 {
            let pages = self.pages(changed);
            said.push(self.pick(
                format!(
                    "{pages} {} still there with something changed.",
                    one(changed, "is", "are")
                ),
                format!(
                    "{pages} {} ahí, con algo cambiado.",
                    one(changed, "sigue", "siguen")
                ),
            ));
        }
        said.retain(|sentence| !sentence.is_empty());
        said.join(" ")
    }

    fn the_same(self, diff: &Diff) -> String {
        let urls = self.urls(diff.counts.compared);
        if !diff.looked_alike() {
            return self.pick(
                format!(
                    "The {urls} that both crawls have give the same answer and have the same \
                     title, description, main heading and canonical as before."
                ),
                format!(
                    "Las {urls} que tienen los dos rastreos responden lo mismo y tienen el mismo \
                     title, descripción, encabezado principal y canonical que antes."
                ),
            );
        }
        let checks = self.number(diff.now.saved.rules.run.len());
        let found = diff.with(Outcome::Still).count();
        let things = self.count(found, ["thing", "things"], ["cosa", "cosas"]);
        let found = match (self.0, found) {
            (Lang::En, 0) => format!("The {checks} checks find nothing, as before."),
            (Lang::En, _) => format!("The {checks} checks find the same {things}."),
            (Lang::Es, 0) => format!("Las {checks} comprobaciones no encuentran nada, como antes."),
            (Lang::Es, _) => format!("Las {checks} comprobaciones encuentran las mismas {things}."),
        };
        self.pick(
            format!(
                "Both crawls found the same {urls}. Each one gives the same answer and has the \
                 same title, description, main heading and canonical as before. {found}"
            ),
            format!(
                "Los dos rastreos encontraron las mismas {urls}. Cada una responde lo mismo y \
                 tiene el mismo title, descripción, encabezado principal y canonical que antes. \
                 {found}"
            ),
        )
    }

    // ------------------------------------------------------ the pages

    /// "4 pages now have a noindex".
    pub fn step(self, step: Step, n: usize) -> String {
        let pages = self.pages(n);
        let en = |one: &str, many: &str| format!("{pages} {}", if n == 1 { one } else { many });
        let es = en;
        match (self.0, step) {
            (Lang::En, Step::Broken) => en("now gives an error", "now give an error"),
            (Lang::Es, Step::Broken) => es("da error ahora", "dan error ahora"),
            (Lang::En, Step::Noindex) => en("now has a noindex", "now have a noindex"),
            (Lang::Es, Step::Noindex) => es("tiene ahora un noindex", "tienen ahora un noindex"),
            (Lang::En, Step::Blocked) => en(
                "is now blocked by robots.txt",
                "are now blocked by robots.txt",
            ),
            (Lang::Es, Step::Blocked) => format!("robots.txt bloquea ahora {pages}"),
            (Lang::En, Step::Canonical) => en(
                "now names another page as the original",
                "now name another page as the original",
            ),
            (Lang::Es, Step::Canonical) => es(
                "señala ahora otra como la original",
                "señalan ahora otra como la original",
            ),
            (Lang::En, Step::Unreadable) => format!("{pages} can no longer be read"),
            (Lang::Es, Step::Unreadable) => es("ya no se puede leer", "ya no se pueden leer"),
            (Lang::En, Step::Refresh) => {
                en("now sends people elsewhere", "now send people elsewhere")
            }
            (Lang::Es, Step::Refresh) => {
                es("lleva ahora a otra parte", "llevan ahora a otra parte")
            }
            (Lang::En, Step::NotAPage) => en("is no longer a web page", "are no longer web pages"),
            (Lang::Es, Step::NotAPage) => es("ya no es una página web", "ya no son páginas web"),
            (Lang::En, Step::Redirect) => en("now redirects", "now redirect"),
            (Lang::Es, Step::Redirect) => es("redirige ahora", "redirigen ahora"),
            (Lang::En, Step::Gone) => en("is not found any more", "are not found any more"),
            (Lang::Es, Step::Gone) => es("ya no se encuentra", "ya no se encuentran"),
            (Lang::En, Step::NotReached) => {
                en("was not reached this time", "were not reached this time")
            }
            (Lang::Es, Step::NotReached) => format!("Esta vez no se llegó a {pages}"),
            (Lang::En, Step::Appeared) => en(
                "was not reached the first time",
                "were not reached the first time",
            ),
            (Lang::Es, Step::Appeared) => format!("La primera vez no se llegó a {pages}"),
            (Lang::En, Step::Back) => format!("{pages} can be indexed now"),
            (Lang::Es, Step::Back) => es("ya se puede indexar", "ya se pueden indexar"),
            (Lang::En, Step::Added) => en("is new", "are new"),
            (Lang::Es, Step::Added) => es("es nueva", "son nuevas"),
            (Lang::En, Step::OutUnknown) => {
                format!("{pages} that cannot be indexed now may not have been before either")
            }
            (Lang::Es, Step::OutUnknown) => es(
                "que ahora no se puede indexar quizá tampoco se podía antes",
                "que ahora no se pueden indexar quizá tampoco se podían antes",
            ),
            (Lang::En, Step::InUnknown) => {
                format!("{pages} that could not be indexed before may still not be")
            }
            (Lang::Es, Step::InUnknown) => es(
                "que antes no se podía indexar quizá siga igual",
                "que antes no se podían indexar quizá sigan igual",
            ),
        }
    }

    /// What it means and what to do. `everywhere` says that the second crawl
    /// followed every link and read the sitemaps.
    pub fn step_means(self, step: Step, n: usize, everywhere: bool) -> &'static str {
        let one = n == 1;
        let of = |english: [&'static str; 2], spanish: [&'static str; 2]| {
            self.pick(english, spanish)[usize::from(!one)]
        };
        match step {
            Step::Broken => of(
                [
                    "Bring it back, or redirect it to the page that takes its place.",
                    "Bring them back, or redirect each one to the page that takes its place.",
                ],
                [
                    "Recupérala, o redirígela a la página que ocupe su lugar.",
                    "Recupéralas, o redirige cada una a la página que ocupe su lugar.",
                ],
            ),
            Step::Noindex => of(
                [
                    "It asks search engines to leave it out of their results. If nobody decided \
                     it, take it off: it often comes from a test copy of the site.",
                    "It asks search engines to leave them out of their results. If nobody decided \
                     it, take it off: it often comes from a test copy of the site.",
                ],
                [
                    "Pide a los buscadores que no la muestren en sus resultados. Si nadie lo ha \
                     decidido, quítalo: suele venir de una copia de pruebas de la web.",
                    "Pide a los buscadores que no las muestren en sus resultados. Si nadie lo ha \
                     decidido, quítalo: suele venir de una copia de pruebas de la web.",
                ],
            ),
            Step::Blocked => of(
                [
                    "Search engines may no longer read it. Look for the line of robots.txt that \
                     forbids it.",
                    "Search engines may no longer read them. Look for the line of robots.txt that \
                     forbids it.",
                ],
                [
                    "Los buscadores ya no tienen permiso para leerla. Busca la línea de robots.txt \
                     que lo prohíbe.",
                    "Los buscadores ya no tienen permiso para leerlas. Busca la línea de \
                     robots.txt que lo prohíbe.",
                ],
            ),
            Step::Canonical => self.pick(
                "With that canonical, search engines will tend to show the other page. Check that \
                 it is the right one.",
                "Con ese canonical, los buscadores tenderán a mostrar la otra página. Comprueba \
                 que es la correcta.",
            ),
            Step::Unreadable => of(
                [
                    "It answers, but its content does not arrive whole.",
                    "They answer, but their content does not arrive whole.",
                ],
                [
                    "Responde, pero su contenido no llega entero.",
                    "Responden, pero su contenido no llega entero.",
                ],
            ),
            Step::Refresh => self.pick(
                "A meta refresh takes everybody to another page before they can read this one.",
                "Un meta refresh lleva a todo el mundo a otra página sin dar tiempo a leer esta.",
            ),
            Step::NotAPage => of(
                [
                    "Its address now gives something else, such as a file. Check that it is what \
                     you want.",
                    "Their addresses now give something else, such as a file. Check that it is \
                     what you want.",
                ],
                [
                    "Su dirección da ahora otra cosa, como un archivo. Comprueba que es lo que \
                     quieres.",
                    "Sus direcciones dan ahora otra cosa, como un archivo. Comprueba que es lo \
                     que quieres.",
                ],
            ),
            Step::Redirect => of(
                [
                    "Normal when a page changes address. Check that it leads to the page that \
                     takes its place.",
                    "Normal when a page changes address. Check that each one leads to the page \
                     that takes its place.",
                ],
                [
                    "Es normal cuando una página cambia de dirección. Comprueba que lleva a la \
                     página que ocupa su lugar.",
                    "Es normal cuando una página cambia de dirección. Comprueba que cada una lleva \
                     a la página que ocupa su lugar.",
                ],
            ),
            Step::Gone if everywhere => of(
                [
                    "No link leads to it and no sitemap lists it. It may still answer, but search \
                     engines can end up dropping it. Link to it again, or redirect it if it was \
                     removed.",
                    "No link leads to them and no sitemap lists them. They may still answer, but \
                     search engines can end up dropping them. Link to them again, or redirect them \
                     if they were removed.",
                ],
                [
                    "Ningún enlace lleva a ella y ningún sitemap la incluye. Puede que aún \
                     responda, pero los buscadores pueden acabar olvidándola. Vuelve a enlazarla, \
                     o redirígela si se ha quitado.",
                    "Ningún enlace lleva a ellas y ningún sitemap las incluye. Puede que aún \
                     respondan, pero los buscadores pueden acabar olvidándolas. Vuelve a \
                     enlazarlas, o redirígelas si se han quitado.",
                ],
            ),
            Step::Gone => of(
                [
                    "The second crawl did not find it, although with its settings it did not look \
                     everywhere. Check that it is still linked, or redirect it if it was removed.",
                    "The second crawl did not find them, although with its settings it did not \
                     look everywhere. Check that they are still linked, or redirect them if they \
                     were removed.",
                ],
                [
                    "El segundo rastreo no la encontró, aunque con sus ajustes no miró en todas \
                     partes. Comprueba que sigue enlazada, o redirígela si se ha quitado.",
                    "El segundo rastreo no las encontró, aunque con sus ajustes no miró en todas \
                     partes. Comprueba que siguen enlazadas, o redirígelas si se han quitado.",
                ],
            ),
            Step::NotReached => of(
                [
                    "The second crawl did not get to it, so there is no telling whether it \
                     changed. It does not count as lost.",
                    "The second crawl did not get to them, so there is no telling whether they \
                     changed. They do not count as lost.",
                ],
                [
                    "El segundo rastreo no llegó a ella, así que no se sabe si ha cambiado. No \
                     cuenta como perdida.",
                    "El segundo rastreo no llegó a ellas, así que no se sabe si han cambiado. No \
                     cuentan como perdidas.",
                ],
            ),
            Step::OutUnknown => of(
                [
                    "The first crawl is of version 0.1.0, which did not look at what keeps it out. \
                     It does not count as lost.",
                    "The first crawl is of version 0.1.0, which did not look at what keeps them \
                     out. They do not count as lost.",
                ],
                [
                    "El primer rastreo es de la versión 0.1.0, que no miraba lo que lo impide. No \
                     cuenta como perdida.",
                    "El primer rastreo es de la versión 0.1.0, que no miraba lo que lo impide. No \
                     cuentan como perdidas.",
                ],
            ),
            Step::Back => of(
                [
                    "What kept it out before is gone.",
                    "What kept them out before is gone.",
                ],
                [
                    "Lo que antes lo impedía ya no está.",
                    "Lo que antes lo impedía ya no está.",
                ],
            ),
            Step::Added => of(
                [
                    "The first crawl did not find it.",
                    "The first crawl did not find them.",
                ],
                [
                    "El primer rastreo no la encontró.",
                    "El primer rastreo no las encontró.",
                ],
            ),
            Step::Appeared => of(
                [
                    "The first crawl did not get to it. It does not count as new.",
                    "The first crawl did not get to them. They do not count as new.",
                ],
                [
                    "El primer rastreo no llegó a ella. No cuenta como nueva.",
                    "El primer rastreo no llegó a ellas. No cuentan como nuevas.",
                ],
            ),
            Step::InUnknown => of(
                [
                    "The second crawl is of version 0.1.0, which did not look at what kept it out. \
                     It does not count as won back.",
                    "The second crawl is of version 0.1.0, which did not look at what kept them \
                     out. They do not count as won back.",
                ],
                [
                    "El segundo rastreo es de la versión 0.1.0, que no miraba lo que lo impedía. \
                     No cuenta como recuperada.",
                    "El segundo rastreo es de la versión 0.1.0, que no miraba lo que lo impedía. \
                     No cuentan como recuperadas.",
                ],
            ),
        }
    }

    // ------------------------------------------------------ what cannot be told

    /// Why some problems cannot be compared: a title, and what it means.
    pub fn doubt(self, doubt: Doubt) -> [&'static str; 2] {
        match doubt {
            Doubt::Rule => self.pick(
                [
                    "Looked for in only one crawl",
                    "These checks did not run in the other one. The problem may have been there \
                     all along: worth fixing all the same.",
                ],
                [
                    "Solo se buscaron en un rastreo",
                    "Estas comprobaciones no se hicieron en el otro. Puede que el problema llevara \
                     ahí mucho tiempo: merece la pena arreglarlo igual.",
                ],
            ),
            Doubt::Revision => self.pick(
                [
                    "Looked for in another way",
                    "These checks have changed from one version to the other, and they no longer \
                     find exactly the same.",
                ],
                [
                    "Se buscaron de otra manera",
                    "Estas comprobaciones han cambiado de una versión a la otra, y ya no \
                     encuentran exactamente lo mismo.",
                ],
            ),
            Doubt::Unseen(_) => self.pick(
                [
                    "On URLs that only one crawl looked at",
                    "The other crawl did not look at these URLs.",
                ],
                [
                    "En URL que solo miró un rastreo",
                    "El otro rastreo no miró estas URL.",
                ],
            ),
            Doubt::Limit => self.pick(
                [
                    "Measured with another limit",
                    "The limit changed, and that is enough for these to come or go.",
                ],
                [
                    "Se midieron con otro límite",
                    "Ha cambiado el límite, y eso basta para que aparezcan o desaparezcan.",
                ],
            ),
            Doubt::OtherRule => self.pick(
                [
                    "Told by another check in one of the crawls",
                    "One of the crawls did not run a check that takes some of these for itself, \
                     so they can appear or disappear on their own.",
                ],
                [
                    "En un rastreo las cuenta otra comprobación",
                    "Uno de los rastreos no hizo una comprobación que se queda con algunas de \
                     estas, así que pueden aparecer o desaparecer solas.",
                ],
            ),
            Doubt::Partial => self.pick(
                [
                    "They depend on seeing the whole site",
                    "The two crawls did not see the same of it, so these can appear or disappear \
                     on their own.",
                ],
                [
                    "Dependen de ver la web entera",
                    "Los dos rastreos no vieron lo mismo de ella, así que pueden aparecer o \
                     desaparecer solos.",
                ],
            ),
        }
    }

    /// The heading of how the crawls differ.
    pub fn apart(self, diff: &Diff) -> &'static str {
        if diff.looked_alike() {
            return self.pick(
                "Look at the order of the two crawls",
                "Mira el orden de los dos rastreos",
            );
        }
        self.pick(
            "The two crawls did not look at the site in the same way",
            "Los dos rastreos no miraron la web de la misma manera",
        )
    }

    /// How the crawls differ, and what is done about it.
    pub fn differences(self, diff: &Diff) -> Vec<Told> {
        let mut tally = Tally::new(diff);
        let differences = diff.differences.iter();
        differences
            .map(|difference| self.difference(difference, &mut tally))
            .collect()
    }

    fn difference(self, difference: &Difference, tally: &mut Tally) -> Told {
        let ordinal = |which| match which {
            Which::First => self.pick("first", "primer"),
            Which::Second => self.pick("second", "segundo"),
        };
        let told = |what: String, so: String| Told {
            what,
            so,
            row: None,
        };
        match difference {
            Difference::Order => told(
                self.pick(
                    "The first crawl is the later one.",
                    "El primer rastreo es el más reciente.",
                )
                .into(),
                self.pick(
                    "They are compared as they were given. To see what has changed since the \
                     older one, give them the other way round.",
                    "Se comparan como se han dado. Para ver qué ha cambiado desde el más antiguo, \
                     ponlos al revés.",
                )
                .into(),
            ),
            Difference::Cut { which, limit } => {
                let nth = ordinal(*which);
                let limit = limit.map(|limit| self.urls(limit));
                let what = match (self.0, limit) {
                    (Lang::En, Some(limit)) => {
                        format!("The {nth} crawl stopped at its limit of {limit}.")
                    }
                    (Lang::Es, Some(limit)) => {
                        format!("El {nth} rastreo se paró en su límite de {limit}.")
                    }
                    (Lang::En, None) => format!("The {nth} crawl was interrupted."),
                    (Lang::Es, None) => format!("El {nth} rastreo se interrumpió."),
                };
                let away = tally.unseen(Unseen::Cut, Some(*which));
                let urls = self.urls(away);
                let so = match (self.0, away, which) {
                    (_, 0, _) => String::new(),
                    (Lang::En, 1, Which::Second) => {
                        format!(
                            "It did not reach {urls} that the other one has: it is not counted as gone."
                        )
                    }
                    (Lang::En, 1, Which::First) => {
                        format!(
                            "It did not reach {urls} that the other one has: it is not counted as new."
                        )
                    }
                    (Lang::En, _, Which::Second) => {
                        format!(
                            "It did not reach {urls} that the other one has: they are not counted as gone."
                        )
                    }
                    (Lang::En, _, Which::First) => {
                        format!(
                            "It did not reach {urls} that the other one has: they are not counted as new."
                        )
                    }
                    (Lang::Es, 1, Which::Second) => {
                        format!(
                            "No llegó a {urls} que el otro sí tiene: no cuenta como desaparecida."
                        )
                    }
                    (Lang::Es, 1, Which::First) => {
                        format!("No llegó a {urls} que el otro sí tiene: no cuenta como nueva.")
                    }
                    (Lang::Es, _, Which::Second) => {
                        format!(
                            "No llegó a {urls} que el otro sí tiene: no cuentan como desaparecidas."
                        )
                    }
                    (Lang::Es, _, Which::First) => {
                        format!("No llegó a {urls} que el otro sí tiene: no cuentan como nuevas.")
                    }
                };
                told(what, self.and_whole_site(so, tally))
            }
            Difference::Start { was, now } => {
                let what = self.pick(
                    "They did not start on the same page.".to_string(),
                    "No empezaron en la misma página.".to_string(),
                );
                Told {
                    what,
                    so: self.reach(tally.unseen(Unseen::Start, None), tally),
                    row: Some([
                        self.pick("Start page", "Página de inicio").into(),
                        was.clone(),
                        now.clone(),
                    ]),
                }
            }
            Difference::Sitemaps { which, files } => {
                let nth = ordinal(*which);
                let files = self.count(*files, ["sitemap", "sitemaps"], ["sitemap", "sitemaps"]);
                let what = self.pick(
                    format!("The {nth} crawl could not read {files} that the other one could."),
                    format!("El {nth} rastreo no pudo leer {files} que el otro sí pudo leer."),
                );
                let away = tally.unseen(Unseen::Sitemaps, None);
                told(what, self.reach(away, tally))
            }
            Difference::Rules { only_in, count } => {
                let nth = ordinal(*only_in);
                let checks = self.count(
                    *count,
                    ["check", "checks"],
                    ["comprobación", "comprobaciones"],
                );
                let what = match (self.0, *count) {
                    (Lang::En, _) => format!("{checks} ran only in the {nth} crawl."),
                    (Lang::Es, 1) => format!("{checks} solo se hizo en el {nth} rastreo."),
                    (Lang::Es, _) => format!("{checks} solo se hicieron en el {nth} rastreo."),
                };
                let found = tally.doubts(|doubt, which| doubt == Doubt::Rule && which == *only_in);
                let n = self.number(found);
                let it = |one, many| if *count == 1 { one } else { many };
                let so = match (self.0, only_in, found) {
                    (Lang::En, Which::Second, 0) => format!("{} found nothing.", it("It", "They")),
                    (Lang::Es, Which::Second, 0) => {
                        format!("No {} nada.", it("encontró", "encontraron"))
                    }
                    (Lang::En, Which::First, 0) => {
                        format!("{} had found nothing.", it("It", "They"))
                    }
                    (Lang::Es, Which::First, 0) => {
                        format!("No {} encontrado nada.", it("había", "habían"))
                    }
                    (Lang::En, Which::Second, _) => format!(
                        "What {} found ({n}) is not counted as new: it may have been there for a \
                         long time.",
                        it("it", "they")
                    ),
                    (Lang::Es, Which::Second, _) => format!(
                        "Lo que {} ({n}) no cuenta como nuevo: puede llevar ahí mucho tiempo.",
                        it("encontró", "encontraron")
                    ),
                    (Lang::En, Which::First, _) => format!(
                        "What {} had found ({n}) is not counted as solved.",
                        it("it", "they")
                    ),
                    (Lang::Es, Which::First, _) => format!(
                        "Lo que {} encontrado ({n}) no cuenta como resuelto.",
                        it("había", "habían")
                    ),
                };
                told(what, so)
            }
            Difference::Revisions { count } => {
                let what = match (self.0, *count) {
                    (Lang::En, _) => format!(
                        "{} changed between the two versions.",
                        self.count(*count, ["check has", "checks have"], ["", ""])
                    ),
                    (Lang::Es, _) => format!(
                        "{} de una versión a la otra.",
                        self.count(
                            *count,
                            ["", ""],
                            ["comprobación ha cambiado", "comprobaciones han cambiado"]
                        )
                    ),
                };
                let found = tally.doubts(|doubt, _| doubt == Doubt::Revision);
                told(what, self.neither(found))
            }
            Difference::Version { which, pages } => {
                let nth = ordinal(*which);
                let what = self.pick(
                    format!("The {nth} crawl is of version 0.1.0."),
                    format!("El {nth} rastreo es de la versión 0.1.0."),
                );
                let so = match (self.0, *pages) {
                    (Lang::En, 1) => {
                        "It did not look at everything that keeps a page out of search engines: 1 \
                         page is not compared."
                            .into()
                    }
                    (Lang::En, n) => format!(
                        "It did not look at everything that keeps a page out of search engines: \
                         {} are not compared.",
                        self.pages(n)
                    ),
                    (Lang::Es, 1) => {
                        "No miraba todo lo que impide indexar una página: 1 página no se compara."
                            .into()
                    }
                    (Lang::Es, n) => format!(
                        "No miraba todo lo que impide indexar una página: {} no se comparan.",
                        self.pages(n)
                    ),
                };
                told(what, so)
            }
            Difference::Limit { name, was, now } => {
                let label = self.limit(name);
                let unit = limits().find(|limit| limit.name == name).map(|l| l.unit);
                let (was, now) = (self.measure(*was, unit), self.measure(*now, unit));
                let what = self.pick(
                    format!("{label} went from {was} to {now}."),
                    format!("{label} ha pasado de {was} a {now}."),
                );
                let found = tally.of_limit(name);
                Told {
                    what,
                    so: self.neither(found),
                    row: Some([label, was, now]),
                }
            }
            Difference::Setting { name, was, now } => {
                let label = self.setting(name);
                let (was, now) = (self.value(was), self.value(now));
                let what = self.pick(
                    format!("{label}: “{was}” before, “{now}” now."),
                    format!("{label}: «{was}» antes, «{now}» ahora."),
                );
                let away = match *name {
                    "mode" => tally.unseen(Unseen::Mode, None) + tally.unseen(Unseen::List, None),
                    "max_depth" => tally.unseen(Unseen::Depth, None),
                    "respect_robots" => tally.unseen(Unseen::Robots, None),
                    "use_sitemaps" => tally.unseen(Unseen::Sitemaps, None),
                    "check_external" => tally.unseen(Unseen::External, None),
                    "check_resources" => tally.unseen(Unseen::Resources, None),
                    "include_subdomains" => tally.unseen(Unseen::Subdomains, None),
                    "include" | "exclude" => tally.unseen(Unseen::Filters, None),
                    _ => 0,
                };
                let so = match *name {
                    "user_agent" | "headers" | "credentials" => self.pick(
                        "The site may answer something else because of it.".into(),
                        "La web puede responder otra cosa por eso.".into(),
                    ),
                    _ => self.reach(away, tally),
                };
                Told {
                    what,
                    so,
                    row: Some([label.into(), was, now]),
                }
            }
        }
    }

    /// What is done with the URLs that only one crawl looked at.
    fn reach(self, away: usize, tally: &mut Tally) -> String {
        let urls = self.urls(away);
        let so = match (self.0, away) {
            (_, 0) => String::new(),
            (Lang::En, 1) => {
                format!("{urls} that only one crawl looked at is not counted as new nor as gone.")
            }
            (Lang::En, _) => {
                format!("{urls} that only one crawl looked at are not counted as new nor as gone.")
            }
            (Lang::Es, 1) => {
                format!(
                    "{urls} que solo miró un rastreo no cuenta como nueva ni como desaparecida."
                )
            }
            (Lang::Es, _) => format!(
                "{urls} que solo miró un rastreo no cuentan como nuevas ni como desaparecidas."
            ),
        };
        self.and_whole_site(so, tally)
    }

    /// Adds, only once, the problems that need the whole site.
    fn and_whole_site(self, mut so: String, tally: &mut Tally) -> String {
        let whole = std::mem::take(&mut tally.whole_site);
        if whole == 0 {
            return so;
        }
        if !so.is_empty() {
            so.push(' ');
        }
        let problems = self.problems(whole);
        so.push_str(&match (self.0, whole) {
            (Lang::En, 1) => {
                format!("{problems} that depends on seeing the whole site is not compared.")
            }
            (Lang::En, _) => {
                format!("{problems} that depend on seeing the whole site are not compared.")
            }
            (Lang::Es, 1) => {
                format!("{problems} que depende de ver la web entera no se compara.")
            }
            (Lang::Es, _) => {
                format!("{problems} que dependen de ver la web entera no se comparan.")
            }
        });
        so
    }

    pub fn problems(self, n: usize) -> String {
        self.count(n, ["problem", "problems"], ["problema", "problemas"])
    }

    /// What is done with the problems that come or go for reasons of ours.
    fn neither(self, found: usize) -> String {
        let problems = self.problems(found);
        match (self.0, found) {
            (Lang::En, 0) => "It makes no difference to what was found.".into(),
            (Lang::Es, 0) => "Lo que se encontró es lo mismo.".into(),
            (Lang::En, 1) => {
                format!("{problems} that comes or goes because of it is neither new nor solved.")
            }
            (Lang::En, _) => {
                format!("{problems} that come or go because of it are neither new nor solved.")
            }
            (Lang::Es, 1) => {
                format!("{problems} que aparece o desaparece por eso no es ni nuevo ni resuelto.")
            }
            (Lang::Es, _) => format!(
                "{problems} que aparecen o desaparecen por eso no son ni nuevos ni resueltos."
            ),
        }
    }

    /// One that a later version could have has its own name.
    fn limit(self, name: &str) -> String {
        let label = match name {
            "title_min" => ["The shortest title allowed", "El title más corto permitido"],
            "title_max" => ["The longest title allowed", "El title más largo permitido"],
            "description_min" => [
                "The shortest description allowed",
                "La descripción más corta permitida",
            ],
            "description_max" => [
                "The longest description allowed",
                "La descripción más larga permitida",
            ],
            "near_duplicate_percent" => [
                "How alike two texts have to be",
                "Cuánto se tienen que parecer dos textos",
            ],
            "words_min" => [
                "The fewest words allowed",
                "El mínimo de palabras permitido",
            ],
            "deep_clicks" => [
                "The most clicks allowed from the start",
                "El máximo de clics permitido desde el inicio",
            ],
            "inlinks_min" => [
                "The fewest pages that have to link to each one",
                "El mínimo de páginas que tienen que enlazar cada una",
            ],
            "inlinks_site_min" => [
                "The size a site needs for counting links",
                "El tamaño que necesita una web para contar enlaces",
            ],
            "image_kb" => [
                "The heaviest image allowed",
                "La imagen más pesada permitida",
            ],
            "uncompressed_kb" => [
                "The largest answer allowed without compression",
                "La respuesta más grande permitida sin comprimir",
            ],
            "cache_days" => ["The shortest cache allowed", "La caché más corta permitida"],
            "slow_ms" => [
                "The slowest answer allowed",
                "La respuesta más lenta permitida",
            ],
            other => return other.into(),
        };
        self.pick(label[0], label[1]).into()
    }

    fn measure(self, value: u64, unit: Option<Unit>) -> String {
        let number = self.number(value);
        let unit = match unit {
            None | Some(Unit::Number) => return number,
            Some(Unit::Percent) => return self.0.percent(value),
            Some(Unit::Milliseconds) => "ms",
            Some(Unit::Kilobytes) => "KB",
            Some(Unit::Clicks) => self.pick("clicks", "clics"),
            Some(Unit::Pages) => self.pick("pages", "páginas"),
            Some(Unit::Days) => self.pick("days", "días"),
        };
        format!("{number} {unit}")
    }

    fn setting(self, name: &'static str) -> &'static str {
        let label = match name {
            "mode" => ["What was crawled", "Qué se rastreó"],
            "max_depth" => ["Limit of clicks", "Límite de clics"],
            "respect_robots" => ["robots.txt obeyed", "robots.txt respetado"],
            "use_sitemaps" => ["Sitemaps read", "Sitemaps leídos"],
            "check_external" => [
                "Links to other sites tested",
                "Enlaces a otras webs comprobados",
            ],
            "check_resources" => [
                "CSS, scripts and fonts checked",
                "CSS, scripts y fuentes comprobados",
            ],
            "include_subdomains" => ["Subdomains crawled", "Subdominios rastreados"],
            "include" => ["Only URLs matching", "Solo las URL que cumplen"],
            "exclude" => ["Skipping URLs matching", "Sin las URL que cumplen"],
            "user_agent" => ["Identified as", "Identificado como"],
            "headers" => ["Headers added", "Cabeceras añadidas"],
            "credentials" => ["With a password", "Con contraseña"],
            other => [other, other],
        };
        self.pick(label[0], label[1])
    }

    fn value(self, value: &Value) -> String {
        match value {
            Value::Flag(true) => self.pick("Yes", "Sí").into(),
            Value::Flag(false) => "No".into(),
            Value::Number(None) => self.pick("None", "Ninguno").into(),
            Value::Number(Some(n)) => self.number(*n),
            Value::Texts(texts) if texts.is_empty() => self.pick("None", "Nada").into(),
            Value::Texts(texts) => texts.join(", "),
            Value::Mode(Mode::Site) => self.pick("The whole site", "Toda la web").into(),
            Value::Mode(Mode::List) => self.pick("A list of URLs", "Una lista de URL").into(),
            Value::Mode(Mode::Sitemap) => {
                self.pick("Only the sitemaps", "Solo los sitemaps").into()
            }
        }
    }
}

/// How much is not compared, and why. Each URL is told once, although two
/// settings may give the same reason.
struct Tally<'a, 'b> {
    diff: &'b Diff<'a>,
    told: HashSet<(Unseen, Option<Which>)>,
    whole_site: usize,
}

impl<'a, 'b> Tally<'a, 'b> {
    fn new(diff: &'b Diff<'a>) -> Self {
        let mut tally = Self {
            diff,
            told: HashSet::new(),
            whole_site: 0,
        };
        tally.whole_site = tally.doubts(|doubt, _| doubt == Doubt::Partial);
        tally
    }

    fn unseen(&mut self, why: Unseen, by: Option<Which>) -> usize {
        if !self.told.insert((why, by)) {
            return 0;
        }
        let pairs = self.diff.pairs.iter().filter(|pair| {
            pair.fate != Fate::Same
                && pair
                    .unseen
                    .is_some_and(|(which, reason)| reason == why && by.is_none_or(|by| by == which))
        });
        pairs.count()
    }

    fn doubts(&self, is_it: impl Fn(Doubt, Which) -> bool) -> usize {
        let problems = self.diff.problems.iter();
        problems
            .filter(|problem| match problem.outcome {
                Outcome::NotCompared(doubt, which) => is_it(doubt, which),
                _ => false,
            })
            .count()
    }

    fn of_limit(&self, name: &str) -> usize {
        let has_it = |code: &str| {
            rule_for(code).is_some_and(|rule| {
                let mut needs = rule.needs.iter();
                needs.any(|need| matches!(need, Need::Limit(limit) if limit.name == name))
            })
        };
        let problems = self.diff.problems.iter();
        problems
            .filter(|problem| {
                matches!(problem.outcome, Outcome::NotCompared(Doubt::Limit, _))
                    && has_it(&problem.issue.code)
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new limit or setting that is not here would be told by its name.
    #[test]
    fn every_limit_has_a_label() {
        for &lang in Lang::ALL {
            for limit in limits() {
                assert_ne!(Words(lang).limit(limit.name), limit.name, "{lang:?}");
            }
        }
        assert_eq!(Words(Lang::En).limit("later_max"), "later_max");
    }

    #[test]
    fn numbers_have_their_thousands_apart() {
        let written = |lang| [999, 1234, 12345, 1234567].map(|n: u64| Words(lang).number(n));
        assert_eq!(written(Lang::En), ["999", "1,234", "12,345", "1,234,567"]);
        assert_eq!(written(Lang::Es), ["999", "1234", "12.345", "1.234.567"]);
    }

    #[test]
    fn one_and_many_are_said_differently() {
        for &lang in Lang::ALL {
            for step in Step::ALL {
                let words = Words(lang);
                let (one, many) = (words.step(step, 1), words.step(step, 2));
                assert!(one.contains('1') && many.contains('2'), "{one} / {many}");
                assert!(!words.step_means(step, 2, true).contains("  "));
            }
        }
        assert_eq!(
            Words(Lang::Es).step(Step::Blocked, 1),
            "robots.txt bloquea ahora 1 página"
        );
    }
}
