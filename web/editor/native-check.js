// Artist – „Pójdzie natywnie?” (plan docs/plany/PLAN-kanal-natywny.md, S22 – KN3): czy kanał VizRS CG Playout narysuje
// scenę rendererem natywnym (vizrs-render), czy przez Chromium, i dlaczego. Sprawdza okno (POST /api/native, src/native.rs –
// vizrs_model::native z VizRS CG System, ta sama lista braków co `vizrs-render check`); tu tylko wynik w UI: znaczek
// na liście scen, pigułka na pasku stanu, okienko z powodami (klik – zaznacza element). Przeliczenie po otwarciu i zapisie
// sceny (wynik dotyczy wersji zapisanej), nie przy każdej zmianie. Wyłączenie: menu Widok (komenda `nativeCheck`).
// Obok – „ciągły ruch” (L5 z PLAN-lekkie-output w CG System): elementy, które ruszają się także wtedy, gdy grafika stoi
// na wizji; liczy je sama strona (`steadyMotion`).

import { html, setHtml } from '/dom.js';
import { ANIM_LABELS, BG_LABELS, LOOP_LABELS, textLabel } from '/motion.js';
import { $, confirmLeave, dirty, locate, openScene, renderSceneSel, scene, scenes } from './core.js';
import { select } from './tree.js';

const KEY = 'vizrs.nativeCheck';
let on = localStorage.getItem(KEY) !== '0';
/** Ostatni wynik całego show: { cg, fonts, native, total, scenes: [{ id, name, native, issues }] } albo null. */
let result = null;
let seq = 0;

const entry = (id) => result?.scenes.find((s) => s.id === id);

/** Wideo w elemencie „obraz” – ten sam warunek co w renderer.js. */
const VIDEO_RE = /\.(mp4|webm|mov)$/i;
const active = (type) => !!type && type !== 'none';

/**
 * Elementy w ciągłym ruchu w stanie ustalonym: miganie, pętla uwagi, efekt tła, ticker przewijany, wideo.
 * Zwraca [{ node, label, kind: 'blink'|'loop'|'bg'|'ticker'|'video', arg }] – element z kilkoma ruchami ma kilka pozycji.
 */
export function steadyMotion(sc) {
  const out = [];
  const walk = (nodes) => {
    for (const n of nodes || []) {
      const p = n.props || {}, add = (kind, arg = '') => out.push({ node: n.id, label: n.name || n.id, kind, arg });
      if (Number(p.blink) > 0 || n.anim?.blink?.some((k) => Number(k.v) > 0)) add('blink');
      if (active(n.motion?.loop?.type)) add('loop', n.motion.loop.type);
      if (active(n.motion?.bg)) add('bg', n.motion.bg);
      if (n.type === 'ticker' && (p.tickerMode || 'crawl') === 'crawl') add('ticker');
      if (n.type === 'image' && VIDEO_RE.test(p.src || '')) add('video', p.src);
      walk(n.children);
    }
  };
  walk(sc?.nodes);
  return out;
}

/** Dopisek do pozycji sceny na liście scen (`renderSceneSel`): sceny przez Chromium i sceny z ciągłym ruchem (↻). */
export function sceneMark(s) {
  if (!on) return '';
  const e = entry(s.id);
  return (e && !e.native ? `  ·  ▲ Chromium (${e.issues.length})` : '') + (steadyMotion(s).length ? '  ·  ↻' : '');
}

/** Przelicza wynik dla całego show (sceny zapisane) i odświeża znaczki; błąd albo starsze okno – znaczki znikają. */
export async function refreshNative() {
  const my = ++seq;
  if (!on) { result = null; return render(); }
  try {
    const r = await fetch('/api/native', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ scenes }) });
    if (my !== seq) return;
    result = r.ok ? await r.json() : null;
  } catch { if (my === seq) result = null; }
  render();
}

function render() {
  renderSceneSel();
  const el = $('#nativePill'); if (!el) return;
  const e = on && scene && entry(scene.id);
  el.hidden = !e;
  if (!e) return;
  el.className = 'pill ' + (e.native ? 'ok' : 'warn');
  const n = e.issues.length, moving = steadyMotion(scenes.find((s) => s.id === scene.id)).length > 0;
  // kropkę stanu daje .pill.ok / .pill.warn
  if (e.native) el.textContent = moving ? 'natywnie · ciągły ruch' : 'natywnie';
  else el.textContent = moving ? `Chromium (${n}) · ciągły ruch` : `Chromium (${n})`;
  el.title = e.native
    ? 'W kanale VizRS CG Playout scena pójdzie rendererem natywnym (bez przeglądarki). Klik – szczegóły'
    : 'W kanale VizRS CG Playout scena pójdzie przez Chromium (większe obciążenie). Klik – dlaczego';
}

/** Włącza / wyłącza znaczki (menu Widok). */
export function toggleNative() {
  on = !on;
  localStorage.setItem(KEY, on ? '1' : '0');
  refreshNative();
}

