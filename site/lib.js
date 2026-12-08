// Pure helpers shared by the explorer and its tests.
export const STOP = new Set('de la le les des du et un une en au aux the of and a an in on to der die das und von im zu el los las y del il lo di della e da do dos das na no om och en het van een'.split(' '));
export const fmt = new Intl.NumberFormat('en-US');

export const norm = (s) => (s || '').toLowerCase().normalize('NFKD').replace(/[̀-ͯ]/g, '');
export const words = (s) => norm(s).split(/[^0-9a-z]+/).filter((w) => w.length >= 2 && !STOP.has(w));
export const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
// BnF ARKs end in a NOID check character computed over "cb" + the 8-digit number.
export const NOID = '0123456789bcdfghjkmnpqrstvwxz';
export const ark = (n) => { const s = `cb${n}`; let t = 0; for (let i = 0; i < s.length; i++) t += Math.max(0, NOID.indexOf(s[i])) * (i + 1); return `https://catalogue.bnf.fr/ark:/12148/${s}${NOID[t % 29]}`; };
export const bnf = (id) => ark(id.slice(5, 13));


// MARC carries ISO 639-2 bibliographic codes; Intl knows the terminology ones.
const B2T = { alb: 'sqi', arm: 'hye', baq: 'eus', bur: 'mya', chi: 'zho', cze: 'ces', dut: 'nld', fre: 'fra', geo: 'kat',
  ger: 'deu', gre: 'ell', ice: 'isl', mac: 'mkd', mao: 'mri', may: 'msa', per: 'fas', rum: 'ron', slo: 'slk', tib: 'bod', wel: 'cym' };
const names = typeof Intl.DisplayNames === 'function' ? new Intl.DisplayNames(['en'], { type: 'language' }) : null;
const EXTRA = { grc: 'Ancient Greek', mul: 'several languages', und: 'undetermined', zxx: 'no linguistic content', mis: 'uncoded language', enm: 'Middle English', fro: 'Old French', frm: 'Middle French', gmh: 'Middle High German', ang: 'Old English', sga: 'Old Irish', ota: 'Ottoman Turkish', san: 'Sanskrit', syc: 'Classical Syriac',
  roa: 'Romance languages', sla: 'Slavic languages', gem: 'Germanic languages', ber: 'Berber languages', map: 'Austronesian languages',
  fiu: 'Finno-Ugrian languages', nah: 'Nahuatl', esp: 'Esperanto', fle: 'Flemish', inc: 'Indic languages', ira: 'Iranian languages',
  dra: 'Dravidian languages', bnt: 'Bantu languages', phi: 'Philippine languages', myn: 'Mayan languages', sue: 'Susu', smi: 'Sami languages',
  tai: 'Tai languages', cpf: 'French-based creoles', cpe: 'English-based creoles', cpp: 'Portuguese-based creoles', crp: 'Creoles and pidgins' };
export const language = (code) => {
  if (!code) return '';
  if (EXTRA[code]) return EXTRA[code];
  try { const n = names?.of(B2T[code] || code); return n && n !== (B2T[code] || code) ? n : code; } catch { return code; }
};

// Highlight query words at word starts.
export const highlight = (text, ws) => {
  const t = esc(text);
  if (!ws.length) return t;
  const n = norm(text);
  const marks = [];
  for (const w of ws) {
    const re = new RegExp(`(^|[^0-9a-z])(${w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'g');
    let m; while ((m = re.exec(n))) marks.push([m.index + m[1].length, m.index + m[1].length + w.length]);
  }
  if (!marks.length || n.length !== text.length) return t;
  marks.sort((a, b) => a[0] - b[0]);
  let out = '', at = 0;
  for (const [s, e] of marks) { if (s < at) continue; out += esc(text.slice(at, s)) + `<mark>${esc(text.slice(s, e))}</mark>`; at = e; }
  return out + esc(text.slice(at));
};

// Column chart of [year, count] pairs, one series. Returns SVG markup;
// each column carries data-tip for the shared tooltip.
export const yearChart = (pairs, { height = 160, from, to, unit = 'edition' } = {}) => {
  if (!pairs.length) return '';
  const lo = from ?? pairs[0][0], hi = to ?? pairs[pairs.length - 1][0];
  const by = new Map(pairs);
  const max = Math.max(...pairs.map((p) => p[1]));
  const W = 640, H = height, L = 34, B = 18, T = 6;
  const n = hi - lo + 1, step = (W - L) / n, bw = Math.max(1, step - (step > 4 ? 2 : 0.5));
  const nice = (v) => { const p = 10 ** Math.floor(Math.log10(v)); return [1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10].map((m) => m * p).find((x) => x >= v); };
  const top = nice(max), y = (v) => T + (H - B - T) * (1 - v / top);
  let s = `<svg class="chart" viewBox="0 0 ${W} ${H}" role="img" aria-label="${esc(unit)}s per year, ${lo} to ${hi}">`;
  for (const g of [0, top / 2, top]) s += `<line class="grid" x1="${L}" x2="${W}" y1="${y(g)}" y2="${y(g)}"/><text x="${L - 6}" y="${y(g) + 4}" text-anchor="end">${fmt.format(g)}</text>`;
  for (let yr = lo; yr <= hi; yr++) {
    const v = by.get(yr) || 0, x = L + (yr - lo) * step;
    const tip = `${yr}: ${fmt.format(v)} ${unit}${v === 1 ? '' : 's'}`;
    s += `<g><rect class="hit" x="${x}" y="${T}" width="${step}" height="${H - B - T}" data-tip="${esc(tip)}"/>`;
    if (v) { const h = Math.max(1.5, H - B - y(v)); s += `<rect class="bar" x="${x}" y="${H - B - h}" width="${bw}" height="${h}" rx="${bw > 6 ? 2 : 0}"/>`; }
    s += '</g>';
    const every = n > 60 ? 10 : n > 25 ? 5 : n > 10 ? 2 : 1;
    if (yr % every === 0) s += `<text x="${x + step / 2}" y="${H - 4}" text-anchor="middle">${yr}</text>`;
  }
  return s + '</svg>';
};

// Tiny inline timeline for a work's editions.
export const spark = (years, lo = 1960, hi = 2026) => {
  const W = 120, H = 18;
  const ys = years.filter((y) => y >= lo && y <= hi);
  const ticks = ys.map((y) => `<rect x="${((y - lo) / (hi - lo)) * (W - 2)}" y="3" width="2" height="12" rx="1"/>`).join('');
  return `<svg class="spark" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" aria-hidden="true"><line x1="0" x2="${W}" y1="9" y2="9" stroke="var(--line)"/><g fill="var(--mark)">${ticks}</g></svg>`;
};
