// Filter tokens for the list views:
//   lang:jpn        original language (ISO 639-2 code)
//   into:fr|de|both|other  translated into French, German, both, or another language
//   year:1990..2000 has editions in that span (also year:1995, year:>2010, year:<1980)
//   tr:>5  ed:>=10  works:<3   counts of translators, editions, works
//   anything else   words that must start a word of the title or name
const STOP = new Set('de la le les des du et un une en au aux the of and a an in on to der die das und von im zu el los las y del il lo di della e da do dos na no om och het van een'.split(' '));
const INTO = { fr: 'fr', fre: 'fr', french: 'fr', francais: 'fr', de: 'de', ger: 'de', deu: 'de', german: 'de', deutsch: 'de', both: 'both', xx: 'xx', other: 'xx' };

export function parse(text) {
  const q = { words: [], lang: null, into: null, from: null, to: null, nums: [], tokens: [] };
  for (const raw of String(text || '').trim().split(/\s+/).filter(Boolean)) {
    const m = raw.toLowerCase().match(/^(lang|into|year|tr|ed|works):(.+)$/);
    if (!m) {
      const folded = raw.toLowerCase().normalize('NFKD').replace(/[̀-ͯ]/g, '');
      for (const w of folded.split(/[^0-9a-z]+/)) if (w.length >= 2 && !STOP.has(w)) q.words.push(w);
      continue;
    }
    const [, k, v] = m;
    if (k === 'lang' && /^[a-z]{3}$/.test(v)) { q.lang = v; q.tokens.push(raw); }
    else if (k === 'into' && INTO[v]) { q.into = INTO[v]; q.tokens.push(raw); }
    else if (k === 'year') {
      let r;
      if ((r = v.match(/^(\d{4})\.\.(\d{4})$/))) { q.from = +r[1]; q.to = +r[2]; }
      else if ((r = v.match(/^>=?(\d{4})$/))) q.from = +r[1] + (v.startsWith('>=') ? 0 : 1);
      else if ((r = v.match(/^<=?(\d{4})$/))) q.to = +r[1] - (v.startsWith('<=') ? 0 : 1);
      else if ((r = v.match(/^(\d{4})$/))) { q.from = +r[1]; q.to = +r[1]; }
      else continue;
      q.tokens.push(raw);
    } else {
      const r = v.match(/^(>=|<=|>|<|=)?(\d+)$/);
      if (!r) continue;
      const op = r[1] || '=', n = +r[2];
      q.nums.push(op === '>=' ? [k, '>', n - 1] : op === '<=' ? [k, '<', n + 1] : [k, op, n]);
      q.tokens.push(raw);
    }
  }
  return q;
}
