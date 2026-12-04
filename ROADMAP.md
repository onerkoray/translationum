# Roadmap (draft 0)

| Phase | Scope | Exit criterion |
|---|---|---|
| 0 · Validation | Download DNB + BnF dumps; measure fill rates of source language (041 $h / UNIMARC 101 $c), original title (240 / 500), translator role (relator `trl` / UNIMARC 730), authority ids | Quality profile per source published; go / no-go |
| 1 · Pilot | BnF only: literature translated into French, observations → works → editions | Pamuk, Orhan; Kafka; Tolstoy resolved by hand-checked sample with ≥ 95 % precision |
| 2 · Second source | DNB; cross-catalogue work matching; person crosswalk via Wikidata | Same sample checked across both catalogues |
| 3 · Release | Parquet + static DuckDB-WASM explorer, Zenodo DOI, methods note | v1 release cited by DOI |
| 4 · Growth | NKP and further CC0 catalogues; relay-translation detection | Each new source admitted with a quality profile |

Estimated first public release: 8–12 months at 6–8 hours a week.