// powód jako wiersz: rodzaj (tekst stały – przekład) i nazwa (preset – etykieta z motion.js; plik i font – translate="no")
const PART_LABELS = { in: 'Ruch wejścia', out: 'Ruch wyjścia', textIn: 'Efekt tekstu na wejściu', textOut: 'Efekt tekstu na wyjściu', loop: 'Pętla uwagi', bg: 'Efekt tła' };
function reason(i) {
  switch (i.kind) {
    case 'motion': {
      const label = i.slot === 'in' || i.slot === 'out' ? ANIM_LABELS[i.arg] : i.slot === 'loop' ? LOOP_LABELS[i.arg] : i.slot === 'bg' ? BG_LABELS[i.arg] : textLabel(i.arg);
      return html`<span>${PART_LABELS[i.slot] || 'Ruch'}</span>: <b>${label || i.arg}</b>`;
    }
    case 'image': return html`<span>Obraz w formacie innym niż PNG, JPEG, WebP</span>: <b translate="no">${i.arg}</b>`;
    case 'ticker': return html`<span>Ticker w trybie</span> <b translate="no">${i.arg}</b>`;
    case 'font': return html`<span>Font spoza fontów kanału (Chromium pobrałby go z Google Fonts)</span>: <b translate="no">${i.arg}</b>`;
    default: return html`<b translate="no">${i.kind} ${i.arg}</b>`;
  }
}
const issueRow = (sid, i) => row(sid, i, reason(i));
// ciągły ruch: rodzaj i nazwa presetu albo pliku
function movement(i) {
  switch (i.kind) {
    case 'blink': return html`<span>Miganie</span>`;
    case 'loop': return html`<span>${PART_LABELS.loop}</span>: <b>${LOOP_LABELS[i.arg] || i.arg}</b>`;
    case 'bg': return html`<span>${PART_LABELS.bg}</span>: <b>${BG_LABELS[i.arg] || i.arg}</b>`;
    case 'ticker': return html`<span>Ticker przewijany</span>`;
    default: return html`<span>Wideo</span>: <b translate="no">${i.arg}</b>`;
  }
}
const row = (sid, i, text) => html`<div class="item nc-issue" role="button" tabindex="0" data-scene="${sid}" data-node="${i.node}"><span class="nc-node" translate="no">${i.label}</span><span>${text}</span></div>`;
// stałe teksty wstawek warunkowych (ekstraktor przekładów czyta tylko napisy najwyższego poziomu)
const NOTE = 'Kanał VizRS CG Playout (renderer: auto) rysuje scenę rendererem natywnym, gdy obsługuje on wszystko w scenie; inaczej przez Chromium – grafika wygląda tak samo, ale mocniej obciąża procesor serwera.';
const MOVE_NOTE = 'Te elementy ruszają się także wtedy, gdy grafika stoi na wizji, więc kanał rysuje każdą klatkę od nowa. Najwięcej kosztuje to przez Chromium. Scena bez ciągłego ruchu po wejściu prawie nie obciąża procesora.';
const FONTS_SERVER = 'fonty z serwera', FONTS_WINDOW = 'fonty pakietu';

/** Okienko z powodami: bieżąca scena i całe show (D4); klik w powód zaznacza element (inna scena – najpierw ją otwiera). */
export async function nativeDialog() {
  await refreshNative();
  if (!result) return;
  const cur = scene && entry(scene.id);
  const moves = steadyMotion(scenes.find((s) => s.id === scene?.id));
  const moving = scenes.filter((s) => steadyMotion(s).length).length;
  const others = result.scenes.filter((s) => !s.native && s.id !== scene?.id);
  const d = document.createElement('div');
  d.className = 'overlay';
  setHtml(d, html`<div class="dialog nc-dialog" role="dialog" aria-label="Pójdzie natywnie?">
    <h2>Pójdzie natywnie?</h2>
    <div class="note">${NOTE}</div>
    <div class="dim"><span>Według VizRS CG System</span> <span translate="no">${result.cg}</span> · <span>${result.fonts === 'server' ? FONTS_SERVER : FONTS_WINDOW}</span></div>
    ${dirty ? html`<div class="note err">Bieżąca scena ma niezapisane zmiany – wynik dotyczy wersji zapisanej.</div>` : ''}
    ${cur ? html`<div class="sec">Ta scena</div>
      ${cur.native ? html`<div class="dim">Natywnie – bez uwag.</div>` : html`<div class="list">${cur.issues.map((i) => issueRow(cur.id, i))}</div>`}` : ''}
    <div class="sec">Całe show: <span>${result.native}/${result.total}</span> scen natywnie</div>
    ${others.length
      ? html`<div class="list">${others.map((s) => html`<div class="nc-scene" translate="no">${s.name || s.id}</div>${s.issues.map((i) => issueRow(s.id, i))}`)}</div>`
      : html`<div class="dim">Pozostałe sceny – natywnie.</div>`}
    <div class="sec">Ciągły ruch: <span>${moving}/${scenes.length}</span> scen (na liście ↻)</div>
    ${moves.length
      ? html`<div class="note">${MOVE_NOTE}</div><div class="list nc-moves">${moves.map((i) => row(scene.id, i, movement(i)))}</div>`
      : html`<div class="dim">Ta scena po wejściu stoi – bez ciągłego ruchu.</div>`}
    <div class="row"><span class="grow"></span><button id="ncOk" class="acc">Zamknij</button></div>
  </div>`);
  document.body.appendChild(d);
  const close = () => { d.remove(); removeEventListener('keydown', esc, true); };
  const esc = (e) => { if (e.key === 'Escape') { e.stopPropagation(); close(); } };
  addEventListener('keydown', esc, true);
  d.addEventListener('mousedown', (e) => { if (e.target === d) close(); });
  d.querySelector('#ncOk').onclick = close;
  const pick = async (e) => {
    const b = e.target.closest('.nc-issue'); if (!b) return;
    close();
    const { scene: sid, node } = b.dataset;
    if (sid !== scene?.id) {
      const s = scenes.find((x) => x.id === sid);
      if (!s || !(await confirmLeave())) return;
      openScene(s);
    }
    if (locate(node)) select(node);
  };
  d.addEventListener('click', pick);
  d.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') pick(e); });
}

/** Pigułka na pasku stanu; wynik liczy openScene / save (core.js). */
export function init() {
  $('#nativePill').onclick = () => nativeDialog();
}
