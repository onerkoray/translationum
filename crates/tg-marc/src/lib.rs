use std::collections::BTreeMap;
use std::io::BufRead;

use anyhow::{Context, Result, anyhow, bail, ensure};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Marc21,
    Unimarc,
}

#[derive(Debug, Deserialize)]
struct Mapping {
    version: String,
    publication_title_tag: String,
    language_tag: String,
    original_language: String,
    intermediate_language: String,
    title_tags: Vec<String>,
    name_tags: Vec<String>,
    authority_codes: Vec<String>,
    work_authority_codes: Vec<String>,
    uniform_title_language: String,
    authority_link_note: Option<String>,
    role_code: String,
    translator: String,
    fixed_target_language: Option<FixedField>,
    /// Subfield of the language field holding the target language.
    target_language_subfield: Option<String>,
    publication_year: Option<YearField>,
    /// Linking field naming the original (UNIMARC 454 "translation of",
    /// MARC 21 765 "original language entry").
    original_title: Option<LinkTitle>,
    /// Name fields of primary responsibility (authors), as opposed to
    /// contributors such as translators.
    #[serde(default)]
    creator_tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct LinkTitle {
    tag: String,
    title: String,
    part: Option<String>,
}

/// Where the first publication year is: a fixed control field (MARC21 008)
/// or a positional subfield (UNIMARC 100 $a).
#[derive(Debug, Deserialize)]
struct YearField {
    tag: String,
    code: Option<String>,
    start: usize,
    end: usize,
}

#[derive(Debug, Deserialize)]
struct FixedField {
    tag: String,
    start: usize,
    end: usize,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coverage {
    pub records: u64,
    pub with_record_id: u64,
    pub marked_translation: u64,
    pub with_original_language_field: u64,
    pub with_usable_original_language: u64,
    pub with_intermediate_language: u64,
    pub with_uniform_title: u64,
    pub with_translator_role: u64,
    pub with_name_authority_id: u64,
    pub with_translator_authority_id: u64,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub all_records: Coverage,
    pub translation_candidates: Coverage,
    /// Distributions over records that name a usable original language
    /// different from their target language.
    #[serde(default)]
    pub translations: Translations,
}

impl Profile {
    /// Adds another profile (e.g. another package of the same dump).
    pub fn merge(&mut self, other: &Profile) {
        self.all_records.merge(&other.all_records);
        self.translation_candidates
            .merge(&other.translation_candidates);
        self.translations.merge(&other.translations);
    }
}

/// Language and time distributions of directly coded translations.
///
/// A record counts when its language field names a usable original
/// language (MARC21 041 $h, UNIMARC 101 $c; first value) that differs from
/// its target language (MARC21 008/35-37, else 041 $a; UNIMARC 101 $a).
/// Years come from MARC21 008/07-10 or UNIMARC 100 $a/9-12 and are kept
/// only when they are four digits between 1450 and 2100.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Translations {
    pub records: u64,
    pub without_target_language: u64,
    pub without_year: u64,
    pub with_intermediate_language: u64,
    pub with_translator_role: u64,
    pub with_translator_authority_id: u64,
    pub by_original_language: BTreeMap<String, u64>,
    pub by_target_language: BTreeMap<String, u64>,
    /// `original>target`
    pub by_pair: BTreeMap<String, u64>,
    /// `original>intermediate>target`
    pub by_relay: BTreeMap<String, u64>,
    pub by_decade: BTreeMap<String, u64>,
    /// decade → original language → records
    pub by_decade_original: BTreeMap<String, BTreeMap<String, u64>>,
    /// decade → `original>target` → records (only records with both)
    #[serde(default)]
    pub by_decade_pair: BTreeMap<String, BTreeMap<String, u64>>,
    /// All bibliographic records with a usable year, by decade: the
    /// denominator that separates a real trend from a cataloguing practice.
    #[serde(default)]
    pub catalogue_by_decade: BTreeMap<String, u64>,
}

fn add_counts(into: &mut BTreeMap<String, u64>, from: &BTreeMap<String, u64>) {
    for (k, v) in from {
        *into.entry(k.clone()).or_default() += v;
    }
}

impl Translations {
    pub fn merge(&mut self, o: &Translations) {
        self.records += o.records;
        self.without_target_language += o.without_target_language;
        self.without_year += o.without_year;
        self.with_intermediate_language += o.with_intermediate_language;
        self.with_translator_role += o.with_translator_role;
        self.with_translator_authority_id += o.with_translator_authority_id;
        add_counts(&mut self.by_original_language, &o.by_original_language);
        add_counts(&mut self.by_target_language, &o.by_target_language);
        add_counts(&mut self.by_pair, &o.by_pair);
        add_counts(&mut self.by_relay, &o.by_relay);
        add_counts(&mut self.by_decade, &o.by_decade);
        for (decade, langs) in &o.by_decade_original {
            add_counts(
                self.by_decade_original.entry(decade.clone()).or_default(),
                langs,
            );
        }
        add_counts(&mut self.catalogue_by_decade, &o.catalogue_by_decade);
        for (decade, pairs) in &o.by_decade_pair {
            add_counts(
                self.by_decade_pair.entry(decade.clone()).or_default(),
                pairs,
            );
        }
    }

