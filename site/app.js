// Translationum workspace: sidebar (views, filters), virtualised list, inspector,
// command palette. Static and private: no server, no tracking, no third parties.
import { fmt, words, esc, ark, gnd, isDnb, tgroup, record, language, into, highlight, timeline, flow } from './lib.js';
import { parse } from './query.js';

const $ = (id) => document.getElementById(id);
const app = $('app'), side = $('side'), center = $('center'), insp = $('insp'), tip = $('tip');
const cache = new Map();
const plural = (n, w, ws = `${w}s`) => `${fmt.format(n)} ${n === 1 ? w : ws}`;
const narrow = () => matchMedia('(max-width: 640px)').matches;
const EVENTS = [[1932, 'Index Translationum begun'], [1946, 'UNESCO takes it over'], [1979, 'Computerised']];
const ICON = {
  overview: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><rect x="1.5" y="1.5" width="5.5" height="5.5" rx="1.2"/><rect x="9" y="1.5" width="5.5" height="5.5" rx="1.2"/><rect x="1.5" y="9" width="5.5" height="5.5" rx="1.2"/><rect x="9" y="9" width="5.5" height="5.5" rx="1.2"/></svg>',
  works: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M3 2.5h7.5l2.5 2.5v8.5H3z"/><path d="M5.5 7h5M5.5 9.5h5"/></svg>',
  authors: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="8" cy="5.5" r="2.8"/><path d="M2.5 14c.6-3 2.8-4.5 5.5-4.5s4.9 1.5 5.5 4.5"/></svg>',
  translators: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M2 3.5h6M5 2v1.5M3.2 3.5c.5 2.3 2 4 4.3 5M7 3.5c-.6 2.6-2.3 4.6-4.8 5.8"/><path d="m8.5 14 2.8-6.5 2.7 6.5M9.4 12h3.8"/></svg>',
  languages: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="8" cy="8" r="6.2"/><path d="M1.8 8h12.4M8 1.8c1.8 1.8 2.6 3.8 2.6 6.2S9.8 12.4 8 14.2C6.2 12.4 5.4 10.4 5.4 8S6.2 3.6 8 1.8z"/></svg>',
  filter: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M2 3h12l-4.5 5.5V13l-3-1.5v-3z"/></svg>',
  download: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M8 2v8m-3.5-3.5L8 10l3.5-3.5M2.5 13.5h11"/></svg>',
  close: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="m4 4 8 8M12 4l-8 8"/></svg>',
  go: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M3 8h10m-4-4 4 4-4 4"/></svg>',
};

// ---------- data ----------
async function load(path) {
  if (cache.has(path)) return cache.get(path);
  const p = (async () => {
    const res = await fetch(`data/${path}`);
    if (!res.ok) throw new Error(`${path}: ${res.status}`);
    if (!path.endsWith('.gz')) return res.json();
    const bytes = new Uint8Array(await res.arrayBuffer());
    if (bytes[0] !== 0x1f || bytes[1] !== 0x8b) return JSON.parse(new TextDecoder().decode(bytes));
    return JSON.parse(await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).text());
  })();
  cache.set(path, p);
  p.catch(() => cache.delete(path));
  return p;
}
const meta = () => load('meta.json');
async function shard(id) {
  const d = new Uint8Array(await crypto.subtle.digest('SHA-1', new TextEncoder().encode(id)));
  return String(d[d.length - 1] % (await meta()).shards).padStart(3, '0');
}
const author = async (uid) => (await load(`a/${await shard(uid)}.json.gz`))[uid];
const translator = async (tid) => (await load(`t/${await shard(tid)}.json.gz`))[tid];

const worker = new Worker('worker.js', { type: 'module' });
const pending = new Map();
let wseq = 0;
const ask = (msg) => new Promise((resolve) => { const seq = ++wseq; pending.set(seq, resolve); worker.postMessage({ ...msg, seq }); });
worker.onmessage = ({ data }) => { const r = pending.get(data.seq); if (r) { pending.delete(data.seq); r(data); } };

