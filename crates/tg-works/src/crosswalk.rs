//! Join two catalogues' translations of the same work.
//!
//! The catalogues share no record identifiers, and their author authorities
//! differ (BnF authority numbers, GND numbers). Each side's bridge maps its
//! authority to a person key built the same way on both sides: the
//! consonant skeleton of the surname, the first letter of the forename and
//! the year of birth ("Tolstoj, Lev, 1828-1910" and "Tolstoï, Léon, 1828-1910"
//! give `tlst|l|1828`). ISNI would be the better key, but the GND records one
//! for few persons (75 165 of 6.7 million), so it serves as the check: where
//! both sides know the ISNI of a joined author, the two must agree.
//!
//! Two translations meet when their person keys, original languages and
//! candidate title keys (romanisation folded, unmarked leading article
//! dropped) agree.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::BufRead;

use anyhow::{Context, Result};
use serde::Serialize;

use crate::{Rule, Translation, display_title};

pub const SCHEMA: &str = "translationum.crosswalk/1";
const RULE: Rule = Rule::CandidateFullTitle;

/// Catalogue author authority → person key, and the ISNI when known.
#[derive(Debug, Default)]
pub struct Bridge(HashMap<String, (String, Option<String>)>);

impl Bridge {
    /// `authority<TAB>person key[<TAB>ISNI]` per line.
    pub fn read(input: impl BufRead) -> Result<Self> {
        let mut map = HashMap::new();
        for (n, line) in input.lines().enumerate() {
            let line = line.with_context(|| format!("read bridge line {}", n + 1))?;
            let mut cols = line.split('\t').map(str::trim);
            if let (Some(id), Some(person)) = (cols.next(), cols.next())
                && !person.is_empty()
            {
                let isni = cols.next().filter(|v| v.len() == 16).map(str::to_owned);
                map.insert(id.to_owned(), (person.to_owned(), isni));
            }
        }
        Ok(Self(map))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn person(&self, creator: &str) -> Option<&str> {
        self.0.get(creator).map(|(p, _)| p.as_str())
    }

    fn isni(&self, creator: &str) -> Option<&str> {
        self.0.get(creator).and_then(|(_, i)| i.as_deref())
    }
}

/// One side of the join.
pub struct Side<'a> {
    pub name: &'static str,
    pub translations: &'a [Translation],
    pub bridge: &'a Bridge,
}

#[derive(Debug, Default, Serialize)]
pub struct SideCoverage {
    pub translations: u64,
    pub with_creator_authority: u64,
    pub with_person_key: u64,
    pub with_title_key: u64,
    /// Person key and title key: the records that can join at all.
    pub joinable: u64,
    pub joined: u64,
}

#[derive(Debug, Serialize)]
pub struct JoinedWork {
    pub schema: &'static str,
    pub person: String,
    /// ISNI per side, where the catalogue records one.
    pub isni: BTreeMap<&'static str, BTreeSet<String>>,
    pub original_language: String,
    pub title_key: String,
    /// Catalogued original titles, per side.
    pub titles: BTreeMap<&'static str, BTreeMap<String, usize>>,
    pub records: BTreeMap<&'static str, usize>,
    pub target_languages: BTreeMap<String, usize>,
    pub creators: BTreeMap<&'static str, BTreeSet<String>>,
    pub sample_records: BTreeMap<&'static str, Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct Metrics {
    pub schema: &'static str,
    pub rule: Rule,
    pub coverage: BTreeMap<&'static str, SideCoverage>,
    pub bridge_entries: BTreeMap<&'static str, usize>,
    pub works: BTreeMap<&'static str, usize>,
    pub joined_works: usize,
    /// Persons with joinable translations on both sides.
    pub shared_authors: usize,
    /// Joined works whose authors have an ISNI on both sides: agreeing and
    /// conflicting. A conflict is two people under one person key.
    pub isni_check: IsniCheck,
    /// For shared authors and original languages: works of the smaller side
    /// that found their title on the other side.
    pub shared_author_title_agreement: Option<f64>,
    pub caveat: &'static str,
}

#[derive(Debug, Default, Serialize)]
pub struct IsniCheck {
    pub joined_works_with_isni_on_both_sides: usize,
    pub agree: usize,
    pub conflict: usize,
}

