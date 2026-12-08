#!/usr/bin/env python3
"""Build the public explorer's static data (site/data) from Phase 1.

Inputs:
  --works    works.jsonl written by scripts/phase1-bnf-works.py
  --dumps    directory of the BnF 2025 cumulative UNIMARC files (*.UTF8),
             the same pinned files Phase 1 reads
Output: site/data (gzip JSON shards, meta.json).

Every value shown on the site comes from these two inputs: the grouping
from works.jsonl, and the title, year, publisher, author and translator
names from the catalogue records themselves.
"""
import argparse
ap = argparse.ArgumentParser()
ap.add_argument('--works', required=True)
ap.add_argument('--dumps', required=True)
ap.add_argument('--out', default='site/data')
ap.add_argument('--csv', default='datasets/phase1-bnf-translations.csv.gz')
args = ap.parse_args()

import json, re, sys, glob, os
ids = set()
for l in open(args.works):
    for m in json.loads(l)['members']:
        ids.add(m['record_id'])
FT, RT, SF = b'\x1e', b'\x1d', b'\x1f'
def subs(v):
    out = []
    for p in v.split(SF)[1:]:
        if p: out.append((chr(p[0]), p[1:].decode('utf8', 'replace').strip()))
    return out
def year(s):
    m = re.search(r'(1[5-9]\d\d|20\d\d)', s or '')
    return int(m.group(1)) if m else None
recs = {}
n = 0
for f in sorted(glob.glob(os.path.join(args.dumps, '*.UTF8'))):
    data = open(f, 'rb').read()
    for rec in data.split(RT):
        if len(rec) < 30: continue
        try: base = int(rec[12:17])
        except ValueError: continue
        d = rec[24:base - 1]
        fields = []
        for k in range(0, len(d) - 11, 12):
            tag = d[k:k+3].decode(); ln = int(d[k+3:k+7]); st = int(d[k+7:k+12])
            fields.append((tag, rec[base+st:base+st+ln].rstrip(FT)))
        rid = next((v.decode() for t, v in fields if t == '001'), None)
        if rid not in ids: continue
        r = {'id': rid, 'title': None, 'pub': None, 'year': None, 'authors': [], 'translators': []}
        for t, v in fields:
            if t == '200' and r['title'] is None:
                s = subs(v); a = [x for c, x in s if c == 'a']
                r['title'] = ' ; '.join(a) or None
            elif t in ('210', '214'):
                for c, x in subs(v):
                    if c == 'c' and not r['pub']: r['pub'] = x
                    if c == 'd' and not r['year']: r['year'] = year(x)
            elif t in ('700', '701', '702', '710', '711'):
                s = dict(); roles = []
                for c, x in subs(v):
                    if c == '4': roles.append(x)
                    elif c not in s: s[c] = x
                name = ', '.join(p for p in (s.get('a'), s.get('b')) if p)
                person = {'name': name, 'id': s.get('3')}
                if t in ('700', '701', '710', '711') and not roles or '070' in roles: r['authors'].append(person)
                if '730' in roles: r['translators'].append(person)
        recs[rid] = r; n += 1
    print(f, n, file=sys.stderr, flush=True)

# ---- build ----

import gzip, io, unicodedata, collections, hashlib, shutil

def dump_gz(path, obj):
    # mtime=0 so the same input gives byte-identical files.
    with open(path, 'wb') as raw, gzip.GzipFile(filename='', fileobj=raw, mode='wb', compresslevel=9, mtime=0) as gz:
        gz.write(json.dumps(obj, ensure_ascii=False, separators=(',', ':')).encode('utf8'))
OUT = args.out
SHARDS = 256
def clean(s):
    return re.sub(r'[\x88\x89\x98\x9c]', '', s or '').strip() or None
def norm(s):
    s = unicodedata.normalize('NFKD', s.lower())
    return ''.join(c for c in s if not unicodedata.combining(c))
STOP = set('de la le les des du et un une en au aux the of and a an in on to der die das und von im zu el los las y del il lo di della e da do dos das na no om och och en het van een'.split())
def words(s):
    return [w for w in re.split(r'[^0-9a-z]+', norm(s)) if len(w) >= 2 and w not in STOP]
