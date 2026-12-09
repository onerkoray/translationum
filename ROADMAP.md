# Roadmap (draft 0)

| Phase | Scope | Exit criterion |
|---|---|---|
| 0 · Validation | Download DNB + BnF dumps; measure fill rates of source language (041 $h / UNIMARC 101 $c), uniform title (130/240 / UNIMARC 500), translator role (MARC21 $4 `trl` / UNIMARC $4 `730`), authority ids | Quality profile per source published; go / no-go |
| 1 · Pilot | BnF only: literature translated into French, observations → works → editions | Camus, Kafka and Tolstoy checked against an independently reviewed sample with ≥ 95 % precision |
| 2 · Second source | DNB; cross-catalogue work matching; person crosswalk via Wikidata | Same sample checked across both catalogues |
| 3 · Release | Parquet + static DuckDB-WASM explorer, Zenodo DOI, methods note | v1 release cited by DOI |
| 4 · Growth | NKP and further CC0 catalogues; relay-translation detection | Each new source admitted with a quality profile |

Phase 0 has a Rust coverage CLI, streaming record evidence, and [initial SRU reports](docs/quality/README.md).
A preliminary same-catalogue work-link review groups exact uniform-title authority references.
The local explorer opens review JSON, exposes MARC evidence and provenance,
and exports reasoned editorial decisions tied to the exact input report.
The [edition-link audit](docs/quality/edition-audit/README.md) measured 90.1% target-link precision on the targeted BnF sample and no proposals on the DNB sample. The public work-link release remains on hold.

**Cross-catalogue join has run.** It produced 13 046 candidate groups using a person key and the original title. The ISNI agrees in 96.7 % of groups with an identifier on both sides. An AI-assisted catalogue pre-review supports the work match in all 60 sampled groups. The DNB's original title coverage limits the join to eligible titles. [Findings](docs/quality/crosswalk/README.md)

**Phase 1 pilot has run** ([findings](docs/quality/phase1/README.md)): 474 106 BnF translation records grouped into 207 195 works by author authority + original language + normalised 454 $t; 0.976 precision and 0.863 same-level recall against the BnF's manual work links. The owner has adjudicated all 60 clusters of the published sample, which meets the ≥ 95 % exit criterion at work level (98.3 %). The owner also reviewed the seven author listings (225 works): no row joins two works, 56 repeat a work under another spelling. **Phase 1 is closed.** Its works are searchable in the [public explorer](https://translationum.korayoner.dev/) and downloadable as a [dataset](datasets/README.md), ahead of the Phase 3 release.

**Phase 2 has started in the explorer.** The [public explorer](https://translationum.korayoner.dev/) now reads all 1 009 208 DNB translation candidates (dump of 13 October 2026, every stream checked against the published SHA-256) next to the BnF records. 724 223 of them carry an author authority and are shown; DNB works are grouped by author, original language and uniform title, and joined to BnF works with the same normalised title. Authors are matched across catalogues by ISNI or by the crosswalk's unique person key (26 604 authors). The DNB also catalogues German works translated into other languages; the explorer counts those separately. Cross-catalogue work matching has not yet been reviewed.

**Phase 0 bulk profiles are done** ([findings](docs/quality/bulk/README.md)): all 40.1 million DNB title records (dump of 2026-10-13) and the 2.78 million records of the BnF national bibliography of books (file of 2026-01-14), each traced to a SHA-256. Decision: BnF go from 1970; DNB go from 1990 as the Phase 2 source. Independent editorial validation remains open.

Estimated first public release: 8–12 months at 6–8 hours a week.
