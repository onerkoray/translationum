// Translationum explorer: static, no tracking. Data: data/meta.json,
// data/s/<2 letters>.json.gz (search), data/a/<shard>.json.gz (authors),
// data/people.json.gz (translator names by BnF authority).
import { fmt, words, esc, ark, bnf, language } from './lib.js';

const view = document.getElementById('view');
const q = document.getElementById('q');
const cache = new Map();
async function load(path) {
  if (cache.has(path)) return cache.get(path);
  const p = (async () => {
    const res = await fetch(path);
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

async function shardOf(cid) {
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-1', new TextEncoder().encode(cid)));
  return String(digest[digest.length - 1] % (await load('data/meta.json')).shards).padStart(3, '0');
}

async function search(text) {
  const ws = words(text);
  if (!ws.length) return home();
  view.innerHTML = '<p class="empty">Searching…</p>';
  let entries;
  try { entries = await load(`data/s/${ws[0].slice(0, 2)}.json.gz`); } catch { entries = []; }
  const matches = (label) => { const lw = words(label); return ws.every((w) => lw.some((x) => x.startsWith(w))); };
  const authors = [], works = [];
  for (const e of entries) {
    if (e[2] === -1) { if (authors.length < 20 && matches(e[0])) authors.push(e); }
    else if (works.length < 60 && matches(`${e[0]} ${e[4]} ${e[5] || ''}`)) works.push(e);
    if (authors.length >= 20 && works.length >= 60) break;
  }
  if (!authors.length && !works.length) {
    view.innerHTML = `<p class="empty">Nothing found for “${esc(text)}”. Try the author's surname or the original title.</p>`;
    return;
  }
  const li = [];
  for (const [label, cid, , n] of authors)
    li.push(`<li><span class="kind">Author</span><a href="#a=${cid}">${esc(label)}</a> <span class="count">${fmt.format(n)} translation${n === 1 ? '' : 's'}</span></li>`);
  for (const [title, cid, i, n, author] of works)
    li.push(`<li><span class="kind">Work</span><a href="#a=${cid}/${i}">${esc(title)}</a> · ${esc(author)} <span class="count">${fmt.format(n)} record${n === 1 ? '' : 's'}</span></li>`);
  view.innerHTML = `<ol class="results">${li.join('')}</ol>`;
}

async function author(cid, open) {
  view.innerHTML = '<p class="empty">Loading…</p>';
  const [shard, people] = await Promise.all([shardOf(cid).then((s) => load(`data/a/${s}.json.gz`)), load('data/people.json.gz')]);
  const a = shard[cid];
  if (!a) { view.innerHTML = '<p class="empty">No translated works under this authority.</p>'; return; }
  const total = a.works.reduce((s, w) => s + w.r.length, 0);
  const person = (p) => p.startsWith('~') ? esc(p.slice(1)) : esc(people[p] || `BnF ${p}`);
  const items = a.works.map((w, i) => {
    const rows = w.r.map(([id, title, year, pub, part, tr, lang]) => `<tr>
      <td class="y">${year ?? ''}</td>
      <td><a href="${bnf(id)}" rel="noopener">${esc(title)}</a>${part ? ` <span class="meta">(${esc(part)})</span>` : ''}${lang && lang !== 'fre' ? ` <span class="meta">[${esc(language(lang))}]</span>` : ''}</td>
      <td>${tr.map(person).join('; ') || '<span class="meta">not recorded</span>'}</td>
      <td class="p">${esc(pub)}</td></tr>`).join('');
    return `<li id="w${i}"><details${i === open ? ' open' : ''}><summary><span class="t">${esc(w.t)}</span>
      <span class="meta">${esc(language(w.l))}</span> <span class="count">${fmt.format(w.r.length)} record${w.r.length === 1 ? '' : 's'} · ${fmt.format(w.n)} translator${w.n === 1 ? '' : 's'}</span></summary>
      <table><thead><tr><th>Year</th><th>French edition</th><th>Translator</th><th class="p">Publisher</th></tr></thead><tbody>${rows}</tbody></table></details></li>`;
  }).join('');
  view.innerHTML = `<h2>${esc(a.name)}</h2>
    <p class="sub">${fmt.format(a.works.length)} work${a.works.length === 1 ? '' : 's'} · ${fmt.format(total)} catalogue record${total === 1 ? '' : 's'} · <a href="${ark(cid)}" rel="noopener">BnF authority ${esc(cid)}</a></p>
    <ol class="works">${items}</ol>`;
  document.title = `${a.name} · Translationum`;
  if (open != null) document.getElementById(`w${open}`)?.scrollIntoView({ block: 'start' });
}

async function home() {
  document.title = 'Translationum · who translated what';
  const m = await load('data/meta.json');
  document.getElementById('scale').textContent = `${fmt.format(m.works)} works`;
  const langs = Object.entries(m.languages).slice(0, 12)
    .map(([l, n]) => `<tr><td>${esc(language(l))}</td><td class="y">${fmt.format(n)}</td></tr>`).join('');
  view.innerHTML = `<p class="sub">${fmt.format(m.records)} catalogue records · ${fmt.format(m.creators)} authors · ${Object.keys(m.languages).length} original languages</p>
    <table style="max-width:18rem"><thead><tr><th>Original language</th><th>Works</th></tr></thead><tbody>${langs}</tbody></table>`;
}

async function route() {
  const h = decodeURIComponent(location.hash.slice(1));
  try {
    if (h.startsWith('a=')) { const [cid, i] = h.slice(2).split('/'); await author(cid, i == null ? null : Number(i)); }
    else if (h.startsWith('q=')) { q.value = h.slice(2); await search(h.slice(2)); }
    else await home();
  } catch (e) {
    view.innerHTML = `<p class="empty">Could not load the data (${esc(e.message)}).</p>`;
  }
}

let timer;
q.addEventListener('input', () => {
  clearTimeout(timer);
  timer = setTimeout(() => { history.replaceState(null, '', `#q=${encodeURIComponent(q.value)}`); search(q.value); }, 200);
});
document.getElementById('search').addEventListener('submit', (e) => { e.preventDefault(); location.hash = `q=${encodeURIComponent(q.value)}`; });
addEventListener('hashchange', route);
route();
