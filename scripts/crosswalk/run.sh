#!/usr/bin/env bash
# Reproduce docs/quality/crosswalk/ (BnF × DNB).
#
#   cargo build --locked --release -p tg-cli --bins
#   scripts/phase1-bnf-works.py work/        # BnF observations in work/observations
#   scripts/crosswalk/run.sh work/ /path/to/bnf/unimarc/files
#
# Streams the DNB title dump (5 files, ~14 GB) and the GND person dump
# (1.4 GB) through parallel range requests; nothing large is kept on disk.
# Every stream's SHA-256 is checked against the DNB's published checksums.
# Data: DNB and GND under CC0 1.0; BnF under the Licence Ouverte.
set -euo pipefail
work=$1; bnf_raw=$2
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
bin=$root/target/release
out=$work/crosswalk; mkdir -p "$out"
check() { # file url
  local sum; sum=$(cut -d' ' -f1 "$1.sha256")
  curl -s "$(dirname "$2")/001_Pruefsumme_Checksum.txt" | grep -q "^$sum $(basename "$2")$" \
    || { echo "checksum mismatch for $2" >&2; exit 1; }
}
gnd=https://data.dnb.de/GND/authorities-gnd-person_dnbmarc_20261013.mrc.gz
if [ ! -f "$out/gnd-names.tsv" ]; then
  python3 -I "$here/pcat.py" "$gnd" | tee >(sha256sum > "$out/gnd-names.tsv.sha256") | gunzip \
    | python3 -I "$here/gnd_names.py" > "$out/gnd-names.tsv.part"
  sleep 1; check "$out/gnd-names.tsv" "$gnd"; mv "$out/gnd-names.tsv.part" "$out/gnd-names.tsv"
fi
python3 -I "$here/bnf_names.py" "$bnf_raw"/* > "$out/bnf-names.tsv"
for i in 1 2 3 4 5; do
  f=$out/dnb-$i.jsonl.gz; url=https://data.dnb.de/DNB/dnb_all_dnbmarc_20261013.$i.mrc.gz
  [ -f "$f" ] && continue
  python3 -I "$here/pcat.py" "$url" | tee >(sha256sum > "$f.sha256") | gunzip \
    | "$bin/translationum" --format marc21 --source "DNB Gesamtabzug 20261013.$i" --source-url "$url" \
        --retrieved-on "$(date +%F)" --observations --candidates-only - | gzip -1 > "$f.part"
  sleep 1; check "$f" "$url"; mv "$f.part" "$f"
done
"$bin/translationum-crosswalk" --bnf "$work"/observations/*.jsonl --bnf-bridge "$out/bnf-names.tsv" \
  --dnb "$out"/dnb-*.jsonl.gz --dnb-bridge "$out/gnd-names.tsv" \
  --works "$out/joined.jsonl" --metrics "$root/docs/quality/crosswalk/metrics.json"
python3 "$root/scripts/crosswalk-sample.py" "$out/joined.jsonl" "$root/docs/quality/crosswalk"
