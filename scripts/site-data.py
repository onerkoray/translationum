#!/usr/bin/env python3
"""Build the public explorer's static data (site/data) and the Phase 1 dataset.

Inputs
  --works     works.jsonl written by scripts/phase1-bnf-works.py (BnF works)
  --bnf-obs   directory of BnF observation files (*.jsonl) from the same run;
              used to find every BnF translation record, grouped or not
  --dumps     directory of the BnF 2025 cumulative UNIMARC files (*.UTF8)
  --dnb       DNB display files written by scripts/dnb-display.py (optional)
  --bridges   directory with bnf-names.tsv, gnd-names.tsv, bnf-isni.tsv and
              gnd-isni.tsv from scripts/crosswalk/run.sh (needed with --dnb)

Every value shown on the site comes from these inputs: the BnF grouping from
works.jsonl; titles, years, publishers and names from the catalogue records.
Authors are joined across the two catalogues only when both sides agree on
the ISNI, or when the crosswalk's person key (surname skeleton, initial,
birth year) is unique on both sides. Output is byte-identical between runs.
"""
import argparse, collections, csv, glob, gzip, hashlib, io, json, os, re, shutil, sys, unicodedata

ap = argparse.ArgumentParser()
ap.add_argument('--works', required=True)
ap.add_argument('--bnf-obs', required=True)
ap.add_argument('--dumps', required=True)
ap.add_argument('--dnb', nargs='*', default=[])
ap.add_argument('--bridges')
ap.add_argument('--out', default='site/data')
ap.add_argument('--csv', default='datasets/phase1-bnf-translations.csv.gz')
args = ap.parse_args()
SHARDS = 256
log = lambda *a: print(*a, file=sys.stderr, flush=True)


def dump_gz(path, obj):
    # mtime=0 and no file name, so the same input gives byte-identical files.
    with open(path, 'wb') as raw, gzip.GzipFile(filename='', fileobj=raw, mode='wb', compresslevel=9, mtime=0) as gz:
        gz.write(json.dumps(obj, ensure_ascii=False, separators=(',', ':')).encode('utf8'))


def clean(s):
    return re.sub(r'[\x88\x89\x98\x9c]', '', s or '').strip() or None


def norm(s):
    s = unicodedata.normalize('NFKD', (s or '').lower())
    return ''.join(c for c in s if not unicodedata.combining(c))


STOP = set('de la le les des du et un une en au aux the of and a an in on to der die das und von im zu el los las y del il lo di della e da do dos das na no om och en het van een'.split())


def words(s):
    return [w for w in re.split(r'[^0-9a-z]+', norm(s)) if len(w) >= 2 and w not in STOP]


def title_key(s):
    return ' '.join(re.split(r'[^0-9a-z]+', norm(s))).strip()


def shard(uid):
    return int(hashlib.sha1(uid.encode()).hexdigest(), 16) % SHARDS


# ---------------- BnF ----------------
grouped = {}
works_in = []
for l in open(args.works):
    w = json.loads(l)
    works_in.append(w)
    for m in w['members']:
        grouped[m['record_id']] = m
cand = {}  # record id -> (original language, target language)
for f in sorted(glob.glob(os.path.join(args.bnf_obs, '*.jsonl'))):
    for l in open(f):
        r = json.loads(l)
        if r.get('type') != 'record' or not r.get('translation_candidate'):
            continue
        ol = next((o['value'] for o in r['observations'] if o['kind'] == 'original_language'), None)
        tl = next((o['value'] for o in r['observations'] if o['kind'] == 'target_language'), None)
        cand[r['record_id']] = (ol, tl)
log('bnf candidates', len(cand), 'grouped', len(grouped))

FT, RT, SF = b'\x1e', b'\x1d', b'\x1f'


def subs(v):
    return [(chr(p[0]), p[1:].decode('utf8', 'replace').strip()) for p in v.split(SF)[1:] if p]


def year(s):
    m = re.search(r'(1[5-9]\d\d|20\d\d)', s or '')
    return int(m.group(1)) if m else None


