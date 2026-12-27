//! Structured data: the JSON-LD of a page.
//!
//! What each type needs is what Google asks for, in the page of its
//! documentation about each one, as it was on 2026-12-27. The list of them:
//! <https://developers.google.com/search/docs/appearance/structured-data/search-gallery>
//!
//! Only what Google calls required, and only the types in [`KINDS`]. An item
//! that is there to complete another, such as the shop in the `seller` of an
//! offer, is not judged: it does not have to be complete. When there is a
//! doubt, nothing is said.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::{Family, Issues, ONLY_THE_PAGE, Severity, Site, rule};
use crate::detail::{Detail, Part, plural};
use crate::explanations::{Lang, structured_data as texts};
use crate::json_ld::{InvalidBlock, ItemRef, JsonProblem};
use crate::model::HtmlData;
use crate::saved::present;

pub(super) const FAMILY: Family = Family {
    rules: &[
        rule(
            "structured-data-unreadable",
            Severity::Error,
            &texts::UNREADABLE,
            ONLY_THE_PAGE,
        ),
        rule(
            "structured-data-missing-property",
            Severity::Warning,
            &texts::MISSING_PROPERTY,
            ONLY_THE_PAGE,
        ),
    ],
    limits: &[],
    check,
};

/// Findings of one page that a phrase tells. The data has them all.
const SAID_MAX: usize = 3;

/// Types that are asked for the same.
struct Kind {
    types: &'static [&'static str],
    /// Without any of these, the item is not after a rich result.
    only_with: &'static [&'static str],
    needs: &'static [Need],
    /// Whether it can have stars: what is in its `review` and its
    /// `aggregateRating` is checked too.
    rated: bool,
}

/// Properties that have to be there.
#[derive(Clone, Copy)]
struct Need {
    /// Where to look for them: the item itself or, with a path such as
    /// `review.reviewRating`, every item there. If there are none, nothing is
    /// missing: whether the path has to be there is for another [`Need`].
    at: &'static str,
    of: Of,
    /// One of these is enough. They can be paths too.
    any: &'static [&'static str],
    unless: Exception,
}

/// The items of the path that count.
#[derive(Clone, Copy)]
enum Of {
    Any,
    Only(&'static str),
    Not(&'static [&'static str]),
}

#[derive(Clone, Copy)]
enum Exception {
    None,
    /// The item has this other property.
    Has(&'static str),
    /// It is the last of the list.
    Last,
}

const fn need(any: &'static [&'static str]) -> Need {
    at("", any)
}

