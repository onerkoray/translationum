"use strict";

// Çeviri akışları: bulk profile summaries (translationum.coverage-summary/1)
// rendered as language rankings and decade trends. Pure helpers are
// exported for tests; the DOM part runs only in a browser.

const SUMMARY_SCHEMA = "translationum.coverage-summary/1";
const SOURCES = {
  bnf: { file: "data/bnf-livres-2025-summary.json", label: "BnF · Fransa ulusal bibliyografyası (kitaplar)" },
  dnb: { file: "data/dnb-20261013-summary.json", label: "DNB · Almanya Ulusal Kütüphanesi (tüm kayıtlar)" },
};

function validateSummary(data) {
  if (!data || data.schema !== SUMMARY_SCHEMA) throw new Error("Beklenen şema " + SUMMARY_SCHEMA);
  const t = data.coverage && data.coverage.translations;
  if (!t || typeof t.records !== "number") throw new Error("Özet çeviri dağılımı içermiyor");
  return data;
}

function ranked(map, n) {
  return Object.entries(map || {})
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
    .slice(0, n);
}

/** Decades with at least `min` coded translations, oldest first. */
function decades(t, min) {
  return Object.entries(t.by_decade || {})
    .filter(([, n]) => n >= min)
    .map(([d]) => d)
    .sort();
}

/** Share of `lang` among a decade's coded translations, 0–1. */
function share(t, decade, lang) {
  const all = (t.by_decade || {})[decade] || 0;
  const n = ((t.by_decade_original || {})[decade] || {})[lang] || 0;
  return all ? n / all : 0;
}

/** Coded translations among all dated records of a decade, 0–1 or null. */
function translationRate(t, decade) {
  const all = (t.catalogue_by_decade || {})[decade];
  return all ? ((t.by_decade || {})[decade] || 0) / all : null;
}

const LANGUAGES = {
  eng: "İngilizce", ger: "Almanca", fre: "Fransızca", jpn: "Japonca", ita: "İtalyanca", spa: "İspanyolca",
  rus: "Rusça", lat: "Latince", dut: "Felemenkçe", ara: "Arapça", grc: "Antik Yunanca", chi: "Çince",
  swe: "İsveççe", por: "Portekizce", kor: "Korece", heb: "İbranice", dan: "Danca", pol: "Lehçe",
  nor: "Norveççe", gre: "Yunanca", cze: "Çekçe", tur: "Türkçe", hun: "Macarca", fin: "Fince", rum: "Romence",
};

function languageName(code) {
  return LANGUAGES[code] ? `${LANGUAGES[code]} (${code})` : code;
}

function percent(x, digits = 1) {
  return x === null ? "–" : (x * 100).toLocaleString("tr-TR", { maximumFractionDigits: digits, minimumFractionDigits: digits }) + " %";
}

function number(n) {
  return n.toLocaleString("tr-TR");
}

const PALETTE = ["#125e48", "#c58024", "#6968bf", "#ac5d72", "#26836b", "#8799aa"];

/** SVG line chart: share of each language per decade. */
function trendSvg(t, langs, ds) {
  const w = 760, h = 300, left = 44, right = 12, top = 12, bottom = 34;
  const max = Math.max(0.05, ...ds.flatMap((d) => langs.map((l) => share(t, d, l))));
  const x = (i) => left + (ds.length === 1 ? 0 : (i * (w - left - right)) / (ds.length - 1));
  const y = (v) => top + (1 - v / max) * (h - top - bottom);
  let s = `<svg viewBox="0 0 ${w} ${h}" role="img" aria-label="Dillerin onyıllara göre payı">`;
  for (let k = 0; k <= 4; k++) {
    const v = (max * k) / 4;
    s += `<line x1="${left}" x2="${w - right}" y1="${y(v)}" y2="${y(v)}" stroke="var(--line)"/>`;
    s += `<text x="${left - 6}" y="${y(v) + 4}" text-anchor="end" font-size="11" fill="var(--muted)">${Math.round(v * 100)}%</text>`;
  }
  ds.forEach((d, i) => {
    s += `<text x="${x(i)}" y="${h - 12}" text-anchor="middle" font-size="11" fill="var(--muted)">${d.slice(0, 4)}</text>`;
  });
  langs.forEach((l, j) => {
    const pts = ds.map((d, i) => `${x(i).toFixed(1)},${y(share(t, d, l)).toFixed(1)}`).join(" ");
    s += `<polyline fill="none" stroke="${PALETTE[j % PALETTE.length]}" stroke-width="2.5" points="${pts}"/>`;
  });
  return s + "</svg>";
}

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
}

