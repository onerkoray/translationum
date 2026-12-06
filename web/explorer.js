"use strict";

const labels = {
  publication_subtitle: "Alt başlık", responsibility_statement: "Sorumluluk bildirimi",
  material_designation: "Materyal veya içerik türü", catalogue_note: "Katalog notu",
  uniform_title_qualifier: "Başlık niteleyicisi",
  publication_title: "Yayın başlığı", uniform_title: "Tekbiçim başlık",
  uniform_title_language: "Tekbiçim başlık dili", work_authority_id: "Eser otorite başvurusu",
  authority_link_note: "Bağlantı notu", original_language: "Özgün dil",
  target_language: "Kayıt dili", translator_name_part: "Çevirmen adı",
  translator_role: "Çevirmen rolü", name_authority_id: "Kişi otorite başvurusu",
  creator_authority_id: "Yazar otorite başvurusu", original_title: "Özgün başlık", original_title_part: "Özgün başlık bölümü"
};
const languages = { fre: "Fransızca", fra: "Fransızca", ger: "Almanca", deu: "Almanca", tur: "Türkçe", eng: "İngilizce", spa: "İspanyolca" };
const shaPattern = /^[0-9a-f]{64}$/i;

function isText(value) {
  return typeof value === "string" && value.trim() !== "";
}

function validateReport(report) {
  const provenance = report?.provenance;
  if (report?.schema !== "translationum.work-review/1" || !isText(report.rule)
      || !isText(provenance?.source) || !isText(provenance.mapping_version)
      || !shaPattern.test(provenance.input_sha256) || !shaPattern.test(provenance.observation_export_sha256)
      || !Array.isArray(report.groups) || !Array.isArray(report.ambiguous_records)) {
    throw new Error("Beklenen Translationum eser inceleme raporu açılamadı.");
  }
  const recordIds = new Set();
  function uniqueRecord(record) {
    validateRecord(record);
    if (recordIds.has(record.record_id)) throw new Error("Raporda aynı kayıt kimliği tekrarlanıyor.");
    recordIds.add(record.record_id);
  }
  for (const group of report.groups) {
    if (!isText(group?.authority?.value) || !isText(group?.authority?.subfield) || !Array.isArray(group.original_languages)
        || !group.original_languages.every(isText) || typeof group.conflicting_original_languages !== "boolean"
        || !Array.isArray(group.members) || group.members.length < 2) {
      throw new Error("Eser grubu geçersiz.");
    }
    group.members.forEach(uniqueRecord);
  }
  report.ambiguous_records.forEach(uniqueRecord);
  return report;
}

function validateRecord(record) {
  if (!isText(record?.record_id) || typeof record.translation_candidate !== "boolean"
      || !Array.isArray(record.evidence) || !record.evidence.every(entry => isText(entry?.kind)
      && isText(entry?.value) && isText(entry?.tag)
      && Number.isSafeInteger(entry.field_ordinal) && entry.field_ordinal > 0
      && (entry.fixed_range === undefined || (Array.isArray(entry.fixed_range)
      && entry.fixed_range.length === 2 && entry.fixed_range.every(Number.isSafeInteger))))) {
    throw new Error("Katalog kaydı veya kanıt alanı geçersiz.");
  }
}

function values(record, kind) {
  return [...new Set(record.evidence.filter(entry => entry.kind === kind).map(entry => entry.value))];
}

function title(group) {
  return group.members.flatMap(record => values(record, "uniform_title"))[0]
    ?? group.members.flatMap(record => values(record, "publication_title"))[0]
    ?? group.authority.value;
}

function searchable(value) {
  return value.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase().replace(/ı/g, "i");
}

function recordMatches(record, query, authority = "") {
  const fields = [authority, record.record_id,
    ...values(record, "publication_title"), ...values(record, "uniform_title"),
    ...values(record, "publication_subtitle"), ...values(record, "responsibility_statement"),
    ...values(record, "uniform_title_qualifier"), ...values(record, "work_authority_id")];
  const text = searchable(fields.join(" "));
  return searchable(query).trim().split(/\s+/).every(word => text.includes(word));
}

function matchingRecord(group, query) {
  return group.members.find(record => recordMatches(record, query, group.authority.value));
}

function matches(group, query) {
  return matchingRecord(group, query) !== undefined;
}

