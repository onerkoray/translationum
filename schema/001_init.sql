-- Translationum working store, schema v1.
-- Layers: provenance (source, dump, record) → observations → derived
-- entities (person, work, edition) → human decisions that override the
-- resolver. Derived tables can be truncated and rebuilt; decisions cannot.

CREATE SCHEMA tg;
SET search_path = tg;

-- ── Reference ────────────────────────────────────────────────────────────

CREATE TABLE language (
  code      char(3) PRIMARY KEY,            -- ISO 639-3
  name_en   text NOT NULL,
  marc_code char(3) UNIQUE                  -- MARC / ISO 639-2/B, if different
);

CREATE TABLE source (
  code         text PRIMARY KEY,             -- 'dnb', 'bnf', 'nkp'
  name         text NOT NULL,
  country      char(2) NOT NULL,
  format       text NOT NULL CHECK (format IN ('marc21-xml', 'unimarc-xml')),
  licence      text NOT NULL,
  attribution  text NOT NULL                 -- text to print on every release
);

-- ── Provenance ───────────────────────────────────────────────────────────

CREATE TABLE dump (
  id           bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  source       text NOT NULL REFERENCES source,
  url          text NOT NULL,
  retrieved_at timestamptz NOT NULL,
  sha256       char(64) NOT NULL UNIQUE,
  records      bigint
);

CREATE TABLE record (
  source     text NOT NULL REFERENCES source,
  record_id  text NOT NULL,                  -- the catalogue's own id
  dump_id    bigint NOT NULL REFERENCES dump,
  raw_sha256 char(64) NOT NULL,              -- detects changes between dumps
  PRIMARY KEY (source, record_id)
);

-- ── Observations: one row per extracted statement ────────────────────────

CREATE TYPE observation_kind AS ENUM (
  'title', 'original_title', 'target_language', 'source_language',
  'relay_language', 'author', 'translator', 'publisher', 'place', 'year',
  'isbn', 'work_authority', 'person_authority', 'genre'
);

CREATE TABLE observation (
  id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  source     text NOT NULL,
  record_id  text NOT NULL,
  kind       observation_kind NOT NULL,
  value      text NOT NULL,
  qualifier  text,                           -- e.g. authority scheme 'isni', 'gnd'
  field      text NOT NULL,                  -- '041$h', '700$4', 'UNI:101$c'
  ordinal    smallint NOT NULL DEFAULT 0,    -- position when repeated
  mapping    text NOT NULL,                  -- mapping file version that produced it
  FOREIGN KEY (source, record_id) REFERENCES record ON DELETE CASCADE
);
CREATE INDEX observation_record ON observation (source, record_id);
CREATE INDEX observation_kind_value ON observation (kind, value);

-- ── Derived entities (rebuildable) ───────────────────────────────────────

CREATE TABLE person (
  id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  name       text NOT NULL,                  -- preferred form
  wikidata   text UNIQUE CHECK (wikidata ~ '^Q[0-9]+$'),
  isni       char(16) UNIQUE,
  gnd        text UNIQUE,
  viaf       text UNIQUE,
  born       smallint,
  died       smallint
);

CREATE TABLE work (
  id               bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  original_title   text NOT NULL,
  title_key        text NOT NULL,            -- normalised for matching
  original_lang    char(3) REFERENCES language,
  first_year       smallint,
  bnf_work_ark     text UNIQUE                -- gold link where BnF provides it
);
CREATE INDEX work_match ON work (original_lang, title_key);

CREATE TABLE work_author (
  work_id   bigint NOT NULL REFERENCES work ON DELETE CASCADE,
  person_id bigint NOT NULL REFERENCES person ON DELETE CASCADE,
  PRIMARY KEY (work_id, person_id)
);

CREATE TABLE edition (
  source        text NOT NULL,
  record_id     text NOT NULL,
  work_id       bigint REFERENCES work ON DELETE SET NULL,   -- NULL = unresolved
  title         text NOT NULL,
  target_lang   char(3) NOT NULL REFERENCES language,
  source_lang   char(3) REFERENCES language,
  relay_lang    char(3) REFERENCES language,                 -- translated via
  year          smallint,
  publisher     text,
  place         text,
  isbn          text,
  match_rule    text,                                        -- which resolver rule linked work_id
  match_score   real CHECK (match_score BETWEEN 0 AND 1),
  PRIMARY KEY (source, record_id),
  FOREIGN KEY (source, record_id) REFERENCES record ON DELETE CASCADE,
  CHECK (relay_lang IS NULL OR relay_lang <> target_lang)
);
CREATE INDEX edition_flow ON edition (source_lang, target_lang, year);
CREATE INDEX edition_work ON edition (work_id);

CREATE TABLE edition_translator (
  source    text NOT NULL,
  record_id text NOT NULL,
  person_id bigint NOT NULL REFERENCES person ON DELETE CASCADE,
  ordinal   smallint NOT NULL DEFAULT 0,
  PRIMARY KEY (source, record_id, person_id),
  FOREIGN KEY (source, record_id) REFERENCES edition ON DELETE CASCADE
);

-- ── Human decisions (never truncated) ────────────────────────────────────

CREATE TABLE decision (
  id         bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  kind       text NOT NULL CHECK (kind IN ('merge_person', 'split_person', 'merge_work', 'split_work', 'link_edition')),
  subject    jsonb NOT NULL,     -- stable identifiers only (record ids, authority ids), never derived ids
  reason     text NOT NULL,
  decided_by text NOT NULL,
  decided_at timestamptz NOT NULL DEFAULT now()
);

-- ── Releases ─────────────────────────────────────────────────────────────

CREATE TABLE release (
  version     text PRIMARY KEY,               -- '2027.1'
  built_at    timestamptz NOT NULL,
  dumps       bigint[] NOT NULL,              -- dump ids included
  doi         text UNIQUE,
  editions    bigint NOT NULL,
  works       bigint NOT NULL,
  persons     bigint NOT NULL
);

-- ── Quality profile per source (Phase 0) ─────────────────────────────────

CREATE VIEW source_quality AS
SELECT r.source,
       count(*)                                                        AS records,
       avg((EXISTS (SELECT 1 FROM observation o WHERE o.source = r.source AND o.record_id = r.record_id
                     AND o.kind = 'source_language'))::int)::numeric(5,4)   AS has_source_lang,
       avg((EXISTS (SELECT 1 FROM observation o WHERE o.source = r.source AND o.record_id = r.record_id
                     AND o.kind = 'original_title'))::int)::numeric(5,4)    AS has_original_title,
       avg((EXISTS (SELECT 1 FROM observation o WHERE o.source = r.source AND o.record_id = r.record_id
                     AND o.kind = 'translator'))::int)::numeric(5,4)        AS has_translator,
       avg((EXISTS (SELECT 1 FROM observation o WHERE o.source = r.source AND o.record_id = r.record_id
                     AND o.kind = 'person_authority'))::int)::numeric(5,4)  AS has_person_authority
FROM record r
GROUP BY r.source;

-- Translation flows between languages per decade.
CREATE VIEW flow AS
SELECT source_lang, target_lang, (year / 10) * 10 AS decade, count(*) AS editions
FROM edition
WHERE source_lang IS NOT NULL AND source_lang <> target_lang
GROUP BY 1, 2, 3;