    fn count(&mut self, record: &Record) {
        if let Some(y) = record.year {
            *self
                .catalogue_by_decade
                .entry(format!("{}0s", y / 10))
                .or_default() += 1;
        }
        let Some(original) = record.original_language.as_deref() else {
            return;
        };
        let target = record
            .target_language
            .as_deref()
            .filter(|t| usable_language(t));
        if target == Some(original) {
            return;
        }
        self.records += 1;
        *self
            .by_original_language
            .entry(original.to_owned())
            .or_default() += 1;
        match target {
            Some(t) => {
                *self.by_target_language.entry(t.to_owned()).or_default() += 1;
                *self.by_pair.entry(format!("{original}>{t}")).or_default() += 1;
                if let Some(via) = record.intermediate_language.as_deref() {
                    *self
                        .by_relay
                        .entry(format!("{original}>{via}>{t}"))
                        .or_default() += 1;
                }
            }
            None => self.without_target_language += 1,
        }
        self.with_intermediate_language += u64::from(record.intermediate);
        self.with_translator_role += u64::from(record.translator);
        self.with_translator_authority_id += u64::from(record.translator_authority);
        match record.year {
            Some(y) => {
                let decade = format!("{}0s", y / 10);
                *self.by_decade.entry(decade.clone()).or_default() += 1;
                if let Some(t) = target {
                    *self
                        .by_decade_pair
                        .entry(decade.clone())
                        .or_default()
                        .entry(format!("{original}>{t}"))
                        .or_default() += 1;
                }
                *self
                    .by_decade_original
                    .entry(decade)
                    .or_default()
                    .entry(original.to_owned())
                    .or_default() += 1;
            }
            None => self.without_year += 1,
        }
    }
}

/// A directly encoded catalogue statement and its location within the record.
#[derive(Debug, Serialize, Deserialize)]
pub struct Observation {
    pub kind: ObservationKind,
    pub value: String,
    pub tag: String,
    pub field_ordinal: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subfield: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subfield_ordinal: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indicator: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixed_range: Option<[usize; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationKind {
    PublicationTitle,
    PublicationSubtitle,
    ResponsibilityStatement,
    MaterialDesignation,
    CatalogueNote,
    UniformTitleQualifier,
    UniformTitle,
    UniformTitleLanguage,
    WorkAuthorityId,
    AuthorityLinkNote,
    TargetLanguage,
    OriginalLanguage,
    IntermediateLanguage,
    TranslationIndicator,
    TranslatorRole,
    TranslatorNamePart,
    NameAuthorityId,
    /// Authority ID on a name field of primary responsibility (author).
    CreatorAuthorityId,
    /// Title of the original, from the translation linking field.
    OriginalTitle,
    /// Part or volume of the original named in the linking field.
    OriginalTitlePart,
}

/// Evidence from one record, with its position in the selected input.
#[derive(Debug, Serialize)]
pub struct RecordEvidence<'a> {
    pub record_ordinal: u64,
    pub record_id: Option<String>,
    pub translation_candidate: bool,
    pub mapping_version: &'a str,
    pub observations: Vec<Observation>,
}

type EvidenceSink<'a> = dyn FnMut(RecordEvidence<'_>) -> Result<()> + 'a;

#[derive(Default)]
struct Record {
    depth: usize,
    bibliographic_field_seen: bool,
    non_bibliographic: bool,
    record_id: Option<String>,
    fields: u64,
    evidence: Vec<Observation>,
    marked: bool,
    original_field: bool,
    original: bool,
    intermediate: bool,
    title: bool,
    translator: bool,
    authority: bool,
    translator_authority: bool,
    original_language: Option<String>,
    intermediate_language: Option<String>,
    /// From the fixed field when present (it wins), else the language field.
    target_language: Option<String>,
    target_from_fixed: bool,
    year: Option<u16>,
}

#[derive(Default)]
struct Field {
    tag: String,
    translated: bool,
    ordinal: u64,
    parts: Vec<(String, String)>,
}

impl Field {
    fn values<'a>(&'a self, code: &'a str) -> impl Iterator<Item = &'a str> {
        self.parts
            .iter()
            .filter(move |(key, _)| key == code)
            .map(|(_, text)| text.trim())
    }
}

impl Field {
    fn into_evidence(self, mapping: &Mapping) -> Vec<Observation> {
        use ObservationKind as Kind;

        let Self {
            tag,
            translated,
            ordinal,
            parts,
        } = self;
        let language = tag == mapping.language_tag;
        let name = mapping.name_tags.contains(&tag);
        let uniform_title = mapping.title_tags.contains(&tag);
        let translator = name
            && parts.iter().any(|(code, value)| {
                code == &mapping.role_code && value.trim() == mapping.translator
            });
        let mut out = Vec::new();
        if language && translated {
            out.push(Observation {
                kind: Kind::TranslationIndicator,
                value: "1".into(),
                tag: tag.clone(),
                field_ordinal: ordinal,
                subfield: None,
                subfield_ordinal: None,
                indicator: Some(1),
                fixed_range: None,
            });
        }
        for (index, (code, value)) in parts.into_iter().enumerate() {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            let kind = if language && code == "a" {
                Kind::TargetLanguage
            } else if language && code == mapping.original_language {
                Kind::OriginalLanguage
            } else if language && code == mapping.intermediate_language {
                Kind::IntermediateLanguage
            } else if code == "a" && tag == mapping.publication_title_tag {
                Kind::PublicationTitle
            } else if code == "a" && uniform_title {
                Kind::UniformTitle
            } else if uniform_title && mapping.work_authority_codes.contains(&code) {
                Kind::WorkAuthorityId
            } else if uniform_title && code == mapping.uniform_title_language {
                Kind::UniformTitleLanguage
            } else if uniform_title && mapping.authority_link_note.as_deref() == Some(code.as_str())
            {
                Kind::AuthorityLinkNote
            } else if let Some(link) = mapping.original_title.as_ref().filter(|l| l.tag == tag)
                && (code == link.title || link.part.as_deref() == Some(code.as_str()))
            {
                if code == link.title {
                    Kind::OriginalTitle
                } else {
                    Kind::OriginalTitlePart
                }
            } else if name
                && mapping.authority_codes.contains(&code)
                && mapping.creator_tags.contains(&tag)
            {
                Kind::CreatorAuthorityId
            } else if name && mapping.authority_codes.contains(&code) {
                Kind::NameAuthorityId
            } else if translator && code == mapping.role_code && value == mapping.translator {
                Kind::TranslatorRole
            } else if translator && matches!(code.as_str(), "a" | "b") {
                Kind::TranslatorNamePart
            } else {
                match (
                    mapping.publication_title_tag.as_str(),
                    tag.as_str(),
                    code.as_str(),
                ) {
                    ("200", "200", "e") | ("245", "245", "b") => Kind::PublicationSubtitle,
                    ("200", "200", "f" | "g") | ("245", "245", "c") => {
                        Kind::ResponsibilityStatement
                    }
                    ("200", "200", "b") | ("245", "336", "a" | "b") => Kind::MaterialDesignation,
                    ("200", "300" | "327", "a") | ("245", "500" | "505", "a") => {
                        Kind::CatalogueNote
                    }
                    ("200", "500", "n") => Kind::UniformTitleQualifier,
                    _ => continue,
                }
            };
            out.push(Observation {
                kind,
                value: value.to_owned(),
                tag: tag.clone(),
                field_ordinal: ordinal,
                subfield: Some(code),
                subfield_ordinal: Some(index as u64 + 1),
                indicator: None,
                fixed_range: None,
            });
        }
        out
    }
}

/// Recognizes a specific three-letter language code shape for coverage.
pub fn usable_language(value: &str) -> bool {
    value.len() == 3
        && value.bytes().all(|b| b.is_ascii_lowercase())
        && !matches!(value, "und" | "mul" | "zxx" | "mis")
}

impl Record {
    fn observe(&mut self, field: Field, mapping: &Mapping, collect: bool) {
        if field.tag == mapping.language_tag {
            self.marked |= field.translated;
            self.original_field |= field
                .values(&mapping.original_language)
                .any(|v| !v.is_empty());
            self.original |= field
                .values(&mapping.original_language)
                .any(usable_language);
            self.intermediate |= field
                .values(&mapping.intermediate_language)
                .any(usable_language);
            if self.original_language.is_none() {
                self.original_language = field
                    .values(&mapping.original_language)
                    .find(|v| usable_language(v))
                    .map(str::to_owned);
            }
            if self.intermediate_language.is_none() {
                self.intermediate_language = field
                    .values(&mapping.intermediate_language)
                    .find(|v| usable_language(v))
                    .map(str::to_owned);
            }
            if !self.target_from_fixed
                && self.target_language.is_none()
                && let Some(code) = &mapping.target_language_subfield
            {
                self.target_language = field
                    .values(code)
                    .find(|v| usable_language(v))
                    .map(str::to_owned);
            }
        }
        if let Some(year) = &mapping.publication_year
            && year.code.is_some()
            && field.tag == year.tag
            && self.year.is_none()
        {
            let code = year.code.as_deref().unwrap_or_default();
            self.year = field
                .parts
                .iter()
                .filter(|(c, _)| c == code)
                .find_map(|(_, v)| parse_year(v, year));
        }
        if mapping.title_tags.contains(&field.tag) {
            self.title |= field.values("a").any(|v| !v.is_empty());
        }
        if mapping.name_tags.contains(&field.tag) {
            let role = field
                .values(&mapping.role_code)
                .any(|v| v == mapping.translator);
            let authority = mapping
                .authority_codes
                .iter()
                .any(|code| field.values(code).any(|v| !v.is_empty()));
            self.translator |= role;
            self.authority |= authority;
            self.translator_authority |= role && authority;
        }
        if collect {
            self.evidence.extend(field.into_evidence(mapping));
        }
    }