function sourceURL(value) {
  try {
    const url = new URL(value);
    return url.protocol === "https:" && !url.username && !url.password ? url.href : null;
  } catch {
    return null;
  }
}

function create(tag, value, className) {
  const element = document.createElement(tag);
  if (value !== undefined) element.textContent = value;
  if (className) element.className = className;
  return element;
}

function definitionList(entries) {
  const list = create("dl");
  for (const [label, value] of entries) {
    const detail = create("dd");
    detail.append(value);
    list.append(create("dt", label), detail);
  }
  return list;
}

function choice(name, context, current, select) {
  const button = create("button");
  button.type = "button";
  button.append(create("strong", name), create("span", context));
  button.setAttribute("aria-pressed", String(current));
  button.addEventListener("click", () => select(button));
  return button;
}

function recordLanguages(record) {
  return values(record, "target_language").map(code => languages[code] ?? code).join(" · ") || "Dil kaydı yok";
}

const outcomes = [
  ["grouped_records", "Gruplanan", "grouped"],
  ["without_work_authority", "Eser otoritesi yok", "missing"],
  ["singleton_records", "Tekil otorite", "singleton"],
  ["ambiguous_authorities", "Belirsiz", "ambiguous"],
  ["without_record_id", "Kayıt kimliği yok", "missing-id"]
];

function reportStats(report) {
  const counts = report.counts;
  if (!counts || !Number.isSafeInteger(counts.records) || counts.records < 0
      || !outcomes.every(([key]) => Number.isSafeInteger(counts[key]) && counts[key] >= 0)
      || outcomes.reduce((sum, [key]) => sum + counts[key], 0) !== counts.records
      || counts.grouped_records !== report.groups.reduce((sum, group) => sum + group.members.length, 0)
      || counts.ambiguous_authorities !== report.ambiguous_records.length) {
    return null;
  }
  return counts;
}

const ledgerSchema = "translationum.editorial-decisions/1";

function reviewItems(report) {
  const items = new Map();
  for (const group of report.groups) {
    for (const record of group.members) {
      items.set(record.record_id, { record, group, authorities: [group.authority] });
    }
  }
  for (const record of report.ambiguous_records) {
    const authorities = [...new Map(record.evidence
      .filter(entry => entry.kind === "work_authority_id" && isText(entry.subfield))
      .map(({ subfield, value }) => [JSON.stringify([subfield, value]), { subfield, value }])).values()];
    items.set(record.record_id, { record, group: undefined, authorities });
  }
  return items;
}

function ledgerIdentity(report) {
  const p = report.provenance;
  return { source: p.source, rule: report.rule, mapping_version: p.mapping_version,
    input_sha256: p.input_sha256, observation_export_sha256: p.observation_export_sha256 };
}

function validateDecision(decision, item) {
  if (!item || !["accepted", "rejected", "deferred"].includes(decision?.status)
      || !isText(decision.reason) || decision.reason.length > 2000) {
    throw new Error("Karar, kayıt kimliği veya gerekçe geçersiz.");
  }
  const authority = decision.status === "accepted"
    ? item.authorities.find(entry => entry.subfield === decision.authority?.subfield
      && entry.value === decision.authority?.value)
    : null;
  if (decision.status === "accepted" ? !authority : decision.authority !== null) {
    throw new Error("Karar geçerli bir eser otoritesine bağlı değil.");
  }
  return { record_id: item.record.record_id, status: decision.status, authority, reason: decision.reason.trim() };
}

function readLedger(data, report, items) {
  if (data?.schema !== ledgerSchema || !Array.isArray(data.decisions)
      || Object.entries(ledgerIdentity(report)).some(([key, value]) => data.report?.[key] !== value)) {
    throw new Error("Karar dosyası bu katalog raporuna ait değil.");
  }
  const decisions = new Map();
  for (const row of data.decisions) {
    const decision = validateDecision(row, items.get(row?.record_id));
    if (decisions.has(decision.record_id)) throw new Error("Karar dosyasında kayıt tekrarı var.");
    decisions.set(decision.record_id, decision);
  }
  return decisions;
}

