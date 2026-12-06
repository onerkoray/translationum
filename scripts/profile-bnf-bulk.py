#!/usr/bin/env python3
"""Reproduce the BnF bulk profile (docs/quality/bulk/bnf/).

    cargo build --locked --release -p tg-cli --bins
    python3 scripts/profile-bnf-bulk.py 2025 work/

Downloads the cumulative "Bibliographie nationale française – Livres" file
set for the given year (UNIMARC, ISO 2709, UTF-8) from the BnF public
transfer link, file by file, profiles each, deletes it, and merges the
reports. The BnF publishes no checksums; the SHA-256 of each file is
recorded in its report. Data: Licence Ouverte (Etalab), attribution
"Bibliothèque nationale de France" with the retrieval date.
"""
import argparse, hashlib, os, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bnf_godrive  # noqa: E402

LINK = "https://transfert.bnf.fr/link/c06ebbc0-5dd9-44e8-966b-56c91dcf59c5"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("year", help="folder year, e.g. 2025 (each folder is cumulative)")
    ap.add_argument("work", type=Path)
    args = ap.parse_args()
    reports = args.work / "reports"
    reports.mkdir(parents=True, exist_ok=True)
    top, sub = f"BNF-Livres_{args.year}", f"BNF-Livres_{args.year}_Unimarc_UTF8"
    drive = bnf_godrive.GoDrive(LINK)
    drive.open_folder(top)
    names = sorted(r["name"] for r in drive.open_folder(sub))
    for name in names:
        out = reports / f"{name}.json"
        if out.exists():
            continue
        tmp = args.work / "current.mrc"
        for attempt in range(4):
            try:
                drive = bnf_godrive.GoDrive(LINK)
                drive.open_folder(top)
                drive.open_folder(sub)
                drive.download(name, tmp)
                break
            except Exception as e:  # network hiccup: start a new session
                print(f"retry {name}: {e}", file=sys.stderr)
                time.sleep(10)
        else:
            sys.exit(f"could not download {name}")
        digest = hashlib.sha256(tmp.read_bytes()).hexdigest()
        with open(out, "w") as f:
            subprocess.run(["target/release/translationum", "--format", "unimarc", "--source", "BnF",
                            "--source-url", f"{LINK}#/{top}/{sub}/{name}",
                            "--retrieved-on", time.strftime("%Y-%m-%d"), "--expect-sha256", digest, str(tmp)],
                           stdout=f, check=True)
        tmp.unlink()
        print(f"{name} {digest}")
    subprocess.run(["target/release/translationum-summary", "--title",
                    f"BnF Bibliographie nationale française – Livres ({args.year} file)",
                    "--json", str(args.work / f"bnf-livres-{args.year}-summary.json"),
                    "--markdown", str(args.work / f"bnf-livres-{args.year}.md"),
                    "--csv-dir", str(args.work / "csv"), *sorted(map(str, reports.glob("*.json")))], check=True)


if __name__ == "__main__":
    main()
