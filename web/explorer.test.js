"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");
const { validateReport, reviewItems, ledgerIdentity, readLedger } = require("./explorer.js");
const camus = require("./examples/bnf-camus.json");
const kafka = require("./examples/bnf-kafka.json");

function ledger(report, decisions) {
  return { schema: "translationum.editorial-decisions/1", report: ledgerIdentity(report), decisions };
}

test("loads decisions only for the original report and an exact authority", () => {
  const items = reviewItems(validateReport(camus));
  const [item] = items.values();
  const recordId = item.record.record_id;
  const row = { record_id: recordId, status: "accepted", authority: item.authorities[0], reason: " Checked. " };
  assert.equal(readLedger(ledger(camus, [row]), camus, items).get(recordId).reason, "Checked.");
  assert.throws(() => readLedger(ledger(kafka, [row]), camus, items), /ait değil/);
  assert.throws(() => readLedger(ledger(camus, [row, row]), camus, items), /tekrarı/);
  assert.throws(() => readLedger(ledger(camus, [{ ...row, authority: { ...row.authority, subfield: "0" } }]), camus, items), /otorite/);
  assert.throws(() => readLedger(ledger(camus, [{ ...row, reason: " " }]), camus, items), /gerekçe/);
});

test("preserves distinct ambiguous references and validates deferred decisions", () => {
  const reference = (subfield, value) => ({ kind: "work_authority_id", tag: "240", subfield,
    field_ordinal: 1, value });
  const record = { record_id: "fixture", translation_candidate: false,
    evidence: [reference("0", "shared-id"), reference("1", "shared-id"), reference("0", "shared-id")] };
  const report = validateReport({ ...camus, ambiguous_records: [record] });
  const items = reviewItems(report);
  assert.equal(items.get("fixture").authorities.length, 2);
  const row = { record_id: "fixture", status: "deferred", authority: null, reason: "Compare authority records." };
  assert.deepEqual(readLedger(ledger(report, [row]), report, items).get("fixture"), row);
  assert.throws(() => readLedger(ledger(report, [{ ...row, status: "accepted" }]), report, items), /otorite/);
  assert.throws(() => validateReport({ ...report, ambiguous_records: [record, record] }), /tekrarlanıyor/);
});

test("an editor can save, advance, export and resume a review", async () => {
  const fs = require("node:fs");
  const path = require("node:path");
  const vm = require("node:vm");
  class Element {
    children = [];
    events = {};
    style = {};
    value = "";
    hidden = true;
    addEventListener(type, handler) { this.events[type] = handler; }
    append(...children) { this.children.push(...children); }
    replaceChildren(...children) { this.children = children; }
    setAttribute() {}
    focus() {}
    click() { this.events.click?.(); }
  }
  const html = fs.readFileSync(path.join(__dirname, "index.html"), "utf8");
  const elements = new Map([...html.matchAll(/ id="([^"]+)"/g)].map(([, id]) => [id, new Element()]));
  const get = id => elements.get(id);
  let downloaded;
  const document = {
    getElementById: get,
    createElement: () => new Element(),
    querySelectorAll: () => [],
  };
  const URL = { createObjectURL(blob) { downloaded = blob; return "blob:fixture"; } };
  vm.runInNewContext(fs.readFileSync(path.join(__dirname, "explorer.js"), "utf8"), {
    document, URL, Blob, setTimeout() {}, location: { protocol: "file:" },
    Option: function Option(text, value) { Object.assign(this, { text, value }); }
  });
  const tick = () => new Promise(resolve => setImmediate(resolve));
  const upload = async (id, value) => {
    const input = get(id);
    input.files = [{ text: async () => JSON.stringify(value) }];
    await input.events.change();
    await tick();
  };
  await upload("report", camus);
  assert.equal(get("decision-form").hidden, false);
  const first = get("edition").children[1].textContent;
  get("decision").value = "accepted";
  get("decision-note").value = "Matches the catalogue authority.";
  get("decision-form").events.submit({ preventDefault() {} });
  assert.equal(get("review-progress-bar").value, 1);
  get("next-pending").click();
  assert.notEqual(get("edition").children[1].textContent, first);
  get("export-decisions").click();
  const json = JSON.parse(await downloaded.text());
  assert.equal(json.decisions[0].record_id, first);
  const validShape = { ...camus, provenance: { ...camus.provenance, source: "fixture" } };
  await upload("report", validShape);
  await upload("import-decisions", json);
  assert.equal(get("review-progress-bar").value, 0);
  await upload("report", camus);
  assert.equal(get("review-progress-bar").value, 1);
  get("remove-decision").click();
  assert.equal(get("review-progress-bar").value, 0);
  await upload("import-decisions", json);
  assert.equal(get("review-progress-bar").value, 1);
});
