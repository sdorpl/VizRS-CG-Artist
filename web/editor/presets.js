// Artist – biblioteka presetów animacji.

import * as MO from '/motion.js';
import { PROPS, TYPES, uid } from '/renderer.js';
import { confirmBox, promptBox } from '/native.js';
import { $, api, checkpoint, player, scene, selNode, t, toast, undo } from './core.js';
import { outStartOf, renderProps, renderTree } from './props.js';
import { renderTimeline } from './timeline.js';

// ------------------------------------------------------------ biblioteka presetów animacji
// Preset: `tracks` – klucze wejścia (czasy od pierwszego klucza, wstawiane od bieżącego czasu), `outTracks` – klucze wyjścia
// (czasy od ostatniego stop pointu, wstawiane od ostatniego stopu sceny docelowej), `motion` – ruch z zakładki Ruch (presety IN/OUT,
// efekty tekstu, pętla). Wyjście gra od ostatniego stopu (logika Viz), więc jego klucze nie mogą zależeć od długości trzymania
// grafiki w scenie źródłowej. Starsze presety (same `tracks`) wstawiają się jak dawniej.
export let animPresets = [];
async function loadPresets() { animPresets = await api('GET', '/api/animpresets').catch(() => []); }
async function savePresets() { animPresets = await api('PUT', '/api/animpresets', animPresets); }
const EPS = 1e-3;
const r3 = (v) => Math.round(v * 1000) / 1000;
/** Fazy ruchu przenoszone presetem (bez „po węźle” – to zależność od innego węzła tej sceny). */
const MO_KEYS = ['in', 'out', 'textIn', 'textOut', 'loop', 'origin', 'bg'];
const TEXT_KEYS = new Set(['textIn', 'textOut']);
/** Klucze ścieżek przesunięte tak, by najwcześniejszy był w 0 (`base` – stały początek, np. stop point). */
function relTracks(tracks, base) {
  const out = {}; let t0 = base ?? Infinity, t1 = -Infinity;
  if (base == null) for (const tr of Object.values(tracks)) t0 = Math.min(t0, tr[0].t);
  for (const [p, tr] of Object.entries(tracks)) { out[p] = tr.map((k) => ({ ...k, t: r3(k.t - t0) })); t1 = Math.max(t1, tr[tr.length - 1].t); }
  return { tracks: out, duration: Object.keys(out).length ? r3(t1 - t0) : 0 };
}
export function presetFromNode(n, name, outStart) {
  const inT = {}, outT = {};
  for (const [p, tr] of Object.entries(n.anim || {})) {
    if (!tr?.length) continue;
    if (!Number.isFinite(outStart)) { inT[p] = tr; continue; }
    // klucz dokładnie na stopie należy do obu faz: kończy wejście i zaczyna wyjście
    if (tr.some((k) => k.t < outStart - EPS)) inT[p] = tr.filter((k) => k.t <= outStart + EPS);
    if (tr.some((k) => k.t > outStart + EPS)) outT[p] = tr.filter((k) => k.t >= outStart - EPS);
  }
  const motion = {};
  for (const k of MO_KEYS) if (n.motion?.[k] != null) motion[k] = structuredClone(n.motion[k]);
  if (!Object.keys(inT).length && !Object.keys(outT).length && !Object.keys(motion).length) return null;
  const a = relTracks(inT);
  const pr = { id: uid('ap'), name, duration: a.duration, tracks: a.tracks };
  if (Object.keys(outT).length) { const b = relTracks(outT, outStart); pr.outTracks = b.tracks; pr.outDuration = b.duration; }
  if (Object.keys(motion).length) pr.motion = motion;
  return pr;
}
/** Wstawia klucze ścieżek od chwili `at`; usuwa dotychczasowe klucze węzła w zakresie każdej wstawianej ścieżki. */
function placeTracks(n, tracks, at) {
  let used = 0;
  for (const [p, tr] of Object.entries(tracks || {})) {
    if (!tr?.length || !PROPS[p]?.anim || !TYPES[n.type].props.includes(p)) continue;
    n.anim ||= {};
    const lo = at + tr[0].t - 1e-4, hi = at + tr[tr.length - 1].t + 1e-4;
    n.anim[p] = (n.anim[p] || []).filter((k) => k.t < lo || k.t > hi).concat(tr.map((k) => ({ ...k, t: r3(k.t + at) })));
    n.anim[p].sort((a, b) => a.t - b.t); used++;
  }
  return used;
}
/**
 * Stosuje preset do węzła `n` sceny `sc` od chwili `t0`. Wyjście (klucze i ruch OUT) trafia na ostatni stop sceny; bez stopu –
 * stop po wejściu. Scena wydłuża się, gdy wyjście się w niej nie mieści. Zwraca liczbę przeniesionych ścieżek i faz ruchu.
 */
