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
export const language = (code) => {
  if (!code) return '';
  try { const n = names?.of(B2T[code] || code); return n && n !== (B2T[code] || code) ? n : code; } catch { return code; }
};
