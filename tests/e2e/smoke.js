// Test dymny okna Artist na dowolnym systemie (Linux, Windows, macOS), bez serwera vizrs:
//   node tests/e2e/smoke.js ŚCIEŻKA-DO-PROGRAMU
// Okno startuje na pustym katalogu danych, strona łączy się z magazynem lokalnym, zapisuje scenę (show.json)
// i plik od okna (assets/), most odsyła wynik. Magazyn działa w osobnym procesie i zwalnia katalog po ostatnim oknie.
const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');
// okna w teście po polsku (lang.rs: VIZRS_LANG wygrywa z językiem systemu, a CI ma en-US); dziedziczą je procesy potomne
process.env.VIZRS_LANG = 'pl';

const APP = path.resolve(process.argv[2] || '');
if (!fs.existsSync(APP)) { console.error('brak programu: ' + APP); process.exit(2); }
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'vizrs-artist-smoke-'));
const data = path.join(tmp, 'data');
const env = { ...process.env, VIZRS_CONFIG: path.join(tmp, 'cfg'), XDG_STATE_HOME: path.join(tmp, 'state'), XDG_DATA_HOME: path.join(tmp, 'share'), LOCALAPPDATA: path.join(tmp, 'local'), VIZRS_STORE_IDLE: '2' };
const probe = path.join(tmp, 'probe.js'), out = path.join(tmp, 'out.json');
fs.writeFileSync(probe, `(async () => {
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const send = (m) => (window.__vizrsPost || window.ipc.postMessage)(m);
  for (let i = 0; i < 150 && document.querySelector('#conn')?.textContent !== 'połączono'; i++) await sleep(100);
  const r = { title: document.title, conn: document.querySelector('#conn')?.textContent, ua: navigator.userAgent };
  r.mode = (await (await fetch('/api/state')).json()).mode;
  window.__vizrsCmd('save'); await sleep(1000);
  const show = await (await fetch('/api/show')).json();
  r.scenes = show.scenes.length;
  r.native = await (await fetch('/api/native', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ scenes: show.scenes }) })).json();
  window.__vizrsFile.begin('kropka.png'); window.__vizrsFile.chunk(btoa('nie-obraz-ale-plik')); window.__vizrsFile.end();
  await sleep(1000);
  r.assets = (await (await fetch('/api/assets')).json()).map((a) => a.name);
  // „pójdzie natywnie?” (KN3): pigułka po zapisie – plik GIF przez Chromium, po zmianie na preset 3D (flip) natywnie
  const C = await import('/editor/core.js');
  const pill = async (re) => { for (let i = 0; i < 50 && !re.test(document.querySelector('#nativePill')?.textContent || ''); i++) await sleep(100); return document.querySelector('#nativePill')?.textContent; };
  C.scene.nodes.push({ id: 'ncgif', name: 'Logo GIF', type: 'image', props: { w: 300, h: 80, src: 'logo.gif' } });
  C.setDirty(true); await C.save(true);
  r.pillGif = await pill(/Chromium/);
  Object.assign(C.locate('ncgif').node, { type: 'rect', props: { w: 300, h: 80 }, motion: { in: { type: 'flip' } } }); C.setDirty(true); await C.save(true);
  r.pillFlip = await pill(/natywnie/);
  send('probe:' + JSON.stringify(r));
})();`);
const t0 = Date.now();
const p = spawnSync(APP, ['--data', data, '--probe', probe, '--probe-out', out], { env, encoding: 'utf8', timeout: 120000 });
const r = fs.existsSync(out) ? JSON.parse(fs.readFileSync(out, 'utf8')) : null;
let fail = 0;
const ok = (c, m, i) => { console.log((c ? 'PASS ' : 'FAIL ') + m + (c ? '' : ' → ' + JSON.stringify(i))); if (!c) fail++; };
ok(r && r.conn === 'połączono' && r.mode === 'local', 'strona z magazynu lokalnego, połączona', r || { status: p.status, signal: p.signal, stderr: (p.stderr || '').slice(-1500) });
ok(r && r.scenes === 1 && fs.existsSync(path.join(data, 'show.json')), 'zapis sceny do show.json', r);
ok(r && r.native?.total === 1 && typeof r.native.scenes?.[0]?.native === 'boolean' && typeof r.native.native === 'number' && r.native.fonts === 'window' && r.native.cg, '„pójdzie natywnie?” – POST /api/native dla sceny z show', r && r.native);
ok(r && r.pillGif === 'Chromium (1)' && r.pillFlip === 'natywnie', '„pójdzie natywnie?” – pigułka po zapisie: GIF → Chromium, preset 3D → natywnie', r && [r.pillGif, r.pillFlip]);
ok(r && r.assets?.includes('kropka.png') && fs.existsSync(path.join(data, 'assets', 'kropka.png')), 'plik od okna w assets/', r);
// magazyn (osobny proces) zwalnia katalog VIZRS_STORE_IDLE s po ostatnim oknie
const sleepSync = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
for (let i = 0; i < 100 && fs.existsSync(path.join(data, '.vizrs.lock')); i++) sleepSync(100);
ok(!fs.existsSync(path.join(data, '.vizrs.lock')), 'blokada katalogu zwolniona, gdy nie zostało żadne okno');
console.log(`czas do wyniku: ${Date.now() - t0} ms; silnik: ${r?.ua || '?'}`);
sleepSync(500); // proces magazynu kończy się po zwolnieniu blokady (Windows: pliki otwarte)
fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 });
process.exit(fail ? 1 : 0);
