#!/usr/bin/env bash
# Reproduce the DNB bulk profile (docs/quality/bulk/dnb/).
#
#   scripts/profile-dnb-bulk.sh 20261013 work/
#
# Downloads the five MARC 21 (ISO 2709) packages of the given DNB dump with
# parallel ranged requests, verifies each against DNB's published SHA-256,
# profiles it (the CLI checks the checksum again while reading), deletes it,
# and finally merges the five reports. Needs curl, cargo, ~3 GB free disk and
# a few hours on a slow connection. DNB title data is CC0 1.0.
set -euo pipefail

stamp="${1:?dump date, e.g. 20261013}"
work="${2:-work}"
base="https://data.dnb.de/DNB"
mkdir -p "$work/reports"
cargo build --locked --release -p tg-cli --bins
bin="target/release/translationum"
sums="$(curl -sf "$base/001_Pruefsumme_Checksum.txt")"
retrieved="$(date -u +%F)"

for i in 1 2 3 4 5; do
  f="dnb_all_dnbmarc_${stamp}.${i}.mrc.gz"
  want="$(awk -v f="$f" '$2 == f { print $1 }' <<<"$sums")"
  [[ -n "$want" ]] || { echo "no published checksum for $f" >&2; exit 1; }
  size="$(curl -sfI "$base/$f" | tr -d '\r' | awk 'tolower($1) == "content-length:" { print $2 }')"
  chunk=$((64 * 1024 * 1024))
  parts="$work/parts.$i"
  mkdir -p "$parts"
  # shellcheck disable=SC2016 # the inner script is expanded by the inner bash
  seq 0 $(((size + chunk - 1) / chunk - 1)) | xargs -P 12 -I{} bash -c '
    s=$(({} * '"$chunk"')); out="'"$parts"'/$(printf %05d {})"
    [[ -s "$out" ]] && exit 0
    for try in 1 2 3 4 5 6; do
      curl -sf -m 900 -r "$s-$((s + '"$chunk"' - 1))" -o "$out.tmp" "'"$base/$f"'" && mv "$out.tmp" "$out" && exit 0
      sleep 5
    done
    exit 1'
  cat "$parts"/* >"$work/$f" && rm -rf "$parts"
  "$bin" --format marc21 --source DNB --source-url "$base/$f" --retrieved-on "$retrieved" \
    --expect-sha256 "$want" "$work/$f" >"$work/reports/dnb-$stamp-$i.json"
  rm -f "$work/$f"
done

target/release/translationum-summary --title "DNB bulk export ${stamp}" \
  --json "$work/dnb-$stamp-summary.json" --markdown "$work/dnb-$stamp.md" "$work"/reports/dnb-"$stamp"-*.json
