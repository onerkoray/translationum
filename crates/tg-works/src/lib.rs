//! Cluster catalogue records of translations into works.
//!
//! A *work* here is the original a translation was made from. The rule is
//! deliberately transparent: two translation records belong to the same work
//! when they name the same author authority, the same original language and
//! the same normalised original title (UNIMARC 454 $t, MARC 21 765 $t).
//!
//! The clustering can be scored against the catalogue's own work authority
//! links (UNIMARC 500 $3). Those links are not an independent gold standard:
//! some were made by the catalogue's own automatic matching, which is why the
//! metrics are also reported on the manually linked subset.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::BufRead;

pub mod crosswalk;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use tg_marc::{Observation, ObservationKind, usable_language};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

pub const WORKS_SCHEMA: &str = "translationum.works/1";
pub const METRICS_SCHEMA: &str = "translationum.work_metrics/1";

/// Clustering rules, from weakest to strongest normalisation. The first two
/// exist to show what each normalisation step buys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    /// Author + original language + original title exactly as catalogued.
    ExactTitle,
    /// Author + original language + normalised full title, subtitle kept.
    NormalisedFullTitle,
    /// Author + original language + normalised title (non-sorting part,
    /// diacritics, case, punctuation and subtitle removed).
    NormalisedTitle,
    /// As `NormalisedTitle` but ignoring the original language code, which
    /// recovers records whose language was coded inconsistently.
    NormalisedTitleAnyLanguage,
    /// As `NormalisedFullTitle`, plus the normalised volume or part of the
    /// original (UNIMARC 454 $h): volume 1 and volume 2 of a manga series
    /// become two clusters. The part level of the same works.
    NormalisedFullTitleAndPart,
    /// As `NormalisedFullTitle`, but for originals in a non-Latin script the
    /// romanised title is reduced to a consonant skeleton, so "Vojna i mir"
    /// and "Voïna i mir" (two romanisation systems) agree.
    FoldedFullTitle,
    /// `FoldedFullTitle`, plus a leading article of the original language
    /// dropped when the catalogue did not mark it as non-sorting ("O meu pé
    /// de laranja lima" and "Meu pé de laranja lima" agree).
    CandidateFullTitle,
}

pub const RULES: [Rule; 7] = [
    Rule::CandidateFullTitle,
    Rule::FoldedFullTitle,
    Rule::ExactTitle,
    Rule::NormalisedFullTitle,
    Rule::NormalisedFullTitleAndPart,
    Rule::NormalisedTitle,
    Rule::NormalisedTitleAnyLanguage,
];

/// The rule used for the published clusters. Dropping the subtitle
/// (`NormalisedTitle`) agrees better with the catalogue's automatic links but
/// worse with its manual ones: it merges series volumes catalogued as
/// "Series : volume", so the subtitle is kept.
pub const PRIMARY: Rule = Rule::NormalisedFullTitle;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum InputLine {
    Record(InputRecord),
    Manifest {},
}

#[derive(Debug, Deserialize)]
struct InputRecord {
    source: String,
    record_ordinal: u64,
    record_id: Option<String>,
    translation_candidate: bool,
    observations: Vec<Observation>,
}

/// What the clustering needs from one translation record.
#[derive(Clone, Debug, Serialize)]
pub struct Translation {
    pub source: String,
    pub record_ordinal: u64,
    pub record_id: Option<String>,
    pub creator: Option<String>,
    pub original_language: Option<String>,
    pub target_language: Option<String>,
    pub original_title: Option<String>,
    pub original_title_part: Option<String>,
    pub publication_title: Option<String>,
    /// Title on the work authority link (UNIMARC 500 $a).
    pub uniform_title: Option<String>,
    pub translators: Vec<String>,
    pub work_authorities: Vec<String>,
    /// The work link carries the catalogue's "automatic link" note.
    pub automatic_link: bool,
}

