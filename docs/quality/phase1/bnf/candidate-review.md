# Candidate rule: merged titles

**Review status: AI-assisted pre-review for human adjudication.**
Human decisions are pending.

The candidate joins 290 clusters through romanisation folding or removal
of an unmarked leading article. This review checks original-work identity.
Different volumes or excerpts may share the same original work. A separately
created adaptation can have its own work identity.

| Provisional verdict | Clusters | Meaning |
|---|---:|---|
| `ok` | 270 | The available evidence supports one original work. |
| `wrong` | 12 | The cluster contains records for distinct works. |
| `unresolved` | 8 | Source edition, adaptation, or selection needs adjudication. |

The review recovered 1,571 associated records for the 290 rows from the
[BnF 2025 book snapshot](../../bulk/bnf/livres-2025/). All 28 source files
matched their recorded SHA-256 digests, and the recovered groups reproduced
the original table. The [BnF catalogue](https://catalogue.bnf.fr/) supplemented
the snapshot with live records and work authorities. The review compares the
published title and credits (200), original title and part (454), series
and position (461), contents and notes where available, and the catalogue's
work links (500). The original-title column retains the display from the
candidate run. For example, rows 253 and 260 each show one printed title
because removing the article's non-sorting markers makes different keys
look identical. Their catalogue records reveal the collision.

The [published work rule](../README.md#rule) stays in use. The distinct
[precision sample](precision-sample.md) and the Phase 1 exit criterion remain
pending independent human adjudication.

| # | Key (author \| language \| title key) | Catalogued titles (records) | Verdict |
|---|---|---|---|
| 1 | 13556616 \| jpn \| rn knsn | Rurouni Kenshin (6); Rurōni Kenshin (45) | ok |
| 2 | 11907688 \| grc \| ds | Odussea (1); Odusseia (1); Odyssea (44); The Odyssey (1) | wrong |
| 3 | 14620304 \| jpn \| knk n gs | Konjiki no gash !! (3); Konjiki no gāsshu (30) | ok |
| 4 | 16699300 \| jpn \| s n nm | Sousei no onmyouji (8); Sōsei no onmyōji (25) | ok |
| 5 | 16626900 \| jpn \| tr mc n ndx | Toaru majutsu no index (14); Toaru majyutsu no index (16) | ok |
| 6 | 15919065 \| jpn \| knrntr grnd scn | Kenrantaru grand scene (1); Kenrantaru grande scene (25) | ok |
| 7 | 16186467 \| jpn \| md kn t 7 n n m | Yamada kun to 7 nin no majo (15); Yamada-kun to 7-nin no majyo (11) | ok |
| 8 | 17738364 \| jpn \| rg s n n sn | Yuragi-sô no Yuuna-san (2); Yuragi-sô no Yûna-san (22) | ok |
| 9 | 17116494 \| jpn \| rk d | Riku-dou (3); Riku-dō (20) | ok |
| 10 | 15061663 \| jpn \| k k hms | Kyo, koi wo hajimemasu (6); Kyou koi wo hajimemasu (16) | ok |
| 11 | 15559206 \| jpn \| kn s sgtr | Kanojo wa uso o aishisugiteru (7); Kanojo wa uso wo aishisugiteru (15) | ok |
| 12 | 15784337 \| jpn \| mn tnt ngm nr | Majin tantei nougami neuro (1); Majin tantei nōgami neuro (21) | ok |
| 13 | 15791633 \| jpn \| szm hrh n c | Suzumiya Haruhi no yuutsu (9); Suzumiya Haruhi no yūtsu (12) | wrong |
| 14 | 17067120 \| jpn \| bkts bnk g dkn | Bokutachi wa benkyou ga dekinai (20); Bokutachi wa benkyou ga deknai (1) | ok |
| 15 | 11920081 \| grc \| vt prl | Vita parallelae (1); Vitae parallelae (19) | ok |
| 16 | 17030018 \| jpn \| cm sn cms ds | Comi-san wa comyushou desu (2); Comi-san wa, comyusho desu (15); Comi-san wa, comyushou desu (3) | ok |
| 17 | 16515155 \| jpn \| snt nsn | Saint oniisan (2); Seinto oniisan (17) | ok |
| 18 | 17164805 \| jpn \| snk | Yojo senki (3); Youjo senki (16) | ok |
| 19 | 11901803 \| grc \| nsrdn | Encheiridion (1); Enchiridion (17) | ok |
| 20 | 16803241 \| jpn \| m mr t | Yume miru taiyo (10); Yume miru taiyou (8) | ok |
| 21 | 14584077 \| jpn \| k n hsk | Ueki no housoku (11); Ueki no hōsoku (5) | ok |
| 22 | 16992984 \| jpn \| mt sh n slv | Mato seihei no slave (11); Mato seihi no slave (4) | ok |
| 23 | 17807445 \| jpn \| rs n hm skc | Riso no hime seikatsu (5); Riso no himo seikatsu (10) | ok |
| 24 | 11891121 \| fre \| mont saint michel | Le Mont Saint-Michel (5); Le Mont-Saint-Michel (8); Mont-Saint-Michel (1) | unresolved |
| 25 | 15840849 \| jpn \| skn n qsr | Seikon no Qwaser (9); Seykon no Qwaser (5) | ok |
| 26 | 11887957 \| ara \| ktb l mqf | Kitbâb al-Mawâqif (3); Kitâb al-Mawâqif (5); Kitāb al-Mawāqif (3); Kitāb al-mawāqif (2) | ok |
| 27 | 11900477 \| rus \| prstpln nkzn | Prestouplenie i nakazanie (7); Prestouplénié i nakazanié (2); Prestuplenie i nakazanie (3) | ok |
| 28 | 11925110 \| rus \| dn dn vn dnsvc | Odin den'  Ivana Denisoviča (1); Odin den' Ivana Denisoviča (5); Odin denʹ  Ivana Denisoviča (4); Odin denʹ Ivana Denisoviča (2) | ok |
| 29 | 11926775 \| rus \| n krn | Anna Karenina (9); Anna Karina (2) | ok |
| 30 | 11926915 \| rus \| prv lbv | Pervaia lioubov (5); Pervaia lioubov' (1); Pervaâ lûbovʹ (1); Pervaïa lioubov' (3); Pervaĭa Lioubov' (1) | ok |
| 31 | 12202303 \| grc \| hstr rmn | Historia Romana (1); Historia Romanae (1); Historiae Romanae (9) | ok |
| 32 | 17023383 \| jpn \| sngk kn sgk | Shingeki ! Kyojin chugakkō (10); Shingeki ! Kyojin chuugakkō (1) | ok |
| 33 | 17764572 \| jpn \| msgt k mhs n stsmt | Machigatta ko wo mahoushojo ni shiteshimatta (9); Machigatta ko wo mahoushoujo ni shiteshimatta (2) | ok |
| 34 | 17956877 \| jpn \| hsnt sr nds | Hachinantte, sorewa naidesho ! (6); Hachinantte, sorewa naideshoi (5) | ok |
| 35 | 11908544 \| eng \| turn of the screw | The Turn of the screw (3); The turn of the screw (7) | ok |
| 36 | 11926775 \| rus \| vn mr | Vojna i mir (7); Voïna i mir (1); Voĭna I mir (1); Voĭna i mir (1) | ok |
| 37 | 12007375 \| rus \| kptnsk dk | Kapitanskaia dotchka (3); Kapitanskaâ dočka (6); Kapitanskaïa dotchka (1) | ok |
| 38 | 16679979 \| jpn \| srf f t nd sns gln 16 s n ctstrf | Seraph of the end : Ichinose Glenn, 16 sai no catastrophe (9); Seraph of the end : Ichinose Glenn, 16 sai no catastrophy (1) | ok |
| 39 | 12206638 \| jpn \| nr n mr | Noruuei no mori (1); Noruwei no mori (8) | ok |
| 40 | 12516065 \| jpn \| nm ktkr | Nami yo KiiteKure (1); Namiyo kiitekure (8) | ok |
| 41 | 16159757 \| jpn \| spr | Shūpiaria (1); Superior (8) | ok |
| 42 | 16525677 \| jpn \| h rd | Aoha raido (5); Aoha ride (4) | ok |
| 43 | 17950415 \| jpn \| gnbl | Gannibal (1); Gunnibal (8) | ok |
| 44 | 18021410 \| jpn \| sk mk d hrm | Isekai meikyu de harem wo (6); Isekai meikyu de haremu wo (3) | ok |
| 45 | 11891261 \| fre \| mont saint michel | Le Mont Saint-Michel (4); Le Mont-Saint-Michel (4) | unresolved |
| 46 | 11900477 \| rus \| brt krmzv | Brat'ia Karamazovy (2); Brat'â Karamazovy (5); Bratʹâ Karamazovy (1) | ok |
| 47 | 11907378 \| grc \| hstr | Historiae (7); Historiai (1) | ok |
| 48 | 11913283 \| eng \| sea wolf | The Sea wolf (3); The Sea-wolf (1); The sea wolf (3); The sea-wolf (1) | unresolved |
| 49 | 11918148 \| per \| rb t | Roba ̀īyāt (1); Roba´iyyāt (1); Robā īyāt (4); Robā' īyāt (1); Robā:':īyāt (1) | unresolved |
| 50 | 12523809 \| jpn \| hrkn ms | Harukana machi-e (7); Harukana machie (1) | ok |
| 51 | 15848299 \| jpn \| k n nkmr sn | Kyo no Nekomura-san (5); Kyou no Nekomura-san (2); Kyō no Nekomura-san (1) | ok |
| 52 | 17684841 \| jpn \| 30 s md dt dt mhk n nrs | 30-sai made dotei dato mahotsukai ni narerurashii (6); 30-sai made dotei dato mahotsukai ni narerureshii (2) | ok |
| 53 | 11888894 \| jpn \| hmt d sgk n hn | Hajimete deau suugaku no ehon (3); Hajimete deau suugaku nu ehon (4) | ok |
| 54 | 11904478 \| ara \| h lm l dn | Ih·yâ Ulûm al-Din (1); Iḥyā' ´ulūm al-dīn (3); Iḥyāʾ ʿulūm al-Dīn (1); ḥyā  'ulūm al-dīn (1); Îḥyā' 'ulūm al-dîn (1) | ok |
| 55 | 11925151 \| grc \| ntgn | Antigona (5); Antigonē (2) | ok |
| 56 | 11927730 \| por \| meu pe de laranja lima | Meu pé de laranja Lima (1); Meu pé de laranja lima (4); O meu pé de laranja lima (1); O meu pé́ de laranja lima (1) | ok |
| 57 | 11997811 \| rus \| bl gvrd | Belaia gvardiia (3); Belaâ gvardiâ (4) | ok |
| 58 | 12721255 \| fre \| salette marie sur nos chemins | La Salette : Marie sur nos chemins (7) | ok |
| 59 | 14630977 \| jpn \| rnb ns rkb n sn | Rainbow nisha rokubo no schichinin (5); Rainbow nisha rokubo no shichinin (2) | ok |
| 60 | 11895894 \| rus \| klmsk rskz | Kolymskie rasskazy (5); Kolymskiïé rasskazy (1) | ok |
| 61 | 11905286 \| rus \| trs bl b | Taras Boul'ba (4); Taras Bul'ba (2) | ok |
| 62 | 11917438 \| jpn \| mn | Meian (1); Mon (4); Mon. (1) | wrong |
| 63 | 11925110 \| rus \| rkv krps | Rakovyï korpus (2); Rakovyĭ korpous (2); Rakovyǐ korpous (2) | ok |
| 64 | 11926133 \| rus \| d vn | Diadia Vania (1); Dâdâ Vania (1); Dâdâ Vanâ (4) | ok |
| 65 | 11926133 \| rus \| vsnv sd | Vichnevyï sad (1); Višnevyj sad (3); Višnëvyj sad (2) | ok |
| 66 | 11927151 \| rus \| k vrls rvlc | Kak vooroujalas revolioutsia (5); Kak vooroujalas' revolioutsiia (1) | ok |
| 67 | 11999473 \| rus \| kng scst | Kniga o sčastʹe (1); Kniga sčast ́â (1); Kniga sčast'â (3); Kniga sčastʹâ (1) | ok |
| 68 | 12007375 \| rus \| vgn ngn | Evgenii Onegin (1); Evgenij Onegin (1); Evgeniy Onegin (2); Evgeniï Onegin (2) | ok |
| 69 | 15681698 \| jpn \| smk | Sasameke (5); Sasameki (1) | ok |
| 70 | 15756059 \| jpn \| k hr sk d sf n nt | JK Haru wa isekai de shoufu ni natta (4); JK Haru wa isekai de shôfu ni natta (2) | ok |
| 71 | 16720065 \| jpn \| kr n kn n lc crcs t sk gm | Joker no kuni no Alice : circus to usotsuki game (3); Koker no kuni no Alice : circus to usotsuki game (3) | ok |
| 72 | 11889086 \| grc \| lstrt | Lysistrata (4); Lysistrátī (1) | ok |
| 73 | 11905286 \| rus \| mrtv ds | Mertvye douchi (2); Mërtvye duši (3) | wrong |
| 74 | 11908249 \| jpn \| r | Riôjû (1); Ryoju (1); Ryôjû (3) | ok |
| 75 | 11919336 \| rus \| tn tpk | Tayojny toupik (1); Taëǰnyj tupik (4) | ok |
| 76 | 12007375 \| rus \| pkv dm | Pikovaia dama (1); Pikovaja dama (1); Pikovaâ dama (3) | ok |
| 77 | 12372945 \| rus \| b dl | Bab ́â dolâ (2); Bab'ja dolja (1); Babʹâ dolâ (2) | ok |
| 78 | 13091331 \| grc \| tc dm | Ethica Eudemia (2); Ethica eudemia (2); Ēthica eudēmeia (1) | ok |
| 79 | 14146644 \| jpn \| g nps | Yagyu ninpoucho (2); Yagyū ninpōchō (3) | ok |
| 80 | 14427740 \| jpn \| k n rsptn | Yokoku no Rasputin (4); Yukoku no Rasputin (1) | ok |
| 81 | 16989104 \| jpn \| snm m n tstmnt | Shinmai maō no testament (1); Shinmai maō no tesutamento (4) | ok |
| 82 | 16995317 \| jpn \| nz tdn s 16 s kn g dknk | Naze Todain Seiya 16-sai wa kanojo ga dekinainoka ? (2); Naze Todoin Seiya 16-sai wa kanojo ga dekinainoka ? (3) | ok |
| 83 | 17131571 \| jpn \| ksk dstpr | Yakushoku distopiari (2); Yakushoku distopiary (3) | ok |
| 84 | 18178725 \| jpn \| mrdr lk scnk n ksc | Murder lock : satsujinki no kyoshitsu (2); Murder lock : satsujinki no kyoushitsu (3) | ok |
| 85 | 11891122 \| rus \| srbrn glb | Serebrianyï goloub (2); Serebrânyj golubʹ (2) | ok |
| 86 | 11893275 \| rus \| vzvrsls vtr | "I vozvrachtchalsia veter" (1); I vozvrachtchalsia veter (3) | ok |
| 87 | 11896785 \| ara \| zmn l ht | Zaman al-aẖṭāʿ (1); Zaman al-ah̲ṭāʹ (1); Zaman al-ah̲ṭāʼ (2) | ok |
| 88 | 11897014 \| grc \| pdgs | Paedagogus (3); Paidagōgos (1) | ok |
| 89 | 11904838 \| ara \| gnh l mtksr | Al aǧniḥa al-mutakassira (1); Al-Aǧniḥa al-mutakassira (3) | ok |
| 90 | 11912439 \| rus \| gsdrstv rvlc | Gosoudarstvo i revoloutsiia (1); Gosudarstvo i Revolûcia (3) | ok |
| 91 | 11914217 \| rus \| sm vrmn | Choum vremeni (2); Šum vremeni (2) | ok |
| 92 | 11918148 \| per \| rbt | Al-Rubāʿiyyāẗ (1); Robâïât (2); Robāʿiyāt (1) | unresolved |
| 93 | 11920019 \| grc \| lcbds | Alcibiades (2); Alcibiades I (2) | ok |
| 94 | 11920019 \| grc \| ls | Laches (1); Lusis (2); Lysis (1) | wrong |
| 95 | 11928596 \| rus \| vrn rsln | Vernyi Ruslan (2); Vernyĭ Rouslan (2) | ok |
| 96 | 11997811 \| rus \| mrf | Morfij (2); Morphij (2) | ok |
| 97 | 12013579 \| rus \| zn sd b | Jizn'i soud'ba (2); Jizn:': i soud:':ba (1); Žizn' i sud'ba (1) | ok |
| 98 | 12245472 \| rus \| cs krl | Tschass korolya (2); Čas korolâ (2) | ok |
| 99 | 13091498 \| grc \| scl prds | Scala paradisi (3); Scalla Paradisi (1) | ok |
| 100 | 13560639 \| rus \| psldn lbv przdnt | Posledn'aâ liûbov prezidenta (3); Posledniaïa lioubov prezidenta (1) | ok |
| 101 | 13560639 \| rus \| zkn ltk | Zakon oulitki (1); Zakon ulitki (3) | ok |
| 102 | 14623756 \| ara \| mrt qbn | ʿImāraẗ yaʿqūbiyān (1); ʿmāraẗ yaʿqūbiyān (3) | ok |
| 103 | 16227270 \| jpn \| ct hntr gdn n ht s n hn nrn ns | City Hunter gaiden ijuuin hayato-shi no heion naranu nichijou (1); City Hunter gaiden uuuin hayato-shi no heion naranu nichijou (3) | ok |
| 104 | 16982444 \| jpn \| hmr n n | Hajimari no Niina (3); Hajimari no Nina (1) | ok |
| 105 | 17087830 \| rus \| zlh tkrvt glz | Zouleikha otkryvaet glaza (3); Zulejha otkryvaet glaza (1) | ok |
| 106 | 17917375 \| jpn \| 25 ksk d | 25 ji Akasaka de (3); 25 ji Akasake de (1) | ok |
| 107 | 17986652 \| jpn \| kmgrs n m sk szk n tns s s sk n nr | Kamigoroshi no maou, saijaku shuzoku ni tensei shi shijyo saikyo ni naru (1); Kamigoroshi no maou, saijyaku shuzoku ni tensei shi shijyo saikyo ni naru (3) | ok |
| 108 | 11889361 \| per \| mntq t tr | Manteq ot-teyr (1); Manteq ut-tayr (2) | ok |
| 109 | 11893350 \| rus \| mtn lbv | Mitina lioubov (1); Mitina ljubov (2) | ok |
| 110 | 11900340 \| rus \| hrntl drvnst | Hranitel drevnostj (2); Khranitel drevnosteĭ (1) | ok |
| 111 | 11900477 \| rus \| bl nc | Belye noc̆i (2); Belye notchi (1) | ok |
| 112 | 11900477 \| rus \| dvnk | Dvojnik (2); Dvoïnik (1) | ok |
| 113 | 11900477 \| rus \| krtk | Krotkaâ (1); Krotkaïa (2) | ok |
| 114 | 11905286 \| rus \| ns | Die Nase (1); Nos (2) | wrong |
| 115 | 11905412 \| rus \| dcnk | Datchniki (1); Dačniki (2) | ok |
| 116 | 11905412 \| rus \| mt | Mat' (1); Matʹ (2) | ok |
| 117 | 11908154 \| nor \| dukkehjem | Et Dukkehjem (2); Et dukkehjem (1) | ok |
| 118 | 11912573 \| rus \| gr nsg vrmn | Geroj našego vremeni (1); Geroï nachego vremeni (1); Geroǐ nachego vremeni (1) | ok |
| 119 | 11916285 \| jpn \| kmn n khk | Kamen no kokuhaku (2); Kamon no Kokuhaku (1) | ok |
| 120 | 11918546 \| gre \| fns | I Phonissa (1); ′Ē fonissa (2) | ok |
| 121 | 11920094 \| eng \| narrative of arthur gordon pym of nantucket | The Narrative of Arthur Gordon Pym of Nantucket (1); The narrative of Arthur Gordon Pym of Nantucket (2) | wrong |
| 122 | 11921765 \| gre \| ps n | 'Ē papissa Iōnna (2); I papissa Ioanna (1) | ok |
| 123 | 11921944 \| ger \| moderne denkmalkultus | Der Moderne Denkmalkultus (2); Der moderne Denkmalkultus (1) | ok |
| 124 | 11924469 \| rus \| m zn v hrst | Moia jizn' vo Khriste (1); Moya jyzne vo Hriste (1); Moâ žizn′ vo Hriste (1) | ok |
| 125 | 11925071 \| rus \| vdt bg k n st | Videt' Boga kak on est' (2); Videtʹ  Boga kak On estʹ (1) | ok |
| 126 | 11925151 \| grc \| trsn | Trachiniae (2); Trachiniai (1) | ok |
| 127 | 11929586 \| rus \| nvdn | Navodnenie (1); Navodniénié (1); Navodnénié (1) | ok |
| 128 | 11929698 \| rus \| svtl bds | Svetloe boudouchtchee (2); Svetloe buduŝee (1) | ok |
| 129 | 11992003 \| grc \| pt | Puthia (1); Pythia (2) | ok |
| 130 | 11997811 \| rus \| dvld | Dâvolâda (1); Dʹâvoliada (2) | ok |
| 131 | 11997811 \| rus \| sbc srdc | Sobatch'e serdtse (1); Sobač'e serdce (2) | ok |
| 132 | 11997811 \| rus \| trl n rmn | Teatral'nyj roman (2); Teatral'nyĭ roman (1) | ok |
| 133 | 11997811 \| rus \| zpsk ng vrc | Zapiski iounogo vratcha (1); Zapiski ûnogo vrača (2) | ok |
| 134 | 12007375 \| rus \| brs gdnv | Boris Godounov (2); Boris Godunov (1) | ok |
| 135 | 12007375 \| rus \| kmn gst | Kamennyi gost (1); Kamennyj gost' (1); Kamennyj gostʹ (1) | ok |
| 136 | 12015489 \| heb \| g n | Gayʾ ʾwniy (2); Geyʾ ʾwniy (1) | ok |
| 137 | 12081713 \| heb \| spr hdqdq hpnm | Seper hadiqdwq hapeniymiy (2); Seper hadiqdwq hapniymiy (1) | ok |
| 138 | 12206638 \| jpn \| r d | Arawareru idea (1); Araweru idea (2) | ok |
| 139 | 12308467 \| rus \| snk | Sonetchka (1); Sonečka (2) | ok |
| 140 | 12567895 \| jpn \| sk nm | Chikyi wo nomu (2); Chikyū wo nomu (1) | ok |
| 141 | 13193363 \| bul \| prkzk z zmvt | Prikazka za zmejovete (1); Prikazka za zmeyovete (2) | ok |
| 142 | 13528484 \| eng \| suggestion of death | A suggestion of death (3) | ok |
| 143 | 13560051 \| jpn \| b p n sg d | Oya-yubi P no shūgyō jidai (2); Oyayubi P no shūgyō jidai (1) | ok |
| 144 | 15571223 \| rus \| ptlg | Patologii (1); Patologuii (2) | ok |
| 145 | 16672794 \| jpn \| sm gm sk | Ousama game shukyoku (2); Ōsama gēmu shūkyoku (1) | ok |
| 146 | 18018298 \| jpn \| tns rnkncs t nr k sr | Tensei ouji wa renkinjutsushi to nari koukoku suru (1); Tensei oujji wa renkinjutsushi to nari koukoku suru (2) | ok |
| 147 | 11888608 \| rus \| vspmn v m dctv | Vospominania v moem detstve (1); Vospominaniia v moem detstve (1) | ok |
| 148 | 11889312 \| rus \| cr rb | Car Riba (1); Tsar:':-ryba (1) | ok |
| 149 | 11889767 \| rus \| knrm | Konarmia (1); Konarmiia (1) | ok |
| 150 | 11889934 \| rus \| vprs ltrtr stk | Voprosy literatoury i estetiki (1); Voprosy literatury i èstetiki (1) | ok |
| 151 | 11891122 \| rus \| ktk ltv | Kotik Letaev (1); Kotikʺ Letaevʺ (1) | ok |
| 152 | 11894428 \| ger \| erzahlungen der chassidim | Die Erzählungen der Chassidim (2) | ok |
| 153 | 11896857 \| rus \| tn | Ten (1); Tenʹ (1) | ok |
| 154 | 11900477 \| rus \| sl stpnckv g btl | Selo Stepančikovo i ego obitateli (1); Seló Stepantchikovo i ego obitateli (1) | unresolved |
| 155 | 11901572 \| rus \| tmnst ndrmd | Tumannosti Andromedy (1); Tumannostʹ Andromedy (1) | ok |
| 156 | 11904022 \| per \| l mn | Leili-o Majnûn (1); Leilo-o Majnûn (1) | ok |
| 157 | 11904478 \| ara \| km l sdt | Kīmyāʾ al-saʿādaẗ (1); Kīmīyāʾ al-saʿādaẗ (1) | unresolved |
| 158 | 11905412 \| rus \| spvd | Ispoved' (1); Ispovedʹ (1) | ok |
| 159 | 11907188 \| rus \| tp vlst crk svk str t 1917 d nsh dn | Outopiia ou vlasti : otcherki sovetskoĭ istorii ot 1917 do nachikh dneĭ (1); Utopiâ u vlasti : očerki sovetskoj istorii ot 1917 do naših dnej (1) | ok |
| 160 | 11908188 \| rus \| dvndct stl v | Dvenadcat′ stul′ev (1); Dvenadtsat' stoul'ev (1) | ok |
| 161 | 11908327 \| rus \| vzvrsn bd | Vozvrachtchenié Boudi (1); Vozvraŝnie Buddy (1) | ok |
| 162 | 11909334 \| ara \| ktb l t rf li mdhb hl l tsf | Kitāb al-ta 'arruf li-mad̲hab ahl al-taṣawuwuf (1); Kitāb al-ta'arruf li-mad̲hab ahl al-taṣawwuf (1) | ok |
| 163 | 11909524 \| grc \| st plt ts kns | Sta palatia tis Knosou (1); Sta palátia tīs Knōssoú (1) | ok |
| 164 | 11914217 \| rus \| gpk mrk | Egipetskaia marka (1); Egipetskaâ marka (1) | ok |
| 165 | 11914217 \| rus \| ptstv v rmn | Poutechestvie v Armeniiou (1); Putešestvie v Armeniû (1) | ok |
| 166 | 11915147 \| jpn \| k | Kao (1); Koe (1) | wrong |
| 167 | 11916285 \| jpn \| knk | Kinjiki (1); Kinkakuji (1) | wrong |
| 168 | 11917617 \| per \| hft pkr | Haft Paykar (1); Haft peykar (1) | ok |
| 169 | 11917617 \| per \| l v mgn | Laylī va Maǧnūn (1); Leylà va Maǧnūn (1) | ok |
| 170 | 11918035 \| jpn \| r n k knbr ms s | Warera no kyôki o ikinobiru michi o oshie yo (1); Warera no kyōki wo ikinobiru michi wo oshie yo (1) | ok |
| 171 | 11918543 \| rus \| crn mr | Tchornoïe morie (1); Čërnoe more (1) | ok |
| 172 | 11920019 \| grc \| hps mnr | Hippias mineur (1); Hippias minor (1) | ok |
| 173 | 11921459 \| rus \| krstv str | Krestovye sëstry (1); Krestovyâ sestry (1) | ok |
| 174 | 11922003 \| rus \| ltps m mzkl n zn | Letopis:': moeĭ mouzykal:':noĭ jizni (1); Letopisʹ moej muzykal'noj žizni (1) | ok |
| 175 | 11923048 \| rus \| pklps nsg vrmn | Apokalips nachego vremeni (1); Apokalipsis naŝego vremeni (1) | ok |
| 176 | 11923163 \| rus \| dt rbt | Deti Arbata (1); Dieti Arbata (1) | ok |
| 177 | 11924919 \| rus \| spkn nc | Spokojnoj noči (1); Spokoǐnoǐ notchi (1) | ok |
| 178 | 11925110 \| rus \| v krg prvm | V krouge pervom (1); V kruge pervom (1) | ok |
| 179 | 11925422 \| rus \| m zn v skstv | Moâ žiznʹ v iskousstve (1); Moâ žiznʹ v iskusstve (1) | ok |
| 180 | 11925678 \| rus \| vtr nstv mrsn | Vtoroe nachestvie Marsian (1); Vtoroe našestvie Marsian (1) | ok |
| 181 | 11926146 \| rus \| zpsk b n hmtv | Zapiski ob Anne Ahmatovoj (1); Zapiski ob Anne Akhmatovoĭ (1) | ok |
| 182 | 11926775 \| rus \| dvl | Djavol (1); Dʹâvol (1) | ok |
| 183 | 11926775 \| rus \| krcrv snt | Krejcerova sonata (1); Kreïtserova sonata (1) | ok |
| 184 | 11926915 \| rus \| rdn | Roudin (1); Roudine (1) | ok |
| 185 | 11927299 \| rus \| smrt vzr mhtr | Smert' Vazir-Moukhtara (1); Smertʹ Vazir-Muhtara (1) | ok |
| 186 | 11928594 \| gre \| mrtm ts mtrs m | To 'amartēma tēs metros mou (1); To Amartima tis mitros mou (1) | ok |
| 187 | 11929584 \| rus \| sln pd | Solenaia pad' (1); Solënaâ padʹ (1) | ok |
| 188 | 11929698 \| rus \| v prdvr r | V preddveri raâ (1); V preddveriì raia (1) | ok |
| 189 | 11935745 \| rus \| flsf nrvnstv | Filosofia neravenstva (1); Filosofiia neravenstva (1) | ok |
| 190 | 11999473 \| rus \| pmt slmn | Pamiati Chlimana (1); Pamâti Šlimana (1) | ok |
| 191 | 12001087 \| ara \| bt l qdr | ʿAbat̲ al-aqdār (2) | ok |
| 192 | 12006687 \| rus \| blk v stnh | Oblako v chtanakh (1); Oblako v štanah (1) | ok |
| 193 | 12006689 \| rus \| gn ngl | Ognenny angel (1); Ognennyj angel' (1) | ok |
| 194 | 12041231 \| jpn \| k | Aa Koya (1); AaKoya (1) | ok |
| 195 | 12052064 \| heb \| brtps bn lmt | Barṭpws ben ʿalmawet (1); Baʾrṭpws ben ʿalmawwet (1) | ok |
| 196 | 12052125 \| ara \| br l ldn | Birru al-wālidayn (1); Birru l-wâlidayn (1) | ok |
| 197 | 12065817 \| heb \| l lm ml | ´Al ´olam wmlw ̕w (1); ´Al ´Ôlam u-melo ̕ô (1) | ok |
| 198 | 12095459 \| rus \| ks | Kys (1); Kysʹ (1) | ok |
| 199 | 12100380 \| ita \| nuovi test psicologici | I / Nuovi test psicologici (1); I Nuovi test psicologici (1) | ok |
| 200 | 12129144 \| rus \| slnc mrtvh | Solnce mertvyh (1); Solntse miortvykh (1) | ok |
| 201 | 12145585 \| gre \| tls ts mkrs ms pls | To Telos tēs mikrēs mas polēs (1); Tò télos tī̂s mikrī̂s mas pólīs (1) | ok |
| 202 | 12150959 \| heb \| km hdm | Keyamim ahadim (1); Kyamiym ʾaḥadiym (1) | ok |
| 203 | 12150959 \| heb \| stm dbm | Shteim dubim (1); Štayyim dwbiym (1) | ok |
| 204 | 12168217 \| jpn \| prk | Paprika (1); Papurika (1) | ok |
| 205 | 12168217 \| jpn \| tk kr s | Toki o kakeru shojo (1); Toki wo kakeru shojo (1) | ok |
| 206 | 12176376 \| ita \| mondo magico prolegomeni a una storia del magismo | Il mondo magico : prolegomeni a una storia del magismo (1); Il mondo magico, prolegomeni a una storia del magismo (1) | ok |
| 207 | 12178081 \| ara \| br l l | Al biʼr al-awwal (1); Al-biʾr al-awwal (1) | ok |
| 208 | 12205136 \| eng \| last judgement | The Last Judgement (1); The Last judgement (1) | ok |
| 209 | 12209441 \| mac \| crn sm | Crno seme (1); Črno semie (1) | ok |
| 210 | 12228572 \| rus \| svrl vsln | Svirel vselennoj (1); Svirel vselennoï (1) | ok |
| 211 | 12246742 \| ara \| sf b trf hq l mstf | Al-šifā : bi-taʿrīf ḥuqūq al-Muṣṭafā,... (1); Al-šifā bi-taʿrīf ḥuqūq al-Muṣṭafā (1) | ok |
| 212 | 12308467 \| rus \| prst cm | Prosto tchouma (1); Prosto čuma (1) | ok |
| 213 | 12308467 \| rus \| zln str | Zelenyj šater (1); Zeliony chatior (1) | ok |
| 214 | 12434928 \| ara \| trbt bd l qdr l gnb | Tarbiyaẗ 'Abd al-Qâdir al-Ǧannâbî (1); Tarbiyaẗ ʿAbd al-Qādir al-Ǧanābī (1) | ok |
| 215 | 12504851 \| jpn \| hts n rdk | Hitochi no rōdukukai (1); Hitojichi no rōdukukai (1) | ok |
| 216 | 12517797 \| dut \| meisje dat terug in mama s buik wilde | Het meisje dat terug in mama's buik wilde (2) | ok |
| 217 | 12592212 \| rus \| dn rdn ls | Den' rojdeniia Alisy (1); Den:': rojdeniia Alissy (1) | ok |
| 218 | 12614143 \| rus \| bstr sn | Bystrye sni (1); Bystrye sny (1) | ok |
| 219 | 12636796 \| rus \| sn v ncl tmn | Son v natchale toumana (1); Son v natchale tumana (1) | ok |
| 220 | 12639638 \| rus \| bs krs fzk | Obchtchiĭ kours fizik (1); Obchtchiĭ kours fiziki (1) | ok |
| 221 | 12669104 \| heb \| mqrt hdm sl hnsrt | Ha meqwrwt hayhwdiyyim šel hanaṣrwt (1); Ha mqwrwt hayhwdiyyim šel haNaṣrwt (1) | ok |
| 222 | 13091331 \| grc \| d cl | De caelo (1); De caleo (1) | ok |
| 223 | 13330058 \| rus \| plc | Palatch (1); Palač (1) | ok |
| 224 | 13332494 \| jpn \| skr n hn skr | Sakura no hana sakukoro (1); Sakura no hanano sakukoro (1) | ok |
| 225 | 13498856 \| rus \| pvst str | Povest o sestre (1); Povestʹ o sestre (1) | ok |
| 226 | 13548085 \| jpn \| kr skr tst n zn | Ikara chikara toshite no zen (1); Ikira chikara toshite no zen (1) | unresolved |
| 227 | 13760608 \| bul \| dlc t tld | Daletch ot Toledo (1); Daleč ot Toledo (1) | ok |
| 228 | 13760608 \| bul \| ptkn skv | Petoknijie Isaakova (1); Petoknijié Isaakovo (1) | ok |
| 229 | 13760608 \| bul \| sbgm sngh | Sbogom Changhaï (1); Sbogom Shanghai (1) | ok |
| 230 | 14471690 \| ita \| ottomila karakorum e himalaya le quattordici vette piu alte del mondo | Gli Ottomila : Karakorum e Himalaya : le quattordici vette più alte del mondo (1); Gli ottomila : Karakorum e Himalaya : le quattordici vette piu alte del mondo (1) | ok |
| 231 | 14472092 \| bul \| mkt | Majkite (1); Maïkité (1) | ok |
| 232 | 14511398 \| rus \| lnd bztln mrt | Leonid obyazatelno umret (1); Leonid obâzatelʹno umret (1) | ok |
| 233 | 14628607 \| rus \| ngsm lmpd | Neougassimaïa lampada (1); Neugasimaâ lampada (1) | ok |
| 234 | 14631052 \| jpn \| zld n dnsc fsg n bs | Zelda no densetsu fushigi no boshi (1); Zelda no densetsu-fushigi no boushi (1) | ok |
| 235 | 15048281 \| eng \| thousand names for joy | A thousand names for joy (2) | ok |
| 236 | 15564055 \| ara \| ms | Al machâ'a (1); Al-Machâ'a (1) | ok |
| 237 | 15571223 \| rus \| grh | Greh (1); Grekh (1) | ok |
| 238 | 15633270 \| eng \| 4 hour workweek escape 9 5 live anywhere and join the new rich | The 4-Hour workweek : escape 9-5, live anywhere and join the new rich (1); The 4-hour workweek : escape 9-5, live anywhere and join the new rich (1) | ok |
| 239 | 15941720 \| eng \| gift for dying | A gift for dying (2) | ok |
| 240 | 16246369 \| jpn \| sm gm | Oujisama game (1); Ousama game (1) | wrong |
| 241 | 16629182 \| rus \| lbdn psn | Lebedinaâ pesnʹ (1); Lebedinaïa pesn' (1) | ok |
| 242 | 16685578 \| jpn \| sr t kr n mgrm | Shiro to kuro no amigurami (1); Shiro to kuro no amigurumi (1) | ok |
| 243 | 16698348 \| jpn \| sngk n kn knk sntk fl clr | Shingeki no kyojin : kuinaki sentaku full color (1); Shingeki no kyojin : kuinaki sentaku full colour (1) | ok |
| 244 | 16937208 \| jpn \| sbn kr lk msn n ks | Ichiban yokuwakaru lock mischin no kiso (1); Ichiban yokuwakaru lock mishin no kiso (1) | ok |
| 245 | 17021677 \| jpn \| sn n vlkr 2 | Senjy no Valkyria 2 (1); Senjō no Valkyria 2 (1) | ok |
| 246 | 17070977 \| jpn \| bn sk n nr h | Jibun wo suki ni naru houhou (1); Jibun wo suki ni naru hōhō (1) | ok |
| 247 | 17364014 \| jpn \| kgm n k | Kagami no koja (1); Kagami no kojo (1) | ok |
| 248 | 17746899 \| rus \| bvs sn | Byvchi syn (1); Byvšij syn (1) | ok |
| 249 | 17753211 \| jpn \| rkn n cnvs | Rakuen no canvas (1); Rakuen no canvasu (1) | ok |
| 250 | 18043080 \| jpn \| pngkng tbl tns mnstr | Pingkong : table tenis monster (1); Pingkong : table tennis monster (1) | ok |
| 251 | 18074590 \| jpn \| mkb n k | Mokuyōbi ni wa kokoa o (1); Mokuyōbi ni wa kokoa wo (1) | ok |
| 252 | 11888761 \| eng \| shield of time | The shield of time (1) | ok |
| 253 | 11906961 \| ger \| war der hirbel | Das war der Hirbel (1) | wrong |
| 254 | 11914260 \| eng \| dictionary of imaginary places | The dictionary of imaginary places (1) | ok |
| 255 | 11923975 \| dut \| christusontmoeting als sacrament van de godsontmoeting | De Christusontmoeting als sacrament van de Godsontmoeting (1) | ok |
| 256 | 11926766 \| ger \| jugend in deutschland | Eine Jugend in Deutschland (1) | ok |
| 257 | 11990650 \| eng \| state of denmark | A State of Denmark (1) | ok |
| 258 | 12052334 \| eng \| silver swan | The silver swan (1) | ok |
| 259 | 12093851 \| eng \| tantric path of purification | The tantric path of purification (1) | ok |
| 260 | 12115199 \| dan \| som hodder | En som Hodder (1) | wrong |
| 261 | 12116993 \| ara \| ft l mbn f dhkr ml mn sr l dn | Al-fath al-mubîn fî dhikr jumla min asrâr al-dîn (1) | ok |
| 262 | 12164232 \| eng \| history of the arab peoples | A history of the Arab peoples (1) | ok |
| 263 | 12232350 \| dut \| beeldentaal van de dierenriem | De beeldentaal van de dierenriem (1) | ok |
| 264 | 12340948 \| dut \| verdronkene | De verdronkene (1) | ok |
| 265 | 12493711 \| ger \| tuwinische geschichte und neue erzahlungen | Eine tuwinische Geschichte und neue Erzählungen (1) | ok |
| 266 | 12509502 \| heb \| sqt hsqld | ʿIsqat hašwqwlad (1) | ok |
| 267 | 12550432 \| ger \| drachen dschunke | Die Drachen-Dschunke (1) | ok |
| 268 | 12979956 \| ger \| aus den docks | Der aus den Docks (1) | ok |
| 269 | 13026587 \| eng \| broken vessel | A broken vessel (1) | ok |
| 270 | 13055764 \| eng \| evil eye | An evil eye (1) | ok |
| 271 | 13091760 \| fre \| sainte baume haut lieu de la provence | La Sainte-Baume : haut-lieu de la Provence (1) | ok |
| 272 | 13091781 \| eng \| warden | The warden (1) | ok |
| 273 | 13187044 \| eng \| four footed therapist | The four-footed therapist (1) | ok |
| 274 | 13326350 \| ara \| hr | Al-Ḥarīrī (1) | ok |
| 275 | 13339504 \| dut \| ongelooflijke maar waargebeurde verhaal over de dino s | Het ongelooflijke maar waargebeurde verhaal over de dino's (1) | ok |
| 276 | 13502558 \| eng \| tycoon s secret child | The tycoon's secret child (1) | ok |
| 277 | 13568617 \| por \| pes alados de mercurio relatos de viagens a procura do self | Os pés alados de Mercúrio : relatos de viagens à procura do self (1) | ok |
| 278 | 14408405 \| ger \| kind der tod und die medienschlacht um die wahrheit der fall mohammed al durah | Das Kind, der Tod und die Medienschlacht um die Wahrheit : der Fall Mohammed al-Durah (1) | ok |
| 279 | 14418789 \| eng \| fire | The fire (1) | ok |
| 280 | 14452924 \| eng \| kept woman | The kept woman (1) | ok |
| 281 | 14474667 \| heb \| rbm rqdm | ʿArabiym rwqdiym (1) | ok |
| 282 | 15084404 \| eng \| touch of magic | A touch of magic (1) | ok |
| 283 | 15085238 \| eng \| natural way of things | The natural way of things (1) | ok |
| 284 | 15534495 \| ita \| compito inedito | Il compito inedito (1) | ok |
| 285 | 15554258 \| eng \| spy who saved christmas | The spy who saved Christmas (1) | ok |
| 286 | 16271398 \| ita \| uccelli delle alpi come riconoscerli dove e quando osservarli | Gli uccelli delle Alpi : come riconoscerli, dove e quando osservarli (1) | ok |
| 287 | 16640770 \| ger \| mondgartner | Der Mondgärtner (1) | ok |
| 288 | 16677023 \| eng \| 2 day diet | The 2 day diet (1) | ok |
| 289 | 17798135 \| eng \| body clock guide using traditional chinese medecine for prevention and healthcare | The body clock guide : using traditional Chinese medecine for prevention and healthcare (1) | ok |
| 290 | 18088649 \| ita \| miei stupidi intenti | I miei stupidi intenti (1) | ok |

## Incorrect matches

| # | Finding | BnF evidence |
|---|---|---|
| 2 | Robin Lister's English retelling is itself the source of a French edition. The cluster joins that relay translation to translations of Homer's original. | [Lister retelling in French](https://catalogue.bnf.fr/ark:/12148/cb34935932d), [Homer translation](https://catalogue.bnf.fr/ark:/12148/cb35846267j) |
| 13 | Tanigawa's novel and Gaku Tsugano's manga adaptation share a romanised source title. The candidate takes in more manga volumes while retaining the novel in the same cluster. | [Novel](https://catalogue.bnf.fr/ark:/12148/cb420484714), [manga vol. 1](https://catalogue.bnf.fr/ark:/12148/cb42015603v), [manga vol. 18](https://catalogue.bnf.fr/ark:/12148/cb452180746) |
| 62 | Natsume Sōseki's *Meian* and *Mon* are separate novels. | [*Clair-obscur*](https://catalogue.bnf.fr/ark:/12148/cb44353824h), [*La porte*](https://catalogue.bnf.fr/ark:/12148/cb349720143) |
| 73 | The candidate joins Gogol's *Dead Souls* to a French translation of Bulgakov's stage adaptation. The BnF records carry the same source title and automatically assigned work authority. | [Stage adaptation](https://catalogue.bnf.fr/ark:/12148/cb34589241r), [Gogol translation](https://catalogue.bnf.fr/ark:/12148/cb435690187) |
| 94 | Plato's *Laches* and *Lysis* (*Lusis*) are distinct dialogues with separate work authorities. | [*Lachès*](https://catalogue.bnf.fr/ark:/12148/cb123208028), [*Lysis*](https://catalogue.bnf.fr/ark:/12148/cb12309348z), [*Le souci du bien*](https://catalogue.bnf.fr/ark:/12148/cb35559984g) |
| 114 | The picture-book edition translates Sybil Gräfin Schönfeldt's German retelling *Die Nase*. The other editions translate Gogol's Russian story *Nos*. | [Translation of the German retelling](https://catalogue.bnf.fr/ark:/12148/cb355559746), [Direct translation](https://catalogue.bnf.fr/ark:/12148/cb47512389d) |
| 121 | Lamotte's adaptation of Poe is catalogued as a comic in field 608. Other members are translations of the novel. | [Comics adaptation](https://catalogue.bnf.fr/ark:/12148/cb475538666), [Novel translation](https://catalogue.bnf.fr/ark:/12148/cb34652277m) |
| 166 | The rule collapses the first source title *Kao* (The Face) in one Matsumoto anthology into *Koe* (The Voice), the first source title in another. The former anthology also contains *Koe*, which explains the shared French title *La voix*. | [Collection with both source titles](https://catalogue.bnf.fr/ark:/12148/cb355096807), [collection catalogued under *Koe*](https://catalogue.bnf.fr/ark:/12148/cb42805203x) |
| 167 | Mishima's *Kinjiki* and *Kinkakuji* are separate novels. | [*Les amours interdites*](https://catalogue.bnf.fr/ark:/12148/cb356835105), [*Le Pavillon d'or*](https://catalogue.bnf.fr/ark:/12148/cb34564808z) |
| 240 | Ryō Takagi's *Prince Game* and *King Game* are distinct stories. | [*Prince game*](https://catalogue.bnf.fr/ark:/12148/cb42313251n), [*King game*](https://catalogue.bnf.fr/ark:/12148/cb42321909h) |
| 253 | The French edition of *Oma* carries the source title *Das war der Hirbel* in field 454. The catalogued plots differ, and the German *Oma* and its Spanish translation support the separate work identity. | [French *Oma*](https://catalogue.bnf.fr/ark:/12148/cb34630649k), [German *Oma*](https://catalogue.bnf.fr/ark:/12148/cb35426538p), [Spanish *Oma*](https://catalogue.bnf.fr/ark:/12148/cb43434812c), [*On l'appelait Filot*](https://catalogue.bnf.fr/ark:/12148/cb346533863) |
| 260 | BnF field 454 gives *En som Hodder* for both French books. The second book's plot follows Anna and her missing doll, which matches the Danish publisher's *Kaptajn Bimse & Goggeletten*. | [*Je suis Hodder*](https://catalogue.bnf.fr/ark:/12148/cb38866196p), [*Le capitaine Bimse et le Gogguelet*](https://catalogue.bnf.fr/ark:/12148/cb42371089j), [*En som Hodder*](https://catalogue.bnf.fr/ark:/12148/cb40012530g), [Danish publisher](https://www.gyldendal.dk/produkter/kaptajn-bimse-og-goggeletten-9788702089707) |

## Matches needing human review

| # | What to compare | BnF evidence |
|---|---|---|
| 24 | Lucien Bély's short guide and the 64-page Japanese book in the *Aisuru* series have different publication descriptions. Check the French source edition for the latter against *Le Mont-Saint-Michel* and *Aimer le Mont-Saint-Michel*. | [32-page guide](https://catalogue.bnf.fr/ark:/12148/cb34602975t), [64-page Japanese edition](https://catalogue.bnf.fr/ark:/12148/cb443005091), [translation of *Aimer le Mont-Saint-Michel*](https://catalogue.bnf.fr/ark:/12148/cb355214836) |
| 45 | The same Jean-Paul Benoît title covers 32-, 45- and 61-page guides. Compare their French source editions and contents to determine whether they are versions of one guide. | [32-page edition](https://catalogue.bnf.fr/ark:/12148/cb356906389), [45-page edition](https://catalogue.bnf.fr/ark:/12148/cb35688727n), [61-page edition](https://catalogue.bnf.fr/ark:/12148/cb414478439) |
| 48 | The BnF identifies one *Le loup des mers* as Frédérique Sauvage's illustrated adaptation. Compare its text with the direct editions to distinguish an abridgment from a separate retelling. | [Illustrated adaptation](https://catalogue.bnf.fr/ark:/12148/cb346310673), [Other edition](https://catalogue.bnf.fr/ark:/12148/cb34590295q) |
| 49 | The variants of *Rubāʿiyyāt* cover editions based on a Bodleian manuscript, a critical collection by Sadegh Hedayat and short selections. Compare the poem lists and decide how to represent this corpus. | [Bodleian-based edition](https://catalogue.bnf.fr/ark:/12148/cb346085844), [Hedayat edition](https://catalogue.bnf.fr/ark:/12148/cb35592855r), [short edition](https://catalogue.bnf.fr/ark:/12148/cb34647836p) |
| 92 | *Cinq quatrains* explicitly excerpts *Cent un quatrains*. The same cluster includes different editions under the corpus title. Compare their selections before treating the cluster as one defined work. | [Five poems](https://catalogue.bnf.fr/ark:/12148/cb400150884), [101 poems](https://catalogue.bnf.fr/ark:/12148/cb38929165g), [illustrated edition](https://catalogue.bnf.fr/ark:/12148/cb358161111), [multilingual edition](https://catalogue.bnf.fr/ark:/12148/cb437970866) |
| 154 | One record translates Dostoevsky's novel. The shorter illustrated edition credits Thamar de Letay for the adapted text. Compare the texts to determine the scope of the rewriting. | [Novel translation](https://catalogue.bnf.fr/ark:/12148/cb372109905), [Illustrated adaptation](https://catalogue.bnf.fr/ark:/12148/cb34709876r) |
| 157 | Both editions give an Arabic source title for al-Ghazālī's *L'alchimie du bonheur*. One prints Arabic alongside French and describes a possible Persian antecedent. The other specifies self-knowledge and knowledge of God and adds a selection. Compare the Arabic base texts to establish their scope. | [Boutaleb edition](https://catalogue.bnf.fr/ark:/12148/cb469194517), [Chouiref edition](https://catalogue.bnf.fr/ark:/12148/cb45153588q) |
| 226 | The spelling variants of *Ikiru chikara toshite no zen* link two separately titled selections of Sawaki's teachings. Compare the Japanese and German contents to establish whether they share one source work or belong to separate collections. | [*Force vitale*](https://catalogue.bnf.fr/ark:/12148/cb47049818q), [*Le zen*](https://catalogue.bnf.fr/ark:/12148/cb47461658k), [publisher description reproduced by the bookseller](https://www.maraisdulivre.fr/product/show/9782383570332/le-zen) |

## Confirmed work identity in previously unresolved rows

- **93.** The four records in the 2025 cluster link to BnF authority
  FRBNF12011564 for Plato's *Alcibiades I*. The authority distinguishes the
  second dialogue. [Short source title](https://catalogue.bnf.fr/ark:/12148/cb35576291h),
  [numbered source title](https://catalogue.bnf.fr/ark:/12148/cb36160856f),
  [work authority](https://catalogue.bnf.fr/ark:/12148/cb12011564h).
- **129.** The three records use *Puthia* or *Pythia* for Pindar's
  *Pythiques* and share BnF work authority FRBNF12252835.
  [*Puthia*](https://catalogue.bnf.fr/ark:/12148/cb392448615),
  [*Pythia*](https://catalogue.bnf.fr/ark:/12148/cb35528899c),
  [work authority](https://catalogue.bnf.fr/ark:/12148/cb122528355).

## Examples of scope differences within a work

- **15, 47 and 66.** The source title can cover the collected work, a
  volume, or a selection. Examples include Plutarch's
  [*Vies des hommes illustres*](https://catalogue.bnf.fr/ark:/12148/cb34862919x)
  and [*Nicias, Crassus*](https://catalogue.bnf.fr/ark:/12148/cb35427618k),
  Herodotus's [*Enquête*](https://catalogue.bnf.fr/ark:/12148/cb42804112c)
  and [*Marathon*, Book 6](https://catalogue.bnf.fr/ark:/12148/cb43600900d),
  and Trotsky's [first volume](https://catalogue.bnf.fr/ark:/12148/cb47305170m)
  and [selected passages](https://catalogue.bnf.fr/ark:/12148/cb345700127).
- **68.** The anthology lists *Eugène Onéguine* first. Its automatic work
  link for *La Dame de pique* describes a different item in the same book.
  [Anthology](https://catalogue.bnf.fr/ark:/12148/cb34573023m),
  [standalone *Eugène Onéguine*](https://catalogue.bnf.fr/ark:/12148/cb35802309v).
- **201, 204 and 220.** The records represent a
  [volume of Hadzis's collection](https://catalogue.bnf.fr/ark:/12148/cb35071460q)
  alongside the [single-volume edition](https://catalogue.bnf.fr/ark:/12148/cb38921006r),
  consecutive volumes of Tsutsui's *Paprika*
  ([1](https://catalogue.bnf.fr/ark:/12148/cb46776530q),
  [2](https://catalogue.bnf.fr/ark:/12148/cb470015978)), and different
  parts of Sivoukhine's physics course
  ([mechanics and thermodynamics](https://catalogue.bnf.fr/ark:/12148/cb37698459x),
  [optics](https://catalogue.bnf.fr/ark:/12148/cb34765950m)).
- **214.** The publisher describes *Journal inactuel de l'oubli* as a revised
  and expanded translation, with the same team credited for *Horizon
  vertical*. [Earlier edition](https://catalogue.bnf.fr/ark:/12148/cb37024448t),
  [revised translation](https://catalogue.bnf.fr/ark:/12148/cb475278985),
  [publisher](https://editionsasymetrie.org/ouvrage/journal-inactuel-de-loubli-dapres-leducation-del-janabi/).
- **234 and 261.** *The Minish Cap* appears alone and in an omnibus with
  *Phantom Hourglass*. Sharani's book on almsgiving is a revised partial
  edition of *Les secrets des cinq piliers de l'islam* with additional
  material. [Standalone manga](https://catalogue.bnf.fr/ark:/12148/cb42196149v),
  [omnibus](https://catalogue.bnf.fr/ark:/12148/cb45366012c),
  [five pillars](https://catalogue.bnf.fr/ark:/12148/cb47208739p),
  [partial edition](https://catalogue.bnf.fr/ark:/12148/cb476557777).