const fn at(at: &'static str, any: &'static [&'static str]) -> Need {
    Need {
        at,
        of: Of::Any,
        any,
        unless: Exception::None,
    }
}

impl Need {
    const fn of(self, of: Of) -> Self {
        Self { of, ..self }
    }

    const fn unless(self, unless: Exception) -> Self {
        Self { unless, ..self }
    }
}

const KINDS: &[Kind] = &[
    Kind {
        types: &["BreadcrumbList"],
        only_with: &[],
        needs: &[
            need(&["itemListElement"]),
            at("itemListElement", &["position"]),
            at("itemListElement", &["name", "item.name"]),
            at("itemListElement", &["item"]).unless(Exception::Last),
        ],
        rated: false,
    },
    // As a product snippet, which asks for less than a merchant listing.
    Kind {
        types: &["Product"],
        only_with: &[],
        needs: &[
            need(&["name"]),
            need(&["offers", "review", "aggregateRating"]),
            at("offers", &["price", "priceSpecification.price"]).of(Of::Not(&["AggregateOffer"])),
            at("offers", &["lowPrice"]).of(Of::Only("AggregateOffer")),
            at("offers", &["priceCurrency"]).of(Of::Only("AggregateOffer")),
        ],
        rated: true,
    },
    Kind {
        types: &["ProductGroup"],
        only_with: &[],
        needs: &[need(&["name"])],
        rated: true,
    },
    Kind {
        types: LOCAL_BUSINESSES,
        only_with: &[],
        needs: &[need(&["name"]), need(&["address"])],
        rated: true,
    },
    Kind {
        types: EVENTS,
        only_with: &[],
        needs: &[
            need(&["name"]),
            need(&["startDate"]),
            need(&["location"]),
            at("location", &["address"]).of(Of::Not(&["VirtualLocation", "PostalAddress"])),
        ],
        rated: true,
    },
    Kind {
        types: &["Recipe"],
        only_with: &[],
        needs: &[need(&["name"]), need(&["image"])],
        rated: true,
    },
    Kind {
        types: &["VideoObject"],
        only_with: &[],
        needs: &[
            need(&["name"]),
            need(&["thumbnailUrl"]),
            need(&["uploadDate"]),
        ],
        rated: false,
    },
    Kind {
        types: &["JobPosting"],
        only_with: &[],
        needs: &[
            need(&["title"]),
            need(&["description"]),
            need(&["datePosted"]),
            need(&["hiringOrganization"]),
            need(&["jobLocation"]).unless(Exception::Has("applicantLocationRequirements")),
            at("jobLocation.address", &["addressCountry"]),
        ],
        rated: false,
    },
    Kind {
        types: &["Course"],
        only_with: &[],
        needs: &[need(&["name"]), need(&["description"])],
        rated: true,
    },
    // Without ratings it cannot have a rich result, and they cannot be made
    // up: most apps without them only say what they are.
    Kind {
        types: &["SoftwareApplication", "MobileApplication", "WebApplication"],
        only_with: &["aggregateRating", "review"],
        needs: &[
            need(&["name"]),
            need(&["offers"]),
            at("offers", &["price", "priceSpecification.price"]).of(Of::Not(&["AggregateOffer"])),
        ],
        rated: true,
    },
    // A question may not have answers yet.
    Kind {
        types: &["QAPage"],
        only_with: &[],
        needs: &[
            need(&["mainEntity"]),
            at("mainEntity", &["name"]),
            at("mainEntity", &["answerCount"]),
            at("mainEntity.acceptedAnswer", &["text"]),
            at("mainEntity.suggestedAnswer", &["text"]),
        ],
        rated: false,
    },
    Kind {
        types: &["ProfilePage"],
        only_with: &[],
        needs: &[need(&["mainEntity"]), at("mainEntity", &["name"])],
        rated: false,
    },
    // With a `url`, it can be a post that is on another page.
    Kind {
        types: &["DiscussionForumPosting", "SocialMediaPosting"],
        only_with: &[],
        needs: &[
            need(&["author"]),
            at("author", &["name"]),
            need(&["datePublished"]),
            need(&["text", "image", "video"]).unless(Exception::Has("url")),
        ],
        rated: false,
    },
    // The other things that can have stars, and that Google asks for nothing
    // else.
    Kind {
        types: RATED,
        only_with: &["aggregateRating", "review"],
        needs: &[need(&["name"])],
        rated: true,
    },
];

/// Reviews and ratings that are not inside what they talk about.
const LOOSE: &[(&str, &[Need])] = &[("Review", REVIEW_NEEDS), ("AggregateRating", RATING_NEEDS)];

const REVIEW_NEEDS: &[Need] = &[
    need(&["itemReviewed"]),
    at("itemReviewed", &["name"]),
    need(&["author"]),
    need(&["reviewRating"]),
    at("reviewRating", &["ratingValue"]),
];

const RATING_NEEDS: &[Need] = &[
    need(&["itemReviewed"]),
    at("itemReviewed", &["name"]),
    need(&["ratingValue"]),
    need(&["ratingCount", "reviewCount"]),
];

/// The same ones, inside what they talk about.
const RATED_NEEDS: &[Need] = &[
    at("review", &["author"]).of(Of::Not(&["AggregateRating"])),
    at("review", &["reviewRating"]).of(Of::Not(&["AggregateRating"])),
    at("review.reviewRating", &["ratingValue"]),
    at("aggregateRating", &["ratingValue"]),
    at("aggregateRating", &["ratingCount", "reviewCount"]),
];

/// What can be reviewed, besides the types that have their own [`Kind`].
const RATED: &[&str] = &[
    "Book",
    "CreativeWorkSeason",
    "CreativeWorkSeries",
    "Episode",
    "Game",
    "HowTo",
    "MediaObject",
    "Movie",
    "MusicPlaylist",
    "MusicRecording",
    "Organization",
];

/// `Event` and the kinds of it that are for people to go to.
const EVENTS: &[&str] = &[
    "Event",
    "BusinessEvent",
    "ChildrensEvent",
    "ComedyEvent",
    "ConferenceEvent",
    "DanceEvent",
    "EducationEvent",
    "ExhibitionEvent",
    "Festival",
    "FoodEvent",
    "Hackathon",
    "LiteraryEvent",
    "MusicEvent",
    "PerformingArtsEvent",
    "ScreeningEvent",
    "SocialEvent",
    "SportsEvent",
    "TheaterEvent",
    "VisualArtsEvent",
];

/// `LocalBusiness` and every kind of it in schema.org, except
/// `VacationRental`, for which Google asks other things.
const LOCAL_BUSINESSES: &[&str] = &[
    "LocalBusiness",
    "AccountingService",
    "AdultEntertainment",
    "AmusementPark",
    "AnimalShelter",
    "ArchiveOrganization",
    "ArtGallery",
    "Attorney",
    "AutoBodyShop",
    "AutoDealer",
    "AutoPartsStore",
    "AutoRental",
    "AutoRepair",
    "AutoWash",
    "AutomatedTeller",
    "AutomotiveBusiness",
    "Bakery",
    "BankOrCreditUnion",
    "BarOrPub",
    "BeautySalon",
    "BedAndBreakfast",
    "BikeStore",
    "BookStore",
    "BowlingAlley",
    "Brewery",
    "CafeOrCoffeeShop",
    "Campground",
    "Casino",
    "ChildCare",
    "ClothingStore",
    "ComedyClub",
    "ComputerStore",
    "ConvenienceStore",
    "CovidTestingFacility",
    "DaySpa",
    "Dentist",
    "DepartmentStore",
    "Distillery",
    "DryCleaningOrLaundry",
    "Electrician",
    "ElectronicsStore",
    "EmergencyService",
    "EmploymentAgency",
    "EntertainmentBusiness",
    "ExerciseGym",
    "FastFoodRestaurant",
    "FinancialService",
    "FireStation",
    "Florist",
    "FoodEstablishment",
    "FurnitureStore",
    "GardenStore",
    "GasStation",
    "GeneralContractor",
    "GolfCourse",
    "GovernmentOffice",
    "GroceryStore",
    "HVACBusiness",
    "HairSalon",
    "HardwareStore",
    "HealthAndBeautyBusiness",
    "HealthClub",
    "HobbyShop",
    "HomeAndConstructionBusiness",
    "HomeGoodsStore",
    "Hospital",
    "Hostel",
    "Hotel",
    "HousePainter",
    "IceCreamShop",
    "IndividualPhysician",
    "InsuranceAgency",
    "InternetCafe",
    "JewelryStore",
    "LegalService",
    "Library",
    "LiquorStore",
    "Locksmith",
    "LodgingBusiness",
    "MedicalBusiness",
    "MedicalClinic",
    "MensClothingStore",
    "MobilePhoneStore",
    "Motel",
    "MotorcycleDealer",
    "MotorcycleRepair",
    "MovieRentalStore",
    "MovieTheater",
    "MovingCompany",
    "MusicStore",
    "NailSalon",
    "NightClub",
    "Notary",
    "OfficeEquipmentStore",
    "Optician",
    "OutletStore",
    "PawnShop",
    "PetStore",
    "Pharmacy",
    "Physician",
    "PhysiciansOffice",
    "Plumber",
    "PoliceStation",
    "PostOffice",
    "ProfessionalService",
    "PublicSwimmingPool",
    "RadioStation",
    "RealEstateAgent",
    "RecyclingCenter",
    "Resort",
    "Restaurant",
    "RoofingContractor",
    "SelfStorage",
    "ShoeStore",
    "ShoppingCenter",
    "SkiResort",
    "SportingGoodsStore",
    "SportsActivityLocation",
    "SportsClub",
    "StadiumOrArena",
    "Store",
    "TattooParlor",
    "TelevisionStation",
    "TennisComplex",
    "TireShop",
    "TouristInformationCenter",
    "ToyStore",
    "TravelAgency",
    "WholesaleStore",
    "Winery",
];

/// An item in one of these describes something else better: it is not one of
/// the things that the page is about, even if it is written apart.
const COMPLETES: &[&str] = &[
    "aggregateRating",
    "hasVariant",
    "isRelatedTo",
    "isSimilarTo",
    "isVariantOf",
    "item",
    "itemListElement",
    "itemOffered",
    "itemReviewed",
    "review",
];

/// The items in one of these are judged as if they were not inside another.
const MAIN_TOO: &[&str] = &["mainEntity", "breadcrumb", "video"];

/// Other pages where the same is wrong: with many, it is the template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SameOn {
    pub other_pages: usize,
    /// One of them.
    pub example: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unreadable {
    #[serde(flatten)]
    pub invalid: InvalidBlock,
    /// The pages where the block in the same place fails for the same reason.
    #[serde(deserialize_with = "present")]
    pub same_on: Option<SameOn>,
}

/// Items of a type that lack the same.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Incomplete {
    #[serde(rename = "type")]
    pub kind: Cow<'static, str>,
    /// How many of them the page has.
    pub count: usize,
    /// What they lack. When any of several properties would do, they are
    /// together.
    pub missing: Vec<Vec<String>>,
    #[serde(deserialize_with = "present")]
    pub same_on: Option<SameOn>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Finding {
    Unreadable { unreadable_blocks: Vec<Unreadable> },
    Incomplete { incomplete_items: Vec<Incomplete> },
}

fn say_problem(problem: JsonProblem, lang: Lang) -> &'static str {
    use JsonProblem::*;
    match (lang, problem) {
        (Lang::En, MissingComma) => "missing comma, or quotation mark without its backslash",
        (Lang::En, TrailingComma) => "comma with nothing after it",
        (Lang::En, MissingColon) => "missing colon",
        (Lang::En, PropertyName) => "property name without double quotes",
        (Lang::En, ControlCharacter) => "line break or tab inside a text",
        (Lang::En, Escape) => "backslash that means nothing",
        (Lang::En, Unfinished) => "it ends before its time",
        (Lang::En, AfterTheEnd) => "something after the end",
        (Lang::En, Value) => "value that is not JSON",
        (Lang::Es, MissingComma) => "falta una coma, o hay unas comillas sin su barra invertida",
        (Lang::Es, TrailingComma) => "coma sin nada detrás",
        (Lang::Es, MissingColon) => "faltan los dos puntos",
        (Lang::Es, PropertyName) => "nombre de propiedad sin comillas dobles",
        (Lang::Es, ControlCharacter) => "salto de línea o tabulador dentro de un texto",
        (Lang::Es, Escape) => "barra invertida que no significa nada",
        (Lang::Es, Unfinished) => "se acaba antes de tiempo",
        (Lang::Es, AfterTheEnd) => "hay algo después del final",
        (Lang::Es, Value) => "valor que no es JSON",
    }
}

