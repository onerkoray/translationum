# Translationum: architecture (draft 0)

*Working name.* A living successor to UNESCO's Index Translationum: a graph of
who translated what, from which language into which, when, and through which
intermediary language, built automatically from open national-library
catalogues.

## 1. Principles

1. **Provenance first.** Nothing is stored as a bare fact. Every statement is
   an *observation* extracted from one source record, with the record id, the
   field it came from and the dump it was read from.
2. **Entities are derived, decisions are kept.** Persons and works are
   clusters computed from observations. Rebuilding from scratch must give the
   same clusters, except where a human decision (a merge or a split) says
   otherwise. Decisions are stored separately and survive every rebuild.
3. **Every number is reproducible.** A release is a pipeline run over pinned
   dumps (URL, retrieval date, SHA-256). Releases get a DOI.
4. **Measure before you build.** Each source has a quality profile: how often
   it fills the source-language field, original title, translator role and
   authority ids. A source is admitted only when its profile is known.

## 2. Model (LRM-inspired, deliberately smaller)

```
person ──(author_of)──▶ work ◀──(translation_of)── edition ──(translated_by)──▶ person
                          ▲                           │
                          └──(via, optional)──────────┘   relay translation
```

| Entity | Meaning | Identity |
|---|---|---|
| `work` | An original text in its original language | cluster of observations |
| `edition` | One published translation (a catalogue record) | source record id |
| `person` | Author, translator, editor | ISNI / GND / VIAF / Wikidata, else cluster |
| `language` | ISO 639-3 | code |
| `source` | A catalogue (DNB, BnF, NKP, …) | code |

Relay translation ("from Russian via French") is a first-class edge, because
measuring it was one of Index Translationum's unanswered questions.

## 3. Pipeline

```
fetch ─▶ parse ─▶ observe ─▶ resolve ─▶ publish
 dumps    MARC21   rows in     clusters   Parquet + DuckDB-WASM site
 pinned   UNIMARC  PostgreSQL  + decisions + Zenodo DOI
```

* **fetch**: download bulk dumps, record URL / date / SHA-256 in `dump`.
* **parse**: streaming MARC21-XML (DNB, NKP) and UNIMARC (BnF) readers.
  Field mapping per source lives in versioned mapping files, not code.
* **observe**: one row per extracted statement (`observation`), typed.
* **resolve**:
  * persons: authority ids first (exact), crosswalked through Wikidata
    (ISNI ↔ GND ↔ VIAF); remaining names clustered within an author's works.
  * works: blocking on (author cluster, source language), then similarity on
    normalised original title; BnF work authorities are used as gold links
    where present (validated in Phase 0 with Pamuk's *Kar*).
  * every merge carries a score and a rule name, so the rules can be audited.
* **publish**: deterministic export to Parquet, a static site querying it with
  DuckDB-WASM (the geceatlasi pattern), and a Zenodo deposit.

## 4. Storage

PostgreSQL is the working store (constraints, recursive CTEs for relay
chains, partial indexes for the resolver). DuckDB/Parquet is the published
artefact. No graph database: the graph is small enough (≈10⁷ editions) for
SQL, and SQL keeps the release reproducible. See `schema/001_init.sql`.

## 5. Tooling

* The Rust workspace starts with `tg-marc` and `tg-cli` for the
  [catalogue coverage pilot](docs/quality/README.md). The profiler reads
  streaming XML, uses versioned field mappings and hashes the input bytes.
  `tg-resolve` produces candidate groups for review from a completed observation
  export. It scopes the first rule to catalogue authority references and keeps
  conflicting fields visible. Persistent ingestion, human decisions and publication
  follow in later phases.
* trueup verifies that a rebuilt database equals the previous release except
  where the changelog says it should — the two projects test each other.

## 6. Licences

DNB data is CC0; BnF data is Licence Ouverte (attribution with source and
retrieval date); NKP dumps are CC0. The release licence (CC BY 4.0 with
per-source attribution is the working assumption) is confirmed in Phase 0.