    fn candidate(&self) -> bool {
        self.marked || self.original || self.intermediate || self.translator
    }
}

fn parse_year(value: &str, field: &YearField) -> Option<u16> {
    let raw = value.get(field.start..field.end)?;
    if raw.len() != 4 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse().ok().filter(|y| (1450..=2100).contains(y))
}

impl Record {
    /// A control field (`001`, `008`, …) from either syntax.
    fn control(&mut self, tag: &str, value: &str, mapping: &Mapping) -> Result<()> {
        if tag == "001" {
            let value = value.trim();
            if !value.is_empty() {
                ensure!(
                    self.record_id.as_deref().is_none_or(|id| id == value),
                    "conflicting 001 record identifiers"
                );
                self.record_id.get_or_insert_with(|| value.to_owned());
            }
            return Ok(());
        }
        if let Some(fixed) = &mapping.fixed_target_language
            && fixed.tag == tag
            && let Some(raw) = value.get(fixed.start..fixed.end)
            && !raw.trim().is_empty()
        {
            if usable_language(raw) {
                self.target_language = Some(raw.to_owned());
                self.target_from_fixed = true;
            }
            self.evidence.push(Observation {
                kind: ObservationKind::TargetLanguage,
                value: raw.to_owned(),
                tag: tag.to_owned(),
                field_ordinal: self.fields,
                subfield: None,
                subfield_ordinal: None,
                indicator: None,
                fixed_range: Some([fixed.start, fixed.end]),
            });
        }
        if let Some(year) = &mapping.publication_year
            && year.code.is_none()
            && year.tag == tag
        {
            self.year = parse_year(value, year);
        }
        Ok(())
    }
}

impl Coverage {
    pub fn merge(&mut self, o: &Coverage) {
        self.records += o.records;
        self.with_record_id += o.with_record_id;
        self.marked_translation += o.marked_translation;
        self.with_original_language_field += o.with_original_language_field;
        self.with_usable_original_language += o.with_usable_original_language;
        self.with_intermediate_language += o.with_intermediate_language;
        self.with_uniform_title += o.with_uniform_title;
        self.with_translator_role += o.with_translator_role;
        self.with_name_authority_id += o.with_name_authority_id;
        self.with_translator_authority_id += o.with_translator_authority_id;
    }