function setup() {
  const get = id => document.getElementById(id);
  const [input, status, workspace, query, results, groupList, work, edition, provenance, sourcePanel] =
    ["report", "status", "workspace", "query", "result-count", "groups", "work", "edition", "provenance", "source-panel"].map(get);
  const reviewPanel = get("review-panel");
  const reviewList = get("review-records");
  let report;
  let selection;
  let generation = 0;

  const analytics = get("analytics");
  const metrics = get("metrics");
  const distribution = get("distribution-bar");
  const legend = get("distribution-legend");
  const formatNumber = new Intl.NumberFormat("tr-TR");
  const formatPercent = new Intl.NumberFormat("tr-TR", { style: "percent", maximumFractionDigits: 1 });

  const form = get("decision-form");
  const verdict = get("decision");
  const authority = get("decision-authority");
  const authorityLabel = get("authority-label");
  const note = get("decision-note");
  const remove = get("remove-decision");
  const progress = get("review-progress");
  const progressBar = get("review-progress-bar");
  const ledgerStatus = get("ledger-status");
  const next = get("next-pending");
  const exportButton = get("export-decisions");
  const importInput = get("import-decisions");
  let items = new Map();
  let decisions = new Map();
  const sessions = new Map();
  let activeItem;
  let preferredRecord;

  function showProgress() {
    const resolved = [...decisions.values()].filter(row => row.status !== "deferred").length;
    progress.textContent = `${resolved} / ${items.size} kayıt karara bağlandı`
      + (decisions.size > resolved ? ` · ${decisions.size - resolved} ertelendi` : "");
    progressBar.max = items.size || 1;
    progressBar.value = resolved;
    next.disabled = resolved === items.size;
    exportButton.disabled = decisions.size === 0;
  }

  function showAuthority() {
    const choose = activeItem?.authorities.length > 1 && verdict.value === "accepted";
    authority.hidden = authorityLabel.hidden = !choose;
    authority.required = Boolean(choose);
  }

  function showDecision(record) {
    activeItem = items.get(record.record_id);
    const saved = decisions.get(record.record_id);
    form.hidden = !activeItem;
    verdict.value = saved?.status ?? "";
    note.value = saved?.reason ?? "";
    remove.hidden = !saved;
    authority.replaceChildren(new Option("Otorite seçin", ""), ...activeItem.authorities
      .map((entry, index) => new Option(`$${entry.subfield} · ${entry.value}`, String(index))));
    authority.value = saved?.authority
      ? String(activeItem.authorities.findIndex(entry => entry.value === saved.authority.value
        && entry.subfield === saved.authority.subfield)) : "";
    showAuthority();
  }

  function saveDecision(event) {
    event.preventDefault();
    try {
      const picked = activeItem.authorities.length === 1 ? activeItem.authorities[0]
        : (authority.value === "" ? undefined : activeItem.authorities[Number(authority.value)]);
      const decision = validateDecision({ status: verdict.value, reason: note.value,
        authority: verdict.value === "accepted" ? picked : null }, activeItem);
      decisions.set(decision.record_id, decision);
      showProgress();
      showDecision(activeItem.record);
      ledgerStatus.textContent = "Karar kaydedildi. Oturumu saklamak için karar dosyasını indirin.";
    } catch (error) {
      ledgerStatus.textContent = error.message;
    }
  }

  verdict.addEventListener("change", showAuthority);
  form.addEventListener("submit", saveDecision);
  remove.addEventListener("click", () => {
    if (!activeItem) return;
    decisions.delete(activeItem.record.record_id);
    showProgress();
    showDecision(activeItem.record);
    ledgerStatus.textContent = "Karar kaldırıldı.";
  });
  next.addEventListener("click", () => {
    const queue = [...items.values()];
    const position = queue.indexOf(activeItem) + 1;
    const item = [...queue.slice(position), ...queue.slice(0, position)]
      .find(entry => !decisions.has(entry.record.record_id)
        || decisions.get(entry.record.record_id).status === "deferred");
    if (!item) return;
    query.value = "";
    selection = item.group ?? item.record;
    preferredRecord = item.record;
    search();
    verdict.focus();
  });
  exportButton.addEventListener("click", () => {
    const rows = [...items.keys()].flatMap(id => decisions.has(id) ? [decisions.get(id)] : []);
    const json = JSON.stringify({ schema: ledgerSchema, report: ledgerIdentity(report), decisions: rows }, null, 2);
    const url = URL.createObjectURL(new Blob([json + "\n"], { type: "application/json" }));
    const link = create("a");
    link.href = url;
    link.download = "translationum-decisions.json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  });
  importInput.addEventListener("change", async () => {
    const file = importInput.files[0];
    importInput.value = "";
    const current = generation;
    if (!file || !report) return;
    try {
      const loaded = JSON.parse(await file.text());
      if (current !== generation) return;
      const incoming = readLedger(loaded, report, items);
      // Existing decisions take precedence so an older file cannot overwrite edits.
      for (const [id, decision] of incoming) {
        if (!decisions.has(id)) decisions.set(id, decision);
      }
      showProgress();
      if (activeItem) showDecision(activeItem.record);
      ledgerStatus.textContent = "Dosya açıldı. Bu oturumdaki mevcut kararlar korundu.";
    } catch (error) {
      if (current === generation) ledgerStatus.textContent = error.message;
    }
  });

  function showAnalytics(data) {
    const counts = reportStats(data);
    analytics.hidden = !counts;
    if (!counts) return;
    const coverage = counts.records ? formatPercent.format(counts.grouped_records / counts.records) : "—";
    const cards = [
      ["Taranan kayıt", formatNumber.format(counts.records)],
      ["Eser önerisi", formatNumber.format(data.groups.length)],
      ["Gruplama kapsamı", coverage],
      ["Editör incelemesi", formatNumber.format(counts.ambiguous_authorities)]
    ];
    metrics.replaceChildren(...cards.map(([label, value]) => {
      const card = create("div", undefined, "metric");
      card.append(create("span", label), create("strong", value));
      return card;
    }));
    distribution.replaceChildren();
    legend.replaceChildren();
    for (const [key, label, theme] of outcomes) {
      if (counts[key] > 0) {
        const segment = create("span", undefined, theme);
        segment.style.flexGrow = String(counts[key]);
        distribution.append(segment);
      }
      const item = create("li");
      item.append(create("span", undefined, "swatch " + theme), create("span", label),
        create("strong", formatNumber.format(counts[key])));
      legend.append(item);
    }
    distribution.hidden = counts.records === 0;
  }

  function showRecord(record) {
    const rows = create("ul", undefined, "evidence");
    for (const observation of record.evidence) {
      const field = observation.subfield == null ? observation.tag : observation.tag + "$" + observation.subfield;
      const row = create("li");
      const position = [field, "alan " + observation.field_ordinal];
      if (observation.subfield_ordinal != null) position.push("alt alan " + observation.subfield_ordinal);
      if (observation.fixed_range) position.push("bayt aralığı " + observation.fixed_range.join("–"));
      const location = create("div");
      location.append(create("strong", labels[observation.kind] ?? observation.kind), create("div", position.join(" · "), "subtle"));
      row.append(location, create("code", observation.value));
      rows.append(row);
    }
    edition.replaceChildren(create("h3", "Katalog kanıtı"), create("p", record.record_id, "subtle"), rows);
    showDecision(record);
  }

  function showWork(group) {
    edition.replaceChildren();
    form.hidden = true;
    activeItem = undefined;
    if (!group) {
      work.replaceChildren(create("h2", "Eser bulunamadı"));
      return;
    }
    const buttons = create("div", undefined, "editions");
    const initialRecord = group.members.includes(preferredRecord) ? preferredRecord
      : matchingRecord(group, query.value) ?? group.members[0];
    preferredRecord = undefined;
    group.members.forEach(record => {
      const label = values(record, "publication_title")[0] ?? record.record_id;
      const context = [...values(record, "material_designation"), recordLanguages(record)].join(" · ");
      buttons.append(choice(label, context, record === initialRecord, selected => {
        for (const button of buttons.children) button.setAttribute("aria-pressed", String(button === selected));
        showRecord(record);
      }));
    });
    work.replaceChildren(create("p", "Eşleştirme önerisi", "subtle"), create("h2", title(group)),
      definitionList([
        ["Otorite başvurusu", group.authority.value],
        ["Özgün dil", group.original_languages.map(code => languages[code] ?? code).join(" · ") || "Kodlanmamış"]
      ]));
    if (group.conflicting_original_languages) work.append(create("p", "Özgün dil kodları çelişiyor.", "flag"));
    work.append(create("h3", "Baskı kayıtları"), buttons);
    showRecord(initialRecord);
  }

  function showSelection() {
    if (!selection || selection.members) {
      showWork(selection);
      return;
    }
    const name = values(selection, "publication_title")[0] ?? selection.record_id;
    work.replaceChildren(create("p", "Birden fazla eser otoritesine bağlı kayıt", "flag"),
      create("h2", name));
    showRecord(selection);
  }

  function select(item, button) {
    selection = item;
    for (const list of [groupList, reviewList]) {
      for (const option of list.children) option.setAttribute("aria-pressed", String(option === button));
    }
    showSelection();
  }

  function search() {
    const groups = report.groups.filter(group => matches(group, query.value));
    const reviewRecords = report.ambiguous_records.filter(record => recordMatches(record, query.value));
    if (!groups.includes(selection) && !reviewRecords.includes(selection)) {
      selection = groups[0] ?? reviewRecords[0];
    }
    results.textContent = groups.length + " eser önerisi"
      + (report.ambiguous_records.length ? " · " + reviewRecords.length + " belirsiz kayıt" : "");
    groupList.replaceChildren(...groups.map(group => choice(title(group),
      group.members.length + " kayıt · " + group.authority.value, group === selection,
      button => select(group, button))));
    reviewList.replaceChildren(...reviewRecords.map(record => choice(
      values(record, "publication_title")[0] ?? record.record_id, record.record_id, record === selection,
      button => select(record, button))));
    reviewPanel.hidden = reviewRecords.length === 0;
    showSelection();
  }

  function showSource(data) {
    const p = data.provenance;
    const url = sourceURL(p.source_url);
    const link = url ? create("a", "Katalog sorgusunu aç") : create("span", "Sorgu adresi kaydedilmemiş");
    if (url) link.href = url;
    provenance.replaceChildren(definitionList([
      ["Katalog", p.source], ["Alınma tarihi", p.retrieved_on || "Kaydedilmemiş"],
      ["Sorgu", link], ["Alan eşlemesi", p.mapping_version], ["Kural", data.rule],
      ["XML SHA-256", create("code", p.input_sha256)],
      ["JSONL SHA-256", create("code", p.observation_export_sha256)]
    ]));
  }

  async function loadReport(read, activeExample) {
    const current = ++generation;
    status.textContent = "Rapor okunuyor…";
    workspace.hidden = true;
    analytics.hidden = true;
    try {
      const data = validateReport(await read());
      if (current !== generation) return;
      report = data;
      items = reviewItems(data);
      const sessionKey = JSON.stringify(ledgerIdentity(data));
      if (!sessions.has(sessionKey)) sessions.set(sessionKey, new Map());
      decisions = sessions.get(sessionKey);
      ledgerStatus.textContent = "";
      preferredRecord = undefined;
      showProgress();
      for (const button of examples) {
        button.setAttribute("aria-pressed", String(button === activeExample));
      }
      selection = undefined;
      query.value = "";
      sourcePanel.open = false;
      showSource(data);
      showAnalytics(data);
      search();
      workspace.hidden = false;
      status.textContent = data.provenance.source + " · " + data.groups.length + " eser önerisi"
        + (data.ambiguous_records.length ? " · " + data.ambiguous_records.length + " belirsiz kayıt" : "");
    } catch (error) {
      if (current === generation) status.textContent = "Rapor açılamadı. " + error.message;
    }
  }

  input.addEventListener("change", () => {
    const file = input.files[0];
    if (file) loadReport(async () => JSON.parse(await file.text()));
  });

  const examples = [...document.querySelectorAll("[data-example]")];
  const bundledExamples = get("bundled-examples");
  if (bundledExamples || location.protocol === "https:" || location.protocol === "http:") {
    document.querySelector(".examples").hidden = false;
    for (const button of examples) {
      button.addEventListener("click", () => {
        input.value = "";
        loadReport(async () => {
          const name = button.dataset.example;
          if (bundledExamples) return JSON.parse(bundledExamples.textContent)[name];
          const response = await fetch("examples/bnf-" + name + ".json");
          if (!response.ok) throw new Error("Örnek rapor indirilemedi.");
          return response.json();
        }, button);
      });
    }
    examples[0].click();
  }

  query.addEventListener("input", () => { if (report) search(); });
}

if (typeof document !== "undefined") setup();
if (typeof module !== "undefined") module.exports = { validateReport, title, matches, sourceURL, reportStats, reviewItems, ledgerIdentity, readLedger };
