"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");
const { validateSummary, ranked, decades, share, translationRate, trendSvg, escapeHtml } = require("./flows.js");

const t = {
  records: 10,
  by_original_language: { eng: 6, jpn: 3, ger: 1 },
  by_decade: { "1990s": 4, "2010s": 6, "1700s": 1 },
  by_decade_original: { "1990s": { eng: 4 }, "2010s": { eng: 2, jpn: 3, ger: 1 } },
  catalogue_by_decade: { "1990s": 40, "2010s": 30 },
};

test("rejects other schemas", () => {
  assert.throws(() => validateSummary({ schema: "x" }), /şema/);
  assert.ok(validateSummary({ schema: "translationum.coverage-summary/1", coverage: { translations: t } }));
});

test("ranks, filters decades and computes shares", () => {
  assert.deepEqual(ranked(t.by_original_language, 2), [["eng", 6], ["jpn", 3]]);
  assert.deepEqual(decades(t, 2), ["1990s", "2010s"]);
  assert.equal(share(t, "2010s", "jpn"), 0.5);
  assert.equal(translationRate(t, "1990s"), 0.1);
  assert.equal(translationRate(t, "1700s"), null);
});

test("chart and labels escape data", () => {
  assert.match(trendSvg(t, ["eng", "jpn"], ["1990s", "2010s"]), /<polyline/);
  assert.equal(escapeHtml("<x&>"), "&lt;x&amp;&gt;");
});