export function applyPreset(n, pr, sc, t0) {
  let used = placeTracks(n, pr.tracks, t0);
  const txt = n.type === 'text' || n.type === 'clock';
  for (const [k, v] of Object.entries(pr.motion || {})) {
    if (TEXT_KEYS.has(k) && !txt) continue;
    (n.motion ||= {})[k] = structuredClone(v); used++;
  }
  const outKeys = Object.values(pr.outTracks || {}).some((tr) => tr?.length);
  const outLen = Math.max(outKeys ? +pr.outDuration || 0 : 0, n.motion ? MO.outLen(n.motion, n.props?.text) : 0);
  if (!outKeys && !(outLen > 0)) return used;
  const st = [...(sc.stops || [])].sort((a, b) => a - b);
  let stop = st.length ? st[st.length - 1] : null;
  if (stop == null) {
    const inE = Math.max(t0 + (+pr.duration || 0), n.motion ? MO.inEnd(n.motion, MO.sequenceShifts(sc.nodes).get(n.id) || 0, n.props?.text) : 0);
    stop = Math.round(Math.max(inE, 0.04) * 100) / 100;
    sc.stops = [stop];
  }
  if (outKeys) used += placeTracks(n, pr.outTracks, stop);
  if (+sc.duration < stop + outLen - EPS) sc.duration = Math.round((stop + outLen) * 100) / 100;
  return used;
}

/** Zdarzenia i stan początkowy; woła main.js, moduły w kolejności dawnego skryptu. */
export function init() {
  $('#props').addEventListener('click', async (e) => {
    const b = e.target.closest('[data-ap]'); if (!b) return;
    const n = selNode(); if (!n) return;
    const act = b.dataset.ap;
    try {
      if (act === 'save') {
        const name = await promptBox('Nazwa presetu animacji', n.name + ' – animacja', { title: 'Zapisz preset', ok: 'Zapisz' }); if (!name) return;
        const pr = presetFromNode(n, name, outStartOf());
        if (!pr) return toast('Węzeł nie ma kluczy ani ruchu', true);
        animPresets.push(pr); await savePresets(); renderProps(); toast(`Zapisano preset „${name}”`);
      } else {
        const sel = $('#apSel')?.value, pr = animPresets.find((x) => x.id === sel);
        if (act === 'apply') {
          if (!pr) return toast('Wybierz preset', true);
          checkpoint(); const used = applyPreset(n, pr, scene, t);
          if (!used) { undo.pop(); return toast('Ten węzeł nie ma właściwości z presetu', true); }
          $('#dur').value = scene.duration;
          player.setScene(scene); player.seek(t); renderTimeline(); renderTree(); renderProps(); toast(`Zastosowano preset „${pr.name}” od ${t.toFixed(2)}s`);
        } else if (act === 'del') {
          if (!pr || !(await confirmBox(`Preset „${pr.name}” zostanie usunięty.`, { title: 'Usunąć preset?', ok: 'Usuń' }))) return;
          animPresets = animPresets.filter((x) => x.id !== pr.id); await savePresets(); renderProps();
        } else if (act === 'export') {
          if (!pr) return toast('Wybierz preset', true);
          const a = document.createElement('a');
          a.href = URL.createObjectURL(new Blob([JSON.stringify(pr, null, 2)], { type: 'application/json' }));
          a.download = (pr.name || 'preset').replace(/[^\w.\-]+/g, '_') + '.animpreset.json'; a.click();
        } else if (act === 'import') {
          const fi = $('#fileIn'); fi.accept = '.json,application/json'; fi.value = '';
          fi.onchange = async () => {
            try { const x = JSON.parse(await fi.files[0].text()); if (!x || typeof x !== 'object' || !(x.tracks || x.outTracks || x.motion)) throw new Error('to nie jest preset animacji'); x.tracks ||= {}; x.duration = +x.duration || 0; x.id = uid('ap'); animPresets.push(x); await savePresets(); renderProps(); toast('Zaimportowano preset'); }
            catch (err) { toast('Import: ' + err.message, true); }
          };
          fi.click();
        }
      }
    } catch (err) { toast(err.message, true); }
  });
  loadPresets();
}
