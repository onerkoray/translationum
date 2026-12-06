# Bulk export profiles

Phase 0 asks one question before any graph is built: **how much translation
evidence do the national catalogues actually encode, across their whole
holdings, not in a hand-picked sample?** This directory answers it for full
bulk exports, file by file, with every number traceable to a published
checksum.

| catalogue | file | records | findings | data |
|---|---|---:|---|---|
| Deutsche Nationalbibliothek (DNB) | all title data, dump of 2026-10-13, MARC 21 ISO 2709, 5 packages | 40 100 473 | [dnb-20261013.md](dnb/dnb-20261013.md) | [summary](dnb/dnb-20261013-summary.json), [packages](dnb/packages/), [CSV](dnb/csv/) |
| Bibliothèque nationale de France (BnF) | *Bibliographie nationale française – Livres*, cumulative file of 2026-01-14, UNIMARC ISO 2709 UTF-8, 28 files | 2 780 793 | [bnf-livres-2025.md](bnf/bnf-livres-2025.md) | [summary](bnf/bnf-livres-2025-summary.json), [files](bnf/livres-2025/), [CSV](bnf/csv/) |

The pages are also charted, in Turkish, in the [translation flows view](../../../web/flows.html).

## Findings

| | DNB (all title data) | BnF (national bibliography, books) |
|---|---:|---:|
| records | 40 100 473 | 2 780 793 |
| coded translations (usable original ≠ target language) | 794 927 (2.0 %) | 433 736 (15.6 %) |
| … of dated records, 1970s → 2000s | 0.2 % → 4.0 % | 10.1 % → 18.8 % |
| translation flag set (041 / 101 first indicator) | never | 16.2 % of records |
| intermediate language coded | never | 0.9 % of translations |
| translator role on a coded translation | 35.3 % | 57.7 % |
| translator authority ID on a coded translation | 28.1 % | 57.7 % |
| uniform title on a translation candidate | 24.4 % | 5.0 % |
| original languages / language pairs seen | 199 / 1 545 | 253 / 787 |

1. **The BnF codes translations; the DNB mostly does not.** One BnF book
   record in six names its original language, and every BnF translator role
   comes with an authority ID. In the DNB, coded translations are 2 % of all
   records and practically absent before the 1990s (0.2 % of dated records
   in the 1970s, 0.5 % in the 1980s). A DNB-based graph before 1990 would
   measure cataloguing practice, not translation.
2. **The catalogues are complementary, not redundant.** The DNB carries the
   work-level signal the BnF lacks: a uniform title on 24 % of its
   translation candidates against 5 % in the BnF. The BnF carries the
   person-level signal: translator authority IDs on 58 % of translations
   against 28 %. Matching works across catalogues will lean on DNB uniform
   titles; resolving translators will lean on BnF authorities.
3. **Relay translation is barely coded.** The DNB never codes an
   intermediate language; the BnF does for 0.9 % of translations, most often
   Japanese, German, Chinese, Italian and Tibetan via English. Detecting relay
   translation (a Phase 4 goal) will need evidence other than the language
   field.
4. **A finding the denominators make visible:** Japanese grew from 0.2 % of
   coded translations into French in the 1960s to 17.3 % in the 2020s, and
   from 0.4 % to 9.3 % of those catalogued by the DNB between the 1990s and
   the 2020s. In the BnF the share of English stayed between 57 % and 62 %
   throughout, and the share of coded translations among all dated records
   is stable since the 1990s (16–19 %), so the rise is not a coding
   artefact there.
5. **Both catalogues collect translations *out of* their language too.** The
   DNB collects German works translated abroad (German is the original
   language of 33 % of its coded translations: `ger → eng` 40 052,
   `ger → fre` 24 291, `ger → spa` 22 707), the French national bibliography
   records French works translated in France (`fre → eng` 10 531).

### Phase 0 decision

* **BnF: go.** Coverage and identifiers are sufficient for the Phase 1 pilot
  from 1970 on.
* **DNB: go for 1990 onwards, as the second source of Phase 2.** Before 1990
  its coded evidence is too thin to support any claim about translation
  flows.
* **Both:** counts are records (editions), not works. Every comparison
  between periods should be read against the decade denominators published
  with each profile.

## How a profile is produced

1. **Download** each package from the publisher (DNB:
   `https://data.dnb.de/DNB/`, CC0 1.0) and compare its SHA-256 with the
   publisher's checksum file.
2. **Profile** it with the Rust CLI, which reads ISO 2709 or MARC XML,
   gzip-compressed or not, hashes the bytes while it reads them and refuses
   the result if the hash differs from `--expect-sha256`. The report
   (`translationum.coverage/2`) records the URL, retrieval date, syntax and
   input SHA-256.
3. **Merge** the package reports with `translationum-summary`, which refuses
   mixed sources or a package counted twice, and renders the findings page.

`scripts/profile-dnb-bulk.sh <dump date> <work dir>` does all three for the
DNB. For the BnF, which offers its files through an interactive transfer
page and publishes no checksums, `scripts/profile-bnf-bulk.py <year> <work
dir>` drives that page anonymously the way a browser does, records the
SHA-256 of every file it profiles, and merges the reports. Downloading the
28 BnF files twice gave identical checksums. Each BnF year folder is
cumulative (the 2022 file has 2.41 million records, the 2025 file 2.78
million), so only the newest folder is profiled; summing folders would count
records several times. No record content is kept: files are deleted after
profiling, and the reports contain only counts.

### The two readers agree

The ISO 2709 reader is new; the MARC XML reader was used for the SRU
samples. DNB publishes each package in both syntaxes in the same record
order, so the readers can be compared directly: on the first 300 000 records
of package 1, the binary file and the MARC-XML file produce **identical**
profiles, distributions included.

## What is counted

The coverage columns follow [the sample methodology](../README.md): each
record is counted once per signal, signals are read only where they are
directly coded, and a translation candidate is a record with a translation
indicator, a usable original or intermediate language, or a coded
translator role.

The new **coded translations** section counts a record when its language
field names a usable original language (MARC 21 041 `$h`, UNIMARC 101 `$c`;
first value) that differs from its target language (MARC 21 008/35-37, else
041 `$a`; UNIMARC 101 `$a`). It then distributes these records over original
language, target language, language pair, coded relay path
(original → intermediate → target) and decade of publication (MARC 21
008/07-10, UNIMARC 100 `$a`/9-12; four digits between 1450 and 2100).

## How to read the numbers

* **Records are manifestations, not works.** A novel reprinted five times in
  the same translation is five records. Distributions describe what the
  catalogue holds, not how many distinct works were translated; that needs
  the work clustering of Phase 1.
* **A missing code is not a missing translation.** These are lower bounds
  of what is *coded*. A translation catalogued without 041 `$h` is invisible
  here, which is exactly what Phase 0 is meant to measure.
* **Collection scope shapes the pairs.** The DNB collects German-language
  publications, publications from Germany, and translations of German works
  published abroad, so German appears both as a target and as an original
  language. The BnF national bibliography covers what is published or
  distributed in France.
* **Language codes are MARC codes** (`ger`, `fre`, `chi`, …), counted as
  coded, not validated against a registry.