/// " (also on 3 other pages, e.g. …)"
fn say_same_on<'a>(same_on: Option<&'a SameOn>, lang: Lang, parts: &mut Vec<Part<'a>>) {
    let Some(SameOn {
        other_pages,
        example,
    }) = same_on
    else {
        return;
    };
    parts.push(Part::Text(match (lang, other_pages) {
        (Lang::En, n) => format!(" (also on {}, e.g. ", plural(*n, "other page")),
        (Lang::Es, 1) => " (también en otra página: ".into(),
        (Lang::Es, n) => format!(
            " (también en otras {} páginas, por ejemplo ",
            lang.number(*n)
        ),
    }));
    parts.push(Part::Url(example));
    parts.push(Part::Text(")".into()));
}

impl Finding {
    pub(crate) fn parts(&self, lang: Lang) -> Vec<Part<'_>> {
        let mut parts = Vec::new();
        let found = match self {
            Finding::Unreadable { unreadable_blocks } => {
                for (i, Unreadable { invalid, same_on }) in
                    unreadable_blocks.iter().take(SAID_MAX).enumerate()
                {
                    let next = if i > 0 { ". " } else { "" };
                    let InvalidBlock {
                        block,
                        line,
                        column,
                        problem,
                        near,
                    } = invalid;
                    let problem = say_problem(*problem, lang);
                    parts.push(Part::Text(match lang {
                        Lang::En => format!(
                            "{next}block {block}, line {line}, column {column}: {problem}, near \""
                        ),
                        Lang::Es => format!(
                            "{next}bloque {block}, línea {line}, columna {column}: {problem}, cerca de \""
                        ),
                    }));
                    parts.push(Part::Quote(near));
                    parts.push(Part::Text("\"".into()));
                    say_same_on(same_on.as_ref(), lang, &mut parts);
                }
                unreadable_blocks.len()
            }
            Finding::Incomplete { incomplete_items } => {
                for (i, item) in incomplete_items.iter().take(SAID_MAX).enumerate() {
                    let next = if i > 0 { ". " } else { "" };
                    parts.push(Part::Text(format!("{next}{}", item.say(lang))));
                    say_same_on(item.same_on.as_ref(), lang, &mut parts);
                }
                incomplete_items.len()
            }
        };
        let more = found.saturating_sub(SAID_MAX);
        if more > 0 {
            parts.push(Part::Text(match lang {
                Lang::En => format!(". And {more} more"),
                Lang::Es => format!(". Y {} más", lang.number(more)),
            }));
        }
        parts
    }
}

