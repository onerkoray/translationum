#!/usr/bin/env python3
"""Derive publishable views from a translationum-works --works export.

Writes, into OUT_DIR:
  top-works-by-records.csv      1000 largest works by catalogue records
  top-works-by-translators.csv  1000 works with most distinct translator authorities
  precision-sample.md           a deterministic sample of multi-record works
                                for human precision review

The sample is chosen by SHA-256 of the work key, so anyone re-running the
pipeline on the same input gets the same sample.
"""
import csv, hashlib, json, sys
from pathlib import Path

works_path, out_dir = Path(sys.argv[1]), Path(sys.argv[2])
size = int(sys.argv[3]) if len(sys.argv) > 3 else 60
out_dir.mkdir(parents=True, exist_ok=True)

rows, multi = [], []
with works_path.open(encoding="utf-8") as f:
    for line in f:
        w = json.loads(line)
        rows.append({
            "creator_authority": w["creator"],
            "original_language": w["original_language"] or "",
            "original_title": w["original_title"],
            "records": w["records"],
            "translator_authorities": w["translators"],
            "target_languages": " ".join(f"{k}:{v}" for k, v in w["target_languages"].items()),
            "work_links": " ".join(f"{k}:{v}" for k, v in w["work_authorities"].items()),
        })
        if w["records"] > 1:
            digest = hashlib.sha256(w["key"].encode()).hexdigest()
            multi.append((digest, w))

fields = list(rows[0])
for name, key in [("top-works-by-records.csv", lambda r: (-r["records"], r["original_title"])),
                  ("top-works-by-translators.csv", lambda r: (-r["translator_authorities"], -r["records"], r["original_title"]))]:
    with (out_dir / name).open("w", newline="", encoding="utf-8") as f:
        wr = csv.DictWriter(f, fieldnames=fields, lineterminator="\n")
        wr.writeheader()
        wr.writerows(sorted(rows, key=key)[:1000])

multi.sort(key=lambda x: x[0])
def cell(s):
    return (s or "").replace("|", "\\|").replace("\n", " ")
lines = [
    "# Precision review sample",
    "",
    f"{size} works with at least two records, chosen by SHA-256 of the work key from "
    f"{len(multi)} such works. For each, a reviewer checks that every listed edition "
    "translates the same original. Verdict: **ok**, or **wrong: n** with the number of "
    "records that do not belong.",
    "",
]
for i, (_, w) in enumerate(multi[:size], 1):
    lines.append(f"## {i}. {cell(w['original_title'])} ({w['original_language']}, author {w['creator']}, {w['records']} records)")
    lines.append("")
    lines.append("| Record | Catalogued original title | French title | Target |")
    lines.append("|---|---|---|---|")
    for m in w["members"][:8]:
        lines.append(f"| {m['record_id']} | {cell(m['original_title'])} | {cell(m['publication_title'])} | {m['target_language'] or ''} |")
    if w["records"] > 8:
        lines.append(f"| … | {w['records'] - 8} more | | |")
    lines.append("")
    lines.append("Verdict: ")
    lines.append("")
(out_dir / "precision-sample.md").write_text("\n".join(lines), encoding="utf-8")
print(f"{len(rows)} works, {len(multi)} with several records")