// ---------- state in the URL: #/view?q=..&sort=..&sel=kind:id ----------
const VIEWS = ['overview', 'works', 'authors', 'translators', 'languages'];
function state() {
  const [path, qs] = location.hash.slice(1).split('?');
  const p = new URLSearchParams(qs || '');
  const v = (path || '/').replace(/^\//, '') || 'overview';
  return { view: VIEWS.includes(v) ? v : 'overview', q: p.get('q') || '', sort: p.get('sort') || 'ed', sel: p.get('sel') || '' };
}
function nav(patch, replace = false) {
  const s = { ...state(), ...patch };
  const p = new URLSearchParams();
  if (s.q) p.set('q', s.q);
  if (s.sort && s.sort !== 'ed') p.set('sort', s.sort);
  if (s.sel) p.set('sel', s.sel);
  const h = `#/${s.view}${p.toString() ? `?${p}` : ''}`;
  if (replace) { history.replaceState(null, '', h); route(); } else location.hash = h;
}
// Older links (#a=, #t=, #l=) open the matching inspector.
function legacy() {
  const h = decodeURIComponent(location.hash.slice(1));
  const m = h.match(/^(a|t|l)=(.+)$/);
  if (!m) return false;
  const [uid, i] = m[2].split('/');
  const sel = m[1] === 'a' ? (i != null ? `w:${uid}/${i}` : `a:${uid}`) : m[1] === 't' ? `t:${m[2]}` : `l:${m[2]}`;
  const view = m[1] === 'l' ? 'languages' : m[1] === 't' ? 'translators' : i != null ? 'works' : 'authors';
  history.replaceState(null, '', `#/${view}?sel=${encodeURIComponent(sel)}`);
  return true;
}

// ---------- sidebar ----------
const compact = (n) => n >= 1e6 ? `${(n / 1e6).toFixed(1)}M` : n >= 1e4 ? `${Math.round(n / 1e3)}k` : fmt.format(n);
async function renderSide() {
  const m = await meta(), s = state(), q = parse(s.q);
  const total = m.records.b + m.records.d, grouped = m.grouped;
  const counts = { works: m.works, authors: m.authors, translators: m.translators, languages: Object.keys(m.languages).length };
  const navs = VIEWS.map((v) => `<a href="#/${v}" ${s.view === v ? 'aria-current="page"' : ''} title="${v[0].toUpperCase() + v.slice(1)}">${ICON[v]}<span class="lbl">${v[0].toUpperCase() + v.slice(1)}</span>${counts[v] ? `<span class="c">${compact(counts[v])}</span>` : ''}</a>`).join('');
  const intoBtn = (k, label, dot) => `<button class="f" data-tok="into:${k}" aria-pressed="${q.into === k}"><span class="dot ${dot}"></span><span class="lbl">${label}</span></button>`;
  const langs = Object.entries(m.languages).slice(0, 10).map(([c, n]) => `<button class="f" data-tok="lang:${c}" aria-pressed="${q.lang === c}"><span class="lbl">${esc(language(c))}</span><span class="c">${compact(n)}</span></button>`).join('');
  const decades = [1970, 1980, 1990, 2000, 2010, 2020].map((d) => `<button class="f" data-tok="year:${d}..${d + 9}" aria-pressed="${q.from === d && q.to === d + 9}"><span class="lbl">${d}s</span></button>`).join('');
  const listy = ['works', 'authors', 'translators'].includes(s.view);
  side.innerHTML = `<div class="nav">${navs}</div>
    ${listy ? `<div class="flist"><h4>Translated into</h4>${intoBtn('fr', 'French', 'fr')}${intoBtn('de', 'German', 'de')}${intoBtn('xx', 'Other languages', 'xx')}${s.view === 'works' ? intoBtn('both', 'French and German', 'both') : ''}
    <h4>Original language</h4>${langs}<h4>Period</h4>${decades}</div>` : ''}
    <div class="meter"><b>${fmt.format(total)}</b> catalogued translations
      <div class="bar"><i style="width:${(100 * m.targets.fr) / total}%;background:var(--fr)"></i><i style="width:${(100 * m.targets.de) / total}%;background:var(--de)"></i><i style="width:${(100 * m.targets.xx) / total}%;background:var(--xx)"></i></div>
      <p>Into French, German and other languages. ${Math.round((100 * grouped) / total)}% are grouped into works; the rest lack a recorded original title.</p></div>
    <p class="byline">Built and maintained by <a href="https://korayoner.dev/koray-oner/">Koray Öner</a></p>`;
}
side.addEventListener('click', (e) => {
  const b = e.target.closest('button[data-tok]');
  if (!b) return;
  const tok = b.dataset.tok, key = tok.split(':')[0];
  const parts = state().q.split(/\s+/).filter(Boolean);
  const had = parts.includes(tok);
  const kept = parts.filter((p) => !p.toLowerCase().startsWith(`${key}:`));
  nav({ q: (had ? kept : [...kept, tok]).join(' ') });
});

// ---------- overview ----------
async function overview() {
  const [m, h] = await Promise.all([meta(), load('home.json.gz')]);
  const total = m.records.b + m.records.d;
  const top = (rows, fn) => `<ul class="mini">${rows.map(fn).join('')}</ul>`;
  center.innerHTML = `<div class="over">
    <p class="lede"><b>Who translated what, from which language, and when.</b> UNESCO's <em>Index Translationum</em> registered the world's translations from 1932. This register rebuilds one from two open national-library catalogues, the BnF in France and the DNB in Germany, and links every edition to its record. The DNB also catalogues German books translated into other languages. <span class="desk">Press <kbd>Ctrl K</kbd> to search, or open a view on the left.</span><span class="mob">Tap the search bar, or open a view below.</span></p>
    <div class="kpis">
      <div class="kpi"><span>Catalogued translations</span><b>${fmt.format(total)}</b><small><span class="fr">${compact(m.targets.fr)} fr</span> · <span class="de">${compact(m.targets.de)} de</span> · <span style="color:var(--xx)">+${compact(m.targets.xx)}</span></small></div>
      <div class="kpi"><span>Works</span><b>${fmt.format(m.works)}</b><small>${Math.round((100 * m.grouped) / total)}% of records grouped</small></div>
      <div class="kpi"><span>Authors</span><b>${fmt.format(m.authors)}</b><small>${fmt.format(m.joined_authors)} in both catalogues</small></div>
      <div class="kpi"><span>Translators</span><b>${fmt.format(m.translators)}</b><small>with an authority record</small></div>
      <div class="kpi"><span>Original languages</span><b>${fmt.format(Object.keys(m.languages).length)}</b><small>${esc(language(Object.keys(m.languages)[0]))} first</small></div>
    </div>
    <div class="grid2">
      <section class="box flow"><h2>From which languages</h2><p>Every catalogued translation by its original language and target. Select a band to list that language's works.</p>${flow(h.flows, narrow() ? { width: 360, height: 420, show: 10, compact: true } : { width: 620, height: 430, show: 12 })}</section>
      <section class="box"><h2>Most translated works</h2><p>Ranked by distinct translators, so reprints do not count twice.</p>${top(h.works.slice(0, 13), ([u, i, t, a, , , , f, d, o]) => `<li data-sel="w:${esc(u)}/${i}"><span class="t">${esc(t)} <small>${esc(a)}</small></span>${badges(f, d, o)}</li>`)}</section>
    </div>
    <section class="box timeline"><h2>Editions per year, 1930–2025</h2><p>The catalogues mark a book as a translation reliably only in recent decades: the BnF from about 1970, the DNB mostly from the 1990s. Earlier translations exist; their open records do not say they are translations.</p>
      ${timeline(narrow() ? { fr: h.years.fr, de: h.years.de, xx: h.years.xx, from: 1950, to: 2025, width: 400, rowH: 50 } : { fr: h.years.fr, de: h.years.de, xx: h.years.xx, from: 1930, to: 2025, events: EVENTS, width: 1000, rowH: 62 })}
      <p class="legend"><span><i class="f"></i>into French</span><span><i class="d"></i>into German</span><span><i class="x"></i>into other languages (German originals, DNB)</span><span>Each row has its own scale.</span></p></section>
    <div class="grid3">
      <section class="box"><h2>Authors</h2>${top(h.authors.slice(0, 10), ([u, n, recs]) => `<li data-sel="a:${esc(u)}"><span class="t">${esc(n)}</span><span class="mono muted">${fmt.format(recs)}</span></li>`)}</section>
      <section class="box"><h2>Translators</h2>${top(h.translators.slice(0, 10), ([t, n, recs]) => `<li data-sel="t:${esc(t)}"><span class="t">${esc(n || t)} <small>${t.startsWith('g') ? 'DNB' : 'BnF'}</small></span><span class="mono muted">${fmt.format(recs)}</span></li>`)}</section>
      <section class="box"><h2>Translated into both</h2>${top(h.both.slice(0, 10), ([u, i, t, a, , , , f, d, o]) => `<li data-sel="w:${esc(u)}/${i}"><span class="t">${esc(t)} <small>${esc(a)}</small></span>${badges(f, d, o)}</li>`)}</section>
    </div>
    <p class="foot-note">Sources: Bibliothèque nationale de France, 2025 cumulative national bibliography files (<a href="https://www.bnf.fr/fr/conditions-de-reutilisations-des-donnees-de-la-bnf">Licence Ouverte</a>); Deutsche Nationalbibliothek, complete title data of 13 October 2026 (CC0). Works are grouped by author, original language and original title; in a reviewed sample of 60 groups, 59 were correct. <a href="https://github.com/onerkoray/translationum/blob/main/docs/quality/phase1/README.md">Method and limits</a> · <a href="https://github.com/onerkoray/translationum/blob/main/datasets/README.md">Data</a>. Translationum is an independent project by <a href="https://korayoner.dev/koray-oner/">Koray Öner</a>, not affiliated with UNESCO. Type: Inter and JetBrains Mono (OFL).</p>
  </div>`;
}

// ---------- languages ----------
async function languages() {
  const m = await meta();
  const rows = Object.entries(m.languages);
  const max = rows[0][1];
  center.innerHTML = `<div class="bar2"><h1>Languages</h1><span class="muted" style="font-size:12px">${plural(rows.length, 'original language')}</span></div>
    <div class="over"><section class="box"><ul class="mini">${rows.map(([c, n]) => `<li data-sel="l:${c}"><span class="t">${esc(language(c))} <small class="mono">${c}</small></span>
      <span style="display:flex;align-items:center;gap:10px"><span style="width:160px;height:4px;background:var(--line);border-radius:2px;overflow:hidden"><i style="display:block;height:4px;width:${(100 * n) / max}%;background:var(--fr)"></i></span><span class="mono muted" style="width:64px;text-align:right">${fmt.format(n)}</span></span></li>`).join('')}</ul></section></div>`;
}

// ---------- list views ----------
const COLS = {
  works: [['title', 'Work'], ['name', 'Author'], [null, 'Language'], [null, 'Editions'], ['tr', 'Transl.', 'r'], ['first', 'Years', 'r']],
  authors: [['name', 'Author'], [null, 'Language'], ['works', 'Works', 'r'], [null, 'Editions'], ['tr', 'Transl.', 'r'], ['first', 'Years', 'r']],
  translators: [['name', 'Translator'], [null, 'Authority'], [null, 'From'], ['works', 'Works', 'r'], ['ed', 'Editions', 'r'], ['first', 'Years', 'r']],
};
const badges = (f, d, o = 0) => `<span class="badges">${f ? `<span class="badge fr">fr ${compact(f)}</span>` : '<span class="badge off">fr</span>'}${d ? `<span class="badge de">de ${compact(d)}</span>` : '<span class="badge off">de</span>'}${o ? `<span class="badge xx" title="into other languages">+${compact(o)}</span>` : ''}</span>`;
const years = (a, b) => a ? (a === b ? `${a}` : `${a}–${b}`) : '';
const ROW = {
  works: ([u, i, t, a, l, f, d, tr, y0, y1, o]) => [`w:${u}/${i}`, `<span class="t">${esc(t)}</span><span class="a">${esc(a)}</span><span class="code" title="${esc(language(l))}">${esc(l)}</span>${badges(f, d, o)}<span class="n r">${tr}</span><span class="y r">${years(y0, y1)}</span>`],
  authors: ([u, n, w, f, d, tr, y0, y1, l, o]) => [`a:${u}`, `<span class="t">${esc(n)}</span><span class="code" title="${esc(language(l))}">${esc(l || '—')}</span><span class="n r">${fmt.format(w)}</span>${badges(f, d, o)}<span class="n r">${fmt.format(tr)}</span><span class="y r">${years(y0, y1)}</span>`],
  translators: ([t, n, ed, w, y0, y1, l]) => [`t:${t}`, `<span class="t">${esc(n || t)}</span><span>${t.startsWith('g') ? '<span class="code">DNB</span>' : '<span class="code">BnF</span>'}</span><span class="code">${esc(l || '—')}</span><span class="n r">${fmt.format(w)}</span><span class="n r">${fmt.format(ed)}</span><span class="y r">${years(y0, y1)}</span>`],
};
let list = null;
async function listView(kind) {
  const s = state();
  const placeholder = { works: 'kafka lang:ger into:both year:1990..2010 tr:>3', authors: 'pamuk into:de ed:>50', translators: 'vialatte lang:ger year:>2000' }[kind];
  center.innerHTML = `<div class="bar2"><h1>${kind[0].toUpperCase() + kind.slice(1)}</h1>
      <label class="filter">${ICON.filter}<span class="sr">Filter</span><input id="flt" spellcheck="false" autocomplete="off" value="${esc(s.q)}" placeholder="${placeholder}"></label>
      <button class="btn" id="export" title="Download the filtered list as CSV">${ICON.download}<span>CSV</span></button></div>
    <div class="tokens" id="toks"></div>
    <div class="count" id="count">Indexing in your browser…</div>
    <div class="list ${kind}" id="list"><div class="thead">${COLS[kind].map(([k, label, cls]) => `<span class="${cls || ''}">${k ? `<button data-sort="${k}" ${s.sort === k ? 'aria-sort="descending"' : ''}>${label}</button>` : label}</span>`).join('')}</div><div class="body" id="body"></div></div>`;
  const flt = $('flt');
  let t;
  flt.addEventListener('input', () => { clearTimeout(t); t = setTimeout(() => nav({ q: flt.value }, true), 200); });
  if (s.q && !narrow()) { flt.focus(); flt.setSelectionRange(flt.value.length, flt.value.length); }
  const res = await ask({ type: 'query', kind, text: s.q, sort: s.sort });
  if (state().view !== kind || state().q !== s.q) return;
  const q = res.query;
  $('toks').innerHTML = q.tokens.length ? `Active: ${q.tokens.map((x) => `<button class="tok" data-drop="${esc(x)}" title="Remove this filter">${esc(x)} ×</button>`).join('')}`
    : `Try: ${['into:both', 'lang:jpn', 'year:1990..1999', 'tr:>5'].map((x) => `<button class="tok" data-add="${x}">${x}</button>`).join('')}`;
  $('count').innerHTML = `${plural(res.total, kind.slice(0, -1))}${res.total !== res.of ? ` of ${fmt.format(res.of)}` : ''} · <span class="fr">${fmt.format(res.fr)} into French</span> · <span class="de">${fmt.format(res.de)} into German</span>${res.xx ? ` · <span style="color:var(--xx)">${fmt.format(res.xx)} into other languages</span>` : ''}`;
  list = { kind, total: res.total, rows: new Map(), loading: new Set() };
  const body = $('body'), box = $('list');
  const H = narrow() ? 58 : 44;
  body.style.height = `${res.total * H}px`;
  const draw = async () => {
    const from = Math.max(0, Math.floor(box.scrollTop / H) - 10), to = Math.min(res.total, from + Math.ceil(box.clientHeight / H) + 20);
    const missing = [];
    for (let i = from; i < to; i++) if (!list.rows.has(i)) missing.push(i);
    if (missing.length) {
      const a = missing[0], b = missing[missing.length - 1] + 1, key = `${a}-${b}`;
      if (!list.loading.has(key)) {
        list.loading.add(key);
        const r = await ask({ type: 'rows', from: a, to: b });
        r.rows.forEach((row, k) => list.rows.set(a + k, row));
        list.loading.delete(key);
      }
    }
    const sel = state().sel;
    let html = '';
    for (let i = from; i < to; i++) {
      const row = list.rows.get(i);
      if (!row) continue;
      const [id, cells] = ROW[kind](row);
      html += `<div class="row" style="top:${i * H}px" data-sel="${esc(id)}" aria-selected="${id === sel}">${cells}</div>`;
    }
    body.innerHTML = html || (res.total ? '' : '<div class="loading">Nothing matches these filters. Remove one above, or try another spelling.</div>');
  };
  box.addEventListener('scroll', () => requestAnimationFrame(draw), { passive: true });
  await draw();
  $('toks').addEventListener('click', (e) => {
    const drop = e.target.closest('[data-drop]'), add = e.target.closest('[data-add]');
    if (drop) nav({ q: s.q.split(/\s+/).filter((p) => p !== drop.dataset.drop).join(' ') });
    if (add) nav({ q: `${s.q} ${add.dataset.add}`.trim() });
  });
  box.querySelector('.thead').addEventListener('click', (e) => { const b = e.target.closest('[data-sort]'); if (b) nav({ sort: b.dataset.sort }); });
  $('export').addEventListener('click', () => exportCsv(kind));
  list.redraw = draw;
}

async function exportCsv(kind) {
  const r = await ask({ type: 'all' });
  const headRow = { works: ['author_id', 'work', 'original_title', 'author', 'original_language', 'editions_fr', 'editions_de', 'translators', 'first_year', 'last_year', 'editions_other'],
    authors: ['author_id', 'author', 'works', 'editions_fr', 'editions_de', 'translators', 'first_year', 'last_year', 'main_language', 'editions_other'],
    translators: ['translator_id', 'translator', 'editions', 'works', 'first_year', 'last_year', 'main_language'] }[kind];
  const cell = (v) => { const s = v == null ? '' : String(v); return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s; };
  const csv = [headRow, ...r.rows].map((row) => row.map(cell).join(',')).join('\n');
  const a = Object.assign(document.createElement('a'), { href: URL.createObjectURL(new Blob([csv], { type: 'text/csv' })), download: `translationum-${kind}.csv` });
  a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 2000);
}

