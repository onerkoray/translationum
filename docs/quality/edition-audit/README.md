# Edition-link audit

The 2026-12-05 audit covers 347 bibliographic records from eight first-page
SRU queries. Six pages (281 records) were collected for this audit and two
(66 records) come from the Camus and Kafka pilot. The queries deliberately
include overlapping titles, adaptations, recordings and translated editions.
They form a targeted challenge set. The catalogue totals in the source
manifest are SRU hit counts, while the record column below counts the MARC
records actually delivered in each saved response.

| Catalogue and target work | Records | Grouped records | Confirmed target links | Different work or adaptation | Singleton authority | No supported reference |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| BnF · Camus, *L’Étranger* | 44 | 30 | 28 | 2 | 2 | 12 |
| BnF · Camus, *La Peste* | 48 | 26 | 26 | 0 | 2 | 20 |
| BnF · Kafka, *Die Verwandlung* | 22 | 18 | 18 | 0 | 1 | 3 |
| BnF · Kafka, *Der Prozess* | 42 | 27 | 20 | 7 | 1 | 14 |
| BnF · Dostoevsky, *Crime and Punishment* | 41 | 31 | 29 | 2 | 1 | 9 |
| BnF · Tolstoy, *Anna Karenina* | 50 | 50 | 43 | 7 | 0 | 0 |
| DNB · Kafka, *Die Verwandlung* | 50 | 0 | 0 | 0 | 0 | 50 |
| DNB · Camus, *L’Étranger* | 50 | 0 | 0 | 0 | 0 | 50 |
| **Total** | **347** | **182** | **164** | **18** | **7** | **158** |

## What was measured

The Rust reviewer emitted 11 candidate groups. The evaluation unit was one
proposed bibliographic record considered as a link to the target literary
work for its query. An original text, translation, reading, volume or
explicit excerpt can support this link. A film, opera, stage or graphic
adaptation requires its own work identity. A collection headed by the
target can support a link to the included text without identifying the
entire collection as that work.

The audit compared title and responsibility statements, format, notes and
contents when available. The shared authority reference was not sufficient
evidence for a positive editorial decision. This was a single editorial
pass, without an independent second annotator.

- Target-link precision if every grouped record were promoted to the target
  in its query was **164/182 (90.1%)**, below the pilot's 95% threshold.
  Several excluded records form plausible groups for their own adaptations.
  This measure evaluates that promotion policy on this challenge set.
- The reviewer grouped **182/247 (73.7%)** of the BnF records and **0/100** of
  the DNB records. Precision on DNB is undefined. Grouping coverage uses
  all returned records as its denominator, including off-target hits.
- No sampled record carried multiple supported title authority references.
  No proposed group had conflicting original-language codes. These cases
  remain covered by resolver tests and need real catalogue examples.
- Recall and catalogue-wide precision were not estimated. The ungrouped
  records were not exhaustively labelled and the sample uses targeted
  first-page queries.

## Editorial decisions

[The decision ledger](decisions.csv) records all 182 proposed links, all
seven singleton authorities and ten inspected records without a supported
reference. Each row identifies the catalogue record and the basis for the
decision. A target decision in this ledger authorizes no automatic merge.
A separate-work decision excludes the record from the source literary work
and retains the bibliographic identification.

- *L’Étranger*: Jacques Ferrandez’s two editions stay with the graphic
  adaptation. The alternate BnF references 20181693 and 27164751 have
  bibliographic evidence linking the title to Camus. Their authority
  entities stay separate pending a direct comparison of authority records.
- *Le Procès*: the seven Welles records stay outside Kafka’s novel.
  This includes a printed film continuity, FRBNF397676710000007.
- *Anna Karenina*: FRBNF31478233000000X shares the novel’s title authority
  and explicitly names Jacques Marcireau’s adaptation in 200$a. The
  editorial decision overrides the shared reference. The two film groups
  also stay outside the novel.
- In DNB, records 1420107003 and 1261384628 have written title and author
  evidence but lack an authority subfield on their uniform-title field.
  The name authority in 100 identifies a person. It cannot supply a work ID.

The 148 remaining records without a supported reference stay unlinked.
The work-review report emitted no multi-reference records requiring a
record-level choice in this corpus. The ledger records pilot decisions
for review and does not alter the resolver, catalogue records or a graph.

## Reproduce the baseline

[Source manifest](sources.json) pins each query, retrieval date, record
count and SHA-256 of its SRU response. [Results](results.json) records the
Rust report counts and hashes. The local XML files and intermediate
outputs are ignored by Git. SRU results can change. Recheck response hashes
before comparing a new run to this audit.

Use the Rust source at tag `v0.1.0-preview.1`, which emits mapping version 2.
For each verified XML snapshot, run the following commands. Substitute
the format, source URL and path from the manifest. Use UTF-8 for all outputs.

```sh
cargo run --locked -p tg-cli -- --source BnF --format unimarc \
  --retrieved-on 2026-12-05 --source-url "$SRU_URL" --observations \
  "data/$SAMPLE.xml" > "data/$SAMPLE-audit.jsonl"
cargo run --locked -p tg-cli --bin translationum-review -- \
  "data/$SAMPLE-audit.jsonl" > "data/$SAMPLE-audit.json"
```

DNB uses `--source DNB --format marc21`. Match rows by sample and
catalogue record ID, then count `target` decisions among `proposed`
entries. A source with zero proposals has no precision denominator.

Hold open publication of automatically promoted work links. Before
re-evaluation, retain adaptation and component evidence in the report,
verify the alternate authority entities, and measure a DNB-specific rule
on an independently labelled holdout. Keep the same threshold and
publish the new denominator alongside the score.
