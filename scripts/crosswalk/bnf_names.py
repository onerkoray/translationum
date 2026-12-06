# BnF UNIMARC files -> "authority<TAB>name key<TAB>ISNI or empty" from 700-711 $3 $a $b $f $o.
import sys, re, collections
sys.path.insert(0, __file__.rsplit("/", 1)[0])
from namekey import key
seen = {}
for path in sys.argv[1:]:
    for rec in open(path, "rb").read().split(b"\x1d"):
        if len(rec) < 25:
            continue
        try:
            base = int(rec[12:17]); d = rec[24:base - 1]
        except ValueError:
            continue
        for i in range(0, len(d) - 11, 12):
            if d[i:i+3] not in (b"700", b"701"):
                continue
            ln = int(d[i+3:i+7]); st = int(d[i+7:i+12])
            body = rec[base+st:base+st+ln].decode("utf-8", "replace")
            subs = {}
            for p in body.split("\x1f")[1:]:
                subs.setdefault(p[:1], p[1:].strip("\x1e").strip())
            auth = subs.get("3")
            if not auth or seen.get(auth, ("",))[0]:
                continue
            k = key(subs.get("a", ""), subs.get("b", ""), subs.get("f", ""))
            isni = re.sub(r"[^0-9X]", "", subs.get("o", "").upper())
            seen[auth] = (k or "", isni if len(isni) == 16 else "")
for auth, (k, isni) in sorted(seen.items()):
    if k:
        print(f"{auth}\t{k}\t{isni}")
print(f"authorities {len(seen)} with name key {sum(bool(k) for k, _ in seen.values())}", file=sys.stderr)
