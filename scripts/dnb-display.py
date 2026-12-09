#!/usr/bin/env python3
"""Read display fields for DNB translation candidates from a MARC21 stream.

  python3 -I scripts/crosswalk/pcat.py URL | gunzip | python3 -I scripts/dnb-display.py IDS > out.jsonl

IDS is a file of record ids (one per line): the translation candidates the
Rust CLI found. For each, prints id, title, year, publisher, original title
(240/130), original and target languages (041), the author (100/110/111 name
and GND number) and translators (700 with $4 trl, name and GND number).
"""
import json, re, sys
ids = set(open(sys.argv[1]).read().split())
FT, RT, SF = b'\x1e', b'\x1d', b'\x1f'
def subs(v):
    return [(chr(p[0]), p[1:].decode('utf8', 'replace').strip()) for p in v.split(SF)[1:] if p]
def gnd(ss):
    for c, x in ss:
        if c == '0' and x.startswith('(DE-588)'): return x[8:]
    return None
def year(s):
    m = re.search(r'(1[5-9]\d\d|20\d\d)', s or '')
    return int(m.group(1)) if m else None
buf = b''
inp = sys.stdin.buffer
out = sys.stdout
while True:
    chunk = inp.read(1 << 22)
    if not chunk and not buf: break
    buf += chunk
    parts = buf.split(RT)
    buf = parts.pop() if chunk else b''
    for rec in parts:
        if len(rec) < 30: continue
        try: base = int(rec[12:17])
        except ValueError: continue
        d = rec[24:base - 1]
        fields = []
        try:
            for k in range(0, len(d) - 11, 12):
                fields.append((d[k:k+3].decode(), rec[base + int(d[k+7:k+12]):base + int(d[k+7:k+12]) + int(d[k+3:k+7])].rstrip(FT)))
        except ValueError:
            continue
        rid = next((v.decode().strip() for t, v in fields if t == '001'), None)
        if rid not in ids: continue
        r = {'id': rid, 'title': None, 'year': None, 'pub': None, 'orig': None, 'ol': [], 'tl': [], 'authors': [], 'translators': []}
        for t, v in fields:
            if t == '008' and r['year'] is None:
                s = v.decode('ascii', 'replace'); r['year'] = year(s[7:11])
            elif t == '245' and r['title'] is None:
                r['title'] = ' '.join(x for c, x in subs(v) if c == 'a').rstrip(' /:;') or None
            elif t in ('264', '260'):
                for c, x in subs(v):
                    if c == 'b' and not r['pub']: r['pub'] = x.rstrip(' ,:;')
                    if c == 'c' and not r['year']: r['year'] = year(x)
            elif t in ('240', '130') and not r['orig']:
                r['orig'] = ' '.join(x for c, x in subs(v) if c == 'a') or None
            elif t == '041':
                for c, x in subs(v):
                    if c == 'h': r['ol'].append(x)
                    if c == 'a': r['tl'].append(x)
            elif t in ('100', '110', '111'):
                ss = subs(v); r['authors'].append({'name': next((x for c, x in ss if c == 'a'), None), 'id': gnd(ss)})
            elif t == '700':
                ss = subs(v)
                if any(c == '4' and x == 'trl' for c, x in ss):
                    r['translators'].append({'name': next((x for c, x in ss if c == 'a'), None), 'id': gnd(ss)})
        out.write(json.dumps(r, ensure_ascii=False) + '\n')
