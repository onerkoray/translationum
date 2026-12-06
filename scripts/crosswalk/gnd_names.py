# GND person MARC 21 stream on stdin -> "(DE-588)id<TAB>name key<TAB>ISNI or empty".
import sys, re
sys.path.insert(0, __file__.rsplit("/", 1)[0])
from namekey import key
buf = sys.stdin.buffer; pending = b""; n = hits = 0
while True:
    chunk = buf.read(1 << 22)
    pending += chunk
    parts = pending.split(b"\x1d")
    pending = parts.pop() if chunk else b""
    for rec in parts:
        if len(rec) < 25:
            continue
        n += 1
        try:
            base = int(rec[12:17]); d = rec[24:base - 1]
        except ValueError:
            continue
        gnd = None; isni = ""; name = None
        for i in range(0, len(d) - 11, 12):
            tag = d[i:i+3]
            if tag not in (b"035", b"024", b"100"):
                continue
            ln = int(d[i+3:i+7]); st = int(d[i+7:i+12])
            body = rec[base+st:base+st+ln].decode("utf-8", "replace")
            subs = {}
            for p in body.split("\x1f")[1:]:
                subs.setdefault(p[:1], p[1:].strip("\x1e").strip())
            if tag == b"035" and subs.get("a", "").startswith("(DE-588)") and gnd is None:
                gnd = subs["a"]
            elif tag == b"024" and subs.get("2") == "isni":
                v = re.sub(r"[^0-9X]", "", subs.get("a", "").upper())
                if len(v) == 16:
                    isni = v
            elif tag == b"100" and name is None:
                a = subs.get("a", "")
                surname, _, forename = a.partition(",")
                name = key(surname, forename, subs.get("d", ""))
        if gnd and name:
            hits += 1
            sys.stdout.write(f"{gnd}\t{name}\t{isni}\n")
    if not chunk:
        break
print(f"persons {n} with name key {hits}", file=sys.stderr)
