"use strict";

const labels = {
  publication_title: "YayÄ±n baÅŸlÄ±ÄŸÄ±", uniform_title: "TekbiÃ§im baÅŸlÄ±k",
  uniform_title_language: "TekbiÃ§im baÅŸlÄ±k dili", work_authority_id: "Eser otorite baÅŸvurusu",
  authority_link_note: "BaÄŸlantÄ± notu", original_language: "Ã–zgÃ¼n dil",
  target_language: "KayÄ±t dili", translator_name_part: "Ã‡evirmen adÄ±",
  translator_role: "Ã‡evirmen rolÃ¼", name_authority_id: "KiÅŸi otorite baÅŸvurusu"
};
const languages = { fre: "FransÄ±zca", fra: "FransÄ±zca", ger: "Almanca", deu: "Almanca", tur: "TÃ¼rkÃ§e", eng: "Ä°ngilizce", spa: "Ä°spanyolca" };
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
    throw new Error("Beklenen Translationum eser inceleme raporu aÃ§Ä±lamadÄ±.");
  }
  for (const group of report.groups) {
    if (!isText(group?.authority?.value) || !Array.isArray(group.original_languages)
        || !group.original_languages.every(isText) || typeof group.conflicting_original_languages !== "boolean"
        || !Array.isArray(group.members) || group.members.length < 2) {
      throw new Error("Eser grubu geÃ§ersiz.");
    }
    for (const record of group.members) {
      if (!isText(record?.record_id) || typeof record.translation_candidate !== "boolean"
          || !Array.isArray(record.evidence) || !record.evidence.every(entry => isText(entry?.kind)
          && isText(entry?.value) && isText(entry?.tag)
          && Number.isSafeInteger(entry.field_ordinal) && entry.field_ordinal > 0
          && (entry.fixed_range === undefined || (Array.isArray(entry.fixed_range)
          && entry.fixed_range.length === 2 && entry.fixed_range.every(Number.isSafeInteger))))) {
        throw new Error("Katalog kaydÄ± veya kanÄ±t alanÄ± geÃ§ersiz.");
      }
    }
  }
  return report;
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
  return value.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase().replace(/Ä±/g, "i");
}

function matches(group, query) {
  const fields = [group.authority.value, ...group.members.flatMap(record => [
    record.record_id, ...values(record, "publication_title"), ...values(record, "uniform_title")
  ])];
  const text = searchable(fields.join(" "));
  return searchable(query).trim().split(/\s+/).every(word => text.includes(word));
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
  return values(record, "target_language").map(code => languages[code] ?? code).join(" Â· ") || "Dil kaydÄ± yok";
}

function setup() {
  const get = id => document.getElementById(id);
  const [input, status, workspace, query, results, groupList, work, edition, provenance, sourcePanel] =
    ["report", "status", "workspace", "query", "result-count", "groups", "work", "edition", "provenance", "source-panel"].map(get);
  let report;
  let selection;
  let generation = 0;

  function showRecord(record) {
    const rows = create("ul", undefined, "evidence");
    for (const observation of record.evidence) {
      const field = observation.subfield == null ? observation.tag : observation.tag + "$" + observation.subfield;
      const row = create("li");
      const position = [field, "alan " + observation.field_ordinal];
      if (observation.subfield_ordinal != null) position.push("alt alan " + observation.subfield_ordinal);
      if (observation.fixed_range) position.push("bayt aralÄ±ÄŸÄ± " + observation.fixed_range.join("â€“"));
      const location = create("div");
      location.append(create("strong", labels[observation.kind] ?? observation.kind), create("div", position.join(" Â· "), "subtle"));
      row.append(location, create("code", observation.value));
      rows.append(row);
    }
    edition.replaceChildren(create("h3", "Katalog kanÄ±tÄ±"), create("p", record.record_id, "subtle"), rows);
  }

  function showWork(group) {
    edition.replaceChildren();
    if (!group) {
      work.replaceChildren(create("h2", "Eser bulunamadÄ±"));
      return;
    }
    const buttons = create("div", undefined, "editions");
    group.members.forEach((record, index) => {
      const label = values(record, "publication_title")[0] ?? record.record_id;
      buttons.append(choice(label, recordLanguages(record), index === 0, selected => {
        for (const button of buttons.children) button.setAttribute("aria-pressed", String(button === selected));
        showRecord(record);
      }));
    });
    work.replaceChildren(create("p", "EÅŸleÅŸtirme Ã¶nerisi", "subtle"), create("h2", title(group)),
      definitionList([
        ["Otorite baÅŸvurusu", group.authority.value],
        ["Ã–zgÃ¼n dil", group.original_languages.map(code => languages[code] ?? code).join(" Â· ") || "KodlanmamÄ±ÅŸ"]
      ]));
    if (group.conflicting_original_languages) work.append(create("p", "Ã–zgÃ¼n dil kodlarÄ± Ã§eliÅŸiyor.", "flag"));
    work.append(create("h3", "BaskÄ± kayÄ±tlarÄ±"), buttons);
    showRecord(group.members[0]);
  }

  function search() {
    const groups = report.groups.filter(group => matches(group, query.value));
    if (!groups.includes(selection)) selection = groups[0];
    results.textContent = groups.length + " eser Ã¶nerisi";
    groupList.replaceChildren(...groups.map(group => choice(title(group), group.members.length + " katalog kaydÄ±", group === selection,
      selected => {
        selection = group;
        for (const button of groupList.children) button.setAttribute("aria-pressed", String(button === selected));
        showWork(group);
      })));
    showWork(selection);
  }

  function showSource(data) {
    const p = data.provenance;
    const url = sourceURL(p.source_url);
    const link = url ? create("a", "Katalog sorgusunu aÃ§") : create("span", "Sorgu adresi kaydedilmemiÅŸ");
    if (url) link.href = url;
    provenance.replaceChildren(definitionList([
      ["Katalog", p.source], ["AlÄ±nma tarihi", p.retrieved_on || "KaydedilmemiÅŸ"],
      ["Sorgu", link], ["Alan eÅŸlemesi", p.mapping_version], ["Kural", data.rule],
      ["XML SHA-256", create("code", p.input_sha256)],
      ["JSONL SHA-256", create("code", p.observation_export_sha256)]
    ]));
  }

  async function loadReport(read, activeExample) {
    const current = ++generation;
    status.textContent = "Rapor okunuyorâ€¦";
    workspace.hidden = true;
    try {
      const data = validateReport(await read());
      if (current !== generation) return;
      report = data;
      for (const button of examples) {
        button.setAttribute("aria-pressed", String(button === activeExample));
      }
      selection = undefined;
      query.value = "";
      sourcePanel.open = false;
      showSource(data);
      search();
      workspace.hidden = false;
      status.textContent = data.provenance.source + " Â· " + data.groups.length + " eser Ã¶nerisi"
        + (data.ambiguous_records.length ? " Â· " + data.ambiguous_records.length + " belirsiz kayÄ±t" : "");
    } catch (error) {
      if (current === generation) status.textContent = "Rapor aÃ§Ä±lamadÄ±. " + error.message;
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
if (typeof module !== "undefined") module.exports = { validateReport, title, matches, sourceURL };
