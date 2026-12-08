// Translationum explorer: static, no tracking, no third-party requests.
// Data (all under data/): meta.json, home.json.gz, s/<2 letters>.json.gz (search),
// a/<shard>.json.gz (authors), t/<shard>.json.gz (translators),
// l/<code>.json.gz (original languages), people.json.gz (translator names).
import { fmt, words, esc, ark, bnf, language, highlight, yearChart, spark } from './lib.js';

const view = document.getElementById('view');
const q = document.getElementById('q');
const box = document.getElementById('suggest');
const tip = document.getElementById('tip');
const cache = new Map();
const plural = (n, w) => `${fmt.format(n)} ${w}${n === 1 ? '' : 's'}`;

async function load(path) {
  if (cache.has(path)) return cache.get(path);
  const p = (async () => {
    const res = await fetch(`data/${path}`);
    if (!res.ok) throw new Error(`${path}: ${res.status}`);
    if (!path.endsWith('.gz')) return res.json();
    const bytes = new Uint8Array(await res.arrayBuffer());
    // Some servers already decode .gz; only gunzip real gzip bytes.
    if (bytes[0] !== 0x1f || bytes[1] !== 0x8b) return JSON.parse(new TextDecoder().decode(bytes));
    const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
    return JSON.parse(await new Response(stream).text());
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
const author = async (cid) => (await load(`a/${await shard(cid)}.json.gz`))[cid];
const translator = async (tid) => (await load(`t/${await shard(tid)}.json.gz`))[tid];
const people = () => load('people.json.gz');

const loading = () => { view.innerHTML = '<div class="skel" style="width:40%"></div><div class="skel"></div><div class="skel" style="width:80%"></div>'; };
const tiles = (items) => `<div class="tiles">${items.map(([v, l]) => `<div class="tile"><b>${typeof v === 'number' ? fmt.format(v) : esc(v)}</b><span>${esc(l)}</span></div>`).join('')}</div>`;
const rank = (rows, max) => `<ol class="rank">${rows.map(([html, n, label]) => `<li><span class="who">${html}</span><span class="count">${label ?? fmt.format(n)}</span><span class="track"><span class="fill" style="width:${Math.max(1.5, (100 * n) / max)}%"></span></span></li>`).join('')}</ol>`;
const workLink = (cid, i, title) => `<a href="#a=${cid}/${i}">${esc(title)}</a>`;
const authorLink = (cid, name) => `<a href="#a=${cid}">${esc(name)}</a>`;
const yearsOf = (rows) => { const c = new Map(); for (const r of rows) if (r[2]) c.set(r[2], (c.get(r[2]) || 0) + 1); return [...c].sort((a, b) => a[0] - b[0]); };
const span = (pairs) => pairs.length ? (pairs[0][0] === pairs[pairs.length - 1][0] ? `${pairs[0][0]}` : `${pairs[0][0]}–${pairs[pairs.length - 1][0]}`) : '—';

// ---------- pages ----------

async function home() {
  document.title = 'Translationum · who translated what';
  loading();
  const [m, h] = await Promise.all([meta(), load('home.json.gz')]);
  const maxL = Math.max(...h.languages.map((l) => l[2])), maxW = h.works[0][6], maxT = h.translators[0][2], maxA = h.authors[0][2];
  view.innerHTML = `
    <h1>Who translated what, into French</h1>
    <p class="lede">Every French translation the national library catalogued with an original title, grouped into works and linked to the record it comes from. Search an author, a title in any language, or browse below.</p>
    ${tiles([[m.records, 'catalogued translations'], [m.works, 'original works'], [m.creators, 'authors'], [Object.keys(m.languages).length, 'original languages']])}
    ${/Christie/.test(h.authors[0][1]) ? `<p class="callout">${esc(h.authors[0][1].split(', ').reverse().join(' '))} is the most translated author here, with ${plural(h.authors[0][2], 'record')}, as she is in UNESCO's <em>Index Translationum</em>. ${esc(h.authors[1][1].split(', ').reverse().join(' '))} and ${esc(h.authors[2][1].split(', ').reverse().join(' '))} follow.</p>` : ''}
    <div class="grid">
      <section class="card wide"><h2>Translations published per year</h2>${yearChart(h.years.filter(([y]) => y >= 1950 && y <= 2025), { from: 1950, to: 2025, unit: 'translation' })}
        <p class="note">Publication year of each catalogued edition. The latest years are still being catalogued; the file is of January 2026.</p></section>
      <section class="card"><h2>Translated from</h2>${rank([...h.languages].sort((x, y) => y[2] - x[2]).slice(0, 15).map(([c, works, recs]) => [`<a href="#l=${c}">${esc(language(c))}</a>`, recs, fmt.format(recs)]), maxL)}
        <p class="note">Records per original language, top 15 of ${Object.keys(m.languages).length}. Open one for its authors and works.</p></section>
      <section class="card"><h2>Most translated works</h2>${rank(h.works.slice(0, 15).map(([cid, i, t, a, , recs, n]) => [`${workLink(cid, i, t)} <small>· ${esc(a)}</small>`, n, plural(n, 'translator')]), maxW)}
        <p class="note">Ranked by distinct translators: a new translation counts, a reprint does not.</p></section>
      <section class="card"><h2>Most translated authors</h2>${rank(h.authors.slice(0, 15).map(([cid, n, recs]) => [authorLink(cid, n), recs, plural(recs, 'record')]), maxA)}</section>
      <section class="card"><h2>Most prolific translators</h2>${rank(h.translators.slice(0, 15).map(([tid, n, recs, works]) => [`<a href="#t=${tid}">${esc(n || `BnF ${tid}`)}</a> <small>· ${plural(works, 'work')}</small>`, recs, plural(recs, 'edition')]), maxT)}</section>
    </div>`;
}

async function authorPage(cid, open) {
  loading();
  const [a, names] = await Promise.all([author(cid), people()]);
  if (!a) { view.innerHTML = '<p class="loading">No translated works under this authority.</p>'; return; }
  document.title = `${a.name} · Translationum`;
  const rows = a.works.flatMap((w) => w.r);
  const ys = yearsOf(rows);
  const translators = new Set(rows.flatMap((r) => r[5]));
  const langs = [...new Set(a.works.map((w) => w.l))];
  const person = (p) => p.startsWith('~') ? esc(p.slice(1)) : `<a href="#t=${p}">${esc(names[p] || `BnF ${p}`)}</a>`;
  const workItem = (w, i) => {
    const wy = w.r.map((r) => r[2]).filter(Boolean);
    const body = w.r.map(([id, title, year, pub, part, tr, lang]) => `<tr>
      <td class="y">${year ?? ''}</td>
      <td><a href="${bnf(id)}" rel="noopener" title="Open the BnF record">${esc(title)}</a>${part ? ` <span class="pill">${esc(part)}</span>` : ''}${lang && lang !== 'fre' ? ` <span class="pill">into ${esc(language(lang))}</span>` : ''}</td>
      <td>${tr.map(person).join('; ') || '<span class="count">not recorded</span>'}</td>
      <td class="p">${esc(pub)}</td></tr>`).join('');
    return `<li id="w${i}" data-i="${i}"><details${i === open ? ' open' : ''}><summary>
      <span class="t">${esc(w.t)}</span>${spark(wy)}
      <span class="sub">${esc(language(w.l))} · ${plural(w.r.length, 'edition')} · ${plural(w.n, 'translator')} · ${esc(span(yearsOf(w.r)))}</span></summary>
      <table><thead><tr><th>Year</th><th>Translation</th><th>Translator</th><th class="p">Publisher</th></tr></thead><tbody>${body}</tbody></table></details></li>`;
  };
  view.innerHTML = `
    <div class="crumb"><a href="#">Translationum</a> · author · <a href="${ark(cid)}" rel="noopener">BnF authority ${esc(cid)}</a></div>
    <h1>${esc(a.name)}</h1>
    ${tiles([[a.works.length, a.works.length === 1 ? 'work' : 'works'], [rows.length, 'editions'], [translators.size, 'translators'], [span(ys), 'published']])}
    ${ys.length > 1 ? `<section class="card wide"><h2>Editions per year</h2>${yearChart(ys, { unit: 'edition', height: 120 })}<p class="note">Translated from ${langs.map((l) => `<a href="#l=${l}">${esc(language(l))}</a>`).join(', ')}.</p></section>` : ''}
    <div class="tools"><input id="filter" type="search" placeholder="Filter these works" aria-label="Filter works">
      <select id="sort" aria-label="Sort works"><option value="e">Most editions</option><option value="t">Most translators</option><option value="y">First published</option><option value="a">Title A–Z</option></select>
      <span class="count" id="shown"></span></div>
    <ol class="works" id="works"></ol>`;
  const list = document.getElementById('works');
  const order = (k) => a.works.map((w, i) => [w, i]).sort(([w1, i1], [w2, i2]) =>
    k === 't' ? w2.n - w1.n || i1 - i2 : k === 'y' ? (Math.min(...w1.r.map((r) => r[2] || 9999)) - Math.min(...w2.r.map((r) => r[2] || 9999))) || i1 - i2
      : k === 'a' ? String(w1.t).localeCompare(String(w2.t)) : i1 - i2);
  const render = () => {
    const ws = words(document.getElementById('filter').value);
    const keep = order(document.getElementById('sort').value).filter(([w]) => !ws.length || ws.every((x) => words(`${w.t} ${w.r.map((r) => r[1]).join(' ')}`).some((y) => y.startsWith(x))));
    list.innerHTML = keep.map(([w, i]) => workItem(w, i)).join('');
    document.getElementById('shown').textContent = keep.length === a.works.length ? plural(keep.length, 'work') : `${fmt.format(keep.length)} of ${plural(a.works.length, 'work')}`;
  };
  document.getElementById('filter').addEventListener('input', render);
  document.getElementById('sort').addEventListener('change', render);
  render();
  if (open != null) {
    const el = document.getElementById(`w${open}`);
    if (el) { el.classList.add('hl'); el.scrollIntoView({ block: 'center' }); }
  }
}

async function translatorPage(tid) {
  loading();
  const t = await translator(tid);
  if (!t) { view.innerHTML = '<p class="loading">No translations recorded under this authority.</p>'; return; }
  document.title = `${t.name || tid} · Translationum`;
  const all = t.items.flatMap((it) => it[2]).filter(Boolean);
  const c = new Map(); for (const y of all) c.set(y, (c.get(y) || 0) + 1);
  const ys = [...c].sort((x, y) => x[0] - y[0]);
  const authors = new Set(t.items.map((it) => it[0]));
  const langs = new Map(); for (const it of t.items) langs.set(it[5], (langs.get(it[5]) || 0) + 1);
  view.innerHTML = `
    <div class="crumb"><a href="#">Translationum</a> · translator · <a href="${ark(tid)}" rel="noopener">BnF authority ${esc(tid)}</a></div>
    <h1>${esc(t.name || `BnF ${tid}`)}</h1>
    ${tiles([[all.length, 'editions'], [t.items.length, 'works'], [authors.size, 'authors'], [span(ys), 'active']])}
    ${ys.length > 1 ? `<section class="card wide"><h2>Editions per year</h2>${yearChart(ys, { unit: 'edition', height: 120 })}<p class="note">Translating from ${[...langs].sort((a, b) => b[1] - a[1]).map(([l, n]) => `<a href="#l=${l}">${esc(language(l))}</a> (${n})`).join(', ')}.</p></section>` : ''}
    <ol class="works">${t.items.map(([cid, i, yrs, title, name, lang]) => `<li><details><summary>
      <span class="t">${workLink(cid, i, title)}</span>${spark(yrs.filter(Boolean))}
      <span class="sub">${authorLink(cid, name)} · ${esc(language(lang))} · ${plural(yrs.length, 'edition')} · ${esc(span(yrs.filter(Boolean).map((y) => [y])))}</span></summary></details></li>`).join('')}</ol>`;
}

async function languagePage(code) {
  loading();
  const [d, m] = await Promise.all([load(`l/${code}.json.gz`).catch(() => null), meta()]);
  if (!d) { view.innerHTML = '<p class="loading">No works from this language.</p>'; return; }
  const name = language(code);
  document.title = `From ${name} · Translationum`;
  const total = d.years.reduce((s, [, n]) => s + n, 0);
  view.innerHTML = `
    <div class="crumb"><a href="#">Translationum</a> · original language · ${esc(code)}</div>
    <h1>Translated from ${esc(name)}</h1>
    ${tiles([[d.count, 'works'], [total, 'dated editions'], [span(d.years), 'published'], [`#${Object.keys(m.languages).indexOf(code) + 1}`, `by works, of ${Object.keys(m.languages).length} languages`]])}
    <div class="grid">
      ${d.years.length > 1 ? `<section class="card wide"><h2>Translations per year</h2>${yearChart(d.years, { unit: 'translation', height: 140 })}</section>` : ''}
      <section class="card"><h2>Authors</h2>${rank(d.authors.slice(0, 20).map(([cid, n, recs]) => [authorLink(cid, n), recs, plural(recs, 'record')]), d.authors[0]?.[2] || 1)}</section>
      <section class="card"><h2>Works</h2>${rank(d.works.slice(0, 20).map(([cid, i, t, a, , recs, n]) => [`${workLink(cid, i, t)} <small>· ${esc(a)}</small>`, recs, plural(recs, 'edition')]), d.works[0]?.[5] || 1)}</section>
    </div>`;
}

// ---------- search ----------

let active = -1, results = [], seq = 0;
async function lookup(text) {
  const ws = words(text);
  if (!ws.length) return { ws, items: [] };
  let entries = [];
  try { entries = await load(`s/${ws[0].slice(0, 2)}.json.gz`); } catch { /* no shard: no hits */ }
  const matches = (label) => { const lw = words(label); return ws.every((w) => lw.some((x) => x.startsWith(w))); };
  const authors = [], works = [];
  for (const e of entries) {
    if (e[2] === -1) { if (authors.length < 6 && matches(e[0])) authors.push(e); }
    else if (works.length < 30 && matches(`${e[0]} ${e[4]} ${e[5] || ''}`)) works.push(e);
    if (authors.length >= 6 && works.length >= 30) break;
  }
  // Works whose own title matches come before works found through a French title.
  works.sort((x, y) => (matches(`${y[0]} ${y[4]}`) - matches(`${x[0]} ${x[4]}`)));
  return { ws, items: [...authors.map((e) => ({ kind: 'Author', href: `#a=${e[1]}`, label: e[0], n: plural(e[3], 'edition') })),
    ...works.slice(0, 12).map((e) => ({ kind: 'Work', href: `#a=${e[1]}/${e[2]}`, label: e[0], extra: e[4], n: plural(e[3], 'edition') }))] };
}
function paint({ ws, items }) {
  results = items; active = items.length ? 0 : -1;
  box.innerHTML = items.length ? items.map((it, k) => `<li role="option" id="o${k}" aria-selected="${k === active}" data-href="${it.href}">
      <span class="k">${it.kind}</span><span class="t">${highlight(it.label, ws)}${it.extra ? ` <span class="count">· ${highlight(it.extra, ws)}</span>` : ''}</span><span class="n">${it.n}</span></li>`).join('')
    : `<li class="empty">No author or title starts with “${esc(q.value)}”.</li>`;
  box.hidden = false; q.setAttribute('aria-expanded', 'true');
}
const close = () => { box.hidden = true; q.setAttribute('aria-expanded', 'false'); };
const go = (href) => { close(); q.blur(); location.hash = href.slice(1); };
let timer;
q.addEventListener('input', () => {
  clearTimeout(timer);
  if (!words(q.value).length) { close(); return; }
  const mine = ++seq;
  timer = setTimeout(async () => { const r = await lookup(q.value); if (mine === seq) paint(r); }, 120);
});
q.addEventListener('keydown', (e) => {
  if (box.hidden || !results.length) return;
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault();
    active = (active + (e.key === 'ArrowDown' ? 1 : -1) + results.length) % results.length;
    box.querySelectorAll('li').forEach((li, k) => li.setAttribute('aria-selected', String(k === active)));
    box.querySelector(`#o${active}`)?.scrollIntoView({ block: 'nearest' });
    q.setAttribute('aria-activedescendant', `o${active}`);
  } else if (e.key === 'Escape') close();
});
document.getElementById('search').addEventListener('submit', (e) => { e.preventDefault(); if (results[active]) go(results[active].href); });
box.addEventListener('mousedown', (e) => { const li = e.target.closest('li[data-href]'); if (li) { e.preventDefault(); go(li.dataset.href); } });
q.addEventListener('blur', () => setTimeout(close, 120));
q.addEventListener('focus', () => { if (results.length && words(q.value).length) { box.hidden = false; } });
addEventListener('keydown', (e) => { if (e.key === '/' && document.activeElement !== q && !/input|select|textarea/i.test(document.activeElement?.tagName)) { e.preventDefault(); q.focus(); q.select(); } });

// ---------- shared tooltip for charts ----------
document.addEventListener('pointerover', (e) => {
  const t = e.target.closest?.('[data-tip]');
  if (!t) { tip.hidden = true; return; }
  tip.textContent = t.dataset.tip; tip.hidden = false;
  const r = t.getBoundingClientRect();
  tip.style.left = `${r.left + r.width / 2}px`; tip.style.top = `${r.top + 2}px`;
});
addEventListener('scroll', () => { tip.hidden = true; }, { passive: true });

// ---------- routing ----------
async function route() {
  const h = decodeURIComponent(location.hash.slice(1));
  tip.hidden = true;
  try {
    if (h.startsWith('a=')) { const [cid, i] = h.slice(2).split('/'); await authorPage(cid, i == null ? null : Number(i)); }
    else if (h.startsWith('t=')) await translatorPage(h.slice(2));
    else if (h.startsWith('l=')) await languagePage(h.slice(2));
    else await home();
    if (!h.includes('/')) scrollTo({ top: 0 });
  } catch (e) {
    view.innerHTML = `<p class="loading">Could not load the data (${esc(e.message)}).</p>`;
  }
}
addEventListener('hashchange', route);
route();
