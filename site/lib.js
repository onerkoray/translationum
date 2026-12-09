// Pure helpers shared by the explorer and its tests.
export const STOP = new Set('de la le les des du et un une en au aux the of and a an in on to der die das und von im zu el los las y del il lo di della e da do dos das na no om och en het van een'.split(' '));
export const fmt = new Intl.NumberFormat('en-US');
export const norm = (s) => (s || '').toLowerCase().normalize('NFKD').replace(/[̀-ͯ]/g, '');
export const words = (s) => norm(s).split(/[^0-9a-z]+/).filter((w) => w.length >= 2 && !STOP.has(w));
export const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

// BnF ARKs end in a NOID check character computed over "cb" + the 8-digit number.
export const NOID = '0123456789bcdfghjkmnpqrstvwxz';
export const ark = (n) => { const s = `cb${n}`; let t = 0; for (let i = 0; i < s.length; i++) t += Math.max(0, NOID.indexOf(s[i])) * (i + 1); return `https://catalogue.bnf.fr/ark:/12148/${s}${NOID[t % 29]}`; };
export const isDnb = (id) => !id.startsWith('FRBNF');
// Target group of an edition row [id, title, year, publisher, part, translators, target].
export const tgroup = (r) => r[6] === 'fre' ? 'fr' : r[6] === 'ger' ? 'de' : 'xx';
export const bnf = (id) => ark(id.slice(5, 13));
export const record = (id) => isDnb(id) ? `https://d-nb.info/${encodeURIComponent(id)}` : bnf(id);
export const gnd = (id) => `https://d-nb.info/gnd/${encodeURIComponent(id)}`;

// MARC carries ISO 639-2 bibliographic codes; Intl knows the terminology ones.
const B2T = { alb: 'sqi', arm: 'hye', baq: 'eus', bur: 'mya', chi: 'zho', cze: 'ces', dut: 'nld', fre: 'fra', geo: 'kat',
  ger: 'deu', gre: 'ell', ice: 'isl', mac: 'mkd', mao: 'mri', may: 'msa', per: 'fas', rum: 'ron', slo: 'slk', tib: 'bod', wel: 'cym' };
const EXTRA = { grc: 'Ancient Greek', mul: 'several languages', und: 'undetermined', zxx: 'no linguistic content', mis: 'uncoded language',
  enm: 'Middle English', fro: 'Old French', frm: 'Middle French', gmh: 'Middle High German', goh: 'Old High German', ang: 'Old English',
  sga: 'Old Irish', ota: 'Ottoman Turkish', san: 'Sanskrit', syc: 'Classical Syriac', roa: 'Romance languages', sla: 'Slavic languages',
  gem: 'Germanic languages', ber: 'Berber languages', map: 'Austronesian languages', fiu: 'Finno-Ugrian languages', nah: 'Nahuatl',
  esp: 'Esperanto', fle: 'Flemish', inc: 'Indic languages', ira: 'Iranian languages', dra: 'Dravidian languages', bnt: 'Bantu languages',
  phi: 'Philippine languages', myn: 'Mayan languages', sue: 'Susu', smi: 'Sami languages', tai: 'Tai languages', cpf: 'French-based creoles',
  cpe: 'English-based creoles', cpp: 'Portuguese-based creoles', crp: 'Creoles and pidgins', gmw: 'West Germanic languages', nds: 'Low German' };
const names = typeof Intl.DisplayNames === 'function' ? new Intl.DisplayNames(['en'], { type: 'language' }) : null;
export const language = (code) => {
  if (!code) return '';
  if (EXTRA[code]) return EXTRA[code];
  try { const n = names?.of(B2T[code] || code); return n && n !== (B2T[code] || code) ? n : code; } catch { return code; }
};
export const into = (code) => code === 'fre' ? 'French' : code === 'ger' ? 'German' : language(code);

