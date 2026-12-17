# Translationum

<!-- project-logo -->
<img src="brand/logo.svg" alt="Translationum logo" width="72">

[![CI](https://github.com/onerkoray/translationum/actions/workflows/ci.yml/badge.svg)](https://github.com/onerkoray/translationum/actions/workflows/ci.yml)

Translationum is a research project for tracing published translations across
national-library catalogues. It aims to link works, editions, translators,
and languages to the catalogue records that support each relationship.

The model is the *Index Translationum*, the register of published translations
that the League of Nations' International Institute of Intellectual
Co-operation began in 1932. UNESCO took it over after 1946 and computerised it
in 1979. Translationum asks what such a register looks like when it is rebuilt
from open national-library catalogues, with every statement traceable to the
record it came from.

**Search it:** the [public explorer](https://translationum.korayoner.dev/) is a
workspace over two open catalogues: <!-- claim:readme.explorer-bnf -->435 669<!-- /claim --> translation records from the
BnF national bibliography and <!-- claim:readme.explorer-dnb -->724 223<!-- /claim --> from the DNB, including German
books translated into other languages. They form <!-- claim:readme.explorer-works -->323 460<!-- /claim --> works
by <!-- claim:readme.explorer-authors -->224 991<!-- /claim --> authors; <!-- claim:readme.explorer-joined -->26 604<!-- /claim --> authors are matched across the two
catalogues by ISNI or by the crosswalk's person key. Every edition links to its
catalogue record. Records without a recorded original title are listed under
their author but not grouped into works. Lists filter in the browser
(`lang:jpn into:both year:1990..2000 tr:>3`); <kbd>Ctrl K</kbd> searches everything.
The site is static and built by [`scripts/site-data.py`](scripts/site-data.py)
from the pinned dumps (DNB display fields: [`scripts/dnb-display.py`](scripts/dnb-display.py),
every stream checked against the DNB's published SHA-256). Two runs give
byte-identical output. The Phase 1 BnF works are also in
[`datasets/phase1-bnf-translations.csv.gz`](datasets/README.md), one row per record.

**Status** · Research preview. The Rust CLI measures field
coverage in bibliographic MARC21 XML and BnF UNIMARC MarcXchange files. It
accepts SRU XML responses and gzip-compressed files. A work review command now
proposes links for records that share a uniform-title authority reference. A local
browser pilot lets readers inspect these reports. Catalogue-wide validation
and a public graph are planned in later phases. The [edition-link audit](docs/quality/edition-audit/README.md)
reviewed 347 BnF and DNB records. Promoting every proposed BnF record to its
query’s target work yielded 90.1% precision. The rule emitted no proposals
for the DNB sample.

## What the catalogues contain

The Phase 0 [bulk profiles](docs/quality/bulk/README.md) read every record
of two national catalogues, not a sample:

| | DNB, all title data | BnF, national bibliography of books |
|---|---:|---:|
| records | <!-- claim:readme.dnb-records -->40 100 473<!-- /claim --> | <!-- claim:readme.bnf-records -->2 780 793<!-- /claim --> |
| coded translations | <!-- claim:readme.dnb-translations -->794 927<!-- /claim --> (<!-- claim:readme.dnb-translation-share -->2.0<!-- /claim --> %) | <!-- claim:readme.bnf-translations -->433 736<!-- /claim --> (<!-- claim:readme.bnf-translation-share -->15.6<!-- /claim --> %) |
| translator authority ID on a translation | 28.1 % | 57.7 % |
| uniform title on a translation candidate | 24.4 % | 5.0 % |

The BnF codes translations and translators; the DNB codes uniform titles and
almost no translations before 1990. Japanese rose from 0.2 % of coded
translations into French in the 1960s to 17.3 % in the 2020s. Every number
links back to the checksummed file it came from; the
[flows view](web/flows.html) charts them. The figures quoted on this page
and in the crosswalk findings are bound to the metrics files they come from
([claimtrace.json](claimtrace.json)), and CI fails if one drifts.

## From records to works

The Phase 1 [pilot](docs/quality/phase1/README.md) groups the BnF's <!-- claim:readme.phase1-translations -->474 106<!-- /claim -->
translation records into works with one auditable rule: same author
authority, same original language, same normalised original title
(454 $t). <!-- claim:readme.phase1-clusterable-share -->64<!-- /claim --> % of records carry all three; they form <!-- claim:readme.phase1-works -->207 195<!-- /claim --> works. Against the BnF's
own manually made work links the rule reaches <!-- claim:readme.phase1-precision -->0.976<!-- /claim --> pairwise precision; most
disagreements are granularity (the catalogue links a volume to its series,
or a part to its own work), not matching errors.

The AI-assisted [catalogue pre-review](docs/quality/phase1/bnf/precision-sample.md) supports
work-level matches in <!-- claim:readme.phase1-pre-review-work -->98.3<!-- /claim --> % of sampled clusters
and part-level matches in <!-- claim:readme.phase1-pre-review-part -->86.7<!-- /claim --> %.
The project owner has adjudicated all 60 sampled clusters, in agreement with the pre-review, so the sample meets the ≥ 95 % exit criterion. The owner also reviewed the seven author listings: no row joins two works, and 56 rows repeat a work under another spelling. Phase 1 is closed.

```sh
translationum --format unimarc --source BnF --observations --candidates-only P174_0.mrc > p0.jsonl
translationum-works p0.jsonl p1.jsonl … --works works.jsonl --metrics metrics.json
```

## Across catalogues

The [BnF × DNB join](docs/quality/crosswalk/README.md) produces <!-- claim:readme.crosswalk-groups -->13 046<!-- /claim -->
candidate work groups using a person key (surname skeleton, initial, birth year)
and the original title. It uses the full DNB dump (40.1 million records, CC0).
Where both catalogues record an author's ISNI, it agrees in <!-- claim:readme.crosswalk-isni-agreement -->96.7<!-- /claim --> % of groups.
The [catalogue review](docs/quality/crosswalk/crosswalk-sample.md) records
the evidence for the 60 sampled groups.

## Profile a catalogue sample

Use Rust 1.89 or later. Save a bibliographic export locally and pass its
catalogue, format, and provenance to the CLI. The CLI reads MARC XML (also
inside SRU responses) and ISO 2709 bulk files (`.mrc`), gzip-compressed or
not, and `-` reads standard input. `--expect-sha256` refuses an input whose
checksum differs from the publisher's; `--limit N` profiles only the first
N records.

```sh
cargo run --locked -p tg-cli -- --source BnF --format unimarc \
  --retrieved-on 2026-12-04 data/bnf-neige-sru.xml
cargo run --locked -p tg-cli -- --source DNB --format marc21 \
  --retrieved-on 2026-12-04 data/dnb-sru.xml.gz
```

Pass `--source-url` with the exact download or query URL used to acquire the
input. The JSON report includes the SHA-256 of the input bytes. It counts
fields for all records and for records with at least one translation signal.
Use the corresponding record count as the denominator for fill rates.

## Export record evidence

Pass `--observations` to stream one JSON Lines entry per bibliographic record,
followed by a provenance manifest. This preserves repeated fields, disagreements
between fields, and the specific name field that carries a translator role.

```sh
cargo run --locked -p tg-cli -- --source BnF --format unimarc \
  --observations data/bnf-neige-sru.xml > data/bnf-observations.jsonl
```

The final `manifest` line contains the input SHA-256 and coverage totals.
Check for that line and a successful exit before using the output.

## Review proposed work links

Use a fresh observation export made with the current version.

```sh
cargo run --locked -p tg-cli --bin translationum-review -- \
  data/bnf-observations.jsonl > data/bnf-work-review.json
```

The review groups records from one catalogue by an exact uniform-title
authority reference. It includes field evidence for every member, surfaces
conflicting original-language codes, and lists records with multiple authority
references for separate review. Groups are proposals. The command leaves work
and person identities for the resolution step.

## Open the local explorer

Serve the explorer from the repository root with Python 3.

```sh
python -m http.server 8000 --bind 127.0.0.1 --directory web
```

Open [the local explorer](http://127.0.0.1:8000) to try the included Camus and
Kafka reports. You can also open [web/index.html](web/index.html) directly
and select a downloaded work review JSON file. To bundle both examples in
one HTML file that works offline, run
`python web/build_offline.py translationum.html` and open the resulting file.
The explorer reads selected files on-device. Search by title,
catalogue record ID, or authority reference. Select a record to inspect its
MARC evidence and open the source panel to inspect provenance and checksums.
Records linked to multiple work authorities appear in the editorial review
section, where you can inspect the competing references and their MARC fields.

For each proposed or ambiguous record, save an acceptance, rejection or
deferral with a reason. An acceptance on an ambiguous record requires
choosing one of its reported authority references. Use **Sıradaki kayıt**
to move to the next unresolved record. Download the decisions before closing
the page and import them with the same catalogue report to resume. Imports
are verified against the report identity and preserve existing session
decisions. The JSON ledger carries the source and report checksums.

Try the bundled BnF reports for [Camus’ *L’Étranger*](web/examples/bnf-camus.json)
or [Kafka’s *Die Verwandlung*](web/examples/bnf-kafka.json). Save the JSON
file and open it in the explorer. The reports contain candidate links and
include the original query, retrieval date and checksums. To regenerate a report, run the
observation export and work review commands above on a BnF bibliographic
export. Keep the source URL and retrieval date in the observation manifest.
The workflow processes catalogue metadata. It does not fetch book contents.

[Sample reports and methodology](docs/quality/README.md) ·
[Architecture](ARCHITECTURE.md) · [Roadmap](ROADMAP.md) ·
[PostgreSQL schema](schema/001_init.sql)

Source code · Software Heritage [`swh:1:rev:0015025541e77fe3a03a4e80eb9e41f43fb062e0`](https://archive.softwareheritage.org/swh:1:rev:0015025541e77fe3a03a4e80eb9e41f43fb062e0/)

## Licensing

The code uses [Apache-2.0](LICENSE). The project's original derived outputs
use CC BY 4.0 under the terms in [Data licensing and attribution](DATA-LICENSE.md),
which also lists the catalogue sources and their terms.
