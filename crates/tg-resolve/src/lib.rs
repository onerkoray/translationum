use std::collections::{BTreeMap, BTreeSet};
use std::io::BufRead;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tg_marc::{Observation, ObservationKind, usable_language};

const INPUT_SCHEMA: &str = "translationum.observations/1";
const RULE: &str = "catalogue_uniform_title_authority_exact/1";

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum InputLine {
    Record(InputRecord),
    Manifest(Manifest),
}

#[derive(Debug, Deserialize)]
struct InputRecord {
    source: String,
    record_ordinal: u64,
    record_id: Option<String>,
    mapping_version: String,
    translation_candidate: bool,
    observations: Vec<Observation>,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    schema: String,
    source: String,
    format: String,
    source_url: Option<String>,
    retrieved_on: Option<String>,
    input_sha256: String,
    coverage: ManifestCoverage,
}

#[derive(Debug, Deserialize)]
struct ManifestCoverage {
    all_records: ManifestCounts,
}

#[derive(Debug, Deserialize)]
struct ManifestCounts {
    records: u64,
}

#[derive(Debug, Serialize)]
pub struct Review {
    pub schema: &'static str,
    pub rule: &'static str,
    pub provenance: Provenance,
    pub counts: ReviewCounts,
    pub groups: Vec<Group>,
    pub ambiguous_records: Vec<Member>,
}

#[derive(Debug, Serialize)]
pub struct Provenance {
    pub source: String,
    pub source_url: Option<String>,
    pub retrieved_on: Option<String>,
    pub input_sha256: String,
    pub observation_export_sha256: String,
    pub mapping_version: String,
}