bnf = {}
for f in sorted(glob.glob(os.path.join(args.dumps, '*.UTF8'))):
    for rec in open(f, 'rb').read().split(RT):
        if len(rec) < 30:
            continue
        try:
            base = int(rec[12:17])
        except ValueError:
            continue
        d = rec[24:base - 1]
        fields = []
        for k in range(0, len(d) - 11, 12):
            fields.append((d[k:k+3].decode(), rec[base + int(d[k+7:k+12]):base + int(d[k+7:k+12]) + int(d[k+3:k+7])].rstrip(FT)))
        rid = next((v.decode() for t, v in fields if t == '001'), None)
        if rid not in cand:
            continue
        r = {'id': rid, 'title': None, 'pub': None, 'year': None, 'authors': [], 'translators': []}
        for t, v in fields:
            if t == '200' and r['title'] is None:
                r['title'] = ' ; '.join(x for c, x in subs(v) if c == 'a') or None
            elif t in ('210', '214'):
                for c, x in subs(v):
                    if c == 'c' and not r['pub']:
                        r['pub'] = x
                    if c == 'd' and not r['year']:
                        r['year'] = year(x)
            elif t in ('700', '701', '702', '710', '711'):
                s, roles = {}, []
                for c, x in subs(v):
                    if c == '4':
                        roles.append(x)
                    elif c not in s:
                        s[c] = x
                person = {'name': clean(', '.join(p for p in (s.get('a'), s.get('b')) if p)), 'id': s.get('3')}
                if t in ('700', '701', '710', '711') and not roles or '070' in roles:
                    r['authors'].append(person)
                if '730' in roles:
                    r['translators'].append(person)
        bnf[rid] = r
log('bnf records read', len(bnf))

# ---------------- DNB ----------------
dnb = {}
for f in args.dnb:
    for l in open(f):
        r = json.loads(l)
        dnb[r['id']] = r
log('dnb records', len(dnb))

# ---------------- people ----------------
names = collections.defaultdict(collections.Counter)  # person id -> name counts
for r in bnf.values():
    for p in r['authors'] + r['translators']:
        if p['id'] and p['name']:
            names[p['id']][p['name']] += 1
for r in dnb.values():
    for p in r['authors'] + r['translators']:
        if p['id'] and p['name']:
            names['g' + p['id']][clean(p['name'])] += 1


def name(pid):
    c = names.get(pid)
    return c.most_common(1)[0][0] if c else None


# Author unification: BnF authority <-> GND, by ISNI or unique person key.
bnf_for_gnd = {}
if dnb and args.bridges:
    def table(path, strip=''):
        out = {}
        for line in open(path):
            parts = line.rstrip('\n').split('\t')
            if len(parts) >= 2 and parts[1]:
                out[parts[0].replace(strip, '')] = parts[1]
        return out
    b_key, g_key = table(f'{args.bridges}/bnf-names.tsv'), table(f'{args.bridges}/gnd-names.tsv', '(DE-588)')
    b_isni, g_isni = table(f'{args.bridges}/bnf-isni.tsv'), table(f'{args.bridges}/gnd-isni.tsv', '(DE-588)')
    used_g = {p['id'] for r in dnb.values() for p in r['authors'] if p['id']}
    by_isni = collections.defaultdict(set)
    for b, i in b_isni.items():
        by_isni[i].add(b)
    for g in sorted(used_g):
        i = g_isni.get(g)
        if i and len(by_isni.get(i, ())) == 1:
            bnf_for_gnd[g] = next(iter(by_isni[i]))
    kb = collections.defaultdict(set)
    for b, k in b_key.items():
        kb[k].add(b)
    kg = collections.defaultdict(set)
    for g in used_g:
        if g in g_key:
            kg[g_key[g]].add(g)
    for k, gs in kg.items():
        if len(gs) == 1 and len(kb.get(k, ())) == 1:
            g = next(iter(gs))
            bnf_for_gnd.setdefault(g, next(iter(kb[k])))
    log('gnd authors joined to bnf', len(bnf_for_gnd))


def tid_bnf(p):
    return p['id'] if p['id'] else ('~' + p['name'] if p['name'] else None)


def tid_dnb(p):
    return 'g' + p['id'] if p['id'] else ('~' + clean(p['name']) if p['name'] else None)


# ---------------- authors and works ----------------
authors = collections.defaultdict(lambda: {'works': [], 'loose': [], 'idx': {}})
for w in works_in:
    rows = []
    for m in w['members']:
        r = bnf[m['record_id']]
        rows.append([m['record_id'], clean(r['title']), r['year'], clean(r['pub']), m.get('original_title_part'),
                     [t for t in map(tid_bnf, r['translators']) if t], m.get('target_language')])
    a = authors[w['creator']]
    a['idx'][(w['original_language'], title_key(w['original_title']))] = len(a['works'])
    a['works'].append({'t': clean(w['original_title']), 'l': w['original_language'], 'r': rows})