// ---------- inspector ----------
const personLink = (tid, names) => tid.startsWith('~') ? esc(tid.slice(1)) : `<a href="#" data-sel="t:${esc(tid)}">${esc(names[tid] || (tid.startsWith('g') ? `GND ${tid.slice(1)}` : `BnF ${tid}`))}</a>`;
const range = (ys) => { const v = ys.filter(Boolean).sort((a, b) => a - b); return v.length ? (v[0] === v[v.length - 1] ? `${v[0]}` : `${v[0]}–${v[v.length - 1]}`) : '—'; };
const ihead = (kind, title) => `<div class="insp-h"><div><div class="k">${kind}</div><h2>${esc(title)}</h2></div><button class="iconbtn close" data-close aria-label="Close details">${ICON.close}</button></div>`;
const edList = (rows, names) => `<ul class="eds">${rows.map(([id, title, year, pub, part, tr, tl]) => `<li><span class="y">${year ?? ''}</span><span class="ti">${esc(title)}${part && !/^[a-z]{3}$/.test(part) ? ` <span class="muted">${esc(part)}</span>` : ''}${tl && tl !== 'fre' && tl !== 'ger' ? ` <span class="muted">into ${esc(into(tl))}</span>` : ''}</span>
  <a class="rec" href="${record(id)}" target="_blank" rel="noopener" title="Open the catalogue record">${isDnb(id) ? 'DNB' : 'BnF'} ↗</a>
  <span class="by">${tr.length ? `Translated by ${tr.map((t) => personLink(t, names)).join(', ')}` : 'Translator not recorded'}${pub ? ` · ${esc(pub)}` : ''}</span></li>`).join('')}</ul>`;
