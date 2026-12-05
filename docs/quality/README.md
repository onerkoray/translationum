# Catalogue coverage pilot

The profiler looks for directly encoded evidence. A translation candidate
has an explicit translation indicator, a usable original or intermediate
language code, or a coded translator role. A uniform title is a title
signal and can refer to something other than the original title.
A name authority ID is counted only on a name field. A translator authority
ID must occur on the same name field as the translator role.

| Evidence | MARC21 | BnF UNIMARC |
| --- | --- | --- |
| Explicit translation flag | 041 first indicator 1 | 101 first indicator 1 |
| Original language | 041 $h | 101 $c |
| Intermediate language | 041 $k | 101 $b |
| Uniform title | 130 or 240 $a | 500 $a |
| Translator role | Name field $4 with code `trl` | Name field $4 with code `730` |
| Name authority ID | Name field $0 or $1 | Name field $3 |

The usable-language count accepts lower-case three-letter codes and excludes
common placeholders. It does not validate the code against a language
registry. The field-presence count also includes nonblank placeholders.
Profiles count only fields directly on the MARC record. They count each
record once per metric, regardless of repeated fields. Free-text roles and
linked work records are outside this extraction pass.

## Evidence export

The JSON Lines output contains `record` entries and a final `manifest` entry.
Each record includes its catalogue and 001 identifier, one-based record
position in the scan and mapping version. An absent 001 remains `null`.
Each observation carries the MARC tag and the one-based position among direct
control and data fields. Subfield positions are one-based within their field.
Indicator evidence names the indicator. MARC21 008 language values identify
their zero-based, end-exclusive byte range. The reader also retains 041 $a
when both sources of language evidence occur in a record.

A uniform title remains distinct from a publication title. Values preserve
catalogue codes and text after trimming outer whitespace. Authority IDs and
translator roles on different name fields remain separate. A translation
candidate is a record for review and can carry conflicting evidence.
The export has no resolved work or person identifiers.

Mapping version 3 also preserves evidence needed to inspect adaptations,
recordings and collections. BnF exports include material designation
(200 $b), subtitle (200 $e), responsibility (200 $f and $g), notes and
contents (300 $a and 327 $a), and uniform-title qualifiers (500 $n).
MARC21 exports include subtitle (245 $b), responsibility (245 $c),
content type (336 $a and $b), and notes and contents (500 $a and 505 $a).
Each value keeps its original field and subfield positions. The explorer
shows this evidence with the edition, and the work-link rule remains
based on the exact authority reference.

Check the process exit status and require the final manifest before importing
an export. The manifest uses `translationum.observations/1` and records scope,
the input SHA-256, and the scanned record count. A failed scan can leave
earlier records in the output without a manifest.

## Work-link review

The rule `catalogue_uniform_title_authority_exact/1` groups two or more
distinct records from one complete export if each has exactly one distinct
uniform-title authority reference and the references match. BnF uses
`500$3`. MARC21 uses `130$0`, `240$0`, `130$1`, or `240$1`. The
rule keeps `$0` identifiers separate from `$1` entity URIs. The raw reference
and source catalogue identify the namespace. BnF `500$2` link notes remain
visible as evidence, and `500$m` remains the language of the uniform-title
field. It does not replace the coded original language.

Records without a catalogue ID or authority reference are counted separately.
Records with several distinct references are listed as ambiguous, without
adding them to a group. A group flags more than one distinct usable raw
original-language code. Codes can differ because of cataloguing conventions;
the export preserves them for review. Title similarity and cross-catalogue
identifier links are out of scope for this rule.

The review requires a single source, the version 2 or 3 mappings, unique
catalogue record IDs, consistent record ordinals and a terminal manifest with
the expected record count and input digest. The digest identifies the source
bytes declared by the extractor. The reviewer hashes the exact observation export separately. It uses that
export as input and does not re-read the original XML. Regenerate version 2 exports to include the additional editorial evidence.

The BnF sample selects records matching Orhan Pamuk and *Neige*. The DNB
sample selects the first 20 records returned for the title query *Schnee*.
The queries and byte digests are in the reports. SRU results may change over
time. The review grouped the five BnF records under one uniform-title authority
reference. It found no supported authority reference in the 20 DNB records.
These small, differently selected samples validate the workflow. Catalogue-wide rates and a go/no-go decision require pinned bulk
exports or a sampling design with documented selection probabilities.

| SRU sample, 2026-12-04 | Records | Translation candidates | Usable original language among candidates | Coded translator among candidates | Uniform title among candidates |
| --- | ---: | ---: | ---: | ---: | ---: |
| BnF, Pamuk and *Neige* | 5 | 4 | 3 | 4 | 4 |
| DNB, *Schnee* | 20 | 4 | 4 | 4 | 3 |

- [BnF sample report](bnf-neige-sru.json) and [BnF SRU documentation](https://api.bnf.fr/fr/api-sru-catalogue-general).
- [DNB sample report](dnb-sru.json) and [DNB bulk download index](https://data.dnb.de/DNB/).
- [BnF uniform-title authority fields](https://www.bnf.fr/sites/default/files/2023-10/UNIMARC_B.pdf#page=46) · [MARC21 uniform title 130](https://loc.gov/marc/bibliographic/bd130.html) · [MARC21 uniform title 240](https://loc.gov/marc/bibliographic/bd240.html).
- [Library of Congress MARC21 language field](https://www.loc.gov/marc/bibliographic/bd041.html) and [BnF UNIMARC bibliographic format](https://www.bnf.fr/sites/default/files/2023-10/UNIMARC_B.pdf).

The [2026-12-05 edition-link audit](edition-audit/README.md) adds eight targeted pages across BnF and DNB, with pinned source digests and a record-level decision ledger.