#[derive(Debug, Default, Serialize)]
pub struct ReviewCounts {
    pub records: u64,
    pub without_record_id: u64,
    pub without_work_authority: u64,
    pub ambiguous_authorities: u64,
    pub singleton_records: u64,
    pub grouped_records: u64,
    pub groups: u64,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Authority {
    pub subfield: String,
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct Group {
    pub authority: Authority,
    pub conflicting_original_languages: bool,
    pub original_languages: Vec<String>,
    pub members: Vec<Member>,
}

#[derive(Debug, Serialize)]
pub struct Member {
    pub record_id: String,
    pub record_ordinal: u64,
    pub translation_candidate: bool,
    pub evidence: Vec<Observation>,
}

#[derive(Default)]
struct ReviewState {
    source: Option<String>,
    mapping_version: Option<String>,
    record_ids: BTreeSet<String>,
    counts: ReviewCounts,
    candidates: BTreeMap<Authority, Vec<Member>>,
    ambiguous_records: Vec<Member>,
}

impl ReviewState {
    fn add(&mut self, record: InputRecord) -> Result<()> {
        self.counts.records += 1;
        ensure!(
            record.record_ordinal == self.counts.records,
            "expected record position {}, got {}",
            self.counts.records,
            record.record_ordinal
        );
        ensure!(!record.source.trim().is_empty(), "missing catalogue source");
        ensure!(
            self.source.get_or_insert(record.source.clone()) == &record.source,
            "mixed catalogue sources in one export"
        );
        ensure!(
            matches!(
                record.mapping_version.as_str(),
                "marc21-xml/2"
                    | "marc21-xml/3"
                    | "marc21-xml/4"
                    | "unimarc-xml/2"
                    | "unimarc-xml/3"
                    | "unimarc-xml/4"
            ),
            "unsupported mapping {}; regenerate the observations with the current exporter",
            record.mapping_version
        );
        ensure!(
            self.mapping_version
                .get_or_insert(record.mapping_version.clone())
                == &record.mapping_version,
            "mixed mapping versions in one export"
        );

        let Some(id) = record.record_id.filter(|id| !id.trim().is_empty()) else {
            self.counts.without_record_id += 1;
            return Ok(());
        };
        ensure!(
            self.record_ids.insert(id.clone()),
            "duplicate catalogue record ID {id:?}"
        );

        let authorities = record
            .observations
            .iter()
            .filter(|obs| obs.kind == ObservationKind::WorkAuthorityId)
            .map(|obs| authority_key(obs, &record.mapping_version))
            .collect::<Result<BTreeSet<_>>>()?;
        if authorities.is_empty() {
            self.counts.without_work_authority += 1;
            return Ok(());
        }
        let member = Member {
            record_id: id,
            record_ordinal: record.record_ordinal,
            translation_candidate: record.translation_candidate,
            evidence: record.observations,
        };
        if authorities.len() > 1 {
            self.counts.ambiguous_authorities += 1;
            self.ambiguous_records.push(member);
        } else if let Some(authority) = authorities.into_iter().next() {
            self.candidates.entry(authority).or_default().push(member);
        }
        Ok(())
    }

    fn finish(mut self, manifest: Manifest, observation_export_sha256: String) -> Result<Review> {
        ensure!(
            manifest.schema == INPUT_SCHEMA,
            "unsupported observation schema"
        );
        ensure!(self.counts.records > 0, "export has no records");
        ensure!(
            manifest.coverage.all_records.records == self.counts.records,
            "manifest record count differs from input"
        );
        ensure!(
            self.source.as_deref() == Some(manifest.source.as_str()),
            "manifest source mismatch"
        );
        let version = self
            .mapping_version
            .context("export has no mapping version")?;
        ensure!(
            matches!(
                (manifest.format.as_str(), version.as_str()),
                ("marc21", "marc21-xml/2" | "marc21-xml/3" | "marc21-xml/4")
                    | (
                        "unimarc",
                        "unimarc-xml/2" | "unimarc-xml/3" | "unimarc-xml/4"
                    )
            ),
            "manifest format does not match the mapping version"
        );
        ensure!(
            manifest.input_sha256.len() == 64
                && manifest.input_sha256.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid input SHA-256 in manifest"
        );

        let mut groups = Vec::new();
        for (authority, mut members) in self.candidates {
            if members.len() == 1 {
                self.counts.singleton_records += 1;
                continue;
            }
            self.counts.grouped_records += members.len() as u64;
            members.sort_unstable_by(|a, b| a.record_id.cmp(&b.record_id));
            let languages: BTreeSet<_> = members
                .iter()
                .flat_map(|m| &m.evidence)
                .filter(|obs| obs.kind == ObservationKind::OriginalLanguage)
                .map(|obs| obs.value.as_str())
                .filter(|code| usable_language(code))
                .map(str::to_owned)
                .collect();
            groups.push(Group {
                authority,
                conflicting_original_languages: languages.len() > 1,
                original_languages: languages.into_iter().collect(),
                members,
            });
        }
        self.counts.groups = groups.len() as u64;
        self.ambiguous_records
            .sort_unstable_by(|a, b| a.record_id.cmp(&b.record_id));
        Ok(Review {
            schema: "translationum.work-review/1",
            rule: RULE,
            provenance: Provenance {
                source: manifest.source,
                source_url: manifest.source_url,
                retrieved_on: manifest.retrieved_on,
                input_sha256: manifest.input_sha256,
                observation_export_sha256,
                mapping_version: version,
            },
            counts: self.counts,
            groups,
            ambiguous_records: self.ambiguous_records,
        })
    }
}

fn authority_key(observation: &Observation, version: &str) -> Result<Authority> {
    let code = observation
        .subfield
        .as_deref()
        .context("authority ID has no subfield")?;
    ensure!(
        matches!(
            (version, observation.tag.as_str(), code),
            (
                "unimarc-xml/2" | "unimarc-xml/3" | "unimarc-xml/4",
                "500",
                "3"
            ) | (
                "marc21-xml/2" | "marc21-xml/3" | "marc21-xml/4",
                "130" | "240",
                "0" | "1"
            )
        ),
        "authority ID appears in an unsupported MARC field"
    );
    ensure!(
        observation.field_ordinal > 0
            && observation
                .subfield_ordinal
                .is_some_and(|ordinal| ordinal > 0)
            && !observation.value.trim().is_empty(),
        "invalid catalogue authority evidence"
    );
    Ok(Authority {
        subfield: code.to_owned(),
        value: observation.value.clone(),
    })
}

/// Proposes within-catalogue links from one complete observation export.
/// This report does not merge records or assign work identifiers.
pub fn review(mut input: impl BufRead) -> Result<Review> {
    let mut state = ReviewState::default();
    let mut manifest = None;
    let mut hash = Sha256::new();
    let mut line = String::new();
    let mut number = 1;
    while input
        .read_line(&mut line)
        .with_context(|| format!("read line {number}"))?
        > 0
    {
        hash.update(line.as_bytes());
        ensure!(
            manifest.is_none(),
            "unexpected entry after the final manifest"
        );
        match serde_json::from_str(&line)
            .with_context(|| format!("invalid JSONL at line {number}"))?
        {
            InputLine::Record(record) => state.add(record)?,
            InputLine::Manifest(value) => manifest = Some(value),
        }
        number += 1;
        line.clear();
    }
    if let Some(manifest) = manifest {
        state.finish(manifest, hex(&hash.finalize()))
    } else {
        bail!("observation export has no final manifest")
    }
}

/// Lowercase hex of a digest.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn record(ordinal: u64, id: &str, authorities: &[&str], language: &str) -> Value {
        let mut observations: Vec<_> = authorities
            .iter()
            .enumerate()
            .map(|(index, value)| {
                json!({
                    "kind":"work_authority_id", "value":value, "tag":"500", "field_ordinal":index+1,
                    "subfield":"3", "subfield_ordinal":1
                })
            })
            .collect();
        observations.push(json!({
            "kind":"original_language", "value":language, "tag":"101", "field_ordinal":4,
            "subfield":"c", "subfield_ordinal":1
        }));
        json!({
            "type":"record", "source":"BnF", "record_ordinal":ordinal, "record_id":id,
            "mapping_version":"unimarc-xml/2", "translation_candidate":true, "observations":observations
        })
    }

