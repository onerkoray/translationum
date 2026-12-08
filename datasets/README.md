# Datasets

## `phase1-bnf-translations.csv.gz`

One row per BnF catalogue record grouped by the Phase 1 pilot: 304 101
translations into French forming 207 195 works. The public explorer shows the
same data. [`scripts/site-data.py`](../scripts/site-data.py) writes both from the
pinned BnF 2025 cumulative book files and `works.jsonl`. Its output is
byte-identical from run to run.

| Column | Content |
|---|---|
| `record_id` | BnF record number (`FRBNF…`) |
| `bnf_ark` | the record's ARK; prefix `https://catalogue.bnf.fr/` to open it |
| `author_authority`, `author` | BnF authority number and heading of the author (UNIMARC 700/701) |
| `original_language` | ISO 639-2 code (UNIMARC 101 `$c`) |
| `original_title`, `original_part` | the work's original title as grouped, and the record's 454 `$h` |
| `french_title` | title proper (200 `$a`) |
| `year`, `publisher` | first year and publisher in 210/214 |
| `translator_authorities`, `translators` | 702 entries with role 730, `|`-separated; names without an authority number appear only in `translators` |
| `target_language` | 101 `$a`, almost always `fre` |

**Grouping.** Records are grouped by author authority, original language and
normalised original title. A reviewed sample of 60 groups found 59 correct at
work level ([method and limits](../docs/quality/phase1/README.md)). Records
lacking an original title or author authority are not in the file.

**Licence.** The catalogue metadata comes from the BnF under the
[Licence Ouverte / Open Licence](https://www.bnf.fr/fr/conditions-de-reutilisations-des-donnees-de-la-bnf).
The grouping is Translationum's and is licensed CC BY 4.0. Keep both
attributions; see [DATA-LICENSE.md](../DATA-LICENSE.md).