for rid in sorted(cand):
    if rid in grouped or rid not in bnf:
        continue
    r = bnf[rid]
    au = next((p['id'] for p in r['authors'] if p['id']), None)
    if not au:
        continue
    ol, tl = cand[rid]
    authors[au]['loose'].append([rid, clean(r['title']), r['year'], clean(r['pub']), ol,
                                 [t for t in map(tid_bnf, r['translators']) if t], tl])
for rid in sorted(dnb):
    r = dnb[rid]
    g = next((p['id'] for p in r['authors'] if p['id']), None)
    if not g:
        continue
    uid = bnf_for_gnd.get(g, 'g' + g)
    ol = r['ol'][0] if r['ol'] else None
    tl = r['tl'][0] if r['tl'] else None
    row = [rid, clean(r['title']), r['year'], clean(r['pub']), None, [t for t in map(tid_dnb, r['translators']) if t], tl]
    a = authors[uid]
    if r['orig'] and ol:
        k = (ol, title_key(r['orig']))
        if k not in a['idx']:
            a['idx'][k] = len(a['works'])
            a['works'].append({'t': clean(r['orig']), 'l': ol, 'r': []})
        a['works'][a['idx'][k]]['r'].append(row)
    else:
        row[4] = ol
        a['loose'].append(row)

is_dnb = lambda rid: not rid.startswith('FRBNF')
# Target language group of a record: French, German or another language.
tg = lambda r: 'fr' if r[6] == 'fre' else 'de' if r[6] == 'ger' else 'xx'
TG = ('fr', 'de', 'xx')


def label(uid):
    return name(uid) or (f'GND {uid[1:]}' if uid.startswith('g') else f'BnF authority {uid}')


# ---------------- write ----------------
if os.path.exists(args.out):
    shutil.rmtree(args.out)
for sub in ('a', 's', 't', 'l'):
    os.makedirs(f'{args.out}/{sub}')
buckets = collections.defaultdict(dict)
index = collections.defaultdict(list)
tr_items = collections.defaultdict(list)
years = {g: collections.Counter() for g in TG}
flows = collections.Counter()
lang = collections.defaultdict(lambda: {'years': {g: collections.Counter() for g in TG}, 'authors': collections.Counter(), 'works': []})
targets = collections.Counter()
author_records = collections.Counter()
top_works = []
totals = collections.Counter()
for uid in sorted(authors):
    a = authors[uid]
    ws = a['works']
    for w in ws:
        w['r'].sort(key=lambda r: (r[2] or 9999, r[0]))
        w['n'] = len({t for r in w['r'] for t in r[5]})
    order = sorted(range(len(ws)), key=lambda i: (-len(ws[i]['r']), ws[i]['t'] or ''))
    ws = [ws[i] for i in order]
    a['loose'].sort(key=lambda r: (r[2] or 9999, r[0]))
    if not ws and not a['loose']:
        continue
    lab = label(uid)
    people = {}
    every = [(w, i, r) for i, w in enumerate(ws) for r in w['r']] + [(None, None, r) for r in a['loose']]
    per_tr = collections.defaultdict(lambda: collections.defaultdict(list))
    for w, i, r in every:
        totals['d' if is_dnb(r[0]) else 'b'] += 1
        cat = tg(r)
        targets[cat] += 1
        ol = w['l'] if w else r[4]
        if r[2] and 1900 <= r[2] <= 2026:
            years[cat][r[2]] += 1
            if ol:
                lang[ol]['years'][cat][r[2]] += 1
        if ol:
            flows[(ol, cat)] += 1
            lang[ol]['authors'][uid] += 1
        for t in r[5]:
            if not t.startswith('~'):
                people[t] = name(t)
                per_tr[t][i if i is not None else -1].append(r[2] or 0)
    author_records[uid] = len(every)
    for i, w in enumerate(ws):
        top_works.append((w['n'], len(w['r']), uid, i))
        lang[w['l']]['works'].append((len(w['r']), w['n'], uid, i))
    for t, byw in per_tr.items():
        for i, ys in byw.items():
            tr_items[t].append([uid, i, sorted(ys)])
    entry = {'name': lab, 'works': [{'t': w['t'], 'l': w['l'], 'n': w['n'], 'r': w['r']} for w in ws], 'loose': a['loose'], 'p': dict(sorted(people.items()))}
    if not uid.startswith('g'):
        entry['bnf'] = uid
    gs = sorted(g for g, b in bnf_for_gnd.items() if b == uid)
    if uid.startswith('g'):
        gs = [uid[1:]]
    if gs:
        entry['gnd'] = gs
    buckets[shard(uid)][uid] = entry
    seen = set()
    for k in words(lab):
        if k[:2] not in seen:
            seen.add(k[:2])
            index[k[:2]].append([lab, uid, -1, len(every)])
    for i, w in enumerate(ws):
        own = set(words(w['t'] or '')) | set(words(lab))
        # Edition titles add the words readers search for (Le procès, Der Prozess);
        # the 24 most frequent are enough and keep the shards small.
        freq = collections.Counter(x for r in w['r'] for x in set(words(r[1] or '')) if x not in own)
        extra = ' '.join(sorted(x for x, _ in sorted(freq.items(), key=lambda kv: (-kv[1], kv[0]))[:24]))
        e = [w['t'], uid, i, len(w['r']), lab] + ([extra] if extra else [])
        for k in sorted({x[:2] for x in set(words(w['t'] or '')) | set(extra.split())}):
            index[k].append(e)
