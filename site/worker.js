// Holds the flat indexes (works, authors, translators) off the main thread,
// filters them by query tokens and returns only the rows on screen.
//   works:       [uid, i, title, author, lang, fr, de, translators, first, last, other]
//   authors:     [uid, name, works, fr, de, translators, first, last, lang, other]
//   translators: [tid, name, editions, works, first, last, lang]
import { parse } from './query.js';

const data = {};
let current = { kind: null, idx: [] };

async function load(kind) {
  if (data[kind]) return data[kind];
  const res = await fetch(`data/${kind}.json.gz`);
  const bytes = new Uint8Array(await res.arrayBuffer());
  const text = bytes[0] === 0x1f && bytes[1] === 0x8b
    ? await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).text()
    : new TextDecoder().decode(bytes);
  const rows = JSON.parse(text);
  // Precompute folded search text once.
  const fold = (s) => (s || '').toLowerCase().normalize('NFKD').replace(/[̀-ͯ]/g, '');
  data[kind] = rows.map((r) => ({ r, s: kind === 'works' ? ` ${fold(r[2])} ${fold(r[3])}`.replace(/[^0-9a-z]+/g, ' ') : ` ${fold(r[1])}`.replace(/[^0-9a-z]+/g, ' ') }));
  return data[kind];
}

const view = {
  works: (r) => ({ fr: r[5], de: r[6], xx: r[10] || 0, tr: r[7], first: r[8], last: r[9], lang: r[4], ed: r[5] + r[6] + (r[10] || 0), title: r[2], name: r[3] }),
  authors: (r) => ({ fr: r[3], de: r[4], xx: r[9] || 0, tr: r[5], first: r[6], last: r[7], lang: r[8], ed: r[3] + r[4] + (r[9] || 0), works: r[2], title: r[1], name: r[1] }),
  translators: (r) => ({ fr: r[0].startsWith('g') ? 0 : r[2], de: r[0].startsWith('g') ? r[2] : 0, xx: 0, tr: 0, first: r[4], last: r[5], lang: r[6], ed: r[2], works: r[3], title: r[1], name: r[1] }),
};

function test(q, v, s) {
  if (q.words.length && !q.words.every((w) => s.includes(` ${w}`))) return false;
  if (q.lang && v.lang !== q.lang) return false;
  if (q.into === 'fr' && !v.fr) return false;
  if (q.into === 'de' && !v.de) return false;
  if (q.into === 'both' && !(v.fr && v.de)) return false;
  if (q.into === 'xx' && !v.xx) return false;
  if (q.from && (!v.last || v.last < q.from)) return false;
  if (q.to && (!v.first || v.first > q.to)) return false;
  for (const [k, op, n] of q.nums) {
    const x = k === 'tr' ? v.tr : k === 'ed' ? v.ed : v.works ?? 0;
    if (op === '>' ? !(x > n) : op === '<' ? !(x < n) : x !== n) return false;
  }
  return true;
}

const sorters = {
  ed: (a, b) => b.ed - a.ed, tr: (a, b) => b.tr - a.tr, works: (a, b) => (b.works ?? 0) - (a.works ?? 0),
  first: (a, b) => (a.first || 9999) - (b.first || 9999), title: (a, b) => String(a.title).localeCompare(String(b.title)),
  name: (a, b) => String(a.name).localeCompare(String(b.name)),
};

onmessage = async ({ data: m }) => {
  if (m.type === 'query') {
    const rows = await load(m.kind);
    const q = parse(m.text);
    const v = view[m.kind];
    const idx = [];
    let fr = 0, de = 0, xx = 0;
    for (let i = 0; i < rows.length; i++) {
      const x = v(rows[i].r);
      if (test(q, x, rows[i].s)) { idx.push(i); fr += x.fr; de += x.de; xx += x.xx; }
    }
    const sort = sorters[m.sort];
    if (sort && m.sort !== 'ed') idx.sort((a, b) => sort(v(rows[a].r), v(rows[b].r)) || a - b);
    current = { kind: m.kind, idx };
    postMessage({ type: 'result', seq: m.seq, total: idx.length, of: rows.length, fr, de, xx, query: q });
  } else if (m.type === 'rows') {
    const rows = data[current.kind] || [];
    postMessage({ type: 'rows', seq: m.seq, from: m.from, rows: current.idx.slice(m.from, m.to).map((i) => rows[i].r) });
  } else if (m.type === 'all') {
    const rows = data[current.kind] || [];
    postMessage({ type: 'all', seq: m.seq, kind: current.kind, rows: current.idx.map((i) => rows[i].r) });
  }
};