pub const CAVEAT: &str = "No common reference exists for the two catalogues, so the join is measured by \
coverage and agreement, not precision; the review sample is for human judgement. Works whose two \
catalogues give the original title in different forms (a German uniform title on one side) do not join.";

fn key(t: &Translation, bridge: &Bridge) -> Option<(String, String, String)> {
    let isni = bridge.person(t.creator.as_deref()?)?;
    let raw = t.key(RULE)?;
    let mut parts = raw.split('\u{1f}');
    let _creator = parts.next()?;
    let language = parts.next()?.to_owned();
    let title = parts.next()?.to_owned();
    Some((isni.to_owned(), language, title))
}

pub fn join(a: &Side<'_>, b: &Side<'_>) -> (Vec<JoinedWork>, Metrics) {
    type Key = (String, String, String);
    let mut groups: BTreeMap<Key, [Vec<&Translation>; 2]> = BTreeMap::new();
    let mut coverage: BTreeMap<&'static str, SideCoverage> = BTreeMap::new();
    for (index, side) in [a, b].into_iter().enumerate() {
        let c = coverage.entry(side.name).or_default();
        for t in side.translations {
            c.translations += 1;
            c.with_creator_authority += u64::from(t.creator.is_some());
            c.with_person_key += u64::from(
                t.creator
                    .as_deref()
                    .and_then(|x| side.bridge.person(x))
                    .is_some(),
            );
            c.with_title_key += u64::from(t.key(RULE).is_some());
            if let Some(k) = key(t, side.bridge) {
                c.joinable += 1;
                groups.entry(k).or_default()[index].push(t);
            }
        }
    }
    let mut works = BTreeMap::new();
    works.insert(a.name, groups.values().filter(|g| !g[0].is_empty()).count());
    works.insert(b.name, groups.values().filter(|g| !g[1].is_empty()).count());
    // Title agreement among authors present on both sides.
    let mut by_author: BTreeMap<(&str, &str), [usize; 2]> = BTreeMap::new();
    let mut matched_author_titles: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for ((isni, language, _), g) in &groups {
        let entry = by_author.entry((isni, language)).or_default();
        entry[0] += usize::from(!g[0].is_empty());
        entry[1] += usize::from(!g[1].is_empty());
        if !g[0].is_empty() && !g[1].is_empty() {
            *matched_author_titles.entry((isni, language)).or_default() += 1;
        }
    }
    let shared: Vec<_> = by_author
        .iter()
        .filter(|(_, n)| n[0] > 0 && n[1] > 0)
        .collect();
    let smaller: usize = shared.iter().map(|(_, n)| n[0].min(n[1])).sum();
    let agreeing: usize = shared
        .iter()
        .map(|(k, _)| matched_author_titles.get(*k).copied().unwrap_or(0))
        .sum();
    let shared_authors = shared
        .iter()
        .map(|((isni, _), _)| *isni)
        .collect::<BTreeSet<_>>()
        .len();

    let mut joined = Vec::new();
    let mut isni_check = IsniCheck::default();
    for ((isni_key, language, title_key), g) in groups {
        if g[0].is_empty() || g[1].is_empty() {
            continue;
        }
        let mut titles = BTreeMap::new();
        let mut records = BTreeMap::new();
        let mut creators = BTreeMap::new();
        let mut sample_records = BTreeMap::new();
        let mut target_languages = BTreeMap::new();
        let mut isni = BTreeMap::new();
        for ((side, bridge), members) in
            [(a.name, a.bridge), (b.name, b.bridge)].into_iter().zip(&g)
        {
            isni.insert(
                side,
                members
                    .iter()
                    .filter_map(|t| bridge.isni(t.creator.as_deref()?).map(str::to_owned))
                    .collect::<BTreeSet<_>>(),
            );
            let mut forms: BTreeMap<String, usize> = BTreeMap::new();
            for t in members {
                *forms
                    .entry(display_title(
                        t.original_title.as_deref().unwrap_or_default(),
                    ))
                    .or_default() += 1;
                if let Some(l) = &t.target_language {
                    *target_languages.entry(l.clone()).or_default() += 1;
                }
            }
            titles.insert(side, forms);
            records.insert(side, members.len());
            creators.insert(
                side,
                members
                    .iter()
                    .filter_map(|t| t.creator.clone())
                    .collect::<BTreeSet<_>>(),
            );
            let mut ids: Vec<String> = members.iter().filter_map(|t| t.record_id.clone()).collect();
            ids.sort();
            ids.truncate(5);
            sample_records.insert(side, ids);
        }
        for side in [a, b] {
            coverage.get_mut(side.name).expect("side").joined += records[side.name] as u64;
        }
        if !isni[a.name].is_empty() && !isni[b.name].is_empty() {
            isni_check.joined_works_with_isni_on_both_sides += 1;
            if isni[a.name].is_disjoint(&isni[b.name]) {
                isni_check.conflict += 1;
            } else {
                isni_check.agree += 1;
            }
        }
        joined.push(JoinedWork {
            schema: SCHEMA,
            person: isni_key,
            isni,
            original_language: language,
            title_key,
            titles,
            records,
            target_languages,
            creators,
            sample_records,
        });
    }
    joined.sort_by(|x, y| {
        let total = |w: &JoinedWork| w.records.values().sum::<usize>();
        total(y)
            .cmp(&total(x))
            .then_with(|| x.title_key.cmp(&y.title_key))
    });
    let metrics = Metrics {
        schema: "translationum.crosswalk_metrics/1",
        rule: RULE,
        bridge_entries: BTreeMap::from([(a.name, a.bridge.len()), (b.name, b.bridge.len())]),
        joined_works: joined.len(),
        works,
        coverage,
        shared_authors,
        isni_check,
        shared_author_title_agreement: (smaller > 0)
            .then(|| (agreeing as f64 / smaller as f64 * 10_000.0).round() / 10_000.0),
        caveat: CAVEAT,
    };
    (joined, metrics)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(id: &str, creator: &str, lang: &str, title: &str, target: &str) -> Translation {
        Translation {
            source: "test".into(),
            record_ordinal: 0,
            record_id: Some(id.into()),
            creator: Some(creator.into()),
            original_language: Some(lang.into()),
            target_language: Some(target.into()),
            original_title: Some(title.into()),
            original_title_part: None,
            publication_title: None,
            uniform_title: None,
            translators: vec![],
            work_authorities: vec![],
            automatic_link: false,
        }
    }

    #[test]
    fn isni_bridges_two_authority_files() {
        let bnf = [
            t("b1", "11926775", "rus", "Voïna i mir", "fre"),
            t("b2", "11926775", "rus", "Anna Karenina", "fre"),
            t("b3", "99", "eng", "Orphan", "fre"),
        ];
        let dnb = [
            t("d1", "(DE-588)118623761", "rus", "Vojna i mir", "ger"),
            t("d2", "(DE-588)118623761", "rus", "Vojna i mir", "ger"),
            t(
                "d3",
                "(DE-588)118623761",
                "rus",
                "Smert' Ivana Il'iča",
                "ger",
            ),
        ];
        let bridge_a =
            Bridge::read("11926775\ttlst|l|1828\t0000000122424494\n99\t\n".as_bytes()).unwrap();
        let bridge_b = Bridge::read("(DE-588)118623761\ttlst|l|1828\n".as_bytes()).unwrap();
        assert_eq!(bridge_a.len(), 1, "an empty person key is no bridge");
        let (joined, metrics) = join(
            &Side {
                name: "bnf",
                translations: &bnf,
                bridge: &bridge_a,
            },
            &Side {
                name: "dnb",
                translations: &dnb,
                bridge: &bridge_b,
            },
        );
        assert_eq!(joined.len(), 1);
        assert_eq!(joined[0].records["bnf"], 1);
        assert_eq!(joined[0].records["dnb"], 2);
        assert_eq!(joined[0].target_languages["ger"], 2);
        assert_eq!(metrics.coverage["bnf"].joinable, 2);
        assert_eq!(metrics.coverage["bnf"].joined, 1);
        assert_eq!(metrics.shared_authors, 1);
        // Tolstoy: BnF has 2 works, DNB 2; 1 joins.
        assert_eq!(metrics.shared_author_title_agreement, Some(0.5));
        assert_eq!(metrics.isni_check.joined_works_with_isni_on_both_sides, 0);
        assert_eq!(joined[0].isni["bnf"].len(), 1);
    }
}