names = collections.defaultdict(collections.Counter)
for r in recs.values():
    for p in r['authors'] + r['translators']:
        if p['id'] and p['name']: names[p['id']][clean(p['name'])] += 1
def name(pid):
    c = names.get(pid)
    return c.most_common(1)[0][0] if c else None
creators = collections.defaultdict(list)
for l in open(args.works):
    w = json.loads(l)
    members = sorted(w['members'], key=lambda m: (recs[m['record_id']]['year'] or 9999, m['record_id']))
    translators = collections.Counter()
    rows = []
    for m in members:
        r = recs[m['record_id']]
        tr = []
        for p in r['translators']:
            label = clean(p['name']) if p['name'] else None
            if p['id']: tr.append(p['id']); translators[p['id']] += 1
            elif label: tr.append('~' + label); translators['~' + label] += 1
        rows.append([m['record_id'], clean(r['title']), r['year'], clean(r['pub']), m.get('original_title_part'), tr, m.get('target_language')])
    creators[w['creator']].append({'t': clean(w['original_title']), 'l': w['original_language'], 'r': rows, 'n': len(translators)})
if os.path.exists(OUT): shutil.rmtree(OUT)
os.makedirs(OUT + '/a'); os.makedirs(OUT + '/s')
def shard(cid): return int(hashlib.sha1(cid.encode()).hexdigest(), 16) % SHARDS
buckets = collections.defaultdict(dict)
index = collections.defaultdict(list)
people_used = set()
stats = {'works': 0, 'records': 0, 'creators': 0, 'languages': collections.Counter()}
for cid, works in creators.items():
    works.sort(key=lambda w: (-len(w['r']), w['t'] or ''))
    for w in works:
        for row in w['r']:
            people_used.update(p for p in row[5] if not p.startswith('~'))
        stats['works'] += 1; stats['records'] += len(w['r']); stats['languages'][w['l']] += 1
    stats['creators'] += 1
    label = name(cid) or f'BnF authority {cid}'
    buckets[shard(cid)][cid] = {'name': label, 'works': works}
    total = sum(len(w['r']) for w in works)
    seen = set()
    for k in words(label):
        if (k[:2], 'a') not in seen:
            seen.add((k[:2], 'a')); index[k[:2]].append([label, cid, -1, total])
    for i, w in enumerate(works):
        titles = {w['t'] or ''} | {row[1] or '' for row in w['r']}
        keys = {k[:2] for t in titles for k in words(t)}
        own = set(words(w['t'] or '')) | set(words(label))
        extra = ' '.join(sorted({x for t in titles for x in words(t)} - own))
        entry = [w['t'], cid, i, len(w['r']), label] + ([extra] if extra else [])
        for k in keys:
            index[k].append(entry)
persons = {pid: name(pid) for pid in sorted(people_used)}
for b, content in buckets.items():
    dump_gz(f'{OUT}/a/{b:03d}.json.gz', content)
for k, entries in index.items():
    entries.sort(key=lambda e: -e[3])
    dump_gz(f'{OUT}/s/{k}.json.gz', entries)
dump_gz(f'{OUT}/people.json.gz', persons)
# One row per catalogue record, for reuse outside the site.
import csv
os.makedirs(os.path.dirname(args.csv) or '.', exist_ok=True)
buf = io.StringIO()
wr = csv.writer(buf, lineterminator='\n')
wr.writerow(['record_id', 'bnf_ark', 'author_authority', 'author', 'original_language', 'original_title',
             'original_part', 'french_title', 'year', 'publisher', 'translator_authorities', 'translators', 'target_language'])
NOID = '0123456789bcdfghjkmnpqrstvwxz'
def ark(n):
    s = 'cb' + n
    return f"ark:/12148/{s}{NOID[sum(max(NOID.find(c), 0) * (i + 1) for i, c in enumerate(s)) % 29]}"