impl Incomplete {
    /// `Product without name, any of offers, review`
    fn say(&self, lang: Lang) -> String {
        let missing: Vec<String> = self
            .missing
            .iter()
            .map(|any| match (any.as_slice(), lang) {
                ([one], _) => one.clone(),
                (several, Lang::En) => format!("any of ({})", several.join(", ")),
                (several, Lang::Es) => format!("ninguna de ({})", several.join(", ")),
            })
            .collect();
        let missing = missing.join(", ");
        match (lang, self.count) {
            (Lang::En, 1) => format!("{} without {missing}", self.kind),
            (Lang::En, n) => format!("{n} {} items without {missing}", self.kind),
            (Lang::Es, 1) => format!("{} sin {missing}", self.kind),
            (Lang::Es, n) => format!("{} elementos {} sin {missing}", lang.number(n), self.kind),
        }
    }
}

/// Whether `item` has the property at the end of `path`. When the page only
/// names an item, without saying what it is like, it is given as good.
fn may_have(item: ItemRef, path: &str) -> bool {
    match path.split_once('.') {
        None => item.is_only_named() || item.has(path),
        Some((first, rest)) => item.inside(first).any(|(inside, _)| may_have(inside, rest)),
    }
}

/// The items at the end of `path`, each with how many are the same.
fn follow<'a>(item: ItemRef<'a>, path: &str) -> Vec<(ItemRef<'a>, usize)> {
    let mut found = vec![(item, 1)];
    for name in path.split('.').filter(|name| !name.is_empty()) {
        found = found
            .into_iter()
            .flat_map(|(item, _)| item.inside(name))
            .collect();
    }
    found
}

impl Need {
    /// What is missing in `item`; `None` when nothing is.
    fn missing(&self, item: ItemRef) -> Option<Vec<String>> {
        if matches!(self.unless, Exception::Has(other) if item.has(other)) {
            return None;
        }
        let places = follow(item, self.at);
        let last = places.len().saturating_sub(1);
        let lacks = places.iter().enumerate().any(|(i, (place, count))| {
            let counts = match self.of {
                Of::Any => true,
                Of::Only(kind) => place.is_a(&[kind]),
                Of::Not(kinds) => !place.is_a(kinds),
            };
            let excused = matches!(self.unless, Exception::Last) && i == last && *count == 1;
            counts && !excused && !self.any.iter().any(|path| may_have(*place, path))
        });
        let full_path = |path: &&str| match self.at {
            "" => path.to_string(),
            at => format!("{at}.{path}"),
        };
        lacks.then(|| self.any.iter().map(full_path).collect())
    }
}

/// What `item` lacks to be what each of its types says.
fn missing(item: ItemRef) -> Vec<(&'static str, Vec<Vec<String>>)> {
    let lacks = |needs: &[Need]| -> Vec<Vec<String>> {
        needs.iter().filter_map(|need| need.missing(item)).collect()
    };
    let named = |types: &[&'static str]| types.iter().copied().find(|t| item.is_a(&[t]));
    let mut found = Vec::new();
    for kind in KINDS {
        let Some(name) = named(kind.types) else {
            continue;
        };
        if !kind.only_with.is_empty() && !kind.only_with.iter().any(|other| item.has(other)) {
            continue;
        }
        let mut missing = lacks(kind.needs);
        if kind.rated {
            missing.extend(lacks(RATED_NEEDS));
        }
        found.push((name, missing));
    }
    for (name, needs) in LOOSE {
        // Google shows no stars for other things.
        let about_something_else = item.inside("itemReviewed").any(|(reviewed, _)| {
            !reviewed.types().is_empty() && !KINDS.iter().any(|k| k.rated && reviewed.is_a(k.types))
        });
        if item.is_a(&[name]) && !about_something_else {
            found.push((name, lacks(needs)));
        }
    }
    found.retain(|(_, missing)| !missing.is_empty());
    found
}

/// The items of a page that lack something.
fn incomplete(html: &HtmlData) -> Vec<Incomplete> {
    let items = &html.json_ld_items;
    let completes_another = items.named_in(COMPLETES);
    let mut pending = items.roots();
    pending.retain(|(item, _)| !completes_another.contains(&item.index()));
    let inside: Vec<_> = pending
        .iter()
        .flat_map(|(item, _)| MAIN_TOO.iter().flat_map(|name| item.inside(name)))
        .collect();
    pending.extend(inside);

    // The rest of what the page says about an item may be in a block that was
    // not read.
    let all_read = html.json_ld_invalid.is_empty() && html.json_ld_unchecked == 0;
    let mut with_id = HashSet::new();
    let mut found: Vec<Incomplete> = Vec::new();
    for (item, count) in pending {
        if item.is_only_named() || (item.has_id() && (!all_read || !with_id.insert(item.index()))) {
            continue;
        }
        for (kind, missing) in missing(item) {
            let same = |known: &&mut Incomplete| known.kind == kind && known.missing == missing;
            match found.iter_mut().find(same) {
                Some(known) => known.count += count,
                None => found.push(Incomplete {
                    kind: kind.into(),
                    count,
                    missing,
                    same_on: None,
                }),
            }
        }
    }
    found
}

/// The pages where each thing is wrong.
struct Repeated<'a, K>(HashMap<K, Vec<&'a str>>);

