// E2E edytora scen w Chromium (Playwright): drzewo, panel właściwości, oś czasu, pola kontrolne, kanwa, cofanie, zapis.
//   node tests/e2e/editor.js [ścieżka-do-vizrs]
// Strona `web/artist.html` z tego repo działa na serwerze VizRS CG System (`vizrs --web web`, to samo API co magazyn okna);
// `native.css` (plik tylko tego repo) podaje test. Wynik sprawdzany przez `/api/show` po zapisie. Dane: katalog tymczasowy.
// Pilnuje zachowania edytora przy podziale `artist.html` na moduły (plan refaktoryzacji pakietu, A1).
const { spawn } = require('child_process');
const fs = require('fs');
const net = require('net');
const os = require('os');
const path = require('path');

function loadPlaywright() {
  for (const d of [process.env.PLAYWRIGHT_DIR].filter(Boolean)) { try { return require(require.resolve('playwright', { paths: [d] })); } catch { /* dalej */ } }
  return require('playwright');
}
const ROOT = path.join(__dirname, '../..');
const WEB = path.join(ROOT, 'web');
const BIN = path.resolve(process.argv[2] || process.env.VIZRS_BIN || path.join(ROOT, '../VizRS CG System/source/target/release/vizrs'));
let failures = 0;
const ok = (cond, msg, info) => { console.log((cond ? 'PASS ' : 'FAIL ') + msg + (!cond && info !== undefined ? ' → ' + JSON.stringify(info) : '')); if (!cond) failures++; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const freePort = () => new Promise((res, rej) => { const s = net.createServer(); s.once('error', rej); s.listen(0, '127.0.0.1', () => { const { port } = s.address(); s.close(() => res(port)); }); });
const findNode = (nodes, id) => { for (const n of nodes || []) { if (n.id === id) return n; const c = findNode(n.children, id); if (c) return c; } return null; };

(async () => {
  if (!fs.existsSync(BIN)) { console.error('brak vizrs: ' + BIN); process.exit(2); }
  const data = fs.mkdtempSync(path.join(os.tmpdir(), 'vizrs-artist-editor-'));
  const port = await freePort();
  const srv = spawn(BIN, ['serve', '--port', String(port), '--tcp', '0', '--data', data, '--web', WEB], { stdio: 'ignore' });
  const B = `http://127.0.0.1:${port}`;
  for (let i = 0; i < 50; i++) { try { await fetch(B + '/health'); break; } catch { await sleep(100); } }
  const api = (p) => fetch(B + p).then((r) => r.json());
  const { chromium } = loadPlaywright();
  const browser = await chromium.launch();
  // testy sprawdzają polskie napisy: przeglądarka po polsku (i18n.js wybiera język z przeglądarki, a CI ma en-US)
  for (const k of ['newContext', 'newPage']) { const f = browser[k].bind(browser); browser[k] = (o = {}) => f({ locale: 'pl-PL', ...o }); }
  const errs = [];
  try {
    if (srv.exitCode !== null) throw new Error('vizrs nie wystartował');
    const p = await browser.newPage({ viewport: { width: 1600, height: 950 } });
    p.on('pageerror', (e) => errs.push(e.message));
    p.on('dialog', (d) => d.accept(d.type() === 'prompt' ? d.defaultValue() : undefined));
    // okna strony zamiast okienek przeglądarki – pytania pakietu (dialogs.js) i pole tekstowe (native.js promptBox):
    // pole – window.__promptAnswer (null = wartość domyślna), potem przycisk główny (albo odpowiedź z window.__answers)
    await p.addInitScript(() => {
      new MutationObserver(() => {
        const back = document.querySelector('.dlg-back:not([data-e2e]), .nd-back:not([data-e2e])');
        if (!back) return;
        back.dataset.e2e = '1';
        setTimeout(() => {
          const inp = back.querySelector('.dlg-input, .nd-in');
          if (inp && window.__promptAnswer != null) { inp.value = window.__promptAnswer; inp.dispatchEvent(new Event('input', { bubbles: true })); }
          // pytanie tak/nie: kolejka odpowiedzi window.__answers (domyślnie tak), treści pytań w window.__asks
          let yes = true;
          if (!inp && Array.isArray(window.__answers)) { window.__asks?.push(back.querySelector('.dlg-text')?.textContent || ''); yes = window.__answers.shift() ?? true; }
          const main = back.querySelector('.dlg-btns button.acc, .nd-b button.acc') || [...back.querySelectorAll('.dlg-btns button')].pop();
          (yes ? main : back.querySelector('.dlg-btns button:not(.acc)') || main).click();
        }, 30);
      }).observe(document, { childList: true, subtree: true });
    });
    const setAnswer = (v) => p.evaluate((x) => { window.__promptAnswer = x; }, v ?? null);
    await p.route('**/native.css', (r) => r.fulfill({ contentType: 'text/css', body: fs.readFileSync(path.join(WEB, 'native.css'), 'utf8') }));
    // moduły edytora (`web/editor/`) – serwer `vizrs` ich nie zna, w oknie podaje je binarka
    await p.route('**/editor/*.js', (r) => r.fulfill({ contentType: 'text/javascript', body: fs.readFileSync(path.join(WEB, 'editor', path.basename(new URL(r.request().url()).pathname)), 'utf8') }));
    await p.goto(B + '/artist');
    await p.waitForFunction(() => document.querySelector('#conn')?.textContent === 'połączono', null, { timeout: 10000 });
    await sleep(500);

    // ---- start: lista scen, drzewo pierwszej sceny
    const sceneId = await p.inputValue('#sceneSel');
    const scene0 = (await api('/api/show')).scenes.find((s) => s.id === sceneId);
    ok(scene0 && (await p.locator('#sceneSel option').count()) >= 2, 'lista scen z serwera', sceneId);
    const items = () => p.locator('#tree .item[data-id]');
    const n0 = await items().count();
    ok(n0 >= 2 && (await p.textContent('#tree .item[data-id=""]')).includes(scene0.name), 'drzewo: scena i jej elementy', n0);
    ok((await p.textContent('#propsTitle')) === 'Scena', 'bez zaznaczenia: właściwości sceny');
    ok((await p.$$eval('#stage, #refsU, #refsO', (a) => a.map((e) => e.getAttribute('translate')))).join() === 'no,no,no', 'kanwa i sceny odniesienia poza słownikiem interfejsu (translate="no")');

    // ---- drzewo: zaznaczenie
    const firstId = await items().nth(1).getAttribute('data-id');
    await items().nth(1).click();
    ok((await p.textContent('#propsTitle')).startsWith('Właściwości'), 'klik w drzewie zaznacza element (panel właściwości)', await p.textContent('#propsTitle'));
    ok(await p.locator(`#tree .item.sel[data-id="${firstId}"]`).count() === 1, 'zaznaczony wiersz drzewa');

    // ---- dodanie elementu tekstowego
    await items().first().click(); // scena: nowy element na najwyższym poziomie
    await p.selectOption('#addSel', 'text');
    ok(await items().count() === n0 + 1, 'Dodaj… → tekst: nowy wiersz drzewa', await items().count());
    const newId = await p.getAttribute('#tree .item.sel[data-id]', 'data-id');
    ok(newId && newId !== firstId, 'nowy element zaznaczony', newId);

    // ---- panel właściwości: X, Y i tekst
    const setP = async (prop, v) => { const el = p.locator(`#props [data-p="${prop}"]`).first(); await el.fill(String(v)); await el.dispatchEvent('change'); await el.dispatchEvent('input'); };
    await setP('x', 123); await setP('y', 77);
    await setP('text', 'Ala ma kota');
    await sleep(200);
    const nodeEl = p.locator(`#stage [data-id="${newId}"]`);
    ok((await nodeEl.count()) === 1 && (await nodeEl.textContent()).includes('Ala ma kota'), 'kanwa rysuje nowy element z tekstem z panelu');

    // ---- pole kontrolne
    await setAnswer('tytul');
    await p.locator('#props [data-field="text"]').first().click();
    await sleep(200);
    await setAnswer(undefined);
    ok((await p.textContent(`#tree .item[data-id="${newId}"]`)).includes('tytul'), 'pole kontrolne „tytul” widoczne w drzewie', await p.textContent(`#tree .item[data-id="${newId}"]`));

    // ---- klucze animacji: dwa klucze właściwości X w różnym czasie (scena otwiera się w pierwszym stop poincie – czas 0 jawnie)
    await p.fill('#tc', '0'); await p.locator('#tc').dispatchEvent('change');
    await p.locator('#props [data-key="x"]').first().click();
    await p.fill('#tc', '0.5'); await p.locator('#tc').dispatchEvent('change');
    await setP('x', 300);
    await sleep(150);
    ok((await p.locator(`#tl .tl-area[data-row="${newId}|x"]`).count()) === 1, 'oś czasu: ścieżka klucza X elementu');

    // ---- długość sceny i stop point
    await p.fill('#dur', '2'); await p.locator('#dur').dispatchEvent('change');
    await p.fill('#tc', '1'); await p.locator('#tc').dispatchEvent('change');
    const noStops = await p.evaluate(async () => { const C = await import('/editor/core.js'), T = await import('/editor/timeline.js'); const old = C.scene.stops; C.scene.stops = []; T.renderTimeline(); const v = !document.querySelector('#stopWarn').hidden; C.scene.stops = old; T.renderTimeline(); return v; });
    ok(noStops, 'oś czasu: alert braku stop pointu przy animacji (OUT nie zagra)');
    await p.click('#addStop');
    ok(!(await p.isVisible('#stopWarn')), 'oś czasu: alert znika po dodaniu stop pointu przed końcem sceny');

    // ---- kolejność w drzewie, usunięcie i cofnięcie
    await p.click(`#tree .item[data-id="${newId}"]`);
    const order = async () => (await items().evaluateAll((els) => els.map((e) => e.dataset.id))).slice(1);
    const before = await order();
    await p.click('#tUp');
    const afterUp = await order();
    ok(afterUp.indexOf(newId) === before.indexOf(newId) - 1, 'W górę przesuwa element w drzewie', [before, afterUp]);
    await p.click('#tDown');
    ok(JSON.stringify(await order()) === JSON.stringify(before), 'W dół przywraca kolejność');
    await p.click('#tDel');
    ok(!(await order()).includes(newId), 'Usuń usuwa element');
    await p.click('#bUndo');
    ok((await order()).includes(newId), 'Cofnij przywraca element');
    await p.click('#bRedo');
    ok(!(await order()).includes(newId), 'Ponów usuwa go znowu');
    await p.click('#bUndo');

    // ---- kanwa: przeciągnięcie elementu
    await p.click(`#tree .item[data-id="${newId}"]`);
    await p.fill('#tc', '0'); await p.locator('#tc').dispatchEvent('change');
    const box = await nodeEl.boundingBox();
    await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await p.mouse.down();
    await p.mouse.move(box.x + box.width / 2 + 40, box.y + box.height / 2 + 30, { steps: 6 });
    await p.mouse.up();
    await sleep(200);

    // ---- zapis i wynik na serwerze
    await p.click('#bSave');
    await sleep(800);
    const saved = (await api('/api/show')).scenes.find((s) => s.id === sceneId);
    const n = findNode(saved?.nodes, newId);
    ok(n && n.type === 'text' && n.props.text === 'Ala ma kota', 'zapis: nowy element tekstowy w show', n);
    ok(n?.fields?.text === 'tytul', 'zapis: pole kontrolne', n?.fields);
    ok(n?.anim?.x?.length === 2 && n.anim.x.some((k) => Math.abs(k.t - 0.5) < 1e-6 && k.v === 300), 'zapis: dwa klucze X (0,5 s → 300)', n?.anim?.x);
    ok(n && Math.abs(n.anim.x.find((k) => k.t === 0)?.v - 123) > 5 && n.props.y !== 77, 'zapis: przeciągnięcie na kanwie zmienia położenie (klucz X w 0 s i Y)', { x: n?.anim?.x, y: n?.props?.y });
    ok(saved.duration === 2 && saved.stops.includes(1), 'zapis: długość 2 s i stop point w 1 s', { d: saved.duration, s: saved.stops });
    ok(JSON.stringify(saved.nodes.map((x) => x.id)) === JSON.stringify(before), 'zapis: kolejność elementów po cofnięciu', saved.nodes.map((x) => x.id));
    ok(!(await p.locator('#bSave.dirty').count()), 'po zapisie brak niezapisanych zmian');

    // ---- inna scena i powrót
    const other = await p.locator('#sceneSel option').nth(1).getAttribute('value');
    await p.selectOption('#sceneSel', other === sceneId ? await p.locator('#sceneSel option').nth(0).getAttribute('value') : other);
    await sleep(300);
    await p.selectOption('#sceneSel', sceneId);
    await sleep(300);
    ok((await p.locator(`#tree .item[data-id="${newId}"]`).count()) === 1, 'przełączenie sceny i powrót: element zostaje');

    // ---- zakładki panelu właściwości
    await p.click(`#tree .item[data-id="${newId}"]`);
    for (const tab of ['ruch', 'dane', 'wl']) {
      await p.click(`[data-ptab="${tab}"]`);
      ok(await p.locator(`[data-ptab="${tab}"].on`).count() === 1 && (await p.locator('#props').innerText()).trim().length > 0, `zakładka panelu „${tab}”`);
    }

    // ---- grupowanie dwóch elementów i rozgrupowanie
    await p.click(`#tree .item[data-id="${newId}"]`);
    await p.click(`#tree .item[data-id="${firstId}"]`, { modifiers: ['Control'] });
    const nTop = (await order()).length;
    await p.click('#tGrp');
    const grp = await p.getAttribute('#tree .item.sel[data-id]', 'data-id');
    ok((await order()).length === nTop + 1 && grp && ![newId, firstId].includes(grp), 'Grupuj: nowa grupa z zaznaczonych', { grp, n: (await order()).length });
    await p.click('#tUngrp');
    ok(!(await order()).includes(grp) && (await order()).includes(newId), 'Rozgrupuj: elementy wracają na poziom sceny');

    // ---- właściwości sceny: wariant i powiązanie (dock)
    await items().first().click();
    await setAnswer(undefined);
    await p.click('#addVar'); // domyślnie: styl = info, pilne
    await sleep(200);
    await p.click('#dkAdd');
    await sleep(200);
    ok(await p.locator('#props').getByText('styl', { exact: false }).count() > 0, 'wariant „styl” w panelu sceny');

    // ---- sceny: nowa, kopia, usunięcie
    await p.click('#bSave'); await sleep(600);
    const sc1 = (await api('/api/show')).scenes;
    const me = sc1.find((s) => s.id === sceneId);
    ok(me.fieldMeta?.styl && me.dock?.some((r) => r.target === 'layer:back'), 'zapis: wariant i reguła powiązania', { fm: me.fieldMeta, dock: me.dock });
    ok(!findNode(me.nodes, grp), 'zapis: bez rozgrupowanej grupy');

    // ---- schowek elementów między scenami: kopiuj z menu drzewa (element z wariantem), wklej w nowej scenie
    await p.click(`#tree .item[data-id="${newId}"]`);
    await p.click('[data-ptab="dane"]');
    await p.selectOption('#props select[data-si="field"]', 'styl');
    await p.click(`#tree .item[data-id="${newId}"]`, { button: 'right' });
    ok(!(await p.locator('#ctxMenu').isHidden()), 'prawy klik w drzewie: menu kontekstowe');
    await p.click('#ctxMenu [data-cx="copy"]');
    const clip = await p.evaluate(() => JSON.parse(localStorage.getItem('vizrs.clipNodes') || 'null'));
    ok(clip?.nodes?.[0]?.node?.id === newId && clip.meta?.styl?.type === 'select', 'Kopiuj z drzewa: element i opis wariantu w schowku', clip?.meta);
    await setAnswer('Test e2e');
    await p.click('#bNew'); await sleep(600);
    await setAnswer(undefined);
    const sc2 = (await api('/api/show')).scenes;
    const created = sc2.find((s) => s.name === 'Test e2e');
    ok(sc2.length === sc1.length + 1 && created && (await p.inputValue('#sceneSel')) === created.id, 'Nowa scena: zapisana i otwarta');
    ok(await items().count() === 1, 'nowa scena bez elementów');
    await p.click('#tree .item[data-id=""]', { button: 'right' });
    await p.click('#ctxMenu [data-cx="paste"]');
    await sleep(200);
    ok(await items().count() === 2, 'Wklej w innej scenie: element w drzewie', await items().count());
    await p.click('#bSave'); await sleep(600);
    const pasted = (await api('/api/show')).scenes.find((s) => s.id === created.id);
    const pn = pasted?.nodes?.[0];
    ok(pn && pn.id !== newId && pn.props.text === 'Ala ma kota' && pn.fields?.text === 'tytul' && pn.showIf?.field === 'styl', 'zapis: wklejony element z polem i wariantem (nowe id)', pn);
    ok(pasted?.fieldMeta?.styl?.type === 'select' && pasted.fieldMeta.styl.options?.length > 0, 'zapis: opis wariantu przeniesiony do sceny docelowej', pasted?.fieldMeta);
    await p.click('#bDup'); await sleep(600);
    const sc3 = (await api('/api/show')).scenes;
    ok(sc3.some((s) => s.name === 'Test e2e kopia'), 'Kopia sceny', sc3.map((s) => s.name));
    await p.click('#bDel'); await sleep(600);
    const sc4 = (await api('/api/show')).scenes;
    ok(sc4.length === sc3.length - 1 && !sc4.some((s) => s.name === 'Test e2e kopia'), 'Usuń scenę');

    // ---- usuwanie kluczy: fokus w polu właściwości nie przechwytuje Delete (wcześniej Delete kasował znaki pola,
    // a jego zatwierdzenie nadpisywało wartość klucza), przycisk kosza w panelu klucza usuwa klucz
    await items().first().click();
    await p.selectOption('#addSel', 'rect');
    const kId = await p.getAttribute('#tree .item.sel[data-id]', 'data-id');
    await p.click('[data-ptab="wl"]');
    const at = async (v) => { await p.fill('#tc', String(v)); await p.locator('#tc').dispatchEvent('change'); await sleep(80); };
    await p.fill('#dur', '3'); await p.locator('#dur').dispatchEvent('change');
    await at(0); await setP('x', 100); await p.locator('#props [data-key="x"]').first().click();
    await at(1); await setP('x', 300);
    await at(2); await setP('x', 500);
    const kfs = () => p.$$eval(`#tl .kf[data-k^="${kId}|x|"]`, (a) => a.map((e) => e.title.split(' (')[0]));
    ok((await kfs()).length === 3, 'usuwanie kluczy: trzy klucze X', await kfs());
    await at(1); await p.locator('#props [data-p="x"]').first().focus();
    await p.locator(`#tl .kf[data-k="${kId}|x|2"]`).click(); await sleep(100);
    await p.keyboard.press('Delete'); await sleep(150);
    ok(JSON.stringify(await kfs()) === JSON.stringify(['0.00s = 100', '1.00s = 300']), 'Delete z fokusem w polu X usuwa klucz, wartości pozostałych bez zmian', await kfs());
    await at(2);
    const left = () => p.$eval(`#stage [data-id="${kId}"]`, (e) => e.style.left);
    ok((await left()) === '300px', 'kanwa po usunięciu ostatniego klucza: wartość poprzedniego', await left());
    await p.locator(`#tl .kf[data-k="${kId}|x|0"]`).click(); await sleep(100);
    await p.locator('#kdel i').click(); await sleep(150);
    ok(JSON.stringify(await kfs()) === JSON.stringify(['1.00s = 300']), 'kosz w panelu klucza (klik w ikonę) usuwa klucz', await kfs());

    // ---- wiele kluczy: zaznacz wszystkie, krzywa dla wszystkich, dwuklik w nazwie wiersza, ramka, usuń wszystkie (dwa pytania)
    await at(2); await setP('x', 600);
    await at(0); await setP('opacity', 0.5); await p.locator('#props [data-key="opacity"]').first().click();
    await at(2); await setP('opacity', 1);
    const kAll = () => p.locator('#tl .kf').count(), kSel = () => p.locator('#tl .kf.sel').count();
    await p.click('#keyAll'); await sleep(100);
    const total = await kAll();
    ok(total >= 4 && (await kSel()) === total && (await p.textContent('#keyed')).includes(`${total} zaznaczonych`), 'przycisk ◆◆: wszystkie klucze sceny zaznaczone, panel kilku kluczy', { total, sel: await kSel() });
    await p.selectOption('#kem', 'linear'); await sleep(100);
    ok((await p.$$eval('#tl .kf', (a) => a.every((e) => e.title.endsWith('(linear)')))), 'krzywa dla wszystkich zaznaczonych kluczy');
    await p.locator(`#tl .kf[data-k="${kId}|x|0"]`).click(); await sleep(100);
    ok((await kSel()) === 1, 'klik bez przesunięcia w zaznaczony klucz: zaznaczony tylko on', await kSel());
    await p.locator(`#tl .tl-lbl[data-kp="${kId}|x"]`).dblclick(); await sleep(100);
    ok((await kSel()) === 2 && (await p.locator(`#tl .kf.sel[data-k^="${kId}|x|"]`).count()) === 2, 'dwuklik w nazwie wiersza klucza: klucze tej właściwości', await kSel());
    await p.locator(`#tl .tl-row.node[data-node="${kId}"] .tl-lbl`).dblclick(); await sleep(100);
    ok((await kSel()) === 4, 'dwuklik w nazwie elementu: wszystkie jego klucze', await kSel());
    await p.click('#keyAll'); await p.locator(`#tl .tl-area[data-row="${kId}|x"]`).scrollIntoViewIfNeeded(); // klik w pusty pas osi czyści zaznaczenie
    await p.locator(`#tl .tl-area[data-row="${kId}|x"]`).click({ position: { x: 900, y: 10 } }); await sleep(100);
    ok((await kSel()) === 0, 'klik w puste miejsce osi czyści zaznaczenie kluczy', await kSel());
    const rowBox = await p.locator(`#tl .tl-area[data-row="${kId}|opacity"]`).boundingBox();
    const xBox = await p.locator(`#tl .tl-area[data-row="${kId}|x"]`).boundingBox();
    await p.keyboard.down('Shift');
    await p.mouse.move(xBox.x + 2, xBox.y + 2); await p.mouse.down(); await p.mouse.move(rowBox.x + rowBox.width - 2, rowBox.y + rowBox.height - 2, { steps: 4 }); await p.mouse.up();
    await p.keyboard.up('Shift'); await sleep(100);
    ok((await kSel()) === 4, 'ramka (Shift+przeciągnięcie) zaznacza klucze w obu wierszach', await kSel());
    await p.keyboard.press('Control+a'); await sleep(100);
    ok((await kSel()) === total, 'Ctrl+A na osi czasu: wszystkie klucze', await kSel());
    await p.evaluate(() => { window.__asks = []; window.__answers = [true, false]; });
    await p.click('#keyDelAll'); await sleep(200);
    ok((await kAll()) === total && (await p.evaluate(() => window.__asks.length)) === 2, 'usuń wszystkie: odmowa w drugim pytaniu nic nie usuwa', { k: await kAll(), asks: await p.evaluate(() => window.__asks) });
    await p.evaluate(() => { window.__asks = []; window.__answers = [true, true]; });
    await p.click('#keyDelAll'); await sleep(200);
    ok((await kAll()) === 0 && (await p.evaluate(() => window.__asks.length)) === 2, 'usuń wszystkie: po dwóch potwierdzeniach scena bez kluczy', await kAll());
    await p.keyboard.press('Control+z'); await sleep(200);
    ok((await kAll()) === total, 'Ctrl+Z przywraca wszystkie klucze', await kAll());

    // ---- Delete na osi bez zaznaczonego klucza nie usuwa elementu (tylko podpowiedź)
    const kt = (pr) => p.$$eval(`#tl .kf[data-k^="${kId}|${pr}|"]`, (a) => a.map((e) => e.title));
    const ts = async (pr) => (await kt(pr)).map((x) => x.split('s =')[0]);
    const xRow = p.locator(`#tl .tl-area[data-row="${kId}|x"]`);
    await xRow.scrollIntoViewIfNeeded();
    await xRow.click({ position: { x: 900, y: 10 } }); await sleep(100);
    await p.keyboard.press('Delete'); await sleep(150);
    ok((await p.locator(`#tree .item[data-id="${kId}"]`).count()) === 1 && (await p.textContent('.toast')).includes('Delete usuwa zaznaczone klucze'), 'Delete na osi bez kluczy: element zostaje, podpowiedź', await p.textContent('.toast'));

    // ---- ←/→: zaznaczone klucze o klatkę (25 kl./s), Shift – 10 klatek, w granicach sceny; każde naciśnięcie = krok cofania
    const kx = (i) => p.locator(`#tl .kf[data-k="${kId}|x|${i}"]`);
    await kx(0).click(); await sleep(80);
    await p.keyboard.press('ArrowRight'); await sleep(80);
    ok(JSON.stringify(await ts('x')) === JSON.stringify(['1.04', '2.00']), '→ przesuwa zaznaczony klucz o klatkę (0,04 s)', await ts('x'));
    await p.keyboard.press('Shift+ArrowRight'); await sleep(80);
    ok((await ts('x'))[0] === '1.44', 'Shift+→ – o 10 klatek', await ts('x'));
    await p.keyboard.press('Control+z'); await sleep(150);
    ok((await ts('x'))[0] === '1.04', 'Ctrl+Z cofa jedno przesunięcie strzałką', await ts('x'));
    await p.locator(`#tl .tl-lbl[data-kp="${kId}|x"]`).dblclick(); await sleep(80);
    for (let i = 0; i < 4; i++) { await p.keyboard.press('Shift+ArrowRight'); await sleep(60); }
    ok(JSON.stringify(await ts('x')) === JSON.stringify(['2.04', '3.00']), 'klucze nie wychodzą za koniec sceny (odstęp zostaje)', await ts('x'));
    for (let i = 0; i < 3; i++) { await p.keyboard.press('Control+z'); await sleep(120); }
    ok(JSON.stringify(await ts('x')) === JSON.stringify(['1.04', '2.00']), 'Ctrl+Z po kolei przywraca klucze', await ts('x'));

    // ---- przyciąganie przeciąganego klucza do głowicy (linia przyciągnięcia); Ctrl – bez przyciągania
    const cen = async (loc) => { await loc.scrollIntoViewIfNeeded(); const b = await loc.boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
    const xAt = async (sel) => (await p.locator(sel).boundingBox()).x;
    // x ekranu dla czasu T: linijka zaczyna się w 0 s, linia końca sceny (3 s) daje skalę osi
    const xT = async (T) => { const x0 = await xAt('#tl .tl-area[data-area="ruler"]'); return x0 + T * ((await xAt('#tl .endline')) - x0) / 3; };
    await at(1.5);
    // komunikat (toast) leży nad dołem osi czasu przez 3 s – w testach myszy chowamy go od razu
    const noToast = () => p.evaluate(() => { const el = document.querySelector('.toast'); if (el) el.hidden = true; });
    const drag = async (loc, tx, mods = []) => {
      await noToast();
      const [cx, cy] = await cen(loc);
      for (const m of mods) await p.keyboard.down(m);
      await p.mouse.move(cx, cy); await p.mouse.down(); await p.mouse.move(tx, cy, { steps: 6 });
      const line = await p.locator('#tl .snapline').count();
      await p.mouse.up();
      for (const m of mods) await p.keyboard.up(m);
      await sleep(120); return line;
    };
    let line = await drag(kx(0), (await xAt('#playhead')) + 4);
    ok((await ts('x'))[0] === '1.50' && line === 1, 'klucz przyciągnięty do głowicy, z linią przyciągnięcia', { t: await ts('x'), line });
    ok((await p.locator('#tl .snapline').count()) === 0, 'po puszczeniu linia przyciągnięcia znika');
    line = await drag(kx(0), (await xT(1.52)) + 1.5, ['Control']); // bez Ctrl – przyciągnięcie z powrotem do głowicy
    ok((await ts('x'))[0] === '1.52' && line === 0, 'Ctrl przy przeciąganiu: bez przyciągania', { t: await ts('x'), line });
    line = await drag(kx(0), (await xT(1.505)) + 1.5);
    ok((await ts('x'))[0] === '1.50' && line === 1, 'bez Ctrl ten sam ruch przyciąga do głowicy', { t: await ts('x'), line });
    for (let i = 0; i < 3; i++) { await p.keyboard.press('Control+z'); await sleep(120); }

    // ---- Alt+przeciągnięcie skrajnego klucza zaznaczenia: rozciąganie w czasie względem przeciwnego skraju
    await p.locator(`#tl .tl-row.node[data-node="${kId}"] .tl-lbl`).dblclick(); await sleep(80); // x 1,04 / 2, krycie 0 / 2
    await drag(p.locator(`#tl .kf[data-k="${kId}|opacity|1"]`), (await xAt('#tl .endline')) - 3, ['Alt']);
    ok(JSON.stringify(await ts('x')) === JSON.stringify(['1.56', '3.00']) && JSON.stringify(await ts('opacity')) === JSON.stringify(['0.00', '3.00']), 'Alt+przeciągnięcie: czasy ×1,5 od kotwicy 0 (przyciągnięte do końca sceny)', { x: await ts('x'), o: await ts('opacity') });
    await p.keyboard.press('Control+z'); await sleep(150);
    ok(JSON.stringify(await ts('x')) === JSON.stringify(['1.04', '2.00']), 'rozciągnięcie = jeden krok cofania', await ts('x'));

    // ---- odwrócenie w czasie: czasy odbite w zakresie zaznaczenia, krzywe odcinków przestawione (in ↔ out)
    await kx(0).click(); await sleep(80); await p.selectOption('#ke', 'in'); await sleep(80);
    await p.locator(`#tl .tl-row.node[data-node="${kId}"] .tl-lbl`).dblclick(); await sleep(80);
    await p.click('#krev'); await sleep(120);
    ok(JSON.stringify(await kt('x')) === JSON.stringify(['0.00s = 600 (out)', '0.96s = 300 (linear)']) && JSON.stringify(await kt('opacity')) === JSON.stringify(['0.00s = 1 (linear)', '2.00s = 0.5 (linear)']), 'Odwróć w czasie (⇄): czasy, wartości i krzywe', { x: await kt('x'), o: await kt('opacity') });
    await p.keyboard.press('Control+z'); await sleep(150);
    ok((await kt('x'))[0] === '1.04s = 300 (in)', 'odwrócenie = jeden krok cofania', await kt('x'));

    // ---- przesunięcie wartości wielu kluczy jednej właściwości; zaznaczenie z różnych właściwości – pole wyłączone z powodem
    await p.locator(`#tl .tl-lbl[data-kp="${kId}|x"]`).dblclick(); await sleep(80);
    await p.fill('#kdv', '+50'); await p.press('#kdv', 'Enter'); await sleep(120);
    ok(JSON.stringify(await kt('x')) === JSON.stringify(['1.04s = 350 (in)', '2.00s = 650 (linear)']), 'Δ wart. +50: wartości wszystkich zaznaczonych kluczy', await kt('x'));
    await p.locator(`#tl .tl-row.node[data-node="${kId}"] .tl-lbl`).dblclick(); await sleep(80);
    ok(await p.locator('#kdv').isDisabled() && (await p.getAttribute('#kdv', 'title')).includes('różnych właściwości'), 'Δ wart. przy kluczach różnych właściwości: wyłączone, z wyjaśnieniem', await p.getAttribute('#kdv', 'title'));
    await p.keyboard.press('Control+z'); await sleep(150);

    // ---- menu wiersza klucza: zaznacz, usuń klucze właściwości, usuń klucze elementu (jedno potwierdzenie)
    const rowMenu = async (pr, act) => { await noToast(); await p.locator(`#tl .tl-lbl[data-kp="${kId}|${pr}"]`).click({ button: 'right' }); await sleep(80); await p.click(`#ctxMenu [data-cx="tl:${act}|${kId}"]`); await sleep(150); };
    await rowMenu('opacity', 'ksel:opacity');
    ok((await kSel()) === 2 && (await p.locator(`#tl .kf.sel[data-k^="${kId}|opacity|"]`).count()) === 2, 'menu wiersza: Zaznacz klucze', await kSel());
    await rowMenu('opacity', 'kdel:opacity');
    ok((await p.locator(`#tl .tl-area[data-row="${kId}|opacity"]`).count()) === 0 && (await kt('x')).length === 2, 'menu wiersza: Usuń klucze tej właściwości', await kt('x'));
    await p.evaluate(() => { window.__asks = []; window.__answers = [false]; });
    await rowMenu('x', 'kdelall:');
    ok((await kt('x')).length === 2 && (await p.evaluate(() => window.__asks.length)) === 1, 'Usuń klucze elementu: odmowa nic nie usuwa');
    await p.evaluate(() => { window.__answers = [true]; });
    await rowMenu('x', 'kdelall:');
    ok((await p.locator(`#tl .tl-area[data-row^="${kId}|"]`).count()) === 0, 'Usuń klucze elementu po potwierdzeniu');
    for (let i = 0; i < 2; i++) { await p.keyboard.press('Control+z'); await sleep(150); }
    ok((await kt('x')).length === 2 && (await kt('opacity')).length === 2, 'Ctrl+Z przywraca klucze elementu i właściwości');

    // ---- auto-klucz: zmiana właściwości bez ścieżki tworzy klucz (wartość wyjściowa w props); stan w localStorage okna
    await p.click(`#tree .item[data-id="${kId}"]`);
    const y0 = +(await p.inputValue('#props [data-p="y"]'));
    await p.click('#autoKey');
    ok((await p.locator('#autoKey.on').count()) === 1 && (await p.evaluate(() => localStorage.getItem('vizrs.autoKey'))) === '1', 'auto-klucz włączony (czerwony, zapamiętany)');
    await at(0.5); await setP('y', y0 + 40); await sleep(100);
    await at(1.5); await setP('y', y0 + 80); await sleep(100);
    ok(JSON.stringify(await ts('y')) === JSON.stringify(['0.50', '1.50']), 'auto-klucz: zmiany Y w panelu tworzą klucze (także pierwszy)', await ts('y'));
    await p.click('#autoKey');
    await setP('w', 123); await sleep(100);
    ok((await p.locator('#autoKey.on').count()) === 0 && (await p.locator(`#tl .tl-area[data-row="${kId}|w"]`).count()) === 0 && (await p.evaluate(() => localStorage.getItem('vizrs.autoKey'))) === '0', 'auto-klucz wyłączony: zmiana bez klucza');
    await p.click('#bSave'); await sleep(700);
    const ak = findNode((await api('/api/show')).scenes.flatMap((s) => s.nodes), kId);
    ok(ak?.props?.y === y0 && ak?.anim?.y?.length === 2 && ak.anim.y[0].v === y0 + 40, 'zapis: klucze auto-klucza, wartość wyjściowa Y w props', { props: ak?.props, y: ak?.anim?.y });

    // ---- biblioteka presetów animacji: wyjście (klucze i ruch OUT) od ostatniego stopu sceny docelowej, nie zaraz po wejściu
    const ap = await p.evaluate(async () => {
      const P = await import('/editor/presets.js');
      const src = { id: 'a', type: 'rect', props: {}, anim: { opacity: [{ t: 0, v: 0 }, { t: 0.5, v: 1 }, { t: 1, v: 0 }] } };
      const prK = P.presetFromNode(src, 'fade', 0.5);
      const hold = { stops: [2], duration: 2.5, nodes: [{ id: 'b', type: 'rect', props: {} }] };
      P.applyPreset(hold.nodes[0], prK, hold, 0);
      const mo = P.presetFromNode({ id: 'm', type: 'rect', props: {}, motion: { in: { type: 'fade', dur: 0.4 }, out: { type: 'slide', dur: 0.6 }, after: 'x' } }, 'ruch', Infinity);
      const bare = { stops: [], duration: 1, nodes: [{ id: 'c', type: 'rect', props: {} }] };
      P.applyPreset(bare.nodes[0], mo, bare, 0);
      return { keys: hold.nodes[0].anim.opacity.map((k) => `${k.t}=${k.v}`).join(' '), hold: [hold.stops, hold.duration], mo: bare.nodes[0].motion, bare: [bare.stops, bare.duration] };
    });
    ok(ap.keys === '0=0 0.5=1 2=1 2.5=0' && JSON.stringify(ap.hold) === '[[2],2.5]', 'preset kluczy: wejście od bieżącego czasu, wyjście od ostatniego stopu (długie trzymanie)', ap);
    ok(ap.mo?.out?.type === 'slide' && !ap.mo.after && JSON.stringify(ap.bare) === '[[0.4],1]', 'preset ruchu: IN/OUT z zakładki Ruch, bez „po węźle”; scena bez stopu dostaje stop po wejściu', ap);

    // ---- „pójdzie natywnie?” (KN3): serwer vizrs nie ma /api/native (to trasa okna, src/native.rs – sprawdza ją test dymny),
    // więc odpowiedź podstawia test: preset „flip” na wejściu = Chromium. Tu: przeliczenie po zapisie, pigułka, okienko, wybór elementu.
    await p.route('**/api/native', async (route) => {
      const { scenes } = JSON.parse(route.request().postData() || '{}');
      const walk = (ns, out = []) => { for (const n of ns || []) { if (n.motion?.in?.type === 'flip') out.push({ node: n.id, label: n.name || n.id, kind: 'motion', slot: 'in', arg: 'flip' }); walk(n.children, out); } return out; };
      const list = (scenes || []).map((s) => { const issues = walk(s.nodes); return { id: s.id, name: s.name, native: !issues.length, issues }; });
      await route.fulfill({ json: { cg: 'test', fonts: 'window', native: list.filter((s) => s.native).length, total: list.length, scenes: list } });
    });
    await p.evaluate(async () => {
      const C = await import('/editor/core.js'), E = await import('/editor/props.js');
      C.scene.nodes.push({ id: 'nc3d', name: 'Belka 3D', type: 'rect', props: { x: 100, y: 100, w: 300, h: 80 }, motion: { in: { type: 'flip' } } });
      C.setDirty(true); E.renderAll(); await C.save(true);
    });
    await p.waitForFunction(() => /Chromium \(1\)/.test(document.querySelector('#nativePill')?.textContent || ''), null, { timeout: 5000 }).catch(() => {});
    ok(/Chromium \(1\)/.test(await p.textContent('#nativePill')) && /Chromium \(1\)/.test(await p.evaluate(() => document.querySelector('#sceneSel').selectedOptions[0].textContent)), 'natywnie: po zapisie sceny z presetem 3D – pigułka i lista scen „Chromium (1)”', await p.textContent('#nativePill'));
    await p.click('#nativePill');
    await p.waitForSelector('.nc-dialog .nc-issue');
    const why = await p.textContent('.nc-dialog .nc-issue');
    ok(/Belka 3D/.test(why) && /Ruch wejścia/.test(why) && /odwrócenie Y/.test(why), 'natywnie: okienko podaje element i powód (preset po polsku)', why);
    await p.evaluate(async () => { const C = await import('/editor/core.js'); (await import('/editor/tree.js')).select(null); return C.selId; });
    await p.click('.nc-dialog .nc-issue');
    ok((await p.locator('.nc-dialog').count()) === 0 && (await p.evaluate(async () => (await import('/editor/core.js')).selId)) === 'nc3d', 'natywnie: klik w powód zamyka okienko i zaznacza element');
    await p.evaluate(async () => { const C = await import('/editor/core.js'); C.locate('nc3d').node.motion.in.type = 'fade'; C.setDirty(true); await C.save(true); });
    await p.waitForFunction(() => /natywnie/.test(document.querySelector('#nativePill')?.textContent || ''), null, { timeout: 5000 }).catch(() => {});
    ok((await p.textContent('#nativePill')) === 'natywnie' && !/Chromium/.test(await p.evaluate(() => document.querySelector('#sceneSel').selectedOptions[0].textContent)), 'natywnie: po zmianie presetu na „fade” – „natywnie”, bez znaczka na liście', await p.textContent('#nativePill'));
    // L5: ciągły ruch – każdy z pięciu rodzajów oznacza scenę, statyczna bez znaku; w okienku element i rodzaj, klik zaznacza
    const kinds = await p.evaluate(async () => {
      const { steadyMotion: m } = await import('/editor/native-check.js');
      const of = (n) => m({ nodes: [{ id: 'g', type: 'group', children: [{ id: 'x', ...n }] }] }).map((i) => i.kind).join();
      return [of({ type: 'rect', props: { blink: 1 } }), of({ type: 'rect', motion: { loop: { type: 'pulse' } } }), of({ type: 'rect', motion: { bg: 'glow' } }),
        of({ type: 'ticker', props: {} }), of({ type: 'image', props: { src: 'a.MP4' } }),
        of({ type: 'rect', props: { blink: 0 }, motion: { in: { type: 'fade' }, loop: { type: 'none' }, bg: 'none' } }), of({ type: 'ticker', props: { tickerMode: 'flip' } }), of({ type: 'image', props: { src: 'a.png' } })];
    });
    ok(JSON.stringify(kinds) === '["blink","loop","bg","ticker","video","","",""]', 'ciągły ruch: miganie, pętla, tło, ticker przewijany, wideo – tak; reszta – nie', kinds);
    await p.evaluate(async () => { const C = await import('/editor/core.js'); C.locate('nc3d').node.props.blink = 1; C.setDirty(true); await C.save(true); });
    await p.waitForFunction(() => /ciągły ruch/.test(document.querySelector('#nativePill')?.textContent || ''), null, { timeout: 5000 }).catch(() => {});
    ok((await p.textContent('#nativePill')) === 'natywnie · ciągły ruch' && /↻/.test(await p.evaluate(() => document.querySelector('#sceneSel').selectedOptions[0].textContent)), 'ciągły ruch: pigułka i ↻ na liście scen', await p.textContent('#nativePill'));
    await p.click('#nativePill');
    await p.waitForSelector('.nc-moves .nc-issue');
    const moves = await p.textContent('.nc-moves');
    if (process.env.VIZRS_SHOTS) await p.screenshot({ path: path.join(process.env.VIZRS_SHOTS, 'ruch.png') });
    await p.evaluate(async () => (await import('/editor/tree.js')).select(null));
    await p.click('.nc-moves .nc-issue:has-text("Belka 3D")');
    ok(/Belka 3D/.test(moves) && /Miganie/.test(moves) && (await p.evaluate(async () => (await import('/editor/core.js')).selId)) === 'nc3d', 'ciągły ruch: okienko podaje element i rodzaj, klik zaznacza', moves);
    await p.evaluate(async () => { const C = await import('/editor/core.js'); delete C.locate('nc3d').node.props.blink; C.setDirty(true); await C.save(true); });
    await p.evaluate(async () => (await import('/editor/native-check.js')).toggleNative());
    await sleep(200);
    ok(await p.locator('#nativePill').isHidden(), 'natywnie: wyłączenie w menu Widok chowa pigułkę');
    await p.evaluate(async () => (await import('/editor/native-check.js')).toggleNative());

    ok(errs.length === 0, 'bez błędów JS', errs);
  } catch (e) {
    console.error(e); failures++;
  } finally {
    await browser.close();
    const exited = srv.exitCode !== null ? Promise.resolve() : new Promise((r) => srv.once('exit', r));
    srv.kill();
    await Promise.race([exited, sleep(5000)]);
    fs.rmSync(data, { recursive: true, force: true, maxRetries: 5 });
    console.log(failures ? `\n${failures} FAIL` : '\nOK');
    process.exit(failures ? 1 : 0);
  }
})();