const mini = (opts) => `<div class="timeline">${timeline({ ...opts, to: 2025, width: 360, rowH: 34 })}</div>`;
const yearsOf = (rows) => { const m = { fr: new Map(), de: new Map(), xx: new Map() }; for (const r of rows) if (r[2]) { const g = m[tgroup(r)]; g.set(r[2], (g.get(r[2]) || 0) + 1); } return { fr: [...m.fr], de: [...m.de], xx: [...m.xx] }; };
const startOf = (ys) => Math.max(1930, Math.min(2010, ...ys.filter(Boolean)) - 2);
const count = (rows) => { const c = { fr: 0, de: 0, xx: 0 }; for (const r of rows) c[tgroup(r)]++; return [c.fr, c.de, c.xx]; };

async function inspect(sel) {
  if (!sel) { app.classList.add('noinspect'); insp.innerHTML = ''; return; }
  app.classList.remove('noinspect');
  insp.innerHTML = '<div class="empty-i">Loading…</div>';
  const kind = sel.slice(0, 1), rest = sel.slice(2);
  try {
    if (kind === 'w') { const k = rest.lastIndexOf('/'); await inspectWork(rest.slice(0, k), Number(rest.slice(k + 1))); }
    else if (kind === 'a') await inspectAuthor(rest);
    else if (kind === 't') await inspectTranslator(rest);
    else if (kind === 'l') await inspectLanguage(rest);
  } catch (e) { insp.innerHTML = `${ihead('Details', 'Not loaded')}<div class="empty-i"><b>This entry did not load.</b>${esc(e.message)}</div>`; }
}
async function inspectWork(uid, i) {
  const a = await author(uid), w = a?.works[i];
  if (!w) { insp.innerHTML = `${ihead('Work', 'Not found')}<div class="empty-i">This work is not in the register.</div>`; return; }
  const fr = w.r.filter((r) => tgroup(r) === 'fr'), de = w.r.filter((r) => tgroup(r) === 'de'), xx = w.r.filter((r) => tgroup(r) === 'xx');
  insp.innerHTML = `${ihead('Work', w.t)}<div class="insp-b">
    <dl class="facts"><dt>Author</dt><dd><a class="link" href="#" data-sel="a:${esc(uid)}">${esc(a.name)}</a></dd>
      <dt>Original</dt><dd>${esc(language(w.l))} <span class="muted mono">${esc(w.l)}</span></dd>
      <dt>Editions</dt><dd>${badges(fr.length, de.length, xx.length)}</dd>
      <dt>Translators</dt><dd>${fmt.format(w.n)}</dd><dt>Published</dt><dd>${range(w.r.map((r) => r[2]))}</dd></dl>
    ${mini({ ...yearsOf(w.r), from: startOf(w.r.map((r) => r[2])) })}
    <div class="seg" role="group" aria-label="Show editions">${[['all', `All ${w.r.length}`], ['fr', `French ${fr.length}`], ['de', `German ${de.length}`], ...(xx.length ? [['xx', `Other ${xx.length}`]] : [])].map(([k, l], n) => `<button data-seg="${k}" aria-pressed="${n === 0}">${l}</button>`).join('')}</div>
    <div id="eds">${edList(w.r, a.p)}</div>
    ${a.works.length > 1 ? `<div class="sub">More by ${esc(a.name)}</div><ul class="ilist">${a.works.slice(0, 9).map((x, k) => k === i ? '' : `<li data-sel="w:${esc(uid)}/${k}"><span class="t">${esc(x.t)}</span>${badges(...count(x.r))}</li>`).join('')}</ul>` : ''}</div>`;
  insp.querySelector('.seg').addEventListener('click', (e) => {
    const b = e.target.closest('[data-seg]'); if (!b) return;
    insp.querySelectorAll('.seg button').forEach((x) => x.setAttribute('aria-pressed', String(x === b)));
    $('eds').innerHTML = edList({ fr, de, xx }[b.dataset.seg] || w.r, a.p);
  });
}
async function inspectAuthor(uid) {
  const a = await author(uid);
  if (!a) { insp.innerHTML = `${ihead('Author', 'Not found')}<div class="empty-i">No translations are catalogued under this authority.</div>`; return; }
  const rows = a.works.flatMap((w) => w.r).concat(a.loose);
  const [f, d, o] = count(rows);
  const tr = new Set(rows.flatMap((r) => r[5]).filter((t) => !t.startsWith('~')));
  const langs = [...new Set(a.works.map((w) => w.l).concat(a.loose.map((r) => r[4]).filter(Boolean)))];
  insp.innerHTML = `${ihead('Author', a.name)}<div class="insp-b">
    <dl class="facts"><dt>Editions</dt><dd>${badges(f, d, o)}</dd><dt>Works</dt><dd>${fmt.format(a.works.length)}${a.loose.length ? ` <span class="muted">and ${plural(a.loose.length, 'edition')} without an original title</span>` : ''}</dd>
      <dt>Translators</dt><dd>${fmt.format(tr.size)}</dd><dt>Published</dt><dd>${range(rows.map((r) => r[2]))}</dd>
      <dt>From</dt><dd>${langs.slice(0, 6).map((l) => `<a class="link" href="#" data-sel="l:${l}">${esc(language(l))}</a>`).join(', ') || '—'}</dd>
      <dt>Authority</dt><dd>${[a.bnf ? `<a class="link" href="${ark(a.bnf)}" target="_blank" rel="noopener">BnF ${esc(a.bnf)} ↗</a>` : '', ...(a.gnd || []).map((g) => `<a class="link" href="${gnd(g)}" target="_blank" rel="noopener">GND ${esc(g)} ↗</a>`)].filter(Boolean).join(' · ')}</dd></dl>
    ${mini({ ...yearsOf(rows), from: startOf(rows.map((r) => r[2])) })}
    <button class="btn" data-go="works?q=${encodeURIComponent(a.name.split(',')[0])}" style="width:100%;justify-content:center;margin:6px 0 4px">${ICON.go} List these works</button>
    <div class="sub">Works</div><ul class="ilist">${a.works.slice(0, 60).map((w, k) => `<li data-sel="w:${esc(uid)}/${k}"><span class="t">${esc(w.t)}</span>${badges(...count(w.r))}</li>`).join('') || '<li class="muted">No grouped works.</li>'}</ul>
    ${a.works.length > 60 ? `<p class="muted" style="font-size:12px">Showing 60 of ${fmt.format(a.works.length)}.</p>` : ''}
    ${a.loose.length ? `<div class="sub">Editions without a recorded original title</div>${edList(a.loose.slice(0, 40), a.p)}${a.loose.length > 40 ? `<p class="muted" style="font-size:12px">${fmt.format(a.loose.length - 40)} more.</p>` : ''}` : ''}</div>`;
}
async function inspectTranslator(tid) {
  const t = await translator(tid);
  if (!t) { insp.innerHTML = `${ihead('Translator', 'Not found')}<div class="empty-i">No translations are catalogued under this authority.</div>`; return; }
  const ys = t.items.flatMap((it) => it[2]).filter(Boolean);
  const c = new Map(); for (const y of ys) c.set(y, (c.get(y) || 0) + 1);
  const series = [...c], dnb = tid.startsWith('g');
  const langs = new Map(); for (const it of t.items) if (it[5]) langs.set(it[5], (langs.get(it[5]) || 0) + it[2].length);
  insp.innerHTML = `${ihead(`Translator · ${dnb ? 'DNB' : 'BnF'} authority`, t.name || tid)}<div class="insp-b">
    <dl class="facts"><dt>Editions</dt><dd>${fmt.format(t.items.reduce((s, it) => s + it[2].length, 0))}</dd><dt>Works</dt><dd>${fmt.format(t.items.length)}</dd>
      <dt>Authors</dt><dd>${fmt.format(new Set(t.items.map((it) => it[0])).size)}</dd><dt>Active</dt><dd>${range(ys)}</dd>
      <dt>From</dt><dd>${[...langs].sort((a, b) => b[1] - a[1]).slice(0, 5).map(([l]) => `<a class="link" href="#" data-sel="l:${l}">${esc(language(l))}</a>`).join(', ') || '—'}</dd>
      <dt>Authority</dt><dd>${dnb ? `<a class="link" href="${gnd(tid.slice(1))}" target="_blank" rel="noopener">GND ${esc(tid.slice(1))} ↗</a>` : `<a class="link" href="${ark(tid)}" target="_blank" rel="noopener">BnF ${esc(tid)} ↗</a>`}</dd></dl>
    ${mini({ fr: dnb ? [] : series, de: dnb ? series : [], from: startOf(ys), labels: { fr: 'editions, BnF', de: 'editions, DNB' } })}
    <div class="sub">Translated</div><ul class="ilist">${t.items.slice(0, 120).map(([u, i, yrs, title, an]) => `<li data-sel="${i >= 0 ? `w:${esc(u)}/${i}` : `a:${esc(u)}`}"><span class="t">${esc(i >= 0 ? title : 'Original title not recorded')} <small class="muted">${esc(an)}</small></span><span class="mono muted">${range(yrs)}</span></li>`).join('')}</ul></div>`;
}
async function inspectLanguage(code) {
  const d = await load(`l/${code}.json.gz`);
  insp.innerHTML = `${ihead('Original language', language(code))}<div class="insp-b">
    <dl class="facts"><dt>Editions</dt><dd>${badges(d.by.fr, d.by.de, d.by.xx)}</dd><dt>Works</dt><dd>${fmt.format(d.count)}</dd><dt>Code</dt><dd class="mono">${esc(code)}</dd></dl>
    ${mini({ fr: d.years.fr, de: d.years.de, xx: d.years.xx, from: 1950 })}
    <button class="btn" data-go="works?q=lang:${code}" style="width:100%;justify-content:center;margin:6px 0 4px">${ICON.go} List all works from ${esc(language(code))}</button>
    <div class="sub">Authors</div><ul class="ilist">${d.authors.slice(0, 15).map(([u, n, recs]) => `<li data-sel="a:${esc(u)}"><span class="t">${esc(n)}</span><span class="mono muted">${fmt.format(recs)}</span></li>`).join('')}</ul>
    <div class="sub">Works</div><ul class="ilist">${d.works.slice(0, 15).map(([u, i, t, a, , , , f, dd, o]) => `<li data-sel="w:${esc(u)}/${i}"><span class="t">${esc(t)} <small class="muted">${esc(a)}</small></span>${badges(f, dd, o)}</li>`).join('')}</ul></div>`;
}