    fn count(&mut self, record: &Record) {
        self.records += 1;
        self.with_record_id += u64::from(record.record_id.is_some());
        self.marked_translation += u64::from(record.marked);
        self.with_original_language_field += u64::from(record.original_field);
        self.with_usable_original_language += u64::from(record.original);
        self.with_intermediate_language += u64::from(record.intermediate);
        self.with_uniform_title += u64::from(record.title);
        self.with_translator_role += u64::from(record.translator);
        self.with_name_authority_id += u64::from(record.authority);
        self.with_translator_authority_id += u64::from(record.translator_authority);
    }
}

fn finish(
    record: Record,
    mapping: &Mapping,
    result: &mut Profile,
    evidence_sink: &mut Option<&mut EvidenceSink<'_>>,
) -> Result<()> {
    result.all_records.count(&record);
    let translation_candidate = record.candidate();
    if translation_candidate {
        result.translation_candidates.count(&record);
    }
    result.translations.count(&record);
    if let Some(sink) = evidence_sink {
        sink(RecordEvidence {
            record_ordinal: result.all_records.records,
            record_id: record.record_id,
            translation_candidate,
            mapping_version: &mapping.version,
            observations: record.evidence,
        })?;
    }
    Ok(())
}

fn attr(element: &BytesStart<'_>, key: &str) -> Result<String> {
    for attribute in element.attributes() {
        let attribute = attribute?;
        if attribute.key.as_ref() == key {
            return Ok(attribute
                .normalized_value(XmlVersion::Implicit1_0)?
                .into_owned());
        }
    }
    Ok(String::new())
}

fn mapping(format: Format) -> Result<Mapping> {
    Ok(serde_json::from_str(match format {
        Format::Marc21 => include_str!("../mappings/marc21.json"),
        Format::Unimarc => include_str!("../mappings/unimarc.json"),
    })?)
}

/// Record syntax of an input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Syntax {
    /// MARCXML, MarcXchange or SRU XML.
    Xml,
    /// ISO 2709 binary records (`.mrc`), as in bulk dumps.
    Iso2709,
}

impl Syntax {
    /// Guesses the syntax from the first bytes of a decompressed input:
    /// ISO 2709 starts with the five-digit record length.
    pub fn sniff(head: &[u8]) -> Syntax {
        let start = head
            .iter()
            .position(|b| !b.is_ascii_whitespace())
            .unwrap_or(0);
        if head.len() >= start + 5 && head[start..start + 5].iter().all(u8::is_ascii_digit) {
            Syntax::Iso2709
        } else {
            Syntax::Xml
        }
    }
}

/// Profiles input in either syntax.
pub fn profile_syntax(input: impl BufRead, format: Format, syntax: Syntax) -> Result<Profile> {
    profile_limited(input, format, syntax, None)
}

/// Profiles at most `limit` bibliographic records (a reproducible prefix
/// of a dump, e.g. to compare two exports of the same records).
pub fn profile_limited(
    input: impl BufRead,
    format: Format,
    syntax: Syntax,
    limit: Option<u64>,
) -> Result<Profile> {
    match syntax {
        Syntax::Xml => scan(input, format, None, limit),
        Syntax::Iso2709 => scan_iso2709(input, format, None, limit),
    }
}

