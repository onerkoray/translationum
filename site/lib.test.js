import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ark, bnf, words, language } from './lib.js';
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';

test('ARK check characters match BnF records', () => {
  // Pairs read from catalogue.bnf.fr.
  assert.equal(bnf('FRBNF47600337000000X'), 'https://catalogue.bnf.fr/ark:/12148/cb47600337n');
  assert.equal(bnf('FRBNF345798110000008'), 'https://catalogue.bnf.fr/ark:/12148/cb345798118');
  assert.equal(ark('43850397'), 'https://catalogue.bnf.fr/ark:/12148/cb43850397b');
  assert.equal(ark('40034658'), 'https://catalogue.bnf.fr/ark:/12148/cb400346581');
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
  assert.equal(meta.works, 207195);
});