// ---------- command palette ----------
const COMMANDS = [
  ['Go to overview', () => nav({ view: 'overview', q: '', sel: '' }), 'overview'],
  ['Go to works', () => nav({ view: 'works', sel: '' }), 'works'],
  ['Go to authors', () => nav({ view: 'authors', sel: '' }), 'authors'],
  ['Go to translators', () => nav({ view: 'translators', sel: '' }), 'translators'],
  ['Go to languages', () => nav({ view: 'languages', sel: '' }), 'languages'],
  ['Works translated into both French and German', () => nav({ view: 'works', q: 'into:both', sel: '' }), 'filter'],
  ['German works translated into other languages', () => nav({ view: 'works', q: 'lang:ger into:xx', sel: '' }), 'filter'],
  ['Works translated into German', () => nav({ view: 'works', q: 'into:de', sel: '' }), 'filter'],
  ['Works translated into French', () => nav({ view: 'works', q: 'into:fr', sel: '' }), 'filter'],
  ['Works with more than ten translators', () => nav({ view: 'works', q: 'tr:>10', sel: '' }), 'filter'],
  ['Download the current list as CSV', () => { const v = state().view; if (['works', 'authors', 'translators'].includes(v)) exportCsv(v); }, 'download'],
  ['Switch between dark and light theme', () => toggleTheme(), 'overview'],
  ['Collapse or expand the sidebar', () => app.classList.toggle('collapsed'), 'overview'],
];
async function searchEntities(text) {
  const ws = words(text);
  if (!ws.length) return [];
  let entries = [];
  try { entries = await load(`s/${ws[0].slice(0, 2)}.json.gz`); } catch { /* none */ }
  const ok = (label) => { const lw = words(label); return ws.every((w) => lw.some((x) => x.startsWith(w))); };
  const authors = [], works = [];
  for (const e of entries) {
    if (e[2] === -1) { if (authors.length < 5 && ok(e[0])) authors.push(e); }
    else if (works.length < 30 && ok(`${e[0]} ${e[4]} ${e[5] || ''}`)) works.push(e);
    if (authors.length >= 5 && works.length >= 30) break;
  }
  works.sort((x, y) => ok(`${y[0]} ${y[4]}`) - ok(`${x[0]} ${x[4]}`));
  return [...authors.map((e) => ({ g: 'Authors', label: e[0], s: plural(e[3], 'edition'), sel: `a:${e[1]}`, view: 'authors', ws, icon: 'authors' })),
    ...works.slice(0, 9).map((e) => ({ g: 'Works', label: e[0], sub: e[4], s: plural(e[3], 'edition'), sel: `w:${e[1]}/${e[2]}`, view: 'works', ws, icon: 'works' }))];
}
async function palette() {
  if (document.querySelector('.pal-bg')) return;
  const m = await meta();
  const bg = document.createElement('div');
  bg.className = 'pal-bg';
  bg.innerHTML = `<div class="pal" role="dialog" aria-modal="true" aria-label="Command palette"><input placeholder="Search an author or a title, or type a command" aria-label="Search or command" spellcheck="false"><ul role="listbox"></ul>
    <div class="foot"><span><kbd>↑</kbd> <kbd>↓</kbd> move</span><span><kbd>Enter</kbd> open</span><span><kbd>Esc</kbd> close</span><span style="margin-left:auto">List filters: <span style="font-family:var(--mono)">lang: into: year: tr:</span></span></div></div>`;
  document.body.append(bg);
  const input = bg.querySelector('input'), ul = bg.querySelector('ul');
  let items = [], active = 0, seq = 0;
  const paint = () => {
    let g = '';
    ul.innerHTML = items.map((it, k) => {
      const group = it.g !== g ? `<li class="g">${(g = it.g)}</li>` : '';
      return `${group}<li class="o" role="option" data-k="${k}" aria-selected="${k === active}">${it.icon ? ICON[it.icon] : ''}<span>${it.ws ? highlight(it.label, it.ws) : esc(it.label)}${it.sub ? ` <small>${it.ws ? highlight(it.sub, it.ws) : esc(it.sub)}</small>` : ''}</span>${it.s ? `<span class="s">${esc(it.s)}</span>` : ''}</li>`;
    }).join('') || '<li class="g">Nothing matches. Try a surname, a title or “works”.</li>';
    ul.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
  };
  const update = async () => {
    const text = input.value.trim(), mine = ++seq, low = text.toLowerCase();
    const cmds = COMMANDS.filter(([l]) => !low || l.toLowerCase().includes(low)).map(([label, run, icon]) => ({ g: 'Commands', label, run, icon }));
    const langs = low.length >= 2 ? Object.keys(m.languages).filter((c) => language(c).toLowerCase().startsWith(low) || c === low).slice(0, 4).map((c) => ({ g: 'Languages', label: language(c), s: `${fmt.format(m.languages[c])} editions`, sel: `l:${c}`, view: 'languages', icon: 'languages' })) : [];
    const found = await searchEntities(text);
    if (mine !== seq) return;
    items = [...found, ...langs, ...cmds.slice(0, low ? 6 : 12)];
    active = 0; paint();
  };
  const close = () => bg.remove();
  const choose = (it) => { close(); if (it.run) it.run(); else nav({ view: ['overview', 'languages'].includes(state().view) ? it.view : state().view, sel: it.sel }); };
  input.addEventListener('input', update);
  input.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); if (items.length) { active = (active + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length; paint(); } }
    else if (e.key === 'Enter' && items[active]) { e.preventDefault(); choose(items[active]); }
    else if (e.key === 'Escape') close();
  });
  ul.addEventListener('click', (e) => { const li = e.target.closest('[data-k]'); if (li) choose(items[Number(li.dataset.k)]); });
  bg.addEventListener('mousedown', (e) => { if (e.target === bg) close(); });
  input.focus();
  update();
}

