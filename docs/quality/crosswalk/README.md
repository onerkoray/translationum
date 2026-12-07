# BnF × DNB: candidate work groups in two catalogues

**<!-- claim:crosswalk.groups -->13 046<!-- /claim --> candidate work groups** include <!-- claim:crosswalk.bnf-joined -->28 654<!-- /claim --> BnF and <!-- claim:crosswalk.dnb-joined -->29 027<!-- /claim --> DNB
translation records join. The two catalogues share no record or authority
identifiers, so the join runs through a person key and the original title.
Where both catalogues know the author's ISNI, it agrees in 3 601 of 3 725
joined works (96.7 %). The 124 others were the same person in every case
reviewed so far: ISNI holds two records for that person.

| | |
|---|---|
| metrics | [metrics.json](metrics.json) (`translationum.crosswalk_metrics/1`) |
| review sample | [crosswalk-sample.md](crosswalk-sample.md): 60 joined works picked by SHA-256 of the key, with links to both catalogues |
| ISNI conflicts | [isni-conflicts.md](isni-conflicts.md): all 124 |
| most joined | [joined-top.csv](joined-top.csv): 500 works ranked by the smaller side |
| reproduce | `scripts/crosswalk/run.sh work/ <BnF UNIMARC files>` |

## Inputs

* **BnF**: the 474 106 translation records of Phase 1, unchanged.
* **DNB**: the full title dump of 13 October 2026, five files and 40.1
  million records, under CC0. Of these, 1 009 208 are translation candidates.
  All five SHA-256 digests match the DNB's published checksums.
* **GND**: the person authority dump of the same date (6 707 519 persons).

The dumps were streamed through 64 MB range requests and never stored whole.

## Method

1. **Person key.** BnF authorities and GND numbers never meet, and ISNI is
   too sparse to bridge them: the GND records one for 75 165 persons. Both
   sides therefore get the same key, built from the authority's own name
   heading: the consonant skeleton of the surname, the forename's initial and
   the year of birth. The BnF heading *Tolstoj, Lev Nikolaevič, 1828-1910*
   and the GND heading for the same person (GND 11864291X) both give
   `tlst|l|1828`, and so would *Tolstoï, Léon*. Authorities without a year
   of birth get no key.
2. **Title key.** The candidate rule of Phase 1: normalised full original
   title, romanisation folded for non-Latin originals, an unmarked leading
   article dropped. The DNB records the original title of a translation as
   its uniform title (240 `$a`); the BnF as 454 `$t`.
3. **Join.** Same person key, same original language, same title key.

## Coverage

| | BnF | DNB |
|---|---:|---:|
| translation records | 474 106 | 1 009 208 |
| with an author authority | 434 020 (91.5 %) | 726 447 (72.0 %) |
| with a person key | 264 974 (55.9 %) | 510 402 (50.6 %) |
| with an original title | 304 094 (64.1 %) | 199 399 (19.8 %) |
| **joinable** (both) | 186 306 (39.3 %) | 140 170 (13.9 %) |
| joined | 28 654 (6.0 %) | 29 027 (2.9 %) |

The DNB's original title is the binding constraint: one translation record
in five carries one, nearly all of them recent (Phase 0 found DNB coding
close to zero before the 1990s). Among the 9 781 authors joinable on both
sides, 47.4 % of the smaller side's works find their title on the other
side. The rest are works only one library acquired, and titles written in
different forms.

## Checks

* **ISNI agreement.** 3 725 joined works have an ISNI on both sides; 3 601
  agree. The 25 conflicts reviewed so far (L. M. Montgomery, H. P. Lovecraft,
  Mark Twain, P. D. James, Curzio Malaparte …) are each one person with two
  ISNI records. So the conflicts measure duplication in ISNI, not errors of
  the person key.
* **Catalogue pre-review.** The original titles and creator headings in the
  linked records support all 60 sampled work joins in the
  [AI-assisted review](crosswalk-sample.md). The corpus-wide counts measure
  join coverage and ISNI agreement. A human review and a shared reference
  would support an independent precision estimate.

## What the join shows

The DNB catalogues translations published in Germany in *any* direction. A
joined work therefore gathers French translations (BnF) with German and
other translations (DNB) of the same original: *Die Blechtrommel* joins 8
BnF records and 15 DNB records, *Pride and prejudice* 23 and 40, *Meitantei
Conan* 38 and 14. English originals make up 288 of the 500 most joined works,
German 148 and Japanese 17.