// Highlight query words where they start a word.
export const highlight = (text, ws) => {
  const t = esc(text);
  if (!ws.length || !text) return t;
  const n = norm(text);
  if (n.length !== text.length) return t;
  const marks = [];
  for (const w of ws) {
    const re = new RegExp(`(^|[^0-9a-z])(${w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'g');
    let m; while ((m = re.exec(n))) marks.push([m.index + m[1].length, m.index + m[1].length + w.length]);
  }
  marks.sort((a, b) => a[0] - b[0]);
  let out = '', at = 0;
  for (const [s, e] of marks) { if (s < at) continue; out += esc(text.slice(at, s)) + `<mark>${esc(text.slice(s, e))}</mark>`; at = e; }
  return out + esc(text.slice(at));
};

const nice = (v) => { if (v <= 0) return 1; const p = 10 ** Math.floor(Math.log10(v)); return [1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10].map((m) => m * p).find((x) => x >= v); };

// Two registers on one time axis: French above, German below, each with its
// own scale (small multiples, never a dual axis), plus dated events.
export const timeline = ({ fr = [], de = [], xx = [], from = 1930, to = 2026, events = [], width = 960, rowH = 74, labels = {} }) => {
  const L = 92, R = 8, top = events.length ? 46 : 8, gap = 22, axisH = 20;
  const rows = [[fr, 'b-fr', labels.fr || 'into French'], [de, 'b-de', labels.de || 'into German']];
  if (xx.length) rows.push([xx, 'b-xx', labels.xx || 'into other languages']);
  const H = top + rowH * rows.length + gap * (rows.length - 1) + axisH;
  const n = to - from + 1, step = (width - L - R) / n, bw = Math.max(1, step - (step > 5 ? 1.5 : .4));
  const x = (y) => L + (y - from) * step;
  const maps = rows.map(([d]) => new Map(d));
  const row = (m, y0, cls, label) => {
    const max = nice(Math.max(1, ...m.values()));
    let s = `<text class="lab" x="0" y="${y0 + 12}">${esc(label)}</text><text x="0" y="${y0 + 27}">scale ${fmt.format(max)}</text>`;
    s += `<line class="axis" x1="${L}" x2="${width - R}" y1="${y0 + 4}" y2="${y0 + 4}" stroke-dasharray="1 4"/>`;
    s += `<line class="axis" x1="${L}" x2="${width - R}" y1="${y0 + rowH}" y2="${y0 + rowH}"/>`;
    for (const [yr, v] of m) {
      if (yr < from || yr > to || !v) continue;
      const h = Math.max(1, (rowH - 4) * v / max);
      s += `<rect class="${cls}" x="${x(yr)}" y="${y0 + rowH - h}" width="${bw}" height="${h}"/>`;
    }
    return s;
  };
  let s = `<svg viewBox="0 0 ${width} ${H}" role="img" aria-label="Translations per year into French and into German, ${from} to ${to}">`;
  rows.forEach(([, cls, label], k) => { s += row(maps[k], top + k * (rowH + gap), cls, label); });
  const base = top + rows.length * rowH + (rows.length - 1) * gap;
  for (let yr = Math.ceil(from / 10) * 10; yr <= to; yr += 10) s += `<text x="${x(yr) + step / 2}" y="${base + 15}" text-anchor="middle">${yr}</text>`;
  events.forEach(([yr, text], k) => {
    const ex = x(yr) + step / 2, ty = 12 + (k % 2) * 16;
    s += `<g class="ev"><line x1="${ex}" x2="${ex}" y1="${ty + 4}" y2="${base}" stroke-dasharray="2 3"/><circle cx="${ex}" cy="${ty + 4}" r="2.5"/><text x="${ex + 6}" y="${ty + 8}">${esc(text)}</text></g>`;
  });
  for (let yr = from; yr <= to; yr++) {
    const parts = rows.map(([, , label], k) => `${fmt.format(maps[k].get(yr) || 0)} ${label}`);
    s += `<rect class="hit" x="${x(yr)}" y="${top}" width="${step}" height="${base - top}" data-tip="${yr}: ${parts.join(', ')}"/>`;
  }
  return s + '</svg>';
};

// Source languages flowing into the two catalogues. rows: [[code, fr, de], ...].
export const flow = (rows, { width = 640, height = 420, show = 11, compact = false } = {}) => {
  const top = rows.slice(0, show);
  const rest = rows.slice(show).reduce((a, r) => [a[0] + r[1], a[1] + r[2], a[2] + (r[3] || 0)], [0, 0, 0]);
  const src = [...top.map(([c, f, d, x]) => ({ c, label: language(c), f, d, x: x || 0 })), { c: null, label: compact ? `${rows.length - show} more` : `${rows.length - show} other languages`, f: rest[0], d: rest[1], x: rest[2] }];
  const tf = src.reduce((a, s) => a + s.f, 0), td = src.reduce((a, s) => a + s.d, 0), tx = src.reduce((a, s) => a + s.x, 0), total = tf + td + tx;
  const gapL = 5, gapR = 26, x0 = Math.min(150, width * .36), x1 = width - Math.min(150, width * .26), nw = 8, minH = 15;
  // Small languages get a readable minimum height; the rest share what is left.
  const avail = height - gapL * (src.length - 1);
  let k = avail / total;
  for (let pass = 0; pass < 4; pass++) {
    const small = src.filter((n) => (n.f + n.d + n.x) * k < minH);
    const big = src.filter((n) => (n.f + n.d + n.x) * k >= minH);
    k = (avail - small.length * minH) / big.reduce((a, n) => a + n.f + n.d + n.x, 0);
  }
  const hOf = (n) => Math.max(minH, (n.f + n.d + n.x) * k);
  let s = `<svg viewBox="0 0 ${width} ${height}" role="img" aria-label="Translations by original language into French and German">`;
  // right nodes
  const nT = [tf, td, tx].filter(Boolean).length;
  const hr = (height - gapR * (nT - 1)) / total;
  const R = { f: { y: 0, h: tf * hr } };
  R.d = { y: R.f.h + (tf ? gapR : 0), h: td * hr };
  R.x = { y: R.d.y + R.d.h + (td ? gapR : 0), h: tx * hr };
  const cur = { f: R.f.y, d: R.d.y, x: R.x.y };
  const VAR = { f: 'fr', d: 'de', x: 'xx' }, NAME = { f: 'French', d: 'German', x: 'other languages' };
  let y = 0, i = 0, ribs = '', nodes = '';
  for (const n of src) {
    const h = hOf(n), kk = h / Math.max(1, n.f + n.d + n.x);
    nodes += `<g class="src"><rect x="${x0 - nw}" y="${y}" width="${nw}" height="${Math.max(1, h)}" fill="var(--ink)"/>`;
    const ty = y + Math.max(h, 1) / 2 + 4;
    const link = n.c ? `<a href="#l=${n.c}">` : '<a>';
    nodes += `${link}<text x="${x0 - nw - 8}" y="${ty}" text-anchor="end">${esc(n.label)} <tspan class="n">${fmt.format(n.f + n.d + n.x)}</tspan></text></a></g>`;
    let yy = y;
    for (const t of ['f', 'd', 'x']) {
      const v = n[t]; if (!v) continue;
      const hl = v * kk, hrr = v * hr, ry = cur[t];
      const mx = (x0 + x1) / 2;
      const tipText = `${n.label} into ${NAME[t]}: ${fmt.format(v)} records`;
      ribs += `<path class="rib" style="--i:${i++}" fill="var(--${VAR[t]})" data-tip="${esc(tipText)}" ${n.c ? `data-href="#l=${n.c}"` : ''}
        d="M${x0},${yy} C${mx},${yy} ${mx},${ry} ${x1},${ry} L${x1},${ry + hrr} C${mx},${ry + hrr} ${mx},${yy + hl} ${x0},${yy + hl} Z"/>`;
      yy += hl; cur[t] += hrr;
    }
    y += h + gapL;
  }
  for (const [t, label, v] of compact ? [['f', 'French', tf], ['d', 'German', td], ['x', 'other', tx]] : [['f', 'into French', tf], ['d', 'into German', td], ['x', 'into other languages', tx]]) {
    const r = R[t];
    if (!v) continue;
    nodes += `<g class="dst"><rect x="${x1}" y="${r.y}" width="${nw}" height="${r.h}" fill="var(--${VAR[t]})"/>
      <text class="big" x="${x1 + nw + 10}" y="${r.y + r.h / 2 - 2}">${label}</text>
      <text class="n" x="${x1 + nw + 10}" y="${r.y + r.h / 2 + 15}">${fmt.format(v)}${compact ? "" : " records"}</text></g>`;
  }
  return s + `<g>${ribs}</g>${nodes}</svg>`;
};
