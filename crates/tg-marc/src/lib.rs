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
}

#[derive(Debug, Deserialize)]
struct FixedField {
    tag: String,
    start: usize,
    end: usize,
}

#[derive(Debug, Default, Serialize)]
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

#[derive(Debug, Default, Serialize)]
pub struct Profile {
    pub all_records: Coverage,
    pub translation_candidates: Coverage,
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

impl Coverage {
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

/// Profiles MARCXML or MarcXchange, including XML records embedded in SRU.
pub fn profile(input: impl BufRead, format: Format) -> Result<Profile> {
    scan(input, format, None)
}

/// Streams each record with its field evidence and returns aggregate coverage.
pub fn extract(
    input: impl BufRead,
    format: Format,
    mut on_record: impl FnMut(RecordEvidence<'_>) -> Result<()>,
) -> Result<Profile> {
    scan(input, format, Some(&mut on_record))
}

fn scan(
    input: impl BufRead,
    format: Format,
    mut evidence_sink: Option<&mut EvidenceSink<'_>>,
) -> Result<Profile> {
    let mapping: Mapping = serde_json::from_str(match format {
        Format::Marc21 => include_str!("../mappings/marc21.json"),
        Format::Unimarc => include_str!("../mappings/unimarc.json"),
    })?;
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
                                        || evidence_sink.is_some()
                                            && mapping
                                                .fixed_target_language
                                                .as_ref()
                                                .is_some_and(|fixed| fixed.tag == tag)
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
                        if code == "001" {
                            let value = value.trim();
                            if !value.is_empty() {
                                ensure!(
                                    record.record_id.as_deref().is_none_or(|id| id == value),
                                    "conflicting 001 record identifiers"
                                );
                                record.record_id.get_or_insert_with(|| value.to_owned());
                            }
                        } else if let Some(fixed) = &mapping.fixed_target_language
                            && let Some(raw) = value.get(fixed.start..fixed.end)
                            && !raw.trim().is_empty()
                        {
                            record.evidence.push(Observation {
                                kind: ObservationKind::TargetLanguage,
                                value: raw.to_owned(),
                                tag: code,
                                field_ordinal: record.fields,
                                subfield: None,
                                subfield_ordinal: None,
                                indicator: None,
                                fixed_range: Some([fixed.start, fixed.end]),
                            });
                        }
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
                    result.all_records.count(&record);
                    let translation_candidate = record.candidate();
                    if translation_candidate {
                        result.translation_candidates.count(&record);
                    }
                    if let Some(sink) = &mut evidence_sink {
                        sink(RecordEvidence {
                            record_ordinal: result.all_records.records,
                            record_id: record.record_id,
                            translation_candidate,
                            mapping_version: &mapping.version,
                            observations: record.evidence,
                        })?;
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
        assert_eq!(lines[0]["mapping_version"], "unimarc-xml/3");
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
}