    fn manifest(records: u64) -> Value {
        json!({
            "type":"manifest", "schema":"translationum.observations/1", "source":"BnF", "format":"unimarc",
            "input_sha256":"b".repeat(64), "coverage":{"all_records":{"records":records}}
        })
    }

    fn read(lines: &[Value]) -> Result<Review> {
        let input = lines
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        review(input.as_bytes())
    }

    #[test]
    fn groups_exact_links_and_preserves_conflicting_and_ambiguous_evidence() {
        let report = read(&[
            record(1, "b", &["123"], "tur"),
            record(2, "a", &["123"], "rus"),
            record(3, "ambiguous", &["123", "456"], "tur"),
            record(4, "singleton", &["789"], "und"),
            record(5, "unlinked", &[], "tur"),
            manifest(5),
        ])
        .expect("review");
        assert_eq!(report.counts.groups, 1);
        assert_eq!(report.counts.grouped_records, 2);
        assert_eq!(report.counts.ambiguous_authorities, 1);
        assert_eq!(report.counts.singleton_records, 1);
        assert_eq!(report.counts.without_work_authority, 1);
        assert_eq!(report.groups[0].members[0].record_id, "a");
        assert!(report.groups[0].conflicting_original_languages);
        assert_eq!(report.groups[0].original_languages, ["rus", "tur"]);
        assert_eq!(report.ambiguous_records[0].record_id, "ambiguous");
    }

    #[test]
    fn rejects_incomplete_or_inconsistent_exports() {
        let first = record(1, "a", &["123"], "tur");
        assert!(read(std::slice::from_ref(&first)).is_err());
        assert!(read(&[first.clone(), manifest(2)]).is_err());
        assert!(read(&[first.clone(), manifest(1), manifest(1)]).is_err());
        assert!(read(&[first.clone(), record(2, "a", &["123"], "tur"), manifest(2)]).is_err());
        let mut wrong_source = record(2, "b", &["123"], "tur");
        wrong_source["source"] = json!("Other catalogue");
        assert!(read(&[first, wrong_source, manifest(2)]).is_err());
    }
}