log('authors', sum(len(b) for b in buckets.values()), dict(totals))

for b, content in sorted(buckets.items()):
    dump_gz(f'{args.out}/a/{b:03d}.json.gz', content)
for k, entries in sorted(index.items()):
    entries.sort(key=lambda e: -e[3])
    dump_gz(f'{args.out}/s/{k}.json.gz', entries)


def wref(uid, i):
    a = buckets[shard(uid)][uid]
    w = a['works'][i]
    return [uid, i, w['t'], a['name'], w['l'], len(w['r']), w['n'],
            sum(1 for r in w['r'] if tg(r) == 'fr'), sum(1 for r in w['r'] if tg(r) == 'de'), sum(1 for r in w['r'] if tg(r) == 'xx')]


tbuckets = collections.defaultdict(dict)
tr_records = {}
for t in sorted(tr_items):
    items = sorted(tr_items[t], key=lambda x: (min(x[2]) or 9999, x[0], x[1]))
    rows = []
    for uid, i, ys in items:
        a = buckets[shard(uid)][uid]
        if i == -1:
            rows.append([uid, -1, ys, None, a['name'], None])
        else:
            rows.append([uid, i, ys, a['works'][i]['t'], a['name'], a['works'][i]['l']])
    tr_records[t] = sum(len(x[2]) for x in items)
    tbuckets[shard(t)][t] = {'name': name(t), 'items': rows}
for b, content in sorted(tbuckets.items()):
    dump_gz(f'{args.out}/t/{b:03d}.json.gz', content)

lang_totals = collections.Counter()
for (ol, cat), n in flows.items():
    lang_totals[ol] += n
for code, d in sorted(lang.items()):
    ws = sorted(d['works'], key=lambda x: (-x[0], -x[1], x[2], x[3]))[:60]
    dump_gz(f'{args.out}/l/{code}.json.gz', {
        'years': {c: sorted(v.items()) for c, v in d['years'].items()},
        'works': [wref(u, i) for _, _, u, i in ws],
        'authors': [[u, buckets[shard(u)][u]['name'], n] for u, n in sorted(d['authors'].items(), key=lambda x: (-x[1], x[0]))[:40]],
        'count': len(d['works']), 'records': lang_totals[code],
        'by': {c: flows[(code, c)] for c in TG},
    })