/// Streams record evidence from input in either syntax.
pub fn extract_syntax(
    input: impl BufRead,
    format: Format,
    syntax: Syntax,
    mut on_record: impl FnMut(RecordEvidence<'_>) -> Result<()>,
) -> Result<Profile> {
    match syntax {
        Syntax::Xml => scan(input, format, Some(&mut on_record), None),
        Syntax::Iso2709 => scan_iso2709(input, format, Some(&mut on_record), None),
    }
}

const FIELD_TERMINATOR: u8 = 0x1e;
const SUBFIELD_DELIMITER: u8 = 0x1f;
const RECORD_TERMINATOR: u8 = 0x1d;

/// Streams ISO 2709 records. Each record is read whole (its length is in
/// the leader), its directory is validated against the record bounds, and
/// fields feed the same observation logic as the XML reader. Leader/06
/// `z`, `u`, `v`, `x` and `y` (authority and holdings) are skipped.
fn scan_iso2709(
    mut input: impl BufRead,
    format: Format,
    mut evidence_sink: Option<&mut EvidenceSink<'_>>,
    limit: Option<u64>,
) -> Result<Profile> {
    let mapping = mapping(format)?;
    let mut result = Profile::default();
    let mut buf = Vec::with_capacity(1 << 16);
    let mut offset: u64 = 0;
    loop {
        // Skip newlines some exporters put between records.
        let head = input.fill_buf()?;
        if head.is_empty() {
            break;
        }
        if head[0] == b'\n' || head[0] == b'\r' {
            input.consume(1);
            offset += 1;
            continue;
        }
        let mut len_bytes = [0u8; 5];
        input
            .read_exact(&mut len_bytes)
            .with_context(|| format!("truncated record at byte {offset}"))?;
        let len: usize = std::str::from_utf8(&len_bytes)
            .ok()
            .and_then(|s| s.parse().ok())
            .filter(|&n| n >= 25)
            .ok_or_else(|| anyhow!("invalid ISO 2709 record length at byte {offset}"))?;
        buf.clear();
        buf.extend_from_slice(&len_bytes);
        buf.resize(len, 0);
        input
            .read_exact(&mut buf[5..])
            .with_context(|| format!("truncated record at byte {offset}"))?;
        parse_iso2709(&buf, &mapping, &mut result, &mut evidence_sink)
            .with_context(|| format!("invalid ISO 2709 record at byte {offset}"))?;
        offset += len as u64;
        if limit.is_some_and(|l| result.all_records.records >= l) {
            break;
        }
    }
    ensure!(
        result.all_records.records > 0,
        "input contains no MARC bibliographic records"
    );
    Ok(result)
}

fn parse_iso2709(
    rec: &[u8],
    mapping: &Mapping,
    result: &mut Profile,
    evidence_sink: &mut Option<&mut EvidenceSink<'_>>,
) -> Result<()> {
    ensure!(
        rec.last() == Some(&RECORD_TERMINATOR),
        "missing record terminator"
    );
    let leader = &rec[..24];
    if matches!(leader[6], b'z' | b'u' | b'v' | b'x' | b'y') {
        return Ok(());
    }
    let base: usize = std::str::from_utf8(&leader[12..17])
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .filter(|&b| b > 24 && b <= rec.len())
        .ok_or_else(|| anyhow!("invalid base address"))?;
    let directory = &rec[24..base - 1];
    ensure!(
        directory.len().is_multiple_of(12),
        "directory is not a multiple of 12 bytes"
    );
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let mut record = Record {
        bibliographic_field_seen: true,
        ..Default::default()
    };
    let collect = evidence_sink.is_some();
    for entry in directory.chunks_exact(12) {
        let tag = std::str::from_utf8(&entry[..3]).map_err(|_| anyhow!("non-ASCII tag"))?;
        let flen: usize = std::str::from_utf8(&entry[3..7])
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| anyhow!("bad field length"))?;
        let start: usize = std::str::from_utf8(&entry[7..12])
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| anyhow!("bad field start"))?;
        let from = base + start;
        let to = from + flen;
        ensure!(
            to <= rec.len() && flen > 0,
            "field {tag} outside the record"
        );
        let mut data = &rec[from..to];
        if data.last() == Some(&FIELD_TERMINATOR) {
            data = &data[..data.len() - 1];
        }
        record.fields += 1;
        if tag.starts_with("00") {
            record.control(tag, &text(data), mapping)?;
            continue;
        }
        if data.len() < 2 {
            continue;
        }
        let mut field = Field {
            tag: tag.to_owned(),
            translated: data[0] == b'1',
            ordinal: record.fields,
            parts: Vec::new(),
        };
        for part in data[2..].split(|&b| b == SUBFIELD_DELIMITER).skip(1) {
            if let Some((&code, value)) = part.split_first() {
                field.parts.push(((code as char).to_string(), text(value)));
            }
        }
        record.observe(field, mapping, collect);
    }
    finish(record, mapping, result, evidence_sink)
}

/// Profiles MARCXML or MarcXchange, including XML records embedded in SRU.
pub fn profile(input: impl BufRead, format: Format) -> Result<Profile> {
    scan(input, format, None, None)
}