impl Translation {
    fn from_record(record: InputRecord) -> Self {
        let first = |kind| {
            record
                .observations
                .iter()
                .filter(|o| o.kind == kind)
                .min_by_key(|o| (o.tag.clone(), o.field_ordinal, o.subfield_ordinal))
                .map(|o| o.value.clone())
        };
        let creator = first(ObservationKind::CreatorAuthorityId);
        let original_language = record
            .observations
            .iter()
            .filter(|o| o.kind == ObservationKind::OriginalLanguage)
            .map(|o| o.value.to_ascii_lowercase())
            .find(|v| usable_language(v));
        let target_language = first(ObservationKind::TargetLanguage);
        let original_title = first(ObservationKind::OriginalTitle);
        let original_title_part = first(ObservationKind::OriginalTitlePart);
        let publication_title = first(ObservationKind::PublicationTitle);
        let uniform_title = first(ObservationKind::UniformTitle);
        let translator_fields: BTreeSet<_> = record
            .observations
            .iter()
            .filter(|o| o.kind == ObservationKind::TranslatorRole)
            .map(|o| (o.tag.clone(), o.field_ordinal))
            .collect();
        let translators = record
            .observations
            .iter()
            .filter(|o| {
                o.kind == ObservationKind::NameAuthorityId
                    && translator_fields.contains(&(o.tag.clone(), o.field_ordinal))
            })
            .map(|o| o.value.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let work_authorities = record
            .observations
            .iter()
            .filter(|o| o.kind == ObservationKind::WorkAuthorityId)
            .map(|o| o.value.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let automatic_link = record.observations.iter().any(|o| {
            o.kind == ObservationKind::AuthorityLinkNote
                && o.value.to_lowercase().contains("automatique")
        });
        Self {
            source: record.source,
            record_ordinal: record.record_ordinal,
            record_id: record.record_id,
            creator,
            original_language,
            target_language,
            original_title,
            original_title_part,
            publication_title,
            uniform_title,
            translators,
            work_authorities,
            automatic_link,
        }
    }

    /// The cluster key under `rule`, or `None` when the record lacks the
    /// evidence the rule needs.
    pub fn key(&self, rule: Rule) -> Option<String> {
        let creator = self.creator.as_deref()?;
        let title = self.original_title.as_deref()?;
        let (language, title) = match rule {
            Rule::ExactTitle => (self.original_language.as_deref()?, title.trim().to_owned()),
            Rule::NormalisedFullTitle => {
                (self.original_language.as_deref()?, normalise(title, false))
            }
            Rule::NormalisedTitle => (self.original_language.as_deref()?, normalise_title(title)),
            Rule::NormalisedTitleAnyLanguage => ("*", normalise_title(title)),
            Rule::FoldedFullTitle | Rule::CandidateFullTitle => {
                let language = self.original_language.as_deref()?;
                let mut title = normalise(title, false);
                if rule == Rule::CandidateFullTitle {
                    title = strip_article(language, &title).to_owned();
                }
                let folded = if ROMANISED.contains(&language) {
                    skeleton(&title)
                } else {
                    title
                };
                (language, folded)
            }
            Rule::NormalisedFullTitleAndPart => {
                let part = self.part().unwrap_or_default();
                (
                    self.original_language.as_deref()?,
                    format!("{}\u{1f}{part}", normalise(title, false)),
                )
            }
        };
        if title.is_empty() {
            return None;
        }
        Some(format!("{creator}\u{1f}{language}\u{1f}{title}"))
    }

    /// The normalised volume or part of the original, when catalogued.
    pub fn part(&self) -> Option<String> {
        self.original_title_part
            .as_deref()
            .map(normalise_part)
            .filter(|p| !p.is_empty())
    }

    fn gold(&self) -> Option<&str> {
        match self.work_authorities.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }
}

/// Normalise an original title for matching.
///
/// * the non-sorting part bracketed by U+0098 … U+009C (UNIMARC/MARC
///   "NSB/NSE") is dropped, so "‹Der› Prozess" and "Prozess" agree;
/// * the subtitle after " : " and parallel titles after " = " are dropped;
/// * compatibility decomposition, combining marks removed, lower-cased;
/// * every run of non-alphanumeric characters becomes one space.
pub fn normalise_title(title: &str) -> String {
    normalise(title, true)
}

fn normalise(title: &str, main_title_only: bool) -> String {
    let mut kept = String::with_capacity(title.len());
    let mut skipping = false;
    for c in title.chars() {
        match c {
            '\u{98}' => skipping = true,
            '\u{9c}' => skipping = false,
            _ if skipping || c.is_control() => {}
            _ => kept.push(c),
        }
    }
    let main = if main_title_only {
        kept.split(" : ")
            .next()
            .unwrap_or_default()
            .split(" = ")
            .next()
            .unwrap_or_default()
    } else {
        kept.as_str()
    };
    let mut out = String::with_capacity(main.len());
    let mut space = false;
    for c in main.nfkd().filter(|c| !is_combining_mark(*c)) {
        if c.is_alphanumeric() {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.extend(c.to_lowercase());
        } else {
            space = true;
        }
    }
    out
}

/// Leading articles by original language (MARC language codes). Elided
/// forms ("l'", "dell'") arrive as a separate word after normalisation.
fn articles(language: &str) -> &'static [&'static str] {
    match language {
        "eng" => &["the", "a", "an"],
        "fre" => &["le", "la", "les", "l", "un", "une"],
        "ger" => &["der", "die", "das", "ein", "eine"],
        "ita" => &["il", "lo", "la", "i", "gli", "le", "l", "un", "una", "uno"],
        "spa" => &["el", "la", "los", "las", "un", "una"],
        "por" => &["o", "a", "os", "as", "um", "uma"],
        "dut" => &["de", "het", "een"],
        "swe" | "dan" | "nor" => &["en", "ett", "et"],
        "gre" | "grc" => &["o", "i", "to", "hoi", "hai", "ta", "he", "ho"],
        "ara" => &["al"],
        _ => &[],
    }
}

/// Drop one leading article, unless that would leave nothing ("The" alone,
/// or "A" as the whole title).
pub fn strip_article<'a>(language: &str, normalised: &'a str) -> &'a str {
    match normalised.split_once(' ') {
        Some((first, rest)) if !rest.is_empty() && articles(language).contains(&first) => rest,
        _ => normalised,
    }
}

