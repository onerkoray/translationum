import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ark, bnf, record, words, language, flow, timeline } from './lib.js';
import { parse } from './query.js';
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

test('ARK check characters match BnF records', () => {
  // Pairs read from catalogue.bnf.fr.
  assert.equal(bnf('FRBNF47600337000000X'), 'https://catalogue.bnf.fr/ark:/12148/cb47600337n');
  assert.equal(bnf('FRBNF345798110000008'), 'https://catalogue.bnf.fr/ark:/12148/cb345798118');
  assert.equal(ark('43850397'), 'https://catalogue.bnf.fr/ark:/12148/cb43850397b');
  assert.equal(ark('40034658'), 'https://catalogue.bnf.fr/ark:/12148/cb400346581');
});

test('DNB records link to d-nb.info, BnF records to their ARK', () => {
  assert.equal(record('1205097600'), 'https://d-nb.info/1205097600');
  assert.equal(record('FRBNF47600337000000X'), 'https://catalogue.bnf.fr/ark:/12148/cb47600337n');
});

test('charts draw every source and both registers', () => {
  const svg = flow([['eng', 100, 50], ['jpn', 10, 5], ['ger', 8, 0], ['ita', 1, 1]], { show: 2 });
  assert.match(svg, /English/); assert.match(svg, /2 other languages/); assert.match(svg, /into German/);
  const t = timeline({ fr: [[1980, 3]], de: [[1995, 4]], from: 1970, to: 2000 });
  assert.match(t, /1980: 3 into French, 0 into German/);
  assert.match(t, /1995: 0 into French, 4 into German/);
});

test('search words fold accents and drop articles', () => {
  assert.deepEqual(words('Le procès'), ['proces']);
  assert.deepEqual(words('Der Prozess'), ['prozess']);
});

test('MARC language codes get English names', () => {
  assert.equal(language('ger'), 'German');
  assert.equal(language('fre'), 'French');
  assert.equal(language('tur'), 'Turkish');
  assert.equal(language('grc'), 'Ancient Greek');
});

test('data: every search hit resolves to an author shard', async () => {
  const meta = JSON.parse(readFileSync(new URL('./data/meta.json', import.meta.url)));
  const hits = JSON.parse(gunzipSync(readFileSync(new URL('./data/s/ka.json.gz', import.meta.url))));
  const { createHash } = await import('node:crypto');
  for (const [, cid, i] of hits.slice(0, 200)) {
    const digest = createHash('sha1').update(cid).digest();
    const shard = String(digest[digest.length - 1] % meta.shards).padStart(3, '0');
    const authors = JSON.parse(gunzipSync(readFileSync(new URL(`./data/a/${shard}.json.gz`, import.meta.url))));
    assert.ok(authors[cid], `author ${cid} missing from shard ${shard}`);
    if (i >= 0) assert.ok(authors[cid].works[i], `work ${cid}/${i} missing`);
  }
  const works = JSON.parse(gunzipSync(readFileSync(new URL('./data/works.json.gz', import.meta.url))));
  assert.equal(meta.works, works.length);
  assert.equal(meta.records.b + meta.records.d, meta.targets.fr + meta.targets.de + meta.targets.xx);
});

test('list filter tokens', () => {
  const q = parse('Kafka lang:ger into:both year:1990..2000 tr:>3 ed:>=10 into:nope');
  assert.deepEqual(q.words, ['kafka']);
  assert.equal(q.lang, 'ger'); assert.equal(q.into, 'both');
  assert.equal(q.from, 1990); assert.equal(q.to, 2000);
  assert.deepEqual(q.nums, [['tr', '>', 3], ['ed', '>', 9]]);
  assert.equal(parse('into:other').into, 'xx');
  assert.equal(parse('year:>2010').from, 2011);
});