/// Streams each record with its field evidence and returns aggregate coverage.
pub fn extract(
    input: impl BufRead,
    format: Format,
    mut on_record: impl FnMut(RecordEvidence<'_>) -> Result<()>,
) -> Result<Profile> {
    scan(input, format, Some(&mut on_record), None)
}

fn scan(
    input: impl BufRead,
    format: Format,
    mut evidence_sink: Option<&mut EvidenceSink<'_>>,
    limit: Option<u64>,
) -> Result<Profile> {
    let mapping = mapping(format)?;
    let mut reader = Reader::from_reader(input);
    reader.config_mut().expand_empty_elements = true;
    let mut buffer = Vec::new();
    let mut result = Profile::default();
    let mut depth = 0;
    let mut records = Vec::<Record>::new();
    let mut field = None::<Field>;
    let mut capture = None::<(usize, String, String)>;

    loop {
        let event = reader
            .read_event_into(&mut buffer)
            .with_context(|| format!("invalid XML near byte {}", reader.error_position()))?;
        match event {
            Event::Start(element) => {
                depth += 1;
                let local = element.local_name();
                if local.as_ref() == "record" {
                    ensure!(
                        field.is_none() && capture.is_none(),
                        "nested record inside a MARC field"
                    );
                    let record_type = attr(&element, "type")?;
                    records.push(Record {
                        depth,
                        non_bibliographic: !record_type.is_empty()
                            && !record_type.eq_ignore_ascii_case("bibliographic"),
                        ..Default::default()
                    });
                } else if let Some(record) = records.last_mut() {
                    match (depth - record.depth, local.as_ref()) {
                        (1, "leader" | "controlfield" | "datafield") => {
                            record.bibliographic_field_seen = true;
                            match local.as_ref() {
                                "datafield" => {
                                    record.fields += 1;
                                    field = Some(Field {
                                        ordinal: record.fields,
                                        tag: attr(&element, "tag")?,
                                        translated: attr(&element, "ind1")? == "1",
                                        ..Default::default()
                                    });
                                }
                                "controlfield" => {
                                    record.fields += 1;
                                    let tag = attr(&element, "tag")?;
                                    if tag == "001"
                                        || mapping
                                            .fixed_target_language
                                            .as_ref()
                                            .is_some_and(|f| f.tag == tag)
                                        || mapping
                                            .publication_year
                                            .as_ref()
                                            .is_some_and(|y| y.tag == tag)
                                    {
                                        capture = Some((depth, tag, String::new()));
                                    }
                                }
                                _ => {}
                            }
                        }
                        (2, "subfield") if field.is_some() => {
                            capture = Some((depth, attr(&element, "code")?, String::new()));
                        }
                        _ => {}
                    }
                }
            }
            Event::Text(text) => {
                if let Some((_, _, value)) = &mut capture {
                    value.push_str(&text);
                }
            }
            Event::CData(text) => {
                if let Some((_, _, value)) = &mut capture {
                    value.push_str(&text);
                }
            }
            Event::GeneralRef(reference) => {
                if let Some((_, _, value)) = &mut capture {
                    if let Some(ch) = reference.resolve_char_ref()? {
                        value.push(ch);
                    } else {
                        let name: &str = &reference;
                        value.push_str(
                            quick_xml::escape::resolve_xml_entity(name)
                                .ok_or_else(|| anyhow!("unsupported XML entity &{name};"))?,
                        );
                    }
                }
            }
            Event::End(element) => {
                if capture
                    .as_ref()
                    .is_some_and(|(start, _, _)| *start == depth)
                    && let Some((_, code, value)) = capture.take()
                {
                    if let Some(field) = &mut field {
                        field.parts.push((code, value));
                    } else if let Some(record) = records.last_mut() {
                        record.control(&code, &value, &mapping)?;
                    }
                }
                if let Some(record) = records.last_mut()
                    && depth == record.depth + 1
                    && element.local_name().as_ref() == "datafield"
                    && let Some(field) = field.take()
                {
                    record.observe(field, &mapping, evidence_sink.is_some());
                }
                if records.last().is_some_and(|record| record.depth == depth)
                    && let Some(record) = records.pop()
                    && record.bibliographic_field_seen
                    && !record.non_bibliographic
                {
                    finish(record, &mapping, &mut result, &mut evidence_sink)?;
                    if limit.is_some_and(|l| result.all_records.records >= l) {
                        return Ok(result);
                    }
                }
                depth -= 1;
            }
            Event::DocType(_) => bail!("XML document types are unsupported"),
            Event::Eof => {
                ensure!(depth == 0, "truncated XML document");
                break;
            }
            _ => {}
        }
        buffer.clear();
    }
    ensure!(
        result.all_records.records > 0,
        "input contains no MARC bibliographic records"
    );
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marc21_counts_records_and_authority_only_on_translator_field() {
        let xml = br#"<collection xmlns:m="http://www.loc.gov/MARC21/slim">
          <m:record><m:controlfield tag="001">123</m:controlfield>
            <m:datafield tag="041" ind1="1"><m:subfield code="h">tur</m:subfield><m:subfield code="k">fre</m:subfield></m:datafield>
            <m:datafield tag="240"><m:subfield code="a"><![CDATA[Snow]]></m:subfield></m:datafield>
            <m:datafield tag="700"><m:subfield code="4">tr&#108;</m:subfield></m:datafield>
            <m:datafield tag="100"><m:subfield code="0">(DE-588)123</m:subfield></m:datafield>
          </m:record>
          <m:record><m:datafield tag="041" ind1="0"><m:subfield code="h">und</m:subfield></m:datafield></m:record>
        </collection>"#;
        let p = profile(xml.as_slice(), Format::Marc21).expect("MARC21");
        assert_eq!(p.all_records.records, 2);
        assert_eq!(p.all_records.with_original_language_field, 2);
        assert_eq!(p.all_records.with_usable_original_language, 1);
        assert_eq!(p.translation_candidates.records, 1);
        assert_eq!(p.translation_candidates.with_record_id, 1);
        assert_eq!(p.translation_candidates.with_intermediate_language, 1);
        assert_eq!(p.translation_candidates.with_uniform_title, 1);
        assert_eq!(p.translation_candidates.with_translator_role, 1);
        assert_eq!(p.translation_candidates.with_name_authority_id, 1);
        assert_eq!(p.translation_candidates.with_translator_authority_id, 0);
    }

    #[test]
    fn unimarc_ignores_sru_wrappers_and_matches_numeric_role() {
        let xml = br#"<searchRetrieveResponse><records><record><recordData>
          <record xmlns="info:lc/xmlns/marcxchange-v1" type="Bibliographic">
            <datafield tag="101" ind1="1"><subfield code="c">rus</subfield></datafield>
            <datafield tag="500"><subfield code="a">Title &amp; subtitle</subfield></datafield>
            <datafield tag="702"><subfield code="3">123</subfield><subfield code="4">730</subfield></datafield>
            <datafield tag="702"><subfield code="4"/></datafield>
          </record></recordData></record></records></searchRetrieveResponse>"#;
        let p = profile(xml.as_slice(), Format::Unimarc).expect("UNIMARC");
        assert_eq!(p.all_records.records, 1);
        assert_eq!(p.all_records.marked_translation, 1);
        assert_eq!(p.all_records.with_uniform_title, 1);
        assert_eq!(p.all_records.with_translator_authority_id, 1);
    }

    #[test]
    fn evidence_retains_repeated_fields_and_distinguishes_uniform_title() {
        let xml = br#"<collection>
          <record type="Authority"><controlfield tag="001">ignored</controlfield></record>
          <record type="Bibliographic">
            <controlfield tag="001">bnf-1</controlfield>
            <datafield tag="101" ind1="1">
              <subfield code="a">fre</subfield><subfield code="c">tur</subfield>
              <subfield code="c">und</subfield>
            </datafield>
            <datafield tag="200">
              <subfield code="a">Published title</subfield><subfield code="b">Moving images</subfield>
              <subfield code="e">Subtitle</subfield><subfield code="g">Adapted by an editor</subfield>
            </datafield>
            <datafield tag="500"><subfield code="a">Uniform title</subfield><subfield code="n">film</subfield></datafield>
            <datafield tag="300"><subfield code="a">Based on the novel</subfield></datafield>
            <datafield tag="454"><subfield code="t">&#152;Der &#156;Prozess</subfield><subfield code="h">Band 2</subfield></datafield>
            <datafield tag="700"><subfield code="3">author-1</subfield><subfield code="a">Author</subfield></datafield>
            <datafield tag="702">
              <subfield code="3">authority-1</subfield>
              <subfield code="a">Translator</subfield><subfield code="4">730</subfield>
            </datafield>
            <datafield tag="702"><subfield code="3">authority-2</subfield></datafield>
          </record>
          <record><datafield tag="200"><subfield code="a">No catalogue ID</subfield></datafield></record>
        </collection>"#;
        let mut lines = Vec::new();
        let coverage = extract(xml.as_slice(), Format::Unimarc, |record| {
            lines.push(serde_json::to_value(record)?);
            Ok(())
        })
        .expect("extraction");

        assert_eq!(coverage.all_records.records, 2);
        assert_eq!(lines[0]["record_ordinal"], 1);
        assert_eq!(lines[0]["record_id"], "bnf-1");
        assert_eq!(lines[0]["mapping_version"], "unimarc-xml/4");
        assert_eq!(lines[1]["record_ordinal"], 2);
        assert!(lines[1]["record_id"].is_null());

        let fields = lines[0]["observations"].as_array().expect("observations");
        let find = |value: &str| {
            fields
                .iter()
                .find(|field| field["value"] == value)
                .expect("value")
        };
        assert_eq!(find("1")["indicator"], 1);
        assert_eq!(find("tur")["subfield_ordinal"], 2);
        assert_eq!(find("und")["subfield_ordinal"], 3);
        assert_eq!(find("Uniform title")["kind"], "uniform_title");
        assert_eq!(find("Moving images")["kind"], "material_designation");
        assert_eq!(find("Subtitle")["kind"], "publication_subtitle");
        assert_eq!(
            find("Adapted by an editor")["kind"],
            "responsibility_statement"
        );
        assert_eq!(find("Adapted by an editor")["subfield_ordinal"], 4);
        assert_eq!(find("film")["kind"], "uniform_title_qualifier");
        assert_eq!(find("Based on the novel")["kind"], "catalogue_note");
        assert_eq!(find("\u{98}Der \u{9c}Prozess")["kind"], "original_title");
        assert_eq!(find("Band 2")["kind"], "original_title_part");
        assert_eq!(find("author-1")["kind"], "creator_authority_id");
        assert_eq!(find("authority-1")["kind"], "name_authority_id");
        assert_eq!(
            find("authority-1")["field_ordinal"],
            find("730")["field_ordinal"]
        );
        assert_ne!(
            find("authority-2")["field_ordinal"],
            find("730")["field_ordinal"]
        );
    }

    #[test]
    fn retains_both_fixed_field_and_subfield_language_evidence() {
        let xml = format!(
            r#"<record><controlfield tag="008">{}ger  </controlfield>
          <datafield tag="041"><subfield code="a">fre</subfield></datafield>
          <datafield tag="245"><subfield code="c">Kafka; translated by a contributor</subfield></datafield>
          <datafield tag="336"><subfield code="b">txt</subfield></datafield>
          <datafield tag="505"><subfield code="a">Includes two stories</subfield></datafield>
          </record>"#,
            " ".repeat(35)
        );
        extract(xml.as_bytes(), Format::Marc21, |record| {
            assert_eq!(record.observations.len(), 5);
            assert_eq!(
                record.observations[2].kind,
                ObservationKind::ResponsibilityStatement
            );
            assert_eq!(
                record.observations[3].kind,
                ObservationKind::MaterialDesignation
            );
            assert_eq!(record.observations[4].kind, ObservationKind::CatalogueNote);
            let fixed = &record.observations[0];
            assert_eq!(fixed.value, "ger");
            assert_eq!(fixed.fixed_range, Some([35, 38]));
            assert_eq!(fixed.field_ordinal, 1);
            assert_eq!(record.observations[1].value, "fre");
            assert_eq!(record.observations[1].field_ordinal, 2);
            Ok(())
        })
        .expect("extraction");
    }

    #[test]
    fn rejects_truncated_or_non_marc_input() {
        assert!(
            profile(
                b"<collection><record><leader>test</leader>".as_slice(),
                Format::Marc21
            )
            .is_err()
        );
        assert!(profile(b"<nothing/>".as_slice(), Format::Marc21).is_err());
        assert!(profile(b"<!DOCTYPE record><record/>".as_slice(), Format::Marc21).is_err());
    }

    /// Builds an ISO 2709 record from `(tag, field data)` pairs; data fields
    /// are given as `ind1 ind2 (0x1f code value)*`.
    fn iso(record_type: u8, fields: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut directory = Vec::new();
        let mut data = Vec::new();
        for (tag, body) in fields {
            let start = data.len();
            data.extend_from_slice(body);
            data.push(FIELD_TERMINATOR);
            directory.extend_from_slice(format!("{tag}{:04}{start:05}", body.len() + 1).as_bytes());
        }
        directory.push(FIELD_TERMINATOR);
        let base = 24 + directory.len();
        let len = base + data.len() + 1;
        let mut out = format!("{len:05}n{}a a22{base:05}   4500", record_type as char).into_bytes();
        out.truncate(24);
        out.extend_from_slice(&directory);
        out.extend_from_slice(&data);
        out.push(RECORD_TERMINATOR);
        out
    }

    fn sub(ind1: u8, parts: &[(char, &str)]) -> Vec<u8> {
        let mut v = vec![ind1, b' '];
        for (c, val) in parts {
            v.push(SUBFIELD_DELIMITER);
            v.push(*c as u8);
            v.extend_from_slice(val.as_bytes());
        }
        v
    }

    fn f008(year: &str, lang: &str) -> Vec<u8> {
        format!("{:<35}{lang} d", format!("200101s{year}    gw")).into_bytes()
    }

    #[test]
    fn iso2709_matches_the_xml_reader_and_builds_distributions() {
        let mut dump = Vec::new();
        dump.extend(iso(
            b'a',
            &[
                ("001", b"1001".to_vec()),
                ("008", f008("1987", "ger")),
                ("041", sub(b'1', &[('a', "ger"), ('h', "tur")])),
                (
                    "700",
                    sub(
                        b'1',
                        &[('a', "Translator, A."), ('0', "(DE-588)1"), ('4', "trl")],
                    ),
                ),
            ],
        ));
        dump.push(b'\n'); // some exporters separate records
        dump.extend(iso(
            b'a',
            &[
                ("001", b"1002".to_vec()),
                ("008", f008("2003", "ger")),
                (
                    "041",
                    sub(b'1', &[('a', "ger"), ('h', "jpn"), ('k', "eng")]),
                ),
            ],
        ));
        // Same original and target language: not a translation.
        dump.extend(iso(
            b'a',
            &[
                ("001", b"1003".to_vec()),
                ("008", f008("2003", "ger")),
                ("041", sub(b'0', &[('h', "ger")])),
            ],
        ));
        // Authority record: skipped entirely.
        dump.extend(iso(b'z', &[("001", b"x".to_vec())]));
        // Unknown year ("19uu").
        dump.extend(iso(
            b'a',
            &[
                ("001", b"1004".to_vec()),
                ("008", f008("19uu", "ger")),
                ("041", sub(b'1', &[('h', "fre")])),
            ],
        ));
        assert_eq!(Syntax::sniff(&dump), Syntax::Iso2709);

        let p = profile_syntax(dump.as_slice(), Format::Marc21, Syntax::Iso2709).expect("iso");
        assert_eq!(p.all_records.records, 4);
        assert_eq!(p.all_records.with_translator_authority_id, 1);
        let t = &p.translations;
        assert_eq!(t.records, 3);
        // 008/35-37 supplies the target even where 041 $a is absent.
        assert_eq!(t.by_target_language.get("ger"), Some(&3));
        assert_eq!(t.without_target_language, 0);
        assert_eq!(t.by_pair.get("tur>ger"), Some(&1));
        assert_eq!(t.by_relay.get("jpn>eng>ger"), Some(&1));
        assert_eq!(t.by_decade.get("1980s"), Some(&1));
        assert_eq!(t.without_year, 1);
        assert_eq!(t.by_decade_original["2000s"]["jpn"], 1);
        assert_eq!(t.by_decade_pair["1980s"]["tur>ger"], 1);
        // Denominator: every dated record, translation or not (1003 is not).
        assert_eq!(t.catalogue_by_decade.get("2000s"), Some(&2));
        assert_eq!(t.with_translator_authority_id, 1);

        let mut ids = Vec::new();
        extract_syntax(dump.as_slice(), Format::Marc21, Syntax::Iso2709, |r| {
            ids.push(r.record_id.clone());
            Ok(())
        })
        .expect("evidence");
        assert_eq!(
            ids,
            [
                Some("1001".into()),
                Some("1002".into()),
                Some("1003".into()),
                Some("1004".into())
            ]
        );
    }

    #[test]
    fn iso2709_rejects_corrupt_records() {
        let good = iso(b'a', &[("001", b"1".to_vec())]);
        let mut truncated = good.clone();
        truncated.truncate(good.len() - 3);
        assert!(profile_syntax(truncated.as_slice(), Format::Marc21, Syntax::Iso2709).is_err());
        let mut bad_dir = good.clone();
        bad_dir[27] = b'9'; // field length beyond the record
        assert!(profile_syntax(bad_dir.as_slice(), Format::Marc21, Syntax::Iso2709).is_err());
        assert_eq!(Syntax::sniff(b"  <collection>"), Syntax::Xml);
    }

    #[test]
    fn unimarc_year_comes_from_100_a() {
        let xml = br#"<collection><record type="Bibliographic">
            <datafield tag="100"><subfield code="a">20010203d1956    m  y0frey50      ba</subfield></datafield>
            <datafield tag="101" ind1="1"><subfield code="a">fre</subfield><subfield code="c">rus</subfield></datafield>
        </record></collection>"#;
        let p = profile(xml.as_slice(), Format::Unimarc).expect("unimarc");
        assert_eq!(p.translations.by_pair.get("rus>fre"), Some(&1));
        assert_eq!(p.translations.by_decade.get("1950s"), Some(&1));
    }
}