impl<'a, K: std::hash::Hash + Eq> Repeated<'a, K> {
    fn new(found: impl Iterator<Item = (K, &'a str)>) -> Self {
        let mut pages: HashMap<K, Vec<&str>> = HashMap::new();
        for (key, url) in found {
            let pages = pages.entry(key).or_default();
            // Two blocks of a page do not make two pages.
            if pages.last() != Some(&url) {
                pages.push(url);
            }
        }
        Self(pages)
    }

    fn other_than(&self, url: &str, key: &K) -> Option<SameOn> {
        let pages = self.0.get(key)?;
        let example = pages.iter().find(|page| **page != url)?;
        Some(SameOn {
            other_pages: pages.len() - 1,
            example: example.to_string(),
        })
    }
}

/// Only in the pages that can be in search results. Each page has one finding,
/// which says on how many others the same happens.
fn check(site: &Site, issues: &mut Issues) {
    let pages: Vec<(&str, &HtmlData)> = site
        .indexable_pages()
        .map(|(page, html)| (page.url.as_str(), html))
        .collect();

    let reason = |invalid: &InvalidBlock| (invalid.block, invalid.problem);
    let repeated = Repeated::new(pages.iter().flat_map(|(url, html)| {
        let invalid = html.json_ld_invalid.iter();
        invalid.map(|invalid| (reason(invalid), *url))
    }));
    for (url, html) in &pages {
        let unreadable_blocks: Vec<Unreadable> = html
            .json_ld_invalid
            .iter()
            .map(|invalid| Unreadable {
                invalid: invalid.clone(),
                same_on: repeated.other_than(url, &reason(invalid)),
            })
            .collect();
        if !unreadable_blocks.is_empty() {
            let finding = Finding::Unreadable { unreadable_blocks };
            let detail = Detail::StructuredData(finding);
            issues.add("structured-data-unreadable", url, detail);
        }
    }

    let found: Vec<(&str, Vec<Incomplete>)> = pages
        .iter()
        .map(|(url, html)| (*url, incomplete(html)))
        .filter(|(_, items)| !items.is_empty())
        .collect();
    let reason = |item: &Incomplete| (item.kind.clone(), item.missing.clone());
    let repeated = Repeated::new(
        found
            .iter()
            .flat_map(|(url, items)| items.iter().map(|item| (reason(item), *url))),
    );
    for (url, mut incomplete_items) in found {
        for item in &mut incomplete_items {
            item.same_on = repeated.other_than(url, &reason(item));
        }
        let detail = Detail::StructuredData(Finding::Incomplete { incomplete_items });
        issues.add("structured-data-missing-property", url, detail);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use url::Url;

    use super::*;
    use crate::checks::testing::*;
    use crate::checks::{Issue, analyze};
    use crate::json_ld;
    use crate::model::Page;

    fn page(url: &str, blocks: &[&str]) -> Page {
        let blocks: Vec<String> = blocks.iter().map(ToString::to_string).collect();
        let read = json_ld::read(&blocks, &Url::parse(url).unwrap());
        let mut page = good(url);
        let html = page.html.as_mut().unwrap();
        html.json_ld_count = blocks.len();
        html.json_ld_types = read.types;
        html.json_ld_invalid = read.invalid;
        html.json_ld_unchecked = read.unchecked;
        html.json_ld_items = read.items;
        page
    }

    fn found(pages: Vec<Page>) -> Vec<Issue> {
        let mut issues = analyze(&crawl(pages, vec![]));
        issues.retain(|issue| issue.code.starts_with("structured-data-"));
        issues
    }

    /// What is said of a page with these `items` in a graph; empty when there
    /// is nothing to say.
    fn said(items: &str) -> String {
        let block = format!(r#"{{"@context":"https://schema.org","@graph":[{items}]}}"#);
        said_of(&[&block])
    }

    fn said_of(blocks: &[&str]) -> String {
        let issues = found(vec![page("https://a.com/", blocks)]);
        assert!(issues.len() < 2, "{issues:?}");
        issues.into_iter().map(|issue| issue.detail).collect()
    }

    #[test]
    fn findings() {
        let same_on = |other_pages| {
            Some(SameOn {
                other_pages,
                example: "https://a.com/b".into(),
            })
        };
        let item = |kind: &'static str, count, missing: &[&[&str]], same_on| Incomplete {
            kind: kind.into(),
            count,
            missing: missing
                .iter()
                .map(|any| any.iter().map(ToString::to_string).collect())
                .collect(),
            same_on,
        };
        let items = |incomplete_items: &[Incomplete]| {
            Detail::StructuredData(Finding::Incomplete {
                incomplete_items: incomplete_items.to_vec(),
            })
        };
        let block = |block, problem, same_on| Unreadable {
            invalid: InvalidBlock {
                block,
                line: 4,
                column: 12,
                problem,
                near: "\"price\": 12,}".into(),
            },
            same_on,
        };
        let blocks = |unreadable_blocks: &[Unreadable]| {
            Detail::StructuredData(Finding::Unreadable {
                unreadable_blocks: unreadable_blocks.to_vec(),
            })
        };
        let stars: &[&str] = &["offers", "review", "aggregateRating"];
        let event = item("Event", 1, &[&["location"]], None);
        assert_said(&[
            (
                items(&[item("Recipe", 1, &[&["image"]], None)]),
                "Recipe without image",
                "Recipe sin image",
                json!({"incomplete_items": [
                    {"type": "Recipe", "count": 1, "missing": [["image"]], "same_on": null}
                ]}),
            ),
            (
                items(&[
                    item("Product", 12, &[&["name"], stars], same_on(1)),
                    item("Event", 1, &[&["location"]], same_on(12_000)),
                ]),
                "12 Product items without name, any of (offers, review, aggregateRating) \
                 (also on 1 other page, e.g. https://a.com/b). \
                 Event without location (also on 12000 other pages, e.g. https://a.com/b)",
                "12 elementos Product sin name, ninguna de (offers, review, aggregateRating) \
                 (también en otra página: https://a.com/b). \
                 Event sin location (también en otras 12.000 páginas, por ejemplo https://a.com/b)",
                json!({"incomplete_items": [
                    {"type": "Product", "count": 12, "missing": [["name"], stars],
                     "same_on": {"other_pages": 1, "example": "https://a.com/b"}},
                    {"type": "Event", "count": 1, "missing": [["location"]],
                     "same_on": {"other_pages": 12_000, "example": "https://a.com/b"}},
                ]}),
            ),
            (
                items(&vec![event; 5]),
                "Event without location. Event without location. Event without location. \
                 And 2 more",
                "Event sin location. Event sin location. Event sin location. Y 2 más",
                json!({"incomplete_items": vec![
                    json!({"type": "Event", "count": 1, "missing": [["location"]],
                           "same_on": null}); 5
                ]}),
            ),
            (
                blocks(&[
                    block(2, JsonProblem::TrailingComma, same_on(3)),
                    block(3, JsonProblem::MissingComma, None),
                ]),
                "block 2, line 4, column 12: comma with nothing after it, near \"\"price\": 12,}\" \
                 (also on 3 other pages, e.g. https://a.com/b). \
                 block 3, line 4, column 12: missing comma, or quotation mark without its \
                 backslash, near \"\"price\": 12,}\"",
                "bloque 2, línea 4, columna 12: coma sin nada detrás, cerca de \"\"price\": 12,}\" \
                 (también en otras 3 páginas, por ejemplo https://a.com/b). \
                 bloque 3, línea 4, columna 12: falta una coma, o hay unas comillas sin su barra \
                 invertida, cerca de \"\"price\": 12,}\"",
                json!({"unreadable_blocks": [
                    {"block": 2, "line": 4, "column": 12, "problem": "trailing_comma",
                     "near": "\"price\": 12,}",
                     "same_on": {"other_pages": 3, "example": "https://a.com/b"}},
                    {"block": 3, "line": 4, "column": 12, "problem": "missing_comma",
                     "near": "\"price\": 12,}", "same_on": null},
                ]}),
            ),
        ]);
    }

    /// The least that Google asks of each type, and everything taken away.
    #[test]
    fn what_each_type_needs() {
        for (item, missing) in [
            (
                r#"{"@type":"Product","name":"A","offers":{"@type":"Offer","price":0}}"#,
                "",
            ),
            (
                r#"{"@type":["Product","Car"],"name":"A","offers":[{"priceSpecification":{"price":"1"}}]}"#,
                "",
            ),
            (
                r#"{"@type":"Product","description":"A"}"#,
                "Product without name, any of (offers, review, aggregateRating)",
            ),
            (
                r#"{"@type":"Product","name":"A","offers":[{"price":1},{"@type":"Offer","price":""}]}"#,
                "Product without any of (offers.price, offers.priceSpecification.price)",
            ),
            (
                r#"{"@type":"Product","name":"A","offers":{"@type":"AggregateOffer","price":1}}"#,
                "Product without offers.lowPrice, offers.priceCurrency",
            ),
            (
                r#"{"@type":"Product","name":"A","review":{"@type":"Review","reviewRating":{"@type":"Rating"}},
                    "aggregateRating":{"@type":"AggregateRating","ratingValue":4}}"#,
                "Product without review.author, review.reviewRating.ratingValue, \
                 any of (aggregateRating.ratingCount, aggregateRating.reviewCount)",
            ),
            (
                r#"{"@type":"ProductGroup","hasVariant":{"@type":"Product","sku":"1"}}"#,
                "ProductGroup without name",
            ),
            (r#"{"@type":"Restaurant","name":"A","address":"B"}"#, ""),
            (
                r#"{"@type":["LocalBusiness","Dentist"],"telephone":"1"}"#,
                "LocalBusiness without name, address",
            ),
            (
                r#"{"@type":"Event","name":"A","startDate":"2027","location":{"@type":"Place","address":"B"}}"#,
                "",
            ),
            (
                r#"{"@type":"Event","name":"A","startDate":"2027","location":[{"@type":"VirtualLocation","url":"/"},"C"]}"#,
                "",
            ),
            (
                r#"{"@type":"MusicEvent","location":{"@type":"Place","name":"B"}}"#,
                "MusicEvent without name, startDate, location.address",
            ),
            (r#"{"@type":"Recipe","name":"A","image":["a.jpg"]}"#, ""),
            (
                r#"{"@type":"Recipe","name":null,"image":[]}"#,
                "Recipe without name, image",
            ),
            (
                r#"{"@type":"Course","name":"A"}"#,
                "Course without description",
            ),
            (
                r#"{"@type":"VideoObject","name":"A"}"#,
                "VideoObject without thumbnailUrl, uploadDate",
            ),
            (
                r#"{"@type":"JobPosting","title":"A","description":"B","datePosted":"2027",
                    "hiringOrganization":"C","jobLocation":{"address":{"addressCountry":"ES"}}}"#,
                "",
            ),
            (
                r#"{"@type":"JobPosting","title":"A","description":"B","datePosted":"2027",
                    "hiringOrganization":"C","jobLocationType":"TELECOMMUTE",
                    "applicantLocationRequirements":{"@type":"Country","name":"ES"}}"#,
                "",
            ),
            (
                r#"{"@type":"JobPosting","title":"A","jobLocation":{"address":{"postalCode":"1"}}}"#,
                "JobPosting without description, datePosted, hiringOrganization, \
                 jobLocation.address.addressCountry",
            ),
            (
                r#"{"@type":"QAPage","mainEntity":{"@type":"Question","name":"A","answerCount":0}}"#,
                "",
            ),
            (
                r#"{"@type":"QAPage","mainEntity":{"@type":"Question","name":"A","suggestedAnswer":[{"url":"/"}]}}"#,
                "QAPage without mainEntity.answerCount, mainEntity.suggestedAnswer.text",
            ),
            (
                r#"{"@type":"ProfilePage","name":"A"}"#,
                "ProfilePage without mainEntity",
            ),
            (
                r#"{"@type":"ProfilePage","mainEntity":{"@type":"Person","url":"/"}}"#,
                "ProfilePage without mainEntity.name",
            ),
            (
                r#"{"@type":"DiscussionForumPosting","author":{"url":"/"}}"#,
                "DiscussionForumPosting without author.name, datePublished, any of (text, image, video)",
            ),
            (
                r#"{"@type":"DiscussionForumPosting","author":"A","datePublished":"2027","url":"/b"}"#,
                "",
            ),
            // An app without stars only says what it is.
            (r#"{"@type":"WebApplication","description":"A"}"#, ""),
            (
                r#"{"@type":"WebApplication","aggregateRating":{"ratingValue":4,"ratingCount":1}}"#,
                "WebApplication without name, offers",
            ),
            (r#"{"@type":"Movie","url":"/"}"#, ""),
            (
                r#"{"@type":"Movie","aggregateRating":{"ratingValue":4,"ratingCount":1}}"#,
                "Movie without name",
            ),
            (
                r#"{"@type":"Review","itemReviewed":{"@type":"Book","url":"/"},"author":"A","reviewRating":{"ratingValue":1}}"#,
                "Review without itemReviewed.name",
            ),
            (
                r#"{"@type":"AggregateRating","description":"A"}"#,
                "AggregateRating without itemReviewed, ratingValue, any of (ratingCount, reviewCount)",
            ),
        ] {
            assert_eq!(said(item), missing, "{item}");
        }
    }

    #[test]
    fn breadcrumbs() {
        let list = |items: &str| {
            said(&format!(
                r#"{{"@type":"BreadcrumbList","itemListElement":[{items}]}}"#
            ))
        };
        let (first, last) = (
            r#"{"position":1,"name":"A","item":"/a"}"#,
            r#"{"position":3,"name":"C"}"#,
        );
        for (items, missing) in [
            ("", "BreadcrumbList without itemListElement"),
            (first, ""),
            // The page itself does not need its address.
            (last, ""),
            (&format!("{first},{last}"), ""),
            // The last one is the one with the last position.
            (&format!("{last},{first}"), ""),
            (r#"{"position":1,"item":{"@id":"/a","name":"A"}}"#, ""),
            (
                &format!(r#"{first},{{"position":2,"name":"B"}},{last}"#),
                "BreadcrumbList without itemListElement.item",
            ),
            (
                r#"{"name":"A"},{"name":"A"}"#,
                "BreadcrumbList without itemListElement.position, itemListElement.item",
            ),
            (
                r#"{"position":1,"item":"/a"}"#,
                "BreadcrumbList without any of (itemListElement.name, itemListElement.item.name)",
            ),
        ] {
            assert_eq!(list(items), missing, "{items}");
        }
        // Wherever it is.
        let inside = r#"{"@type":"WebPage","breadcrumb":{"@type":"BreadcrumbList","name":"A"}}"#;
        assert_eq!(said(inside), "BreadcrumbList without itemListElement");
    }

    /// Things that are fine, or that nobody knows whether they are.
    #[test]
    fn what_is_not_judged() {
        for items in [
            // Google asks for nothing, or the type is not one it uses.
            r#"{"@type":"Article","url":"/"}"#,
            r#"{"@type":"Organization","url":"/"}"#,
            r#"{"@type":"FAQPage","url":"/"}"#,
            r#"{"@type":"Spaceship","url":"/"}"#,
            r#"{"url":"/"}"#,
            // Parts of something else.
            r#"{"@type":"Article","publisher":{"@type":"LocalBusiness","name":"A"},"about":{"@type":"Product","name":"B"}}"#,
            r#"{"@type":"ItemList","itemListElement":[{"position":1,"item":{"@type":"Product","name":"A"}}]}"#,
            r##"{"@type":"ItemList","itemListElement":[{"item":{"@id":"#a"}}]},{"@type":"Product","@id":"#a","name":"A"}"##,
            r##"{"@type":"Review","author":"A","reviewRating":{"ratingValue":1},"itemReviewed":{"@id":"#a"}},
                {"@type":"Product","@id":"#a","name":"A"}"##,
            r##"{"@type":"Service","name":"A","review":{"@id":"#a"}},{"@type":"Review","@id":"#a","text":"B"}"##,
            // Reviews of what cannot have stars.
            r#"{"@type":"Review","itemReviewed":{"@type":"Service","url":"/"}}"#,
            // Named, and described in another page.
            r#"{"@type":"Product","@id":"/shoe"}"#,
            r#"{"@type":"Event","name":"A","startDate":"2027","location":{"@id":"/place"}}"#,
        ] {
            assert_eq!(said(items), "", "{items}");
        }
        // Another vocabulary, or none.
        for context in ["", r#""@context":"https://b.com/","#] {
            let block = format!(r#"{{{context}"@type":"Product","url":"/"}}"#);
            assert_eq!(said_of(&[&block]), "", "{block}");
        }
        // The properties of an item can be in two places.
        assert_eq!(
            said(
                r##"{"@type":"Product","@id":"#a","name":"A"},{"@id":"#a","offers":{"@id":"#b"}},
                {"@type":"Offer","@id":"#b","price":1}"##
            ),
            ""
        );
    }

    #[test]
    fn one_finding_for_each_cause() {
        // Two hundred reviews, a single mistake.
        let review = r#"{"@type":"Review","reviewRating":{"ratingValue":5}}"#;
        let reviews = vec![review; 200].join(",");
        assert_eq!(
            said(&format!(
                r#"{{"@type":"Product","name":"A","review":[{reviews}]}}"#
            )),
            "Product without review.author"
        );
        assert_eq!(
            said(
                r#"{"@type":"Recipe","name":"A"},{"@type":"Recipe","name":"B"},
                {"@type":"Recipe","name":"C","url":"/","image":""},{"@type":"Recipe","image":"/a"}"#
            ),
            "3 Recipe items without image. Recipe without name"
        );

        // An unreadable block explains why the rest is not there.
        let broken = r#"{"@context":"https://schema.org","@id":"/a#p","offers":{"price":1,}}"#;
        let half =
            r##"{"@context":"https://schema.org","@type":"Product","@id":"/a#p","name":"A"}"##;
        let issues = found(vec![page("https://a.com/a", &[half, broken])]);
        let codes: Vec<_> = issues.iter().map(|issue| &*issue.code).collect();
        assert_eq!(codes, ["structured-data-unreadable"]);
    }

    #[test]
    fn a_mistake_of_the_template() {
        let recipe = r#"{"@context":"https://schema.org","@type":"Recipe","name":"A"}"#;
        let broken = r#"{"@type":"Recipe",}"#;
        let mut hidden = page("https://a.com/4", &[recipe, broken]);
        hidden.html.as_mut().unwrap().meta_robots = Some("noindex".into());
        let issues = found(vec![
            page("https://a.com/1", &[recipe, broken, broken]),
            page("https://a.com/2", &[recipe, broken]),
            page("https://a.com/3", &[recipe]),
            hidden,
        ]);
        let said: Vec<_> = issues
            .iter()
            .map(|issue| format!("{} {}", &issue.url[13..], issue.detail))
            .collect();
        let near = r#"near "{"@type":"Recipe",}""#;
        let problem = "column 19: comma with nothing after it";
        assert_eq!(
            said,
            [
                &format!(
                    "/1 block 2, line 1, {problem}, {near} (also on 1 other page, e.g. \
                     https://a.com/2). block 3, line 1, {problem}, {near}"
                ),
                &format!(
                    "/2 block 2, line 1, {problem}, {near} (also on 1 other page, e.g. \
                     https://a.com/1)"
                ),
                "/1 Recipe without image (also on 2 other pages, e.g. https://a.com/2)",
                "/2 Recipe without image (also on 2 other pages, e.g. https://a.com/1)",
                "/3 Recipe without image (also on 2 other pages, e.g. https://a.com/1)",
            ]
        );
    }

    /// Every property that a rule asks for is one that is kept: with a wrong
    /// name, `ItemRef::has` would stop here.
    #[test]
    fn every_property_is_kept() {
        let block = r#"{"@context":"https://schema.org","@type":"Thing","name":"A"}"#;
        let page = page("https://a.com/", &[block]);
        let items = &page.html.as_ref().unwrap().json_ld_items;
        let (item, _) = items.roots()[0];
        let needs = KINDS.iter().flat_map(|kind| kind.needs).chain(RATED_NEEDS);
        for need in needs.chain(REVIEW_NEEDS).chain(RATING_NEEDS) {
            let names = need.any.iter().chain([&need.at]);
            for name in names.flat_map(|path| path.split('.')) {
                assert!(name.is_empty() || name == "name" || !item.has(name));
            }
            if let Exception::Has(name) = need.unless {
                assert!(!item.has(name));
            }
        }
        for name in KINDS
            .iter()
            .flat_map(|k| k.only_with)
            .chain(COMPLETES)
            .chain(MAIN_TOO)
        {
            assert!(!item.has(name));
        }
    }
}
