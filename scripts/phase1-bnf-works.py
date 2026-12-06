#!/usr/bin/env python3
"""Reproduce the Phase 1 work-clustering pilot (docs/quality/phase1/bnf/).

    cargo build --locked --release -p tg-cli --bins
    python3 scripts/phase1-bnf-works.py work/

Downloads the 28 files of the cumulative BnF "Bibliographie nationale
française – Livres" 2025 set, checks each against the SHA-256 recorded by
the Phase 0 profile (docs/quality/bulk/bnf/livres-2025/), exports the
translation candidates' evidence, deletes the file, clusters all records
into works and writes the publishable views. Data: Licence Ouverte
(Etalab), attribution "Bibliothèque nationale de France".
"""
import argparse, json, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bnf_godrive  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
LINK = "https://transfert.bnf.fr/link/c06ebbc0-5dd9-44e8-966b-56c91dcf59c5"
TOP, SUB = "BNF-Livres_2025", "BNF-Livres_2025_Unimarc_UTF8"
REVIEW = {  # author authority (700 $3) -> file name
    "11926775": "tolstoy", "11900477": "dostoevsky", "11909301": "kafka",
    "11924607": "shakespeare", "11894985": "camus", "12206638": "murakami",
    "12093134": "pamuk",
}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("work", type=Path)
    args = ap.parse_args()
    obs = args.work / "observations"
    obs.mkdir(parents=True, exist_ok=True)
    expected = {}
    for f in (ROOT / "docs/quality/bulk/bnf/livres-2025").glob("*.json"):
        r = json.loads(f.read_text())
        expected[r["source_url"].rsplit("/", 1)[1]] = r["input_sha256"]
    bin_dir = ROOT / "target/release"
    for name in sorted(expected):
        out = obs / f"{name}.jsonl"
        if out.exists():
            continue
        tmp = args.work / "current.mrc"
        for _ in range(4):
            try:
                drive = bnf_godrive.GoDrive(LINK)
                drive.open_folder(TOP)
                drive.open_folder(SUB)
                drive.download(name, tmp)
                break
            except Exception as e:  # network hiccup: start a new session
                print(f"retry {name}: {e}", file=sys.stderr)
                time.sleep(10)
        else:
            sys.exit(f"could not download {name}")
        part = out.with_suffix(".part")
        with open(part, "w") as f:
            subprocess.run([bin_dir / "translationum", "--format", "unimarc", "--source", "BnF",
                            "--source-url", f"{LINK}#/{TOP}/{SUB}/{name}",
                            "--retrieved-on", time.strftime("%Y-%m-%d"),
                            "--expect-sha256", expected[name], "--observations", "--candidates-only", tmp],
                           stdout=f, check=True)
        part.rename(out)
        tmp.unlink()
        print(name)
    docs = ROOT / "docs/quality/phase1/bnf"
    review = args.work / "review"
    cmd = [bin_dir / "translationum-works", *sorted(obs.glob("*.jsonl")),
           "--works", args.work / "works.jsonl", "--metrics", docs / "metrics.json",
           "--review-dir", review, "--candidate-review", docs / "candidate-review.md"]
    for creator in REVIEW:
        cmd += ["--review-creator", creator]
    subprocess.run(cmd, check=True)
    (docs / "authors").mkdir(parents=True, exist_ok=True)
    for creator, slug in REVIEW.items():
        (docs / "authors" / f"{slug}.md").write_text((review / f"{creator}.md").read_text())
    subprocess.run([sys.executable, ROOT / "scripts/phase1-sample.py", args.work / "works.jsonl", docs], check=True)


if __name__ == "__main__":
    main()
