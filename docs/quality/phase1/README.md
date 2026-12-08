# Phase 1: work clustering pilot (BnF)

Phase 0 showed that the BnF codes translations well enough to build on. Phase 1
asks the next question: **can catalogue records of translations be grouped
into the works they translate, with a rule simple enough to audit, and how
good is that grouping?** This directory answers it for the whole
*Bibliographie nationale française – Livres* (2025 cumulative file, 28 files,
2 780 793 records). The input bytes are the ones profiled in Phase 0: all 28
SHA-256 digests match [`../bulk/bnf/livres-2025/`](../bulk/bnf/livres-2025/).

| | |
|---|---|
| metrics | [bnf/metrics.json](bnf/metrics.json) (`translationum.work_metrics/1`) |
| author listings for review | [Tolstoy](bnf/authors/tolstoy.md), [Dostoevsky](bnf/authors/dostoevsky.md), [Kafka](bnf/authors/kafka.md), [Shakespeare](bnf/authors/shakespeare.md), [Camus](bnf/authors/camus.md), [Murakami](bnf/authors/murakami.md), [Pamuk](bnf/authors/pamuk.md) |
| precision sample | [bnf/precision-sample.md](bnf/precision-sample.md), 60 multi-record works picked by SHA-256 of the key |
| AI-assisted pre-review metrics | [bnf/precision-sample-metrics.json](bnf/precision-sample-metrics.json) |
| largest works | [by records](bnf/top-works-by-records.csv), [by distinct translators](bnf/top-works-by-translators.csv) |
| reproduce | `python3 scripts/phase1-bnf-works.py work/` |

## Rule

Two translation records belong to the same work when they share

1. the **author authority** (UNIMARC 700/701/710/711 `$3`),
2. the **original language** (101 `$c`), and
3. the **normalised original title** (454 `$t`): the non-sorting part between
   U+0098 and U+009C dropped, compatibility-decomposed, diacritics removed,
   lower-cased, punctuation collapsed.

Nothing else: no fuzzy matching, no learned model, no use of the catalogue's
own work links. Every cluster can be explained by three strings.
`translationum-works` computes the clusters; `translationum --observations
--candidates-only` produces its input.

## Evidence available

Of 474 106 translation candidates:

| element | records | share |
|---|---:|---:|
| author authority | 434 020 | 91.5 % |
| usable original language | 451 396 | 95.2 % |
| original title (454 `$t`) | 327 276 | 69.0 % |
| translator authority | 275 943 | 58.2 % |
| catalogue work link (500 `$3`) | 23 826 | 5.0 % |
| … of which noted as automatic | 13 038 | 2.8 % |
| **all three rule inputs** | **304 101** | **64.1 %** |

The original title, not the author or language, is the binding constraint.
The catalogue's own work links cover one translation in twenty: a graph built
on them alone would be a small, unrepresentative sample.

The rule yields **207 195 works**; 50 176 of them have more than one record.

## Agreement with the catalogue's work links

The only reference available is the BnF's own work authority link. It is
**not independent validation**: it covers 5 % of translations, is not a
random sample, and more than half of it was made by the BnF's automatic
matching, which likely uses the same titles. Metrics are therefore reported
on all links and on the **manual** subset; decisions were taken on the
manual subset. Pairwise precision and recall, over records that have both a
cluster key and exactly one link:

| rule | links | records | precision | recall | recall, same level | F1 |
|---|---|---:|---:|---:|---:|---:|
| exact title | manual | 2 596 | 0.987 | 0.653 | 0.847 | 0.786 |
| **normalised full title** (published) | manual | 2 596 | 0.976 | 0.725 | 0.863 | **0.832** |
| normalised main title (subtitle dropped) | manual | 2 596 | 0.965 | 0.728 | 0.864 | 0.830 |
| normalised, any original language | manual | 2 678 | 0.967 | 0.731 | 0.875 | 0.832 |
| exact title | all | 11 408 | 0.994 | 0.556 | 0.702 | 0.713 |
| normalised full title | all | 11 408 | 0.991 | 0.672 | 0.820 | 0.801 |
| normalised main title | all | 11 408 | 0.988 | 0.719 | 0.848 | 0.832 |