// ---------- shell ----------
function toggleTheme() {
  const t = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
  document.documentElement.dataset.theme = t;
  try { localStorage.setItem('theme', t); } catch { /* storage unavailable */ }
}
$('theme').addEventListener('click', toggleTheme);
$('collapse').addEventListener('click', () => app.classList.toggle('collapsed'));
$('open-pal').addEventListener('click', palette);
addEventListener('keydown', (e) => {
  const typing = /input|select|textarea/i.test(document.activeElement?.tagName);
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); palette(); }
  else if (e.key === '/' && !typing) { e.preventDefault(); const f = $('flt'); if (f) f.focus(); else palette(); }
  else if (e.key === 'Escape' && !document.querySelector('.pal-bg') && state().sel) nav({ sel: '' });
});
document.addEventListener('click', (e) => {
  if (e.target.closest('[data-close]')) { nav({ sel: '' }); return; }
  const go = e.target.closest('[data-go]');
  if (go) { const [v, qs] = go.dataset.go.split('?'); nav({ view: v, q: new URLSearchParams(qs).get('q') || '', sel: state().sel }); return; }
  const s = e.target.closest('[data-sel]');
  if (s && !e.target.closest('a[target]')) { e.preventDefault(); nav({ sel: s.dataset.sel }); return; }
  const rib = e.target.closest('path[data-href]');
  if (rib) { const code = rib.dataset.href.split('=')[1]; nav({ view: 'works', q: `lang:${code}`, sel: `l:${code}` }); }
});
document.addEventListener('pointerover', (e) => {
  const t = e.target.closest?.('[data-tip]');
  if (!t) { tip.hidden = true; return; }
  tip.textContent = t.dataset.tip; tip.hidden = false;
  const r = t.getBoundingClientRect();
  tip.style.left = `${Math.min(innerWidth - 150, Math.max(150, e.clientX))}px`;
  tip.style.top = `${Math.max(r.top, e.clientY - 6)}px`;
});

let shown = null;
async function route() {
  if (legacy()) return route();
  const s = state();
  tip.hidden = true;
  const key = `${s.view}|${s.q}|${s.sort}`;
  try {
    await renderSide();
    if (key !== shown) {
      shown = key;
      if (s.view === 'overview') await overview();
      else if (s.view === 'languages') await languages();
      else await listView(s.view);
    } else if (list?.redraw) list.redraw();
    await inspect(s.sel);
    document.title = s.view === 'overview' ? 'Translationum · who translated what' : `${s.view[0].toUpperCase() + s.view.slice(1)} · Translationum`;
  } catch (e) {
    center.innerHTML = `<div class="loading">The data did not load (${esc(e.message)}). Reload the page to try again.</div>`;
  }
}
addEventListener('hashchange', route);
route();
