#!/usr/bin/env python3
"""Publishable views of a translationum-crosswalk --works export.

    crosswalk-sample.py works.jsonl OUT_DIR [SIZE]

Writes:
  joined-top.csv          500 joined works with most records on both sides
  crosswalk-sample.md     SIZE joined works picked by SHA-256 of the key,
                          for a human verdict: same original work or not
"""
import csv, hashlib, json, sys
from pathlib import Path

works_path, out = Path(sys.argv[1]), Path(sys.argv[2])
size = int(sys.argv[3]) if len(sys.argv) > 3 else 60
out.mkdir(parents=True, exist_ok=True)
works = [json.loads(line) for line in works_path.open(encoding="utf-8")]

def forms(w, side):
    return "; ".join(f"{t} ({n})" for t, n in w["titles"][side].items())

def cell(s):
    return (s or "").replace("|", "\\|").replace("\n", " ")

ranked = sorted(works, key=lambda w: (-min(w["records"]["bnf"], w["records"]["dnb"]), -sum(w["records"].values()), w["title_key"]))
with (out / "joined-top.csv").open("w", newline="", encoding="utf-8") as f:
    wr = csv.writer(f, lineterminator="\n")
    wr.writerow(["isni", "original_language", "bnf_titles", "dnb_titles", "bnf_records", "dnb_records"])
    for w in ranked[:500]:
        wr.writerow([w["isni"], w["original_language"], forms(w, "bnf"), forms(w, "dnb"), w["records"]["bnf"], w["records"]["dnb"]])

picked = sorted(works, key=lambda w: hashlib.sha256(f"{w['isni']}|{w['original_language']}|{w['title_key']}".encode()).hexdigest())[:size]
lines = [
    "# Cross-catalogue review sample (BnF × DNB)",
    "",
    f"{size} of {len(works)} joined works, picked by SHA-256 of the key. Each row joins BnF "
    "translations into French and DNB translations into German of what the rule takes to be one "
    "original. Verdict: **ok** (same original work) or **wrong**.",
    "",
    "| # | ISNI | Lang. | BnF original titles (records) | DNB original titles (records) | BnF records | DNB records | Verdict |",
    "|---|---|---|---|---|---|---|---|",
]
for i, w in enumerate(picked, 1):
    bnf = ", ".join(f"[{r}](https://catalogue.bnf.fr/rechercher.do?motRecherche={r})" for r in w["sample_records"]["bnf"])
    dnb = ", ".join(f"[{r}](https://d-nb.info/{r})" for r in w["sample_records"]["dnb"])
    lines.append(f"| {i} | [{w['isni']}](https://isni.org/isni/{w['isni']}) | {w['original_language']} | {cell(forms(w, 'bnf'))} | {cell(forms(w, 'dnb'))} | {bnf} | {dnb} | |")
(out / "crosswalk-sample.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
print(f"{len(works)} joined works")