for cid in sorted(creators):
    label = name(cid) or ''
    for w in creators[cid]:
        for rid, title, yr, pub, part, tr, lang in w['r']:
            ids_ = [p for p in tr if not p.startswith('~')]
            wr.writerow([rid, ark(rid[5:13]), cid, label, w['l'], w['t'] or '', part or '', title or '', yr or '', pub or '',
                         ' | '.join(ids_), ' | '.join(p[1:] if p.startswith('~') else (persons.get(p) or '') for p in tr), lang or ''])
with open(args.csv, 'wb') as raw, gzip.GzipFile(filename='', fileobj=raw, mode='wb', compresslevel=9, mtime=0) as gz:
    gz.write(buf.getvalue().encode('utf8'))
# ---- aggregates for the home, translator and language pages ----
os.makedirs(f'{OUT}/t'); os.makedirs(f'{OUT}/l')
years = collections.Counter()
lang_years = collections.defaultdict(collections.Counter)
lang_works = collections.defaultdict(list)       # code -> [records, translators, cid, i]
lang_authors = collections.defaultdict(collections.Counter)
tr_items = collections.defaultdict(list)          # tid -> [cid, i, years...]
tr_records = collections.Counter()
top_works = []
author_records = collections.Counter()
for cid, works in creators.items():
    for i, w in enumerate(works):
        n = len(w['r']); author_records[cid] += n
        lang_authors[w['l']][cid] += n
        lang_works[w['l']].append((n, w['n'], cid, i))
        top_works.append((w['n'], n, cid, i))
        per_tr = collections.defaultdict(list)
        for row in w['r']:
            y = row[2]
            if y and 1900 <= y <= 2026:
                years[y] += 1; lang_years[w['l']][y] += 1
            for t in row[5]:
                if not t.startswith('~'):
                    per_tr[t].append(y or 0); tr_records[t] += 1
        for t, ys in per_tr.items():
            tr_items[t].append([cid, i, sorted(ys)])
def wref(cid, i):
    w = buckets[shard(cid)][cid]['works'][i]
    return [cid, i, w['t'], buckets[shard(cid)][cid]['name'], w['l'], len(w['r']), w['n']]
top_works.sort(key=lambda x: (-x[0], -x[1], x[2], x[3]))
home = {
    'years': sorted(years.items()),
    'languages': [[code, sum(1 for _ in lang_works[code]), sum(c for c in lang_authors[code].values())]
                  for code, _ in stats['languages'].most_common(30)],
    'works': [wref(c, i) for _, _, c, i in top_works[:40]],
    'translators': [[t, persons.get(t), n, len(tr_items[t])] for t, n in sorted(tr_records.items(), key=lambda x: (-x[1], x[0]))[:40]],
    'authors': [[c, buckets[shard(c)][c]['name'], n] for c, n in sorted(author_records.items(), key=lambda x: (-x[1], x[0]))[:40]],
}
dump_gz(f'{OUT}/home.json.gz', home)
tbuckets = collections.defaultdict(dict)
for t in sorted(tr_items):
    items = sorted(tr_items[t], key=lambda x: (min(x[2]) or 9999, x[0], x[1]))
    tbuckets[shard(t)][t] = {'name': persons.get(t), 'items': [[c, i, ys] + wref(c, i)[2:5] for c, i, ys in items]}
for b, content in tbuckets.items():
    dump_gz(f'{OUT}/t/{b:03d}.json.gz', content)
for code in sorted(lang_works):
    ws = sorted(lang_works[code], key=lambda x: (-x[0], -x[1], x[2], x[3]))[:60]
    dump_gz(f'{OUT}/l/{code}.json.gz', {
        'years': sorted(lang_years[code].items()),
        'works': [wref(c, i) for _, _, c, i in ws],
        'authors': [[c, buckets[shard(c)][c]['name'], n] for c, n in sorted(lang_authors[code].items(), key=lambda x: (-x[1], x[0]))[:40]],
        'count': len(lang_works[code]),
    })
stats['languages'] = dict(stats['languages'].most_common())
json.dump({'shards': SHARDS, **stats}, open(f'{OUT}/meta.json', 'w'), ensure_ascii=False, indent=1)
print({k: v for k, v in stats.items() if k != 'languages'}, len(index), len(persons))
