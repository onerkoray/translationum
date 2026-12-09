# Cross-catalogue review sample (BnF × DNB)

**Review status: AI-assisted pre-review. Independent human adjudication is pending.**

The table contains 60 of 13,046 candidate joins, selected by SHA-256 of
the key. Each join groups records by the inferred creator, original
language and source title. The catalogues include translations into French,
German and other languages.

## Counting works and volumes

Count a documented multi-part original as one work when both catalogues
identify its components as parts of that original. A common series title
alone is insufficient evidence. Count distinct originals and separately
created adaptations as separate works. Keep volume alignment as a separate
judgment, with a match only when both records identify the same component.
Mark abridgments, excerpts and omnibus records with their scope. A common
work link does not establish that the editions cover the same text.

The initial pre-review classified 56 matches, two wrong joins and two open
cases. Applying the work rule to row 17 supports one additional work match.
This is an AI-assisted determination. Independent human adjudication is
pending, and the sample does not establish corpus-wide precision.

| Provisional verdict | Rows | Meaning |
|---|---:|---|
| `ok` | 57 | The records examined support the same original work. |
| `wrong` | 2 | The cluster includes a separately created work or adaptation. |
| `unresolved` | 1 | The relationship between versions needs human adjudication. |

The review compared all 115 BnF and 118 DNB records linked in the table
using the [BnF SRU catalogue](https://api.bnf.fr/fr/api-sru-catalogue-general)
and the [DNB SRU catalogue](https://www.dnb.de/sru). It checked creator and
translation credits, published and original titles, and volume, contents
or genre when available. For rows 2, 4, 18, 20, 36, 39 and 57, where a
catalogue lists more records than the table links, additional author and
title searches supplied supporting evidence. The table's record totals
come from the original dumps, with at most five links per catalogue per
row. Review coverage for the seven rows includes the linked records and
additional matches returned by the live searches.

| # | Person key | Lang. | BnF original titles (records) | DNB original titles (records) | BnF records | DNB records | Verdict |
|---|---|---|---|---|---|---|---|
| 1 | `crks|s|1911` | gre | Hī léschī (1) | Ē leschē (1) | [FRBNF467794690000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF467794690000006) | [1079285784](https://d-nb.info/1079285784) | ok |
| 2 | `grs|g|1927` | ger | Die Blechtrommel (8) | Die Blechtrommel (15) | [FRBNF346312350000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF346312350000009), [FRBNF346518700000008](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF346518700000008), [FRBNF346583970000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF346583970000006), [FRBNF346742800000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF346742800000002), [FRBNF352187080000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF352187080000004) | [1056918101](https://d-nb.info/1056918101), [1078041806](https://d-nb.info/1078041806), [1084592606](https://d-nb.info/1084592606), [1084601664](https://d-nb.info/1084601664), [108460244X](https://d-nb.info/108460244X) | ok |
| 3 | `l|b|1977` | nor | Slapsefjell (1) | Slapsefjell (1) | [FRBNF425688540000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF425688540000004) | [1097607682](https://d-nb.info/1097607682) | ok |
| 4 | `krgrs|m|1976` | ger | 50 Erfolgsmodelle (2) | 50 Erfolgsmodelle (7) | [FRBNF427662040000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF427662040000006), [FRBNF455897300000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF455897300000004) | [1033482420](https://d-nb.info/1033482420), [1046697064](https://d-nb.info/1046697064), [1067597336](https://d-nb.info/1067597336), [1107208815](https://d-nb.info/1107208815), [1163963712](https://d-nb.info/1163963712) | ok |
| 5 | `ptk|a|1984` | eng | The accidental empress (2) | The Accidental Empress (1); The accidental empress (2) | [FRBNF45345783000000X](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF45345783000000X), [FRBNF455801950000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF455801950000005) | [1231244682](https://d-nb.info/1231244682), [1243657154](https://d-nb.info/1243657154), [1244446300](https://d-nb.info/1244446300) | ok |
| 6 | `mf|c|1943` | eng | The democratic paradox (2) | The democratic paradox (1) | [FRBNF45189902000000X](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF45189902000000X), [FRBNF455491970000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF455491970000006) | [1149962941](https://d-nb.info/1149962941) | ok |
| 7 | `smt|w|2000` | eng | Black shield maiden (1) | Black shield maiden (1); The Black Shield Maiden (1) | [FRBNF476182360000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF476182360000007) | [1254680624](https://d-nb.info/1254680624), [1347831657](https://d-nb.info/1347831657) | ok |
| 8 | `rhs|j|1890` | eng | Wide Sargasso sea (4) | Wide Sargasso Sea (2) | [FRBNF345883760000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF345883760000004), [FRBNF352332140000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF352332140000009), [FRBNF35789946000000X](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF35789946000000X), [FRBNF392298720000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF392298720000006) | [1096200244](https://d-nb.info/1096200244), [1118745426](https://d-nb.info/1118745426) | ok |
| 9 | `hndk|p|1942` | ger | Versuch über die Jukebox (1) | Versuch über die Jukebox (1) | [FRBNF355240210000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF355240210000001) | [1184319456](https://d-nb.info/1184319456) | ok |
| 10 | `brk|j|1936` | eng | Crusader's cross (2) | Crusader’s cross (1) | [FRBNF414982770000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF414982770000002), [FRBNF426378450000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF426378450000002) | [1156337135](https://d-nb.info/1156337135) | ok |
| 11 | `hrgrv|k|1990` | eng | The mercies (5) | The Mercies (1); The mercies (2) | [FRBNF466205790000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF466205790000006), [FRBNF466267570000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF466267570000007), [FRBNF467868480000008](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF467868480000008), [FRBNF468485790000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF468485790000005), [FRBNF468912280000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF468912280000006) | [1198619937](https://d-nb.info/1198619937), [1205654631](https://d-nb.info/1205654631), [1220716162](https://d-nb.info/1220716162) | ok |
| 12 | `mrl|c|1890` | eng | Parnassus on wheels (1) | Parnassus on wheels (1) | [FRBNF485587060000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF485587060000009) | [1099722683](https://d-nb.info/1099722683) | ok |
| 13 | `rn|d|1977` | eng | Strange flowers (1) | Strange flowers (2) | [FRBNF485327570000003](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF485327570000003) | [1285605667](https://d-nb.info/1285605667), [1322722064](https://d-nb.info/1322722064) | ok |
| 14 | `rl|r|1973` | eng | Fangirl (5) | Fangirl (1) | [FRBNF437723200000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF437723200000002), [FRBNF442846260000003](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF442846260000003), [FRBNF455241950000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF455241950000001), [FRBNF485580710000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF485580710000009), [FRBNF486199950000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF486199950000002) | [1171738595](https://d-nb.info/1171738595) | wrong |
| 15 | `hstn|b|1954` | eng | There is more (1) | There is More (1); There is more (1) | [FRBNF457180320000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF457180320000006) | [1154728838](https://d-nb.info/1154728838), [1162005858](https://d-nb.info/1162005858) | ok |
| 16 | `hsfr|m|1920` | ger | Wir Töten Stella (1); Wir töten Stella (1) | Wir töten Stella (5) | [FRBNF348762790000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF348762790000006), [FRBNF357730420000000](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF357730420000000) | [1236707540](https://d-nb.info/1236707540), [1279340630](https://d-nb.info/1279340630), [132274792X](https://d-nb.info/132274792X), [1341914410](https://d-nb.info/1341914410), [1368824714](https://d-nb.info/1368824714) | ok |
| 17 | `crtrsc|m|1956` | rum | Orbitor (1) | Orbitor (2) | [FRBNF370778660000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF370778660000009) | [1069867446](https://d-nb.info/1069867446), [1318173728](https://d-nb.info/1318173728) | ok |
| 18 | `hs|h|1877` | ger | Gertrud (4) | Gertrud (10) | [FRBNF347056470000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF347056470000001), [FRBNF347782410000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF347782410000005), [FRBNF354247920000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF354247920000009), [FRBNF357248830000003](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF357248830000003) | [1067265635](https://d-nb.info/1067265635), [1076931723](https://d-nb.info/1076931723), [1187681520](https://d-nb.info/1187681520), [1197083820](https://d-nb.info/1197083820), [1203334648](https://d-nb.info/1203334648) | ok |
| 19 | `rsr|j|1940` | eng | Be careful what you wish for (3) | Be careful what you wish for (1) | [FRBNF445230290000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF445230290000004), [FRBNF450397200000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF450397200000006), [FRBNF475727500000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF475727500000005) | [1080813179](https://d-nb.info/1080813179) | ok |
| 20 | `bnlc|j|1966` | ger | Bretonisches Gold (1) | Bretonisches Gold (20) | [FRBNF450267610000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF450267610000001) | [1071422367](https://d-nb.info/1071422367), [1072571773](https://d-nb.info/1072571773), [1073620174](https://d-nb.info/1073620174), [1096175711](https://d-nb.info/1096175711), [1098454170](https://d-nb.info/1098454170) | ok |
| 21 | `nznsbrgr|h|1929` | ger | Tumult (1) | Tumult (2) | [FRBNF455060730000000](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF455060730000000) | [1084127598](https://d-nb.info/1084127598), [1101489219](https://d-nb.info/1101489219) | ok |
| 22 | `sczr|p|1956` | eng | Emotionally healthy spirituality (1) | Emotionally healthy spirituality (2) | [FRBNF455056510000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF455056510000001) | [1016547757](https://d-nb.info/1016547757), [1184926905](https://d-nb.info/1184926905) | ok |
| 23 | `hmd|s|1969` | eng | Living a feminist life (2) | Living a feminist life (1) | [FRBNF474333630000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF474333630000009), [FRBNF485048380000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF485048380000001) | [1121124321](https://d-nb.info/1121124321) | ok |
| 24 | `kng|s|1947` | eng | Misery (3) | Misery (1) | [FRBNF354802830000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF354802830000006), [FRBNF357066590000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF357066590000009), [FRBNF388787590000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF388787590000007) | [1244849596](https://d-nb.info/1244849596) | ok |
| 25 | `ls|i|1926` | eng | The rivers North of the future (1) | The rivers north of the future (1) | [FRBNF410120130000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF410120130000007) | [1219011630](https://d-nb.info/1219011630) | ok |
| 26 | `hmrskld|d|1905` | swe | Vägmärken (1) | Vägmärken (1) | [FRBNF424243060000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF424243060000004) | [1079354786](https://d-nb.info/1079354786) | ok |
| 27 | `stm|p|1963` | ger | Wir fliegen (1) | Wir fliegen (2) | [FRBNF421982310000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF421982310000007) | [1081164042](https://d-nb.info/1081164042), [1125386193](https://d-nb.info/1125386193) | ok |
| 28 | `mk|g|1946` | dut | Grote verwachtingen (1) | Grote verwachtingen (2) | [FRBNF471691960000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF471691960000009) | [1207858986](https://d-nb.info/1207858986), [1244859761](https://d-nb.info/1244859761) | ok |
| 29 | `std|p|1982` | eng | Amos McGee misses the bus (1) | Amos McGee misses the bus (1) | [FRBNF469521810000000](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF469521810000000) | [1284097692](https://d-nb.info/1284097692) | ok |
| 30 | `glvnc|t|1972` | ger | Carl Haffners Liebe zum Unentschieden (1) | Carl Haffners Liebe zum Unentschieden (1) | [FRBNF372193280000003](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF372193280000003) | [1081379294](https://d-nb.info/1081379294) | ok |
| 31 | `ctn|e|1985` | eng | Birnam Wood (2) | Birnam wood (3) | [FRBNF47402083000000X](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF47402083000000X), [FRBNF48638691000000X](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF48638691000000X) | [1308686234](https://d-nb.info/1308686234), [1323035613](https://d-nb.info/1323035613), [1361915730](https://d-nb.info/1361915730) | ok |
| 32 | `sngr|n|1956` | eng | The survival game (1) | The survival game (2) | [FRBNF458031120000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF458031120000005) | [1168254574](https://d-nb.info/1168254574), [1206365102](https://d-nb.info/1206365102) | ok |
| 33 | `mrgln|p|1944` | eng | Lost lake (1) | Lost Lake (1) | [FRBNF413713130000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF413713130000009) | [1207988480](https://d-nb.info/1207988480) | ok |
| 34 | `dlcrz|m|1971` | eng | The isle of the lost (2) | The isle of the lost (1) | [FRBNF443795850000000](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF443795850000000), [FRBNF456484970000000](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF456484970000000) | [107823793X](https://d-nb.info/107823793X) | ok |
| 35 | `rskft|k|1975` | nor | Alle sammen teller (1) | Alle sammen teller (1) | [FRBNF458082410000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF458082410000005) | [130834600X](https://d-nb.info/130834600X) | ok |
| 36 | `ms|p|1920` | eng | An Unsuitable job for a woman (2); An unsuitable job for a woman (4) | An unsuitable job for a woman (1) | [FRBNF347446110000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF347446110000009), [FRBNF349045870000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF349045870000002), [FRBNF355663720000000](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF355663720000000), [FRBNF358007610000008](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF358007610000008), [FRBNF399305580000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF399305580000002) | [1170418864](https://d-nb.info/1170418864) | ok |
| 37 | `kbtzn|j|1944` | eng | Letting everything become your teacher (2) | Letting everything become your teacher (3) | [FRBNF437904250000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF437904250000002), [FRBNF442797440000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF442797440000006) | [1207782734](https://d-nb.info/1207782734), [120929463X](https://d-nb.info/120929463X), [122595827X](https://d-nb.info/122595827X) | ok |
| 38 | `lstgr|g|1963` | ger | Die Schuld der Anderen (1) | Die Schuld der anderen (1) | [FRBNF451461950000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF451461950000007) | [112876539X](https://d-nb.info/112876539X) | ok |
| 39 | `bzt|d|1906` | ita | Il Deserto dei Tartari (5); Il deserto dei Tartari (5) | Il deserto dei Tartari (1) | [FRBNF345940420000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF345940420000005), [FRBNF346096990000003](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF346096990000003), [FRBNF346985420000003](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF346985420000003), [FRBNF347461900000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF347461900000004), [FRBNF352110980000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF352110980000001) | [1183825331](https://d-nb.info/1183825331) | ok |
| 40 | `grsm|j|1955` | eng | A time to kill (5) | A Time to Kill (1); A time to kill (1) | [FRBNF357265720000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF357265720000002), [FRBNF357325140000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF357325140000004), [FRBNF358141530000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF358141530000005), [FRBNF358241310000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF358241310000001), [FRBNF358604480000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF358604480000001) | [1163832316](https://d-nb.info/1163832316), [139528606X](https://d-nb.info/139528606X) | ok |
| 41 | `hf|w|1802` | ger | Zwerg Nase (3) | Zwerg Nase (1) | [FRBNF347324640000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF347324640000009), [FRBNF367104760000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF367104760000007), [FRBNF438598260000000](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF438598260000000) | [106832239X](https://d-nb.info/106832239X) | ok |
| 42 | `frtzs|h|1943` | ger | Eine Formel verändert die Welt (1) | Eine Formel verändert die Welt (1) | [FRBNF367115200000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF367115200000001) | [1129708713](https://d-nb.info/1129708713) | ok |
| 43 | `gbrl|m|1980` | ger | Der Sinn des Denkens (2) | Der Sinn des Denkens (5) | [FRBNF456722030000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF456722030000007), [FRBNF467383440000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF467383440000002) | [1180330994](https://d-nb.info/1180330994), [1185075925](https://d-nb.info/1185075925), [1185077073](https://d-nb.info/1185077073), [1227905955](https://d-nb.info/1227905955), [1243000244](https://d-nb.info/1243000244) | ok |
| 44 | `hdgr|m|1889` | ger | Parmenides (1) | Parmenides (1) | [FRBNF423549380000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF423549380000009) | [1265412359](https://d-nb.info/1265412359) | ok |
| 45 | `tlkn|j|1892` | eng | The Father Christmas letters (1) | The Father Christmas letters (1) | [FRBNF345862110000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF345862110000005) | [1207860719](https://d-nb.info/1207860719) | ok |
| 46 | `gbn|e|1737` | eng | The history of the decline and fall of the Roman Empire (1) | History of the decline and fall of the Roman Empire (1) | [FRBNF353035020000006](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF353035020000006) | [1117035875](https://d-nb.info/1117035875) | ok |
| 47 | `b|r|1972` | eng | Come again (1) | Come Again (1); Come again (1) | [FRBNF467811840000003](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF467811840000003) | [1244853305](https://d-nb.info/1244853305), [1258710838](https://d-nb.info/1258710838) | ok |
| 48 | `rgs|r|1979` | eng | Miss Peregrine's home for peculiar children (3) | Miss Peregrine's home for peculiar children (4) | [FRBNF451255650000008](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF451255650000008), [FRBNF451336490000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF451336490000004), [FRBNF452118110000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF452118110000004) | [1079403701](https://d-nb.info/1079403701), [1097765245](https://d-nb.info/1097765245), [1098206606](https://d-nb.info/1098206606), [1264374917](https://d-nb.info/1264374917) | wrong |
| 49 | `hrvt|o|1901` | ger | Geschichten aus dem Wiener Wald (3) | Geschichten aus dem Wiener Wald (2) | [FRBNF411235760000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF411235760000005), [FRBNF474234530000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF474234530000004), [FRBNF47423527000000X](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF47423527000000X) | [1303192667](https://d-nb.info/1303192667), [1309073759](https://d-nb.info/1309073759) | unresolved |
| 50 | `sml|j|1924` | ger | Bitte, lasst die Blumen leben (1) | Bitte, lasst die Blumen leben (1) | [FRBNF347700190000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF347700190000007) | [1191841553](https://d-nb.info/1191841553) | ok |
| 51 | `dtmr|p|1978` | eng | Immune (1) | Immune (5) | [FRBNF469780850000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF469780850000009) | [1229759166](https://d-nb.info/1229759166), [123181926X](https://d-nb.info/123181926X), [1255039981](https://d-nb.info/1255039981), [1255043032](https://d-nb.info/1255043032), [1369580428](https://d-nb.info/1369580428) | ok |
| 52 | `br|s|1955` | eng | The Kaiser's web (2); The kaiser's web (1) | The Kaiser's web (1) | [FRBNF468618050000003](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF468618050000003), [FRBNF468681520000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF468681520000007), [FRBNF471808920000004](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF471808920000004) | [1244857440](https://d-nb.info/1244857440) | ok |
| 53 | `sndr|s|1976` | eng | Destiny (1) | Destiny (1) | [FRBNF466869350000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF466869350000002) | [1220796417](https://d-nb.info/1220796417) | ok |
| 54 | `csr|l|1971` | ita | Storia della pasta in dieci piatti (1) | Storia della pasta in dieci piatti (1) | [FRBNF469921270000000](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF469921270000000) | [1229529659](https://d-nb.info/1229529659) | ok |
| 55 | `mrgn|r|1965` | eng | The dark defiles (1) | The dark defiles (1) | [FRBNF450674760000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF450674760000007) | [1181231124](https://d-nb.info/1181231124) | ok |
| 56 | `hrst|j|1970` | nor | Vinterstengt (2) | Vinterstengt (2) | [FRBNF452614580000007](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF452614580000007), [FRBNF468496740000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF468496740000009) | [1147323550](https://d-nb.info/1147323550), [124209783X](https://d-nb.info/124209783X) | ok |
| 57 | `grsm|j|1955` | eng | The reckoning (3) | The Reckoning (1); The reckoning (7) | [FRBNF465364950000002](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF465364950000002), [FRBNF465725390000005](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF465725390000005), [FRBNF467238790000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF467238790000009) | [1170485324](https://d-nb.info/1170485324), [1170497675](https://d-nb.info/1170497675), [117967538X](https://d-nb.info/117967538X), [1198617772](https://d-nb.info/1198617772), [1198620595](https://d-nb.info/1198620595) | ok |
| 58 | `prst|m|1871` | fre | Le côté de Guermantes (1) | Le côté de Guermantes (2) | [FRBNF450719100000009](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF450719100000009) | [1141208741](https://d-nb.info/1141208741), [1324700491](https://d-nb.info/1324700491) | ok |
| 59 | `md|j|1912` | por | Mar morto (1) | Mar morto (1) | [FRBNF34687421000000X](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF34687421000000X) | [1142126382](https://d-nb.info/1142126382) | ok |
| 60 | `stftr|a|1805` | ger | Bergkristall (1) | Bergkristall (1) | [FRBNF465767240000001](https://catalogue.bnf.fr/rechercher.do?motRecherche=FRBNF465767240000001) | [1225049911](https://d-nb.info/1225049911) | ok |

## Incorrect joins

| # | Finding | BnF | DNB |
|---|---|---|---|
| 14 | The French cluster includes Rainbow Rowell's novel and two volumes of its manga adaptation. The German edition translates the novel. The adaptation shares the original title used by the join. | [Novel](https://catalogue.bnf.fr/ark:/12148/cb43772320g), [manga vol. 3](https://catalogue.bnf.fr/ark:/12148/cb48558071x), [manga vol. 4](https://catalogue.bnf.fr/ark:/12148/cb486199950) | [Novel](https://d-nb.info/1171738595) |
| 48 | Both sides group Ransom Riggs's novel with the graphic adaptation drawn by Cassandra Jean. There are corresponding novel and comic records across the catalogues, and the single cluster conflates them. | [Novel](https://catalogue.bnf.fr/ark:/12148/cb45133649p), [graphic adaptation](https://catalogue.bnf.fr/ark:/12148/cb45125565x) | [Novel](https://d-nb.info/1098206606), [comic adaptation](https://d-nb.info/1079403701) |

## One work with different volumes

**17. Orbitor.** The linked BnF record is volume I. The DNB records are
*Der Körper* (II) and *Die Flügel* (III). The publisher and the German
bibliography identify the source trilogy. Work match: yes. Volume match:
no for these linked records. [BnF volume I](https://catalogue.bnf.fr/ark:/12148/cb37077866m),
[DNB volume II](https://d-nb.info/1318173728),
[DNB volume III](https://d-nb.info/1069867446),
[French bibliography](https://www.pol-editeur.com/index.php?numauteur=6172&spec=auteur),
[German bibliography](https://www.literaturhaus-graz.at/mitwirkende/mircea-cartarescu/).

## Joins requiring human adjudication

| # | Finding | BnF | DNB |
|---|---|---|---|
| 49 | The French records include distinct versions of Horváth's play. The Slovenian theatre programme's contents list the play text alongside other material. The Swiss German edition is a two-act dialect adaptation. Compare the scripts to establish which version each translates or adapts and how extensively the text was changed. | [First version](https://catalogue.bnf.fr/ark:/12148/cb47423453z), [second version](https://catalogue.bnf.fr/ark:/12148/cb47423527p) | [Slovenian programme](https://d-nb.info/1303192667), [programme contents](https://d-nb.info/1303192667/04), [Swiss German adaptation](https://d-nb.info/1309073759) |

## Scope differences within provisional matches

- **27.** The English *We're Flying* includes both *Wir fliegen* and
  *Seerücken*. The French record translates *Wir fliegen*. [BnF](https://catalogue.bnf.fr/ark:/12148/cb42198231j),
  [DNB](https://d-nb.info/1125386193),
  [Swiss National Bibliography, entry 686](https://ead.nb.admin.ch/web/sb-pdf/2012/sb201218.pdf#page=46).
- **28.** The French translation covers the expanded 1999–2022 edition of
  Geert Mak's *Grote verwachtingen*. DNB also includes the earlier
  1999–2019 edition. [BnF](https://catalogue.bnf.fr/ark:/12148/cb471691965),
  [DNB earlier edition](https://d-nb.info/1207858986),
  [DNB expanded edition](https://d-nb.info/1244859761).
- **36.** The French omnibus contains *An Unsuitable Job for a Woman* and two
  other P. D. James novels. DNB's linked edition is the standalone novel.
  [BnF omnibus](https://catalogue.bnf.fr/ark:/12148/cb355663729),
  [DNB standalone](https://d-nb.info/1170418864).
- **46.** The French Gibbon is an abridged edition. The German edition ends at
  the fall of the Western Empire. Both draw on the same original history.
  [BnF](https://catalogue.bnf.fr/ark:/12148/cb35303502c),
  [DNB](https://d-nb.info/1117035875).
- **58.** BnF records a Basque translation of *Le côté de Guermantes*.
  The linked German translations place the same component at a different
  number in their edition of Proust's larger work.
  [BnF Basque edition](https://catalogue.bnf.fr/ark:/12148/cb45071910n),
  [DNB German edition](https://d-nb.info/1141208741).