top_works.sort(key=lambda x: (-x[0], -x[1], x[2], x[3]))
both = [x for x in top_works if (lambda r: r[7] and r[8])(wref(x[2], x[3]))][:24]
dump_gz(f'{args.out}/home.json.gz', {
    'years': {c: sorted(v.items()) for c, v in years.items()},
    'flows': [[ol, flows[(ol, 'fr')], flows[(ol, 'de')], flows[(ol, 'xx')]] for ol, _ in lang_totals.most_common(40)],
    'works': [wref(u, i) for _, _, u, i in top_works[:40]],
    'both': [wref(u, i) for _, _, u, i in both],
    'translators': [[t, name(t), n, len(tr_items[t])] for t, n in sorted(tr_records.items(), key=lambda x: (-x[1], x[0]))[:40]],
    'authors': [[u, buckets[shard(u)][u]['name'], n] for u, n in sorted(author_records.items(), key=lambda x: (-x[1], x[0]))[:40]],
})
# Flat indexes for the list views; the browser filters them in a worker.
wl, al = [], []
for b in sorted(buckets):
    for uid in sorted(buckets[b]):
        a = buckets[b][uid]
        nf = nd = no = 0
        yrs = []
        for i, w in enumerate(a['works']):
            f = sum(1 for r in w['r'] if tg(r) == 'fr'); d = sum(1 for r in w['r'] if tg(r) == 'de'); o = len(w['r']) - f - d
            ys = [r[2] for r in w['r'] if r[2]]
            wl.append([uid, i, w['t'], a['name'], w['l'], f, d, w['n'], min(ys) if ys else 0, max(ys) if ys else 0, o])
            nf += f; nd += d; no += o; yrs += ys
        lf = sum(1 for r in a['loose'] if tg(r) == 'fr'); ld = sum(1 for r in a['loose'] if tg(r) == 'de')
        nf += lf; nd += ld; no += len(a['loose']) - lf - ld
        yrs += [r[2] for r in a['loose'] if r[2]]
        langs = collections.Counter([w['l'] for w in a['works']] + [r[4] for r in a['loose'] if r[4]])
        al.append([uid, a['name'], len(a['works']), nf, nd, len(a['p']), min(yrs) if yrs else 0, max(yrs) if yrs else 0,
                   langs.most_common(1)[0][0] if langs else None, no])
wl.sort(key=lambda w: (-(w[5] + w[6] + w[10]), -w[7], w[0], w[1]))
al.sort(key=lambda a: (-(a[3] + a[4] + a[9]), a[0]))
dump_gz(f'{args.out}/works.json.gz', wl)
dump_gz(f'{args.out}/authors.json.gz', al)
tl = []
for t in sorted(tbuckets_all := {k: v for b in tbuckets.values() for k, v in b.items()}):
    it = tbuckets_all[t]['items']
    ys = [y for x in it for y in x[2] if y]
    langs = collections.Counter(x[5] for x in it if x[5])
    tl.append([t, tbuckets_all[t]['name'], sum(len(x[2]) for x in it), len(it), min(ys) if ys else 0, max(ys) if ys else 0,
               langs.most_common(1)[0][0] if langs else None])
tl.sort(key=lambda t: (-t[2], t[0]))
dump_gz(f'{args.out}/translators.json.gz', tl)
json.dump({'shards': SHARDS, 'records': {'b': totals['b'], 'd': totals['d']}, 'targets': {g: targets[g] for g in TG},
           'works': sum(len(b['works']) for s in buckets.values() for b in s.values()),
           'authors': sum(len(s) for s in buckets.values()), 'translators': len(tr_items),
           'languages': dict(lang_totals.most_common()), 'joined_authors': len(set(bnf_for_gnd.values())),
           'grouped': sum(w[5] + w[6] + w[10] for w in wl)},
          open(f'{args.out}/meta.json', 'w'), ensure_ascii=False, indent=1)

# ---------------- Phase 1 dataset (BnF grouped records) ----------------
NOID = '0123456789bcdfghjkmnpqrstvwxz'


def ark(n):
    s = 'cb' + n
    return f"ark:/12148/{s}{NOID[sum(max(NOID.find(c), 0) * (i + 1) for i, c in enumerate(s)) % 29]}"


os.makedirs(os.path.dirname(args.csv) or '.', exist_ok=True)
buf = io.StringIO()
wr = csv.writer(buf, lineterminator='\n')
wr.writerow(['record_id', 'bnf_ark', 'author_authority', 'author', 'original_language', 'original_title',
             'original_part', 'french_title', 'year', 'publisher', 'translator_authorities', 'translators', 'target_language'])
for w in sorted(works_in, key=lambda w: (w['creator'], w['key'])):
    for m in sorted(w['members'], key=lambda m: m['record_id']):
        r = bnf[m['record_id']]
        tr = r['translators']
        wr.writerow([m['record_id'], ark(m['record_id'][5:13]), w['creator'], name(w['creator']) or '', w['original_language'],
                     clean(w['original_title']) or '', m.get('original_title_part') or '', clean(r['title']) or '', r['year'] or '',
                     clean(r['pub']) or '', ' | '.join(p['id'] for p in tr if p['id']),
                     ' | '.join(p['name'] or '' for p in tr), m.get('target_language') or ''])
with open(args.csv, 'wb') as raw, gzip.GzipFile(filename='', fileobj=raw, mode='wb', compresslevel=9, mtime=0) as gz:
    gz.write(buf.getvalue().encode('utf8'))
log('done')