/// Original languages whose titles reach a Latin-script catalogue only as
/// romanisations, under several competing systems.
pub const ROMANISED: [&str; 14] = [
    "rus", "ukr", "bel", "bul", "srp", "mac", "grc", "gre", "jpn", "ara", "per", "heb", "yid",
    "geo",
];

/// Consonant skeleton of a normalised romanised title. Digraphs of the
/// French, English and German traditions are mapped to the letter their
/// scholarly counterpart folds to (`tch`, `tsch`, `ch` → `c`/`s` …); vowels,
/// `y`, `j`, `w` and apostrophes are dropped; doubled letters collapse.
pub fn skeleton(normalised: &str) -> String {
    const DIGRAPHS: [(&str, &str); 14] = [
        ("shch", "s"),
        ("chtch", "s"),
        ("sch", "s"),
        ("tsch", "c"),
        ("tch", "c"),
        ("tsu", "c"),
        ("ts", "c"),
        ("zh", "z"),
        ("kh", "h"),
        ("ch", "s"),
        ("sh", "s"),
        ("ph", "f"),
        ("th", "t"),
        ("ck", "k"),
    ];
    normalised
        .split(' ')
        .map(|word| {
            // "II" marks a sequel: numerals survive the skeleton.
            if word.len() > 1 && word.chars().all(|c| "ivxlc".contains(c)) {
                return word.to_owned();
            }
            let mut w = word.to_owned();
            for (from, to) in DIGRAPHS {
                w = w.replace(from, to);
            }
            let mut out = String::new();
            // Spacing modifier letters (ʹ ʺ ʼ ʻ) mark soft signs and glottal stops.
            for c in w
                .chars()
                .filter(|c| !"aeiouyjw".contains(*c) && !('\u{2b0}'..='\u{2ff}').contains(c))
            {
                if !out.ends_with(c) {
                    out.push(c);
                }
            }
            out
        })
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Normalise a volume or part designation: "Vol. 3", "Tome 3", "Band 3"
/// and "Part III" all become "3"; other words are kept, lower-cased.
pub fn normalise_part(part: &str) -> String {
    const NOISE: [&str; 14] = [
        "vol", "volume", "volumes", "tome", "t", "part", "partie", "band", "bd", "book", "livre",
        "n", "no", "nr",
    ];
    let folded: String = part
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    folded
        .split_whitespace()
        .filter(|w| !NOISE.contains(w))
        .map(|w| roman(w).map_or_else(|| w.trim_start_matches('0').to_owned(), |n| n.to_string()))
        .map(|w| if w.is_empty() { "0".to_owned() } else { w })
        .collect::<Vec<_>>()
        .join(" ")
}

fn roman(word: &str) -> Option<u32> {
    if word.is_empty() || !word.chars().all(|c| "ivxlc".contains(c)) {
        return None;
    }
    let value = |c| match c {
        'i' => 1,
        'v' => 5,
        'x' => 10,
        'l' => 50,
        _ => 100,
    };
    let digits: Vec<u32> = word.chars().map(value).collect();
    let mut total = 0;
    for (i, d) in digits.iter().enumerate() {
        if digits.get(i + 1).is_some_and(|next| next > d) {
            total -= *d as i64;
        } else {
            total += *d as i64;
        }
    }
    u32::try_from(total).ok().filter(|n| *n > 0)
}

/// Read translation records from one observations export. Non-candidates
/// are skipped, so full and `--candidates-only` exports give the same result.
pub fn read(input: impl BufRead, into: &mut Vec<Translation>) -> Result<u64> {
    let mut manifests = 0;
    for (number, line) in input.lines().enumerate() {
        let line = line.with_context(|| format!("read line {}", number + 1))?;
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str(&line).with_context(|| format!("parse line {}", number + 1))? {
            InputLine::Record(record) if record.translation_candidate => {
                into.push(Translation::from_record(record));
            }
            InputLine::Record(_) => {}
            InputLine::Manifest {} => manifests += 1,
        }
    }
    if manifests != 1 {
        bail!("expected exactly one manifest line, found {manifests}; is the export complete?");
    }
    Ok(manifests)
}

#[derive(Debug, Serialize)]
pub struct Work {
    pub schema: &'static str,
    pub rule: Rule,
    pub key: String,
    pub creator: String,
    pub original_language: Option<String>,
    /// The most frequent catalogued form of the original title.
    pub original_title: String,
    pub records: usize,
    pub target_languages: BTreeMap<String, usize>,
    pub translators: usize,
    pub parts: BTreeSet<String>,
    /// Distinct normalised volumes or parts among the members (454 $h).
    pub distinct_parts: usize,
    pub work_authorities: BTreeMap<String, usize>,
    pub members: Vec<Member>,
}

#[derive(Debug, Serialize)]
pub struct Member {
    pub source: String,
    pub record_ordinal: u64,
    pub record_id: Option<String>,
    pub original_title: String,
    pub publication_title: Option<String>,
    pub target_language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_title_part: Option<String>,
}

/// Group translations into works under `rule`, largest first.
pub fn cluster(translations: &[Translation], rule: Rule) -> Vec<Work> {
    let mut groups: HashMap<String, Vec<&Translation>> = HashMap::new();
    for t in translations {
        if let Some(key) = t.key(rule) {
            groups.entry(key).or_default().push(t);
        }
    }
    let mut works: Vec<Work> = groups
        .into_iter()
        .map(|(key, members)| {
            let mut titles: BTreeMap<&str, usize> = BTreeMap::new();
            let mut target_languages = BTreeMap::new();
            let mut work_authorities = BTreeMap::new();
            let mut translators = BTreeSet::new();
            let mut parts = BTreeSet::new();
            let mut languages: BTreeMap<&str, usize> = BTreeMap::new();
            for m in &members {
                let title = m.original_title.as_deref().unwrap_or_default();
                *titles.entry(title).or_default() += 1;
                if let Some(l) = &m.target_language {
                    *target_languages.entry(l.clone()).or_default() += 1;
                }
                if let Some(l) = &m.original_language {
                    *languages.entry(l).or_default() += 1;
                }
                for w in &m.work_authorities {
                    *work_authorities.entry(w.clone()).or_default() += 1;
                }
                translators.extend(m.translators.iter().cloned());
                if let Some(p) = &m.original_title_part {
                    parts.insert(p.clone());
                }
            }
            let most = |map: &BTreeMap<&str, usize>| {
                map.iter()
                    .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
                    .map(|(v, _)| display_title(v))
            };
            let mut members: Vec<Member> = members
                .iter()
                .map(|m| Member {
                    source: m.source.clone(),
                    record_ordinal: m.record_ordinal,
                    record_id: m.record_id.clone(),
                    original_title: display_title(m.original_title.as_deref().unwrap_or_default()),
                    publication_title: m.publication_title.as_deref().map(display_title),
                    target_language: m.target_language.clone(),
                    original_title_part: m.original_title_part.clone(),
                })
                .collect();
            members
                .sort_by(|a, b| (&a.source, a.record_ordinal).cmp(&(&b.source, b.record_ordinal)));
            Work {
                schema: WORKS_SCHEMA,
                rule,
                creator: key.split('\u{1f}').next().unwrap_or_default().to_owned(),
                original_language: most(&languages),
                original_title: most(&titles).unwrap_or_default(),
                key: key.replace('\u{1f}', " | "),
                records: members.len(),
                target_languages,
                translators: translators.len(),
                distinct_parts: members
                    .iter()
                    .filter_map(|m| m.original_title_part.as_deref().map(normalise_part))
                    .collect::<BTreeSet<_>>()
                    .len(),
                parts,
                work_authorities,
                members,
            }
        })
        .collect();
    works.sort_by(|a, b| b.records.cmp(&a.records).then_with(|| a.key.cmp(&b.key)));
    works
}

/// Catalogue title with the non-sorting markers removed but the text kept.
pub fn display_title(title: &str) -> String {
    title
        .chars()
        .filter(|c| !matches!(c, '\u{98}' | '\u{9c}'))
        .collect::<String>()
        .trim()
        .to_owned()
}

#[derive(Debug, Default, Serialize)]
pub struct Coverage {
    pub translations: u64,
    pub with_creator_authority: u64,
    pub with_original_language: u64,
    pub with_original_title: u64,
    pub with_original_title_part: u64,
    pub with_translator_authority: u64,
    pub with_work_authority: u64,
    pub with_several_work_authorities: u64,
    pub with_automatic_work_link: u64,
    /// Records with every element the primary rule needs.
    pub clusterable: u64,
}

pub fn coverage(translations: &[Translation]) -> Coverage {
    let mut c = Coverage::default();
    for t in translations {
        c.translations += 1;
        c.with_creator_authority += u64::from(t.creator.is_some());
        c.with_original_language += u64::from(t.original_language.is_some());
        c.with_original_title += u64::from(t.original_title.is_some());
        c.with_original_title_part += u64::from(t.original_title_part.is_some());
        c.with_translator_authority += u64::from(!t.translators.is_empty());
        c.with_work_authority += u64::from(!t.work_authorities.is_empty());
        c.with_several_work_authorities += u64::from(t.work_authorities.len() > 1);
        c.with_automatic_work_link += u64::from(t.automatic_link);
        c.clusterable += u64::from(t.key(PRIMARY).is_some());
    }
    c
}

/// Pairwise agreement between a clustering and the catalogue's work links.
#[derive(Debug, Serialize)]
pub struct Agreement {
    pub subset: &'static str,
    pub rule: Rule,
    /// Records that have both a cluster key and exactly one work link.
    pub records: u64,
    pub predicted_pairs: u64,
    pub reference_pairs: u64,
    pub agreeing_pairs: u64,
    pub precision: Option<f64>,
    pub recall: Option<f64>,
    pub f1: Option<f64>,
    /// Records whose work link is shared by no other evaluated record; they
    /// add no pairs, so they are counted separately.
    pub singleton_reference_works: u64,
    /// Reference pairs the rule failed to join, by the first difference.
    pub missed_pairs: MissedPairs,
    /// Recall once pairs whose link sits at a broader level than either
    /// record's original title (series, collection) are set aside.
    pub recall_same_level: Option<f64>,
}

/// Why two records linked to the same work ended in different clusters.
#[derive(Debug, Default, Serialize)]
pub struct MissedPairs {
    pub different_creator: u64,
    pub different_original_language: u64,
    /// One record's original title is the authority's title, the other's is
    /// not: transliteration, spelling or a title given in another language.
    pub title_variant: u64,
    /// Neither original title is the authority's title: the link names a
    /// series, collection or broader work than the volume translated.
    pub reference_broader_than_original_title: u64,
}

fn pairs(n: u64) -> u64 {
    n * n.saturating_sub(1) / 2
}

fn ratio(a: u64, b: u64) -> Option<f64> {
    (b > 0).then(|| (a as f64 / b as f64 * 10_000.0).round() / 10_000.0)
}

pub fn agreement(
    translations: &[Translation],
    rule: Rule,
    subset: &'static str,
    include: impl Fn(&Translation) -> bool,
) -> Agreement {
    let mut cells: HashMap<(String, &str), u64> = HashMap::new();
    let mut profiles: HashMap<&str, HashMap<Profile<'_>, u64>> = HashMap::new();
    let mut predicted: HashMap<String, u64> = HashMap::new();
    let mut reference: HashMap<&str, u64> = HashMap::new();
    let mut records = 0;
    for t in translations.iter().filter(|t| include(t)) {
        let (Some(key), Some(gold)) = (t.key(rule), t.gold()) else {
            continue;
        };
        records += 1;
        *predicted.entry(key.clone()).or_default() += 1;
        *reference.entry(gold).or_default() += 1;
        *cells.entry((key, gold)).or_default() += 1;
        *profiles
            .entry(gold)
            .or_default()
            .entry(Profile::of(t, rule))
            .or_default() += 1;
    }
    let mut missed_pairs = MissedPairs::default();
    for groups in profiles.values() {
        let groups: Vec<_> = groups.iter().collect();
        for (i, (a, na)) in groups.iter().enumerate() {
            for (b, nb) in &groups[i + 1..] {
                if a.key == b.key {
                    continue;
                }
                let n = **na * **nb;
                if a.creator != b.creator {
                    missed_pairs.different_creator += n;
                } else if a.language != b.language {
                    missed_pairs.different_original_language += n;
                } else if a.matches_reference || b.matches_reference {
                    missed_pairs.title_variant += n;
                } else {
                    missed_pairs.reference_broader_than_original_title += n;
                }
            }
        }
    }
    let predicted_pairs = predicted.values().map(|n| pairs(*n)).sum();
    let reference_pairs = reference.values().map(|n| pairs(*n)).sum();
    let agreeing_pairs = cells.values().map(|n| pairs(*n)).sum();
    let precision = ratio(agreeing_pairs, predicted_pairs);
    let recall = ratio(agreeing_pairs, reference_pairs);
    let f1 = match (precision, recall) {
        (Some(p), Some(r)) if p + r > 0.0 => {
            Some((2.0 * p * r / (p + r) * 10_000.0).round() / 10_000.0)
        }
        _ => None,
    };
    Agreement {
        subset,
        rule,
        records,
        predicted_pairs,
        reference_pairs,
        agreeing_pairs,
        precision,
        recall,
        f1,
        singleton_reference_works: reference.values().filter(|n| **n == 1).count() as u64,
        recall_same_level: ratio(
            agreeing_pairs,
            reference_pairs - missed_pairs.reference_broader_than_original_title,
        ),
        missed_pairs,
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Profile<'a> {
    key: String,
    creator: Option<&'a str>,
    language: Option<&'a str>,
    matches_reference: bool,
}

impl<'a> Profile<'a> {
    fn of(t: &'a Translation, rule: Rule) -> Self {
        let title = t.original_title.as_deref().map(normalise_title);
        let reference = t.uniform_title.as_deref().map(normalise_title);
        Self {
            key: t.key(rule).unwrap_or_default(),
            creator: t.creator.as_deref(),
            language: match rule {
                Rule::NormalisedTitleAnyLanguage => None,
                _ => t.original_language.as_deref(),
            },
            matches_reference: title.is_some() && title == reference,
        }
    }
}

/// A disagreement worth a human look.
#[derive(Debug, Serialize)]
pub struct Disagreement {
    /// `split`: one work link, several clusters. `merge`: one cluster,
    /// several work links.
    pub kind: &'static str,
    pub id: String,
    pub records: usize,
    pub parts: BTreeMap<String, usize>,
}

/// The largest splits and merges under `rule`, for the review sample.
pub fn disagreements(translations: &[Translation], rule: Rule, limit: usize) -> Vec<Disagreement> {
    let mut by_gold: BTreeMap<&str, BTreeMap<String, usize>> = BTreeMap::new();
    let mut by_key: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for t in translations {
        let (Some(key), Some(gold)) = (t.key(rule), t.gold()) else {
            continue;
        };
        let shown = key.replace('\u{1f}', " | ");
        *by_gold
            .entry(gold)
            .or_default()
            .entry(shown.clone())
            .or_default() += 1;
        *by_key
            .entry(shown)
            .or_default()
            .entry(gold.to_owned())
            .or_default() += 1;
    }
    let collect = |kind, map: BTreeMap<String, BTreeMap<String, usize>>| {
        let mut out: Vec<Disagreement> = map
            .into_iter()
            .filter(|(_, parts)| parts.len() > 1)
            .map(|(id, parts)| Disagreement {
                kind,
                records: parts.values().sum(),
                id,
                parts,
            })
            .collect();
        out.sort_by(|a, b| b.records.cmp(&a.records).then_with(|| a.id.cmp(&b.id)));
        out.truncate(limit);
        out
    };
    let mut out = collect(
        "split",
        by_gold
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    );
    out.extend(collect("merge", by_key));
    out
}

/// Clusters of `candidate` that join records `base` keeps apart: the only
/// records a candidate rule moves, listed for review with the base rule's
/// title forms.
pub fn rule_merges(
    translations: &[Translation],
    base: Rule,
    candidate: Rule,
) -> Vec<(String, BTreeMap<String, usize>)> {
    // key -> normalised title -> (display form -> records)
    type Forms = BTreeMap<String, BTreeMap<String, usize>>;
    let mut groups: BTreeMap<String, Forms> = BTreeMap::new();
    for t in translations {
        if let (Some(key), Some(base_key), Some(title)) =
            (t.key(candidate), t.key(base), &t.original_title)
        {
            *groups
                .entry(key.replace('\u{1f}', " | "))
                .or_default()
                .entry(base_key)
                .or_default()
                .entry(display_title(title))
                .or_default() += 1;
        }
    }
    let mut out: Vec<_> = groups
        .into_iter()
        .filter(|(_, forms)| forms.len() > 1)
        .map(|(key, forms)| {
            let titles = forms.into_values().flatten().collect::<BTreeMap<_, _>>();
            (key, titles)
        })
        .collect();
    out.sort_by(|a, b| {
        let n = |x: &BTreeMap<String, usize>| x.values().sum::<usize>();
        n(&b.1).cmp(&n(&a.1)).then_with(|| a.0.cmp(&b.0))
    });
    out
}

#[derive(Debug, Serialize)]
pub struct Metrics {
    pub schema: &'static str,
    pub primary_rule: Rule,
    pub coverage: Coverage,
    pub works: BTreeMap<String, WorkCounts>,
    pub agreement: Vec<Agreement>,
    pub disagreements: Vec<Disagreement>,
    pub caveat: &'static str,
}

#[derive(Debug, Serialize)]
pub struct WorkCounts {
    pub works: usize,
    pub clustered_records: usize,
    pub works_with_several_records: usize,
    pub works_with_several_target_languages: usize,
    /// Works whose members name two or more different volumes or parts.
    pub works_spanning_parts: usize,
}

pub const CAVEAT: &str = "The reference is the catalogue's own work authority links (UNIMARC 500 $3). \
They cover a small, non-random share of translations and some were made by the catalogue's \
automatic matching, so agreement with them is a consistency check, not independent validation. \
The manual_links subset excludes links noted as automatic.";

pub fn metrics(translations: &[Translation], disagreement_limit: usize) -> Metrics {
    let mut works = BTreeMap::new();
    let mut agreement_rows = Vec::new();
    for rule in RULES {
        let clustered = cluster(translations, rule);
        works.insert(
            serde_json::to_value(rule)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default(),
            WorkCounts {
                works: clustered.len(),
                clustered_records: clustered.iter().map(|w| w.records).sum(),
                works_with_several_records: clustered.iter().filter(|w| w.records > 1).count(),
                works_with_several_target_languages: clustered
                    .iter()
                    .filter(|w| w.target_languages.len() > 1)
                    .count(),
                works_spanning_parts: clustered.iter().filter(|w| w.distinct_parts > 1).count(),
            },
        );
        agreement_rows.push(agreement(translations, rule, "all_links", |_| true));
        agreement_rows.push(agreement(translations, rule, "manual_links", |t| {
            !t.automatic_link
        }));
        agreement_rows.push(agreement(
            translations,
            rule,
            "manual_links_romanised",
            |t| {
                !t.automatic_link
                    && t.original_language
                        .as_deref()
                        .is_some_and(|l| ROMANISED.contains(&l))
            },
        ));
    }
    Metrics {
        schema: METRICS_SCHEMA,
        primary_rule: PRIMARY,
        coverage: coverage(translations),
        works,
        agreement: agreement_rows,
        disagreements: disagreements(translations, PRIMARY, disagreement_limit),
        caveat: CAVEAT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(id: &str, creator: &str, lang: &str, title: &str, gold: &[&str]) -> Translation {
        Translation {
            source: "test".into(),
            record_ordinal: id.parse().unwrap(),
            record_id: Some(id.into()),
            creator: Some(creator.into()),
            original_language: Some(lang.into()),
            target_language: Some("fre".into()),
            original_title: Some(title.into()),
            original_title_part: None,
            publication_title: None,
            uniform_title: None,
            translators: vec![],
            work_authorities: gold.iter().map(|g| (*g).into()).collect(),
            automatic_link: false,
        }
    }

    #[test]
    fn normalisation_drops_non_sorting_part_subtitle_and_diacritics() {
        assert_eq!(normalise_title("\u{98}Der \u{9c}Prozess"), "prozess");
        assert_eq!(normalise_title("Prozess : Roman"), "prozess");
        assert_eq!(normalise_title("Voĭna i mir"), "voina i mir");
        assert_eq!(normalise_title("VOINA I MIR."), "voina i mir");
        assert_eq!(normalise_title("L'étranger = The stranger"), "l etranger");
        assert_eq!(normalise_title("\u{98}The \u{9c}"), "");
        assert_eq!(normalise_part("Vol. 3"), "3");
        assert_eq!(normalise_part("Tome 03"), "3");
        assert_eq!(normalise_part("Part III"), "3");
        assert_eq!(normalise_part("Band 2 : Teil 1"), "2 teil 1");
    }

    #[test]
    fn romanisation_systems_meet_in_the_skeleton() {
        let fold = |t: &str| skeleton(&normalise(t, false));
        assert_eq!(fold("Vojna i mir"), fold("Voïna i mir"));
        assert_eq!(fold("Odyssea"), fold("Odusseia"));
        assert_eq!(
            fold("Prestuplenie i nakazanie"),
            fold("Prestouplénié i nakazanié")
        );
        assert_eq!(fold("Brat'ja Karamazovy"), fold("Bratʹâ Karamazovy"));
        assert_ne!(fold("Vojna i mir"), fold("Anna Karenina"));
        assert_ne!(fold("Dungeon ni deai"), fold("Dungeon ni deai II"));
        let records = [
            t("1", "a", "rus", "Vojna i mir", &[]),
            t("2", "a", "rus", "Voïna i mir", &[]),
            t("3", "b", "ger", "Krieg", &[]),
            t("4", "b", "ger", "Kreig", &[]),
        ];
        let sizes: Vec<_> = cluster(&records, Rule::FoldedFullTitle)
            .iter()
            .map(|w| w.records)
            .collect();
        assert_eq!(sizes, vec![2, 1, 1], "only romanised languages are folded");
    }

    #[test]
    fn unmarked_leading_articles_are_dropped_per_language() {
        assert_eq!(
            strip_article("eng", "the murder on the links"),
            "murder on the links"
        );
        assert_eq!(strip_article("eng", "a"), "a");
        assert_eq!(strip_article("ger", "die verwandlung"), "verwandlung");
        assert_eq!(
            strip_article("eng", "die hard"),
            "die hard",
            "only the original language's articles"
        );
        assert_eq!(strip_article("fre", "l etranger"), "etranger");
        assert_eq!(strip_article("jpn", "the ring"), "the ring");
        let records = [
            t("1", "a", "eng", "The Murder on the links", &[]),
            t("2", "a", "eng", "\u{98}The \u{9c}Murder on the links", &[]),
            t("3", "a", "eng", "Murder on the links", &[]),
        ];
        let sizes = |rule| {
            cluster(&records, rule)
                .iter()
                .map(|w| w.records)
                .collect::<Vec<_>>()
        };
        assert_eq!(sizes(Rule::FoldedFullTitle), vec![2, 1]);
        assert_eq!(sizes(Rule::CandidateFullTitle), vec![3]);
    }

    #[test]
    fn part_rule_separates_volumes_only_where_they_are_catalogued() {
        let mut records = vec![
            t("1", "a", "jpn", "Shitsurakuen", &[]),
            t("2", "a", "jpn", "Shitsurakuen", &[]),
            t("3", "a", "jpn", "Shitsurakuen", &[]),
            t("4", "a", "eng", "Throne of glass", &[]),
            t("5", "a", "eng", "Throne of glass", &[]),
        ];
        records[0].original_title_part = Some("Vol. 1".into());
        records[1].original_title_part = Some("Volume 1".into());
        records[2].original_title_part = Some("Vol. 2".into());
        let works = cluster(&records, Rule::NormalisedFullTitle);
        assert_eq!(works[0].distinct_parts, 2);
        let sizes: Vec<_> = cluster(&records, Rule::NormalisedFullTitleAndPart)
            .iter()
            .map(|w| w.records)
            .collect();
        assert_eq!(sizes, vec![2, 2, 1]);
    }

    #[test]
    fn rules_differ_only_where_normalisation_matters() {
        let records = [
            t("1", "a", "ger", "\u{98}Der \u{9c}Prozess", &["w1"]),
            t("2", "a", "ger", "Prozess", &["w1"]),
            t("3", "a", "cze", "Prozess", &["w1"]),
            t("4", "a", "ger", "Schloss", &["w2"]),
        ];
        let sizes = |rule| {
            cluster(&records, rule)
                .iter()
                .map(|w| w.records)
                .collect::<Vec<_>>()
        };
        assert_eq!(sizes(Rule::ExactTitle), vec![1, 1, 1, 1]);
        assert_eq!(sizes(Rule::NormalisedFullTitle), vec![2, 1, 1]);
        assert_eq!(sizes(Rule::NormalisedTitle), vec![2, 1, 1]);
        assert_eq!(sizes(Rule::NormalisedTitleAnyLanguage), vec![3, 1]);
    }

    #[test]
    fn pairwise_agreement_counts_pairs_not_records() {
        let records = [
            t("1", "a", "ger", "Prozess", &["w1"]),
            t("2", "a", "ger", "Prozess", &["w1"]),
            t("3", "a", "ger", "Prozess", &["w2"]),
            t("4", "a", "ger", "Process", &["w1"]),
            t("5", "a", "ger", "Process", &["w1", "w3"]),
        ];
        let a = agreement(&records, Rule::NormalisedTitle, "all_links", |_| true);
        assert_eq!(a.records, 4, "record with two links is not evaluated");
        assert_eq!(a.predicted_pairs, 3);
        assert_eq!(a.reference_pairs, 3);
        assert_eq!(a.agreeing_pairs, 1);
        assert_eq!(a.precision, Some(0.3333));
        assert_eq!(a.missed_pairs.reference_broader_than_original_title, 2);
        let d = disagreements(&records, Rule::NormalisedTitle, 10);
        assert_eq!(d.iter().filter(|d| d.kind == "split").count(), 1);
        assert_eq!(d.iter().filter(|d| d.kind == "merge").count(), 1);
    }

    #[test]
    fn missed_pairs_are_attributed_to_their_first_difference() {
        let mut records = vec![
            t("1", "a", "grc", "Odyssea", &["w"]),
            t("2", "a", "grc", "Odusseia", &["w"]),
            t("3", "b", "grc", "Odyssea", &["w"]),
            t("4", "a", "lat", "Odyssea", &["w"]),
            t("5", "c", "eng", "Goblet of fire", &["hp"]),
            t("6", "c", "eng", "Chamber of secrets", &["hp"]),
        ];
        for r in &mut records[..4] {
            r.uniform_title = Some("Odyssea".into());
        }
        for r in &mut records[4..] {
            r.uniform_title = Some("Harry Potter".into());
        }
        let a = agreement(&records, Rule::NormalisedTitle, "all_links", |_| true);
        assert_eq!(a.missed_pairs.different_creator, 3);
        assert_eq!(a.missed_pairs.different_original_language, 2);
        assert_eq!(a.missed_pairs.title_variant, 1);
        assert_eq!(a.missed_pairs.reference_broader_than_original_title, 1);
        assert_eq!(a.reference_pairs, 7);
        assert_eq!(a.agreeing_pairs, 0);
        assert_eq!(a.recall_same_level, Some(0.0));
    }

    #[test]
    fn records_without_evidence_are_not_clustered() {
        let mut r = t("1", "a", "ger", "Prozess", &[]);
        r.creator = None;
        assert!(r.key(PRIMARY).is_none());
        let mut r = t("2", "a", "ger", "Prozess", &[]);
        r.original_language = None;
        assert!(r.key(PRIMARY).is_none());
        assert!(r.key(Rule::NormalisedTitleAnyLanguage).is_some());
    }
}
