# ISNI conflicts among joined works

> AI-assisted catalogue pre-review, 8 December 2026. Independent human
> adjudication is pending.

The published crosswalk contains 124 work rows with unequal BnF and DNB
author ISNIs. These rows represent 40 distinct pairs of historical
identifiers. The review compared the linked BnF and DNB/GND person
authorities, the names and works in the live ISNI registry, and the
bibliographic records where the identifier evidence conflicted. The BnF
and GND authorities point to the same author across these 40 pairs.
The verdicts below describe the identifier discrepancies.

| Finding | ISNI pairs | Work rows |
|---|---:|---:|
| Registry merge | 23 | 62 |
| Possible duplicate | 9 | 31 |
| Separate name record | 5 | 21 |
| Joint vs individual | 1 | 8 |
| Namesake ISNI | 1 | 1 |
| Unresolved | 1 | 1 |
| **Total** | **40** | **124** |

For a **registry merge**, the current ISNI record links the historical
numbers to one surviving identifier. A **possible duplicate** has
two active records for the same person, sometimes split by creative role,
and needs adjudication before a merge is proposed. A **separate name
record** is supported by a documented name variant or pseudonym. ISNI
allows separate identifiers for distinct public identities. [ISNI guidance on pseudonyms](https://isni.org/resources/pdfs/isni-pseudonyms.pdf#page=3)

One GND authority carries a namesake's ISNI. In two registry-merge cases
BnF also attaches the surviving ISNI to a separate person. These cases
remain included in the registry-merge counts. The Michael Hjorth case
involves a joint identity and a separate source association for a namesake.

## Authority evidence by identifier pair

The row numbers refer to [the work table](#work-rows). The two historical
ISNIs are linked there. For registry merges, the table below also links
the surviving number verified using the mergedISNI field in the live
[ISNI SRU records](https://isni.oclc.org/sru/DB=1.2/?operation=searchRetrieve&version=1.1&recordSchema=isni-b&query=pica.isn%3D0000000382528206).

| Work rows | Author | Finding | Registry and catalogue evidence | Person authorities |
|---|---|---|---|---|
| 1 | Anthony Burgess | Namesake ISNI | The GND identifier belongs to the author of a 1999 engineering thesis. See the [case notes](#cases-where-the-identifiers-need-separate-treatment). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb118945613) · [GND](https://d-nb.info/gnd/118638092) |
| 2–3 | John Buchan | Separate name record | Cadmus is separately registered and linked to John Buchan in the Library of Congress catalogue. [LC authority](https://id.loc.gov/authorities/names/no96001084), [John Buchan Society](https://johnbuchansociety.co.uk/jbs-work-the-island-of-sheep/) | [BnF](https://catalogue.bnf.fr/ark:/12148/cb118944327) · [GND](https://d-nb.info/gnd/11863805X) |
| 4–17 | Jenny Colgan | Registry merge | Both numbers resolve to [0000000382528206](https://isni.org/isni/0000000382528206). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb13579807p) · [GND](https://d-nb.info/gnd/12362990X) |
| 18–19 | Anne Carson | Registry merge | Both numbers resolve to [0000000108374371](https://isni.org/isni/0000000108374371). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb120964972) · [GND](https://d-nb.info/gnd/122416309) |
| 20 | Frank Wedekind | Registry merge | Both numbers resolve to [000000010856102X](https://isni.org/isni/000000010856102X). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11928976x) · [GND](https://d-nb.info/gnd/118629867) |
| 21–24 | Rita Falk | Registry merge | Both numbers resolve to [0000000122091714](https://isni.org/isni/0000000122091714). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb17047331r) · [GND](https://d-nb.info/gnd/129367842) |
| 25–26 | Ian Fleming | Registry merge | Both numbers resolve to [0000000453026837](https://isni.org/isni/0000000453026837). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11902905j) · [GND](https://d-nb.info/gnd/118691724) |
| 27 | Hal Foster | Registry merge | Both numbers resolve to [0000000090398382](https://isni.org/isni/0000000090398382). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11903184q) · [GND](https://d-nb.info/gnd/118897810) |
| 28–29 | Charlotte Perkins Gilman | Registry merge | Both numbers resolve to [0000000121347773](https://isni.org/isni/0000000121347773). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11904955k) · [GND](https://d-nb.info/gnd/118897535) |
| 30 | Mark Haddon | Registry merge | Both numbers resolve to [0000000122825503](https://isni.org/isni/0000000122825503). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb145413025) · [GND](https://d-nb.info/gnd/130644781) |
| 31–39 | Guy Haley | Possible duplicate | Both ISNI records name the same science fiction writer and list *Warhammer* works. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb170544456) · [GND](https://d-nb.info/gnd/1102549878) |
| 40–47 | Michael Hjorth | Joint vs individual | The BnF identifier is for Hjorth–Rosenfeldt as a team. The GND identifier resolves to Michael Hjorth individually. See the [case notes](#cases-where-the-identifiers-need-separate-treatment). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb15037783m) · [GND](https://d-nb.info/gnd/1016722516) |
| 48 | Gertrud Kolmar | Possible duplicate | Both name Gertrud Kolmar and list her literary works. One also uses G. Chodziesner. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb120266913) · [GND](https://d-nb.info/gnd/118564951) |
| 49 | Michael Krüger | Unresolved | The textbook credit needs independent evidence. See the [case notes](#cases-where-the-identifiers-need-separate-treatment). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb12027780z) · [GND](https://d-nb.info/gnd/118869612) |
| 50 | Ken Kesey | Registry merge | Both numbers resolve to [0000000081738365](https://isni.org/isni/0000000081738365). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11909664x) · [GND](https://d-nb.info/gnd/118777092) |
| 51–54 | Michio Kaku | Registry merge | Both numbers resolve to [0000000118217943](https://isni.org/isni/0000000118217943). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb124039292) · [GND](https://d-nb.info/gnd/118051113) |
| 55 | Martin Walker | Registry merge | Both numbers resolve to [0000000435222527](https://isni.org/isni/0000000435222527). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb123804957) · [GND](https://d-nb.info/gnd/141173505) |
| 56 | Sophia Loren | Possible duplicate | Both name Sophia Loren. One also names Sofia Scicolone and lists her books. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb119394671) · [GND](https://d-nb.info/gnd/118574302) |
| 57 | Shady Lewis | Possible duplicate | The French and German titles in the two ISNI records trace to the same novel. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb181053652) · [GND](https://d-nb.info/gnd/1399681478) |
| 58–63 | H. P. Lovecraft | Separate name record | The GND number is listed as Frederick Willia in ISNI. Lovecraft is documented under the variant Albert Frederick Willie. [LC authority](https://id.loc.gov/authorities/names/n80017007), [Brown University manuscript catalogue](https://repository.library.brown.edu/studio/item/bdr:425379/) | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11913507k) · [GND](https://d-nb.info/gnd/118729241) |
| 64 | Grete Weil | Separate name record | The GND number is registered under Grete Jockisch, a name variant linked to Grete Weil in the authorities. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb12114179b) · [GND](https://d-nb.info/gnd/119074052) |
| 65 | Ian McDonald | Registry merge | Both numbers resolve to [0000000386938616](https://isni.org/isni/0000000386938616). BnF also uses the surviving number on a namesake’s record. See the [case notes](#cases-where-the-identifiers-need-separate-treatment). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb12172998k) · [GND](https://d-nb.info/gnd/128354607) |
| 66 | Gregory Maguire | Registry merge | Both numbers resolve to [0000000401818947](https://isni.org/isni/0000000401818947). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb136287733) · [GND](https://d-nb.info/gnd/137446810) |
| 67–68 | Rebecca Makkai | Registry merge | Both numbers resolve to [0000000108268974](https://isni.org/isni/0000000108268974). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb16615040p) · [GND](https://d-nb.info/gnd/1016120036) |
| 69 | Curzio Malaparte | Separate name record | The GND number is registered under Curt Erich Suckert, the author’s birth name. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11914063x) · [GND](https://d-nb.info/gnd/118781383) |
| 70–71 | Jan-Werner Müller | Registry merge | Both numbers resolve to [0000000374471457](https://isni.org/isni/0000000374471457). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb13743352d) · [GND](https://d-nb.info/gnd/128593040) |
| 72–78 | Lucy Maud Montgomery | Possible duplicate | Both use L. M. Montgomery and list her books. One also gives the married form Lucy Maud Montgomery MacDonald. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb13091851s) · [GND](https://d-nb.info/gnd/118974661) |
| 79–89 | Toni Morrison | Registry merge | Both numbers resolve to [0000000121037927](https://isni.org/isni/0000000121037927). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb120171656) · [GND](https://d-nb.info/gnd/118911627) |
| 90–100 | P. D. James | Separate name record | The GND number is registered under the full married and titled name Phyllis Dorothy White James of Holland Park. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb12012557g) · [GND](https://d-nb.info/gnd/120404389) |
| 101 | Ermal Meta | Possible duplicate | The same novelist and singer-songwriter has separate ISNI records for his book and his music. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb17682535b) · [GND](https://d-nb.info/gnd/112576273X) |
| 102–104 | Oliver Pötzsch | Registry merge | Both numbers resolve to [0000000120205757](https://isni.org/isni/0000000120205757). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb16912467m) · [GND](https://d-nb.info/gnd/134083385) |
| 105–106 | Romana Romanišin | Registry merge | Both numbers resolve to [0000000370841908](https://isni.org/isni/0000000370841908). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb168004683) · [GND](https://d-nb.info/gnd/1228591946) |
| 107 | Robert Falcon Scott | Registry merge | Both numbers resolve to [0000000108914817](https://isni.org/isni/0000000108914817). BnF also uses the surviving number on a namesake’s record. See the [case notes](#cases-where-the-identifiers-need-separate-treatment). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11946321x) · [GND](https://d-nb.info/gnd/118612395) |
| 108 | Charles M. Schulz | Registry merge | Both numbers resolve to [0000000369448578](https://isni.org/isni/0000000369448578). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb119241502) · [GND](https://d-nb.info/gnd/118762435) |
| 109 | Arnold Schoenberg | Registry merge | Both numbers resolve to [000000012095618X](https://isni.org/isni/000000012095618X). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb138995262) · [GND](https://d-nb.info/gnd/118610023) |
| 110–112 | Stefanie Stahl | Registry merge | Both numbers resolve to [0000000028025008](https://isni.org/isni/0000000028025008). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb178063196) · [GND](https://d-nb.info/gnd/129922846) |
| 113 | Bartosz Sztybor | Possible duplicate | Both name Bartosz Sztybor and list titles in the *Cyberpunk 2077* comics. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb17152478v) · [GND](https://d-nb.info/gnd/1212635582) |
| 114–121 | Mark Twain | Possible duplicate | Both use Mark Twain and cite his works. One also gives the name Jean François Alden. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb11927291n) · [GND](https://d-nb.info/gnd/118624822) |
| 122–123 | Gabriele Tergit | Possible duplicate | Both use Gabriele Tergit and list *Effingers*. One also gives Elise Hirschmann. | [BnF](https://catalogue.bnf.fr/ark:/12148/cb136086304) · [GND](https://d-nb.info/gnd/11862136X) |
| 124 | Tina Turner | Registry merge | Both numbers resolve to [0000000385528316](https://isni.org/isni/0000000385528316). | [BnF](https://catalogue.bnf.fr/ark:/12148/cb139006103) · [GND](https://d-nb.info/gnd/118763237) |

## Cases where the identifiers need separate treatment

- **1 — Anthony Burgess.** The BnF and DNB work records credit the novelist
  Anthony Burgess (1917–1993). GND attaches the ISNI which the British
  Library's EThOS export gives to Anthony Burgess of the University of Hull,
  author of a 1999 engineering PhD on ultra-hard cutting tools (EThOS
  310335). This is an identifier for a namesake on the GND author record.
  [BnF translation](https://catalogue.bnf.fr/ark:/12148/cb347359055),
  [DNB translation](https://d-nb.info/1219013102),
  [thesis-author ISNI](https://isni.org/isni/0000000427522300),
  [British Library EThOS metadata](https://doi.org/10.23636/rcm4-zk44).
- **40–47 — Michael Hjorth.** The BnF ISNI identifies the joint
  Hjorth–Rosenfeldt identity. GND's ISNI is listed as merged into
  `000000044458532X` for Michael Hjorth individually. Both catalogues
  credit Hjorth and Hans Rosenfeldt on *Fjällgraven*. The individual ISNI
  also cites a Library of Congress source for a separately catalogued
  Michael Hjorth associated with Danish tax law, alongside the authority
  for the Swedish writer. This source association warrants human review.
  [BnF *Le tombeau*](https://catalogue.bnf.fr/ark:/12148/cb470314650),
  [DNB translation](https://d-nb.info/1156669146),
  [individual ISNI](https://isni.org/isni/000000044458532X),
  [joint ISNI](https://isni.org/isni/0000000120424853),
  [LC Swedish writer](https://id.loc.gov/authorities/names/no2012085715),
  [LC Danish tax-law record](https://id.loc.gov/authorities/names/n85075738).
- **49 — Michael Krüger.** The BnF and DNB editions of *Der Gott hinter dem
  Fenster* identify the poet and publisher born in 1943. The GND-side ISNI
  in the sample lists only *Übungstypologie zum kommunikativen
  Deutschunterricht*. DNB links the poet's authority to that textbook as
  well. The textbook credit needs independent biographical evidence before
  treating the two ISNIs as duplicates or a namesake misassignment.
  [BnF translation](https://catalogue.bnf.fr/ark:/12148/cb45306368k),
  [DNB translation](https://d-nb.info/1192983149),
  [DNB textbook](https://d-nb.info/820316490),
  [ISNI citing the textbook](https://isni.org/isni/0000000109277522),
  [LC poet authority](https://id.loc.gov/authorities/names/n81089884).
- **65 — Ian McDonald.** The *Moon Rising* records identify the novelist
  born in 1960. ISNI lists the DNB identifier as merged into the BnF
  identifier. BnF also assigns that surviving ISNI to Ian McCullough
  MacDonald, a translator of Japanese literature with a separate authority
  and bibliography. The ISNI registry record cites both BnF authorities.
  [BnF *Lune montante*](https://catalogue.bnf.fr/ark:/12148/cb466197119),
  [DNB *Drachenmond*](https://d-nb.info/1170498159),
  [BnF translator authority](https://catalogue.bnf.fr/ark:/12148/cb156174822),
  [translator's publication](https://catalogue.bnf.fr/ark:/12148/cb41229605x).
- **107 — Robert Falcon Scott.** Both catalogues attribute *Scott's Last
  Expedition* to the polar explorer (1868–1912). ISNI lists the DNB
  identifier as merged into the BnF identifier. The same active BnF ISNI
  field also appears on the separate authority for Robert Scott (1811–1887),
  the Greek lexicographer. [BnF expedition](https://catalogue.bnf.fr/ark:/12148/cb355104874),
  [DNB expedition](https://d-nb.info/1201671418),
  [BnF lexicographer authority](https://catalogue.bnf.fr/ark:/12148/cb12361693x),
  [surviving ISNI](https://isni.org/isni/0000000108914817).

## Work rows

| # | Person key | Lang. | BnF title | DNB title | BnF ISNI | DNB ISNI | Pre-review verdict |
|---|---|---|---|---|---|---|---|
| 1 | `brgs\|a\|1917` | eng | Earthly powers | Earthly powers | [0000000121385921](https://isni.org/isni/0000000121385921) | [0000000427522300](https://isni.org/isni/0000000427522300) | Namesake ISNI |
| 2 | `bsn\|j\|1875` | eng | The power house | The power-house | [0000000121371562](https://isni.org/isni/0000000121371562) | [0000000041709949](https://isni.org/isni/0000000041709949) | Separate name record |
| 3 | `bsn\|j\|1875` | eng | The Thirty-nine steps | The thirty-nine steps | [0000000121371562](https://isni.org/isni/0000000121371562) | [0000000041709949](https://isni.org/isni/0000000041709949) | Separate name record |
| 4 | `clgn\|j\|1972` | eng | The bookshop on the shore | The bookshop on the shore | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 5 | `clgn\|j\|1972` | eng | Christmas at little Beach street bakery | Christmas at little beach street bakery | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 6 | `clgn\|j\|1972` | eng | Christmas at the island hotel | Christmas at the island hotel | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 7 | `clgn\|j\|1972` | eng | Close knit | Close knit | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 8 | `clgn\|j\|1972` | eng | The endless beach | The Endless Beach | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 9 | `clgn\|j\|1972` | eng | An island Christmas | An Island Christmas | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 10 | `clgn\|j\|1972` | eng | An island wedding | An island wedding | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 11 | `clgn\|j\|1972` | eng | The Little Beach Street bakery | The little beach street bakery | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 12 | `clgn\|j\|1972` | eng | The little shop of happy ever after | The little shop of happy ever after | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 13 | `clgn\|j\|1972` | eng | Midnight at the Christmas bookshop | Midnight at the Christmas bookshop | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 14 | `clgn\|j\|1972` | eng | The secret Christmas library | The secret christmas library | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 15 | `clgn\|j\|1972` | eng | Summer at little Beach street bakery | Summer at Little Beach Street Bakery | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 16 | `clgn\|j\|1972` | eng | The summer seaside kitchen | The summer seaside kitchen | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 17 | `clgn\|j\|1972` | eng | The summer skies | The summer skies | [0000000459525311](https://isni.org/isni/0000000459525311) | [0000000382528206](https://isni.org/isni/0000000382528206) | Registry merge |
| 18 | `crsn\|a\|1950` | eng | The Albertine workout | Albertine workout | [0000000108374371](https://isni.org/isni/0000000108374371) | [0000000121476276](https://isni.org/isni/0000000121476276) | Registry merge |
| 19 | `crsn\|a\|1950` | eng | Norma Jeane Baker of Troy | Norma Jeane Baker of Troy | [0000000108374371](https://isni.org/isni/0000000108374371) | [0000000121476276](https://isni.org/isni/0000000121476276) | Registry merge |
| 20 | `dknd\|f\|1864` | ger | Frühlings Erwachen | Frühlings Erwachen | [000000010856102X](https://isni.org/isni/000000010856102X) | [0000000368542108](https://isni.org/isni/0000000368542108) | Registry merge |
| 21 | `flk\|r\|1964` | ger | Dampfnudelblues | Dampfnudelblues | [0000000459618980](https://isni.org/isni/0000000459618980) | [0000000122091714](https://isni.org/isni/0000000122091714) | Registry merge |
| 22 | `flk\|r\|1964` | ger | Hannes | Hannes | [0000000459618980](https://isni.org/isni/0000000459618980) | [0000000122091714](https://isni.org/isni/0000000122091714) | Registry merge |
| 23 | `flk\|r\|1964` | ger | Schweinskopf al dente | Schweinskopf al dente | [0000000459618980](https://isni.org/isni/0000000459618980) | [0000000122091714](https://isni.org/isni/0000000122091714) | Registry merge |
| 24 | `flk\|r\|1964` | ger | Winterkartoffelknödel | Winterkartoffelknödel | [0000000459618980](https://isni.org/isni/0000000459618980) | [0000000122091714](https://isni.org/isni/0000000122091714) | Registry merge |
| 25 | `flmng\|i\|1908` | eng | Diamonds are forever | Diamonds are forever | [0000000453026837](https://isni.org/isni/0000000453026837) | [0000000122798250](https://isni.org/isni/0000000122798250) | Registry merge |
| 26 | `flmng\|i\|1908` | eng | Dr No | Dr. No | [0000000453026837](https://isni.org/isni/0000000453026837) | [0000000122798250](https://isni.org/isni/0000000122798250) | Registry merge |
| 27 | `fstr\|h\|1892` | eng | Prince Valiant | Prince Valiant | [0000000090398382](https://isni.org/isni/0000000090398382) | [0000000369235070](https://isni.org/isni/0000000369235070) | Registry merge |
| 28 | `glmn\|c\|1860` | eng | Herland | Herland | [0000000121347773](https://isni.org/isni/0000000121347773) | [0000000354744921](https://isni.org/isni/0000000354744921) | Registry merge |
| 29 | `glmn\|c\|1860` | eng | The yellow wallpaper | The yellow wallpaper | [0000000121347773](https://isni.org/isni/0000000121347773) | [0000000354744921](https://isni.org/isni/0000000354744921) | Registry merge |
| 30 | `hdn\|m\|1962` | eng | The curious incident of the dog in the night-time | The curious incident of the dog in the night-time | [0000000122825503](https://isni.org/isni/0000000122825503) | [0000000067956577](https://isni.org/isni/0000000067956577) | Registry merge |
| 31 | `hl\|g\|1973` | eng | Astorath : angel of mercy | Astorath - angel of mercy | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 32 | `hl\|g\|1973` | eng | Avenging son | Avenging son | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 33 | `hl\|g\|1973` | eng | Dark imperium | Dark imperium | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 34 | `hl\|g\|1973` | eng | Dark imperium : godblight | Dark Imperium: Godblight | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 35 | `hl\|g\|1973` | eng | Flesh and steel | Flesh and steel | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 36 | `hl\|g\|1973` | eng | Pharos | Pharos | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 37 | `hl\|g\|1973` | eng | The silent king | The silent king | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 38 | `hl\|g\|1973` | eng | Throne of light | Throne of light | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 39 | `hl\|g\|1973` | eng | Wolfsbane | Wolfsbane | [000000045294007X](https://isni.org/isni/000000045294007X) | [0000000356162060](https://isni.org/isni/0000000356162060) | Possible duplicate |
| 40 | `hrt\|m\|1963` | swe | Fjâllgraven | Fjällgraven | [0000000120424853](https://isni.org/isni/0000000120424853) | [0000000081467745](https://isni.org/isni/0000000081467745) | Joint vs individual |
| 41 | `hrt\|m\|1963` | swe | Det fördolda | Det Fördolda | [0000000120424853](https://isni.org/isni/0000000120424853) | [0000000081467745](https://isni.org/isni/0000000081467745) | Joint vs individual |
| 42 | `hrt\|m\|1963` | swe | En högre rättvisa | En högre rättvisa | [0000000120424853](https://isni.org/isni/0000000120424853) | [0000000081467745](https://isni.org/isni/0000000081467745) | Joint vs individual |
| 43 | `hrt\|m\|1963` | swe | Lärjungen | Lärjungen | [0000000120424853](https://isni.org/isni/0000000120424853) | [0000000081467745](https://isni.org/isni/0000000081467745) | Joint vs individual |
| 44 | `hrt\|m\|1963` | swe | Skulden man bär | Skulden man bär | [0000000120424853](https://isni.org/isni/0000000120424853) | [0000000081467745](https://isni.org/isni/0000000081467745) | Joint vs individual |
| 45 | `hrt\|m\|1963` | swe | Som man sår | Som man sår | [0000000120424853](https://isni.org/isni/0000000120424853) | [0000000081467745](https://isni.org/isni/0000000081467745) | Joint vs individual |
| 46 | `hrt\|m\|1963` | swe | Den stumma flickan | Den stumma flickan | [0000000120424853](https://isni.org/isni/0000000120424853) | [0000000081467745](https://isni.org/isni/0000000081467745) | Joint vs individual |
| 47 | `hrt\|m\|1963` | swe | De underkända | De Underkända | [0000000120424853](https://isni.org/isni/0000000120424853) | [0000000081467745](https://isni.org/isni/0000000081467745) | Joint vs individual |
| 48 | `klmr\|g\|1894` | ger | Susanna | Susanna | [0000000109085897](https://isni.org/isni/0000000109085897) | [0000000368555240](https://isni.org/isni/0000000368555240) | Possible duplicate |
| 49 | `krgr\|m\|1943` | ger | Der Gott hinter dem Fenster | Der Gott hinter dem Fenster | [0000000108042000](https://isni.org/isni/0000000108042000) | [0000000109277522](https://isni.org/isni/0000000109277522) | Unresolved |
| 50 | `ks\|k\|1935` | eng | One flew over the cuckoo's nest | One flew over the cuckoo’s nest | [0000000081738365](https://isni.org/isni/0000000081738365) | [0000000003216780](https://isni.org/isni/0000000003216780) | Registry merge |
| 51 | `k\|m\|1947` | eng | The future of humanity : terraforming Mars, interstellar travel, immortality and our destiny beyond Earth | The Future of Humanity: Terraforming Mars, Interstellar Travel, Immortality, and Our Destiny Beyond Earth | [0000000118217943](https://isni.org/isni/0000000118217943) | [0000000118219498](https://isni.org/isni/0000000118219498) | Registry merge |
| 52 | `k\|m\|1947` | eng | The God equation | The God equation | [0000000118217943](https://isni.org/isni/0000000118217943) | [0000000118219498](https://isni.org/isni/0000000118219498) | Registry merge |
| 53 | `k\|m\|1947` | eng | Physics of the future | Physics of the future | [0000000118217943](https://isni.org/isni/0000000118217943) | [0000000118219498](https://isni.org/isni/0000000118219498) | Registry merge |
| 54 | `k\|m\|1947` | eng | Physics of the impossible | Physics of the impossible | [0000000118217943](https://isni.org/isni/0000000118217943) | [0000000118219498](https://isni.org/isni/0000000118219498) | Registry merge |
| 55 | `lkr\|m\|1947` | eng | Bruno, chief of police | Bruno, Chief of Police | [0000000435222527](https://isni.org/isni/0000000435222527) | [000000011074698X](https://isni.org/isni/000000011074698X) | Registry merge |
| 56 | `lrn\|s\|1934` | ita | Ieri, oggi, domani | Ieri, oggi, domani | [0000000109380570](https://isni.org/isni/0000000109380570) | [0000000368561843](https://isni.org/isni/0000000368561843) | Possible duplicate |
| 57 | `ls\|s\|1978` | ara | ʽAlâ khat Greenwich | Ala Khatt Greenwich | [000000051309631X](https://isni.org/isni/000000051309631X) | [0000000500033598](https://isni.org/isni/0000000500033598) | Possible duplicate |
| 58 | `lvcrft\|h\|1890` | eng | At the mountains of madness | At the mountains of madness | [0000000121371765](https://isni.org/isni/0000000121371765) | [0000000368643291](https://isni.org/isni/0000000368643291) | Separate name record |
| 59 | `lvcrft\|h\|1890` | eng | The call of Cthulhu | The Call of Cthulhu | [0000000121371765](https://isni.org/isni/0000000121371765) | [0000000368643291](https://isni.org/isni/0000000368643291) | Separate name record |
| 60 | `lvcrft\|h\|1890` | eng | The Case of Charles Dexter Ward | The case of Charles Dexter Ward | [0000000121371765](https://isni.org/isni/0000000121371765) | [0000000368643291](https://isni.org/isni/0000000368643291) | Separate name record |
| 61 | `lvcrft\|h\|1890` | eng | The Dunwich horror | The Dunwich horror | [0000000121371765](https://isni.org/isni/0000000121371765) | [0000000368643291](https://isni.org/isni/0000000368643291) | Separate name record |
| 62 | `lvcrft\|h\|1890` | eng | The shadow over Innsmouth | Shadow Over Innsmouth | [0000000121371765](https://isni.org/isni/0000000121371765) | [0000000368643291](https://isni.org/isni/0000000368643291) | Separate name record |
| 63 | `lvcrft\|h\|1890` | eng | The whisperer in darkness | The whisperer in darkness | [0000000121371765](https://isni.org/isni/0000000121371765) | [0000000368643291](https://isni.org/isni/0000000368643291) | Separate name record |
| 64 | `l\|g\|1906` | ger | Der Weg zur Grenze | Der Weg zur Grenze | [000000011631204X](https://isni.org/isni/000000011631204X) | [000000036860345X](https://isni.org/isni/000000036860345X) | Separate name record |
| 65 | `mcdnld\|i\|1960` | eng | Moon rising | Moon Rising | [0000000386938616](https://isni.org/isni/0000000386938616) | [0000000109216260](https://isni.org/isni/0000000109216260) | Registry merge |
| 66 | `mgr\|g\|1954` | eng | Wicked | Wicked | [0000000083948024](https://isni.org/isni/0000000083948024) | [0000000401818947](https://isni.org/isni/0000000401818947) | Registry merge |
| 67 | `mk\|r\|1978` | eng | The great believers | The great believers | [0000000108268974](https://isni.org/isni/0000000108268974) | [000000014027969X](https://isni.org/isni/000000014027969X) | Registry merge |
| 68 | `mk\|r\|1978` | eng | I have some questions for you | I have some questions for you | [0000000108268974](https://isni.org/isni/0000000108268974) | [000000014027969X](https://isni.org/isni/000000014027969X) | Registry merge |
| 69 | `mlprt\|c\|1898` | ita | La Pelle | La pelle | [0000000121347976](https://isni.org/isni/0000000121347976) | [0000000368642547](https://isni.org/isni/0000000368642547) | Separate name record |
| 70 | `mlr\|j\|1970` | eng | Democracy rules | Democracy rules | [0000000374471457](https://isni.org/isni/0000000374471457) | [0000000081690672](https://isni.org/isni/0000000081690672) | Registry merge |
| 71 | `mlr\|j\|1970` | ger | Furcht und Freiheit | Furcht und Freiheit | [0000000374471457](https://isni.org/isni/0000000374471457) | [0000000081690672](https://isni.org/isni/0000000081690672) | Registry merge |
| 72 | `mntgmr\|l\|1874` | eng | Anne of Avonlea | Anne of Avonlea | [000000012022865X](https://isni.org/isni/000000012022865X) | [0000000368627574](https://isni.org/isni/0000000368627574) | Possible duplicate |
| 73 | `mntgmr\|l\|1874` | eng | Anne of Green Gables | Anne of Green Gables | [000000012022865X](https://isni.org/isni/000000012022865X) | [0000000368627574](https://isni.org/isni/0000000368627574) | Possible duplicate |
| 74 | `mntgmr\|l\|1874` | eng | Anne of the island | Anne of the island | [000000012022865X](https://isni.org/isni/000000012022865X) | [0000000368627574](https://isni.org/isni/0000000368627574) | Possible duplicate |
| 75 | `mntgmr\|l\|1874` | eng | Chronicles of Avonlea | Chronicles of Avonlea | [000000012022865X](https://isni.org/isni/000000012022865X) | [0000000368627574](https://isni.org/isni/0000000368627574) | Possible duplicate |
| 76 | `mntgmr\|l\|1874` | eng | Jane of Lantern Hill | Jane of Lantern Hill | [000000012022865X](https://isni.org/isni/000000012022865X) | [0000000368627574](https://isni.org/isni/0000000368627574) | Possible duplicate |
| 77 | `mntgmr\|l\|1874` | eng | Pat of Silver Bush | Pat of Silver Bush | [000000012022865X](https://isni.org/isni/000000012022865X) | [0000000368627574](https://isni.org/isni/0000000368627574) | Possible duplicate |
| 78 | `mntgmr\|l\|1874` | eng | Rainbow valley | Rainbow Valley | [000000012022865X](https://isni.org/isni/000000012022865X) | [0000000368627574](https://isni.org/isni/0000000368627574) | Possible duplicate |
| 79 | `mrsn\|t\|1931` | eng | The bluest eye | The Bluest Eye | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 80 | `mrsn\|t\|1931` | eng | God help the child | God help the child | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 81 | `mrsn\|t\|1931` | eng | Home | Home | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 82 | `mrsn\|t\|1931` | eng | Jazz | Jazz | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 83 | `mrsn\|t\|1931` | eng | Love | Love | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 84 | `mrsn\|t\|1931` | eng | The origin of others | The origin of others | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 85 | `mrsn\|t\|1931` | eng | Paradise | Paradise | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 86 | `mrsn\|t\|1931` | eng | Song of Solomon | Song of Solomon | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 87 | `mrsn\|t\|1931` | eng | The source of self-regard | The Source of Self-Regard | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 88 | `mrsn\|t\|1931` | eng | Sula | Sula | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 89 | `mrsn\|t\|1931` | eng | Tar Baby | Tar Baby | [0000000121037927](https://isni.org/isni/0000000121037927) | [0000000368636040](https://isni.org/isni/0000000368636040) | Registry merge |
| 90 | `ms\|p\|1920` | eng | The Black tower | The black tower | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 91 | `ms\|p\|1920` | eng | A certain justice | A certain justice | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 92 | `ms\|p\|1920` | eng | Cover her face | Cover her face | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 93 | `ms\|p\|1920` | eng | Death of an expert witness | Death of an expert witness | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 94 | `ms\|p\|1920` | eng | Devices and desires | Devices and desires | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 95 | `ms\|p\|1920` | eng | A Mind to murder | A mind to murder | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 96 | `ms\|p\|1920` | eng | The mistletoe murder and other stories | The mistletoe murder and  other stories | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 97 | `ms\|p\|1920` | eng | Original sin | Original sin | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 98 | `ms\|p\|1920` | eng | The skull beneath the skin | The skull beneath the skin | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 99 | `ms\|p\|1920` | eng | A Taste for death | A taste for death | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 100 | `ms\|p\|1920` | eng | An Unsuitable job for a woman | An unsuitable job for a woman | [0000000120317249](https://isni.org/isni/0000000120317249) | [0000000368630220](https://isni.org/isni/0000000368630220) | Separate name record |
| 101 | `mt\|e\|1981` | ita | Domani e per sempre | Domani e per sempre | [000000051420524X](https://isni.org/isni/000000051420524X) | [0000000466561169](https://isni.org/isni/0000000466561169) | Possible duplicate |
| 102 | `ptzs\|o\|1970` | ger | Die Henkerstochter | Die Henkerstochter | [0000000437027311](https://isni.org/isni/0000000437027311) | [0000000120205757](https://isni.org/isni/0000000120205757) | Registry merge |
| 103 | `ptzs\|o\|1970` | ger | Die Henkerstochter und der König der Bettler | Die Henkerstochter und der König der Bettler | [0000000437027311](https://isni.org/isni/0000000437027311) | [0000000120205757](https://isni.org/isni/0000000120205757) | Registry merge |
| 104 | `ptzs\|o\|1970` | ger | Die Henkerstochter und der schwarze Mönch | Die Henkerstochter und der schwarze Mönch | [0000000437027311](https://isni.org/isni/0000000437027311) | [0000000120205757](https://isni.org/isni/0000000120205757) | Registry merge |
| 105 | `rmnsn\|r\|1984` | ukr | Kudi ì zvìdki | Kudy i zvidky | [0000000370841908](https://isni.org/isni/0000000370841908) | [0000000444727922](https://isni.org/isni/0000000444727922) | Registry merge |
| 106 | `rmnsn\|r\|1984` | ukr | Â tak baču | Ja tak baču | [0000000370841908](https://isni.org/isni/0000000370841908) | [0000000444727922](https://isni.org/isni/0000000444727922) | Registry merge |
| 107 | `sct\|r\|1868` | eng | Scott's last expedition | Scott's last expedition | [0000000108914817](https://isni.org/isni/0000000108914817) | [0000000121371976](https://isni.org/isni/0000000121371976) | Registry merge |
| 108 | `slz\|c\|1922` | eng | The complete Peanuts | The complete Peanuts | [0000000369448578](https://isni.org/isni/0000000369448578) | [0000000114707435](https://isni.org/isni/0000000114707435) | Registry merge |
| 109 | `snbrg\|a\|1874` | ger | Harmonielehre | Harmonielehre | [000000012095618X](https://isni.org/isni/000000012095618X) | [0000000070535669](https://isni.org/isni/0000000070535669) | Registry merge |
| 110 | `sthl\|s\|1963` | ger | Das Kind in dir muss Heimat finden | Das Kind in dir muss Heimat finden | [0000000465990746](https://isni.org/isni/0000000465990746) | [0000000028025008](https://isni.org/isni/0000000028025008) | Registry merge |
| 111 | `sthl\|s\|1963` | ger | Nestwärme, die Flügel verleiht | Nestwärme, die Flügel verleiht | [0000000465990746](https://isni.org/isni/0000000465990746) | [0000000028025008](https://isni.org/isni/0000000028025008) | Registry merge |
| 112 | `sthl\|s\|1963` | ger | Sonnenkind und Schattenkind | Sonnenkind und Schattenkind | [0000000465990746](https://isni.org/isni/0000000465990746) | [0000000028025008](https://isni.org/isni/0000000028025008) | Registry merge |
| 113 | `sztbr\|b\|1980` | eng | Fading memories | Fading memories | [0000000463460549](https://isni.org/isni/0000000463460549) | [0000000113972923](https://isni.org/isni/0000000113972923) | Possible duplicate |
| 114 | `tn\|m\|1835` | eng | Adventures of Huckleberry Finn | Adventures of Huckleberry Finn | [0000000121324854](https://isni.org/isni/0000000121324854) | [0000000368641704](https://isni.org/isni/0000000368641704) | Possible duplicate |
| 115 | `tn\|m\|1835` | eng | Adventures of Tom Sawyer | The Adventures of Tom Sawyer | [0000000121324854](https://isni.org/isni/0000000121324854) | [0000000368641704](https://isni.org/isni/0000000368641704) | Possible duplicate |
| 116 | `tn\|m\|1835` | eng | A double barrelled detective story | A double-barrelled detective story | [0000000121324854](https://isni.org/isni/0000000121324854) | [0000000368641704](https://isni.org/isni/0000000368641704) | Possible duplicate |
| 117 | `tn\|m\|1835` | eng | Letters from the earth | Letters from the earth | [0000000121324854](https://isni.org/isni/0000000121324854) | [0000000368641704](https://isni.org/isni/0000000368641704) | Possible duplicate |
| 118 | `tn\|m\|1835` | eng | The man that corrupted Hadleyburg | The man that corrupted Hadleyburg | [0000000121324854](https://isni.org/isni/0000000121324854) | [0000000368641704](https://isni.org/isni/0000000368641704) | Possible duplicate |
| 119 | `tn\|m\|1835` | eng | The purloining of prince Oleomargarine | The purloining of Prince Oleomargarine | [0000000121324854](https://isni.org/isni/0000000121324854) | [0000000368641704](https://isni.org/isni/0000000368641704) | Possible duplicate |
| 120 | `tn\|m\|1835` | eng | Tom Sawyer detective | Tom Sawyer, Detective | [0000000121324854](https://isni.org/isni/0000000121324854) | [0000000368641704](https://isni.org/isni/0000000368641704) | Possible duplicate |
| 121 | `tn\|m\|1835` | eng | What is man ? | What is man? | [0000000121324854](https://isni.org/isni/0000000121324854) | [0000000368641704](https://isni.org/isni/0000000368641704) | Possible duplicate |
| 122 | `trgt\|g\|1894` | ger | Effingers | Effingers | [0000000109587619](https://isni.org/isni/0000000109587619) | [0000000368564112](https://isni.org/isni/0000000368564112) | Possible duplicate |
| 123 | `trgt\|g\|1894` | ger | Käsebier erobert den Kurfürstendamm | Käsebier erobert den Kurfürstendamm | [0000000109587619](https://isni.org/isni/0000000109587619) | [0000000368564112](https://isni.org/isni/0000000368564112) | Possible duplicate |
| 124 | `trnr\|t\|1939` | eng | My love story | My Love Story | [0000000385528316](https://isni.org/isni/0000000385528316) | [0000000120286171](https://isni.org/isni/0000000120286171) | Registry merge |