function render(root, data) {
  const t = data.coverage.translations;
  const all = data.coverage.all_records.records;
  const langs = ranked(t.by_original_language, 6).map(([l]) => l);
  const ds = decades(t, 100);
  const rows = ranked(t.by_original_language, 15)
    .map(([l, n]) => `<tr><td>${escapeHtml(languageName(l))}</td><td>${number(n)}</td><td>${percent(n / t.records)}</td></tr>`)
    .join("");
  const pairs = ranked(t.by_pair, 10)
    .map(([p, n]) => `<tr><td>${escapeHtml(p.split(">").map(languageName).join(" → "))}</td><td>${number(n)}</td></tr>`)
    .join("");
  const rates = ds
    .map((d) => `<tr><td>${d.slice(0, 4)}’ler</td><td>${number(t.by_decade[d])}</td><td>${percent(translationRate(t, d))}</td></tr>`)
    .join("");
  const legend = langs
    .map((l, j) => `<li><span style="background:${PALETTE[j % PALETTE.length]}"></span>${escapeHtml(languageName(l))}</li>`)
    .join("");
  root.innerHTML = `
    <div class="metrics">
      <div><strong>${number(all)}</strong><span>bibliyografik kayıt</span></div>
      <div><strong>${number(t.records)}</strong><span>kodlu çeviri (${percent(t.records / all)})</span></div>
      <div><strong>${percent(t.with_translator_role / t.records)}</strong><span>çevirmen rolü kodlu</span></div>
      <div><strong>${percent(t.with_intermediate_language / t.records, 2)}</strong><span>ara dil (aktarma çeviri)</span></div>
    </div>
    <h2>Kaynak dillerin payı, onyıllara göre</h2>
    <p class="subtle">Kodlu çeviriler içindeki pay. Yalnızca en az 100 kodlu çevirisi olan onyıllar.</p>
    ${trendSvg(t, langs, ds)}
    <ul class="distribution-legend">${legend}</ul>
    <div class="flow-tables">
      <section><h2>En çok çevrilen diller</h2><table><thead><tr><th>Kaynak dil</th><th>Kayıt</th><th>Pay</th></tr></thead><tbody>${rows}</tbody></table></section>
      <section><h2>Dil çiftleri</h2><table><thead><tr><th>Kaynak → hedef</th><th>Kayıt</th></tr></thead><tbody>${pairs}</tbody></table></section>
      <section><h2>Onyıl</h2><table><thead><tr><th>Onyıl</th><th>Kodlu çeviri</th><th>Tarihli kayıtlara oranı</th></tr></thead><tbody>${rates}</tbody></table>
      <p class="subtle">Oran değişimi yayıncılık kadar kataloglama uygulamasını da yansıtabilir.</p></section>
    </div>
    <p class="subtle">Kaynak dosyalar ve SHA-256 değerleri: <a href="https://github.com/onerkoray/translationum/tree/main/docs/quality/bulk">docs/quality/bulk</a>.
    Sayılar eserleri değil kayıtları (baskıları) sayar.</p>`;
}

if (typeof document !== "undefined") {
  const root = document.getElementById("flows");
  const status = document.getElementById("status");
  const load = async (key) => {
    const src = SOURCES[key];
    status.textContent = src.label + " yükleniyor…";
    try {
      const data = validateSummary(await (await fetch(src.file)).json());
      render(root, data);
      status.textContent = src.label;
    } catch (e) {
      status.textContent = "Özet yüklenemedi: " + e.message;
    }
    document.querySelectorAll("[data-source]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.source === key)));
  };
  document.querySelectorAll("[data-source]").forEach((b) => b.addEventListener("click", () => load(b.dataset.source)));
  load("bnf");
}

if (typeof module !== "undefined") {
  module.exports = { validateSummary, ranked, decades, share, translationRate, trendSvg, languageName, escapeHtml };
}