*Recall, same level* sets aside missed pairs where **neither** record's
original title is the title of the linked authority, i.e. the link names a
series, collection or broader work than the volume translated.

Three decisions follow from the table:

1. **Normalisation pays.** It lifts manual-link recall from 0.65 to 0.73 for
   a 1-point precision cost, by joining forms such as "*Der* Prozess" and
   "Prozess" or "The Heavenly host" and "The heavenly host".
2. **The subtitle is kept.** Dropping it agrees better with the *automatic*
   links (F1 0.832 vs 0.801), which is what one would expect if those links
   were made the same way, but not with the manual ones, and it merges
   distinct volumes catalogued as "Series : volume" (*What on Earth : water*
   and *What on Earth : wind* became one work). The published rule keeps it.
3. **The language code stays in the key.** Ignoring it gains 0.6 points of
   recall from miscoded records (Kafka's *Amerika* coded as French) but
   would join homonymous titles across languages; it is reported, not used.

## Where the rule and the catalogue disagree

Missed reference pairs under the published rule, manual links:

| first difference | pairs |
|---|---:|
| link at a broader level than either original title | 1 679 |
| different author authority | 866 |
| different original language | 252 |
| title variant (one record uses the authority's title) | 89 |

Most disagreements are **granularity**, in both directions, not matching
errors:

* **The catalogue links volumes to a series.** *The Famous Five*,
  *Harry Potter*, *The Walking Dead*: each volume carries
  its own original title in 454, the link names the series. Manga dominate
  the largest clusters for the same reason: *Hajime no Ippo* is one work of
  135 records because each volume is a record.
* **The catalogue links parts to separate works.** *Divina commedia* (Inferno,
  Purgatorio, Paradiso), Plotinus' *Enneads* (single treatises), Plutarch's
  *Parallel lives* (single lives): 454 names the whole, the link names the
  part. These are the rule's largest "false merges".
* **Transliteration.** Tolstoy's *Vojna i mir* and *Voïna i mir* are two
  clusters (French transcription vs scholarly transliteration); *Odyssea*, *Odusseia*,
  *Odussea* likewise. Normalisation cannot fold these without a
  script-aware table.
* **Relay titles.** *Treasure Island* has one cluster under its English title
  and one under *Ostrov pokladu*, the Czech title: 454 sometimes records the
  intermediate translation's title, not the original's.
* **Catalogue errors.** Two *Anna Karenina* records link to the authority of
  *Voskresenie*; one is catalogued as *Anna Karina*. The reference is not
  ground truth.

## Precision sample

[precision-sample.md](bnf/precision-sample.md) lists 60 multi-record works
chosen deterministically, with **every** member record (159), its volume or
part (454 `$h`) and a link to the BnF catalogue. Each work takes two
verdicts: *work* (same original work; volumes of one series count as one)
and *part* (same volume too).

A first review of the 60 clusters and 157 then-listed records found no
record joined to a different original work. Six clusters join **different
volumes** of one original, and 454 `$h` says so in every case: nos. 11, 16,
22, 31, 41 and 45 (manga and comics volumes, *My little pony* vol. 1 and 3,
Elmore Leonard's *Complete western stories* parts I and III). An earlier
note here counted *Throne of glass* as a series-level merge; it is not: all
six records are editions of volume 1 (`461 $v 1`), retitled by the
publisher.

The part level is now a published rule, `normalised_full_title_and_part`:

| level | works | works spanning several volumes | precision, manual links | recall, manual links |
|---|---:|---:|---:|---:|
| work (454 `$t`) | 207 195 | 2 596 (1.3 %) | 0.976 | 0.725 |
| part (454 `$t` + `$h`) | 220 603 | 0 | 0.976 | 0.697 |

Precision does not change and recall drops at the part level: the BnF's own
work links put volumes of one work under one authority. The work level is
therefore the one that agrees with the catalogue; the part level answers
"which volumes were translated". Record counts overstate editions for
series either way; rank by distinct translators
([top-works-by-translators.csv](bnf/top-works-by-translators.csv)) for
"most translated".

## Romanisation folding (candidate rule)

Titles of Russian, Greek, Japanese, Arabic and other non-Latin originals
reach the BnF as romanisations under competing systems: *Vojna i mir*,
*Voïna i mir* and *Voĭna i mir* are three clusters under the published
rule. The candidate rule `folded_full_title` reduces such titles, for
those original languages only, to a consonant skeleton: French, English
and German digraphs (`tch`, `tsch`, `ch`, `sh`, `zh`, `kh`, `ts`) are mapped
to their scholarly letters, vowels, `y`, `j`, `w` and soft signs are dropped,
roman numerals are kept so that sequels stay apart.

| rule | links | precision | recall | recall, same level | F1 |
|---|---|---:|---:|---:|---:|
| normalised full title (published) | manual | 0.976 | 0.725 | 0.863 | 0.832 |
| folded full title (candidate) | manual | 0.976 | 0.746 | 0.868 | 0.846 |
| normalised full title (published) | manual, romanised languages | 0.959 | 0.723 | 0.885 | 0.824 |
| folded full title (candidate) | manual, romanised languages | 0.961 | 0.760 | 0.892 | 0.848 |

Folding joins 230 clusters and changes nothing outside the 14 romanised
languages.

The candidate rule `candidate_full_title` adds one more step: a leading
article of the original language is dropped when the catalogue did not mark
it as non-sorting (*O meu pé de laranja lima* and *Meu pé de laranja lima*,
by the same author). Many rows of the list look identical because the
catalogue marked the article in some records only; the display drops that
mark. It joins 60 more clusters and leaves every manual-link
metric unchanged: none of the linked records differ only by such an article.

All 290 merges of the candidate rule are listed in
[candidate-review.md](bnf/candidate-review.md) for review; *Vojna i mir* is
no. 36. The candidate rule does not replace the published one until that
review is done, so the precision sample under review does not move.

## Phase 1 status

**Go for BnF translations into French, using the published rule
at work level.** Part-level results remain available for volume questions.
The manual-link reference gives precision 0.98 and same-level recall 0.86.
The AI-assisted [catalogue pre-review](bnf/precision-sample.md) supports
59 of 60 clusters at work level (<!-- claim:phase1.pre-review-work -->98.3<!-- /claim --> %)
and 52 of 60 at part level (<!-- claim:phase1.pre-review-part -->86.7<!-- /claim --> %).
The owner adjudicated all 60 sampled clusters (8 December 2026), all as
pre-reviewed: the sample meets the roadmap's ≥ 95 % exit criterion at work
level. The adjudication was informed by the pre-review, not blind. Human
review of the author listings followed on 9 December 2026: **Phase 1 is closed.**

The [candidate rule pre-review](bnf/candidate-review.md) records provisional
verdicts for all 290 proposed merges, with BnF evidence for distinct works
and unresolved cases. Human adjudication is pending. The published work
rule stays in use.

### Author listings

An AI-assisted pre-review of the seven [author listings](bnf/authors/)
(225 works) read the BnF records behind every row. It found **no row that
joins two different works** (no `split`). It found 56 rows that repeat a work
already listed under another spelling and should be merged: romanisation
variants (*Vojna i mir* / *Voïna i mir*), typing slips (*Anna Karina*),
fuller or older title forms (*The tragedy of Hamlet*), English titles
catalogued as originals, and original-language codes catalogued wrongly. Shakespeare
alone accounts for 29. These lower recall, not precision, and are what the
candidate folding rule and uniform titles are meant to fix. The owner
affirmed all verdicts on 9 December 2026.

Not yet solved, in priority order (Phase 2):

1. a **granularity field** beyond 454 `$h`: clusters whose 454 names a
   series or collected source without a part (selections);
2. **romanisation folding and unmarked articles**: measured (above);
   adoption waits on the review of the 290 merges;
3. **cross-catalogue joining** with the DNB from 1990, where uniform titles
   (24 % of candidates) give a second, independent view of the same works.
