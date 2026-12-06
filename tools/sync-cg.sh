#!/bin/sh
# Moduły strony Artist wspólne z VizRS CG System (rysowanie = antena, WYSIWYG): kopia ze źródła w CG System.
#   tools/sync-cg.sh [KATALOG-CG-SYSTEM]          – skopiuj moduły, fonty i fonts.css do web/
#   tools/sync-cg.sh --check [KATALOG-CG-SYSTEM]  – sprawdź, że web/ jest identyczne ze źródłem (CI, bramka)
# Domyślnie ../VizRS CG System. Wersja źródła: web/CG_SYSTEM (pełny commit CG System – CI pobiera go do --check). Zmiana rysowania zawsze najpierw w CG System, potem tu ten skrypt.
# Także rdzeń języków interfejsu (web/i18n.js) i jego narzędzie (tools/i18n-extract.mjs; słownik web/i18n-en.js jest tutejszy)
# oraz bramka spójności UI (tools/ui-gate.mjs; w CI: node tools/ui-gate.mjs web).
# Także moduły okna wspólne dla okien pakietu (src/gpu.rs, src/scale.rs, src/screen.rs, src/conn_url.rs ← source/shell/src/).
# Także informacja o aktualizacji AppImage (tools/appimage-update-info.sh ← deploy/appimage/update-info.sh; workflow wydania).
# artist.html, editor/, native.js i native.css NIE są tu kopiowane – od wydzielenia (2026-11-07) należą do tego repo.
set -e
CHECK=
[ "$1" = --check ] && { CHECK=1; shift; }
TOP="$(cd "$(dirname "$0")/.." && pwd)"
CG="${1:-$TOP/../VizRS CG System}"
SRC="$CG/source/web"
FD="$CG/source/src/fonts_data.rs"
[ -f "$SRC/renderer.js" ] && [ -f "$FD" ] || { echo "Brak źródła CG System: $CG" >&2; exit 2; }
DST="$TOP/web"
# moduły okna (Tauri) wspólne dla okien pakietu – źródło: okno VizRS CG System
WINDOW_SRC="$CG/source/shell/src"
WINDOW="gpu.rs scale.rs screen.rs conn_url.rs lang.rs"
SHARED="renderer.js motion.js qr.js richtext.js ticker-model.js ticker-items.js dialogs.js toast.js menu.js color-picker.js cgpack.js pack-ui.js dom.js ui.css vizrs-ui.css i18n.js"
# narzędzie słownika języków interfejsu (web/i18n-en.js należy do tego repo)
I18N_TOOL_SRC="$CG/source/tools/i18n-extract.mjs"
I18N_TOOL="$TOP/tools/i18n-extract.mjs"
# bramka spójności UI pakietu (sdorpl/VizRS PLAN-ui U7) – wygląd komponentów rdzenia tylko w vizrs-ui.css
UI_GATE_SRC="$CG/source/tools/ui-gate.mjs"
UI_GATE="$TOP/tools/ui-gate.mjs"
# wektory reguł plików paczki – czyta je test `deploy.rs` (te same przypadki co tests/cgpack.mjs w CG System)
VEC_SRC="$CG/source/tests/vectors/cgpack-placer.json"
VEC_DST="$TOP/tests/cgpack-placer.json"
# informacja o aktualizacji AppImage (.upd_info, .zsync) – ten sam skrypt w wydaniach całego pakietu
UPD_SRC="$CG/deploy/appimage/update-info.sh"
UPD="$TOP/tools/appimage-update-info.sh"

# fonts.css – to samo, co serwer `vizrs` podaje pod /fonts/fonts.css (src/fonts.rs + fonts_data.rs)
fonts_css() {
  awk '
    /^pub const RANGE_LATIN:/     { s=$0; sub(/^[^"]*"/, "", s); sub(/";$/, "", s); latin=s }
    /^pub const RANGE_LATIN_EXT:/ { s=$0; sub(/^[^"]*"/, "", s); sub(/";$/, "", s); ext=s }
    /Face \{ family:/ {
      match($0, /family: "[^"]*"/); fam=substr($0, RSTART+9, RLENGTH-10)
      match($0, /file: "[^"]*"/);   file=substr($0, RSTART+7, RLENGTH-8)
      match($0, /subset: "[^"]*"/); sub_=substr($0, RSTART+9, RLENGTH-10)
      match($0, /weight: [0-9]+/);  w=substr($0, RSTART+8, RLENGTH-8)
      match($0, /style: "[^"]*"/);  st=substr($0, RSTART+8, RLENGTH-9)
      printf "@font-face{font-family:\"%s\";font-style:%s;font-weight:%s;font-display:block;src:url(/fonts/%s) format(\"woff2\");unicode-range:%s}\n", fam, st, w, file, (sub_ == "latin" ? latin : ext)
    }' "$FD"
}
# pliki fontów: te z fonts_data.rs (ścieżka względem web/) i licencje
font_files() {
  sed -n 's/.*include_bytes!("\.\.\/web\/\(fonts\/[^"]*\)").*/\1/p' "$FD"
  (cd "$SRC" && ls fonts/*/LICENSE.txt)
}

if [ -n "$CHECK" ]; then
  bad=0
  for f in $SHARED $(font_files); do
    cmp -s "$SRC/$f" "$DST/$f" || { echo "różni się: web/$f" >&2; bad=1; }
  done
  cmp -s "$VEC_SRC" "$VEC_DST" || { echo "różni się: tests/cgpack-placer.json" >&2; bad=1; }
  cmp -s "$I18N_TOOL_SRC" "$I18N_TOOL" || { echo "różni się: tools/i18n-extract.mjs" >&2; bad=1; }
  cmp -s "$UI_GATE_SRC" "$UI_GATE" || { echo "różni się: tools/ui-gate.mjs" >&2; bad=1; }
  cmp -s "$UPD_SRC" "$UPD" || { echo "różni się: tools/appimage-update-info.sh" >&2; bad=1; }
  for f in $WINDOW; do cmp -s "$WINDOW_SRC/$f" "$TOP/src/$f" || { echo "różni się: src/$f" >&2; bad=1; }; done
  fonts_css | cmp -s - "$DST/fonts/fonts.css" || { echo "różni się: web/fonts/fonts.css" >&2; bad=1; }
  # nic poza listą (stare fonty po zmianie w CG System)
  (cd "$DST" && find fonts -type f ! -name fonts.css | sort) > "$DST/.lista.tmp"
  font_files | sort | cmp -s - "$DST/.lista.tmp" || { echo "web/fonts/ ma inny zestaw plików niż fonts_data.rs" >&2; bad=1; }
  rm -f "$DST/.lista.tmp"
  [ $bad = 0 ] && echo "web/ i moduły okna zgodne z CG System ($(git -C "$CG" describe --tags --always 2>/dev/null || echo '?'))"
  exit $bad
fi

mkdir -p "$DST"
for f in $SHARED; do cp "$SRC/$f" "$DST/$f"; done
mkdir -p "$(dirname "$VEC_DST")"; cp "$VEC_SRC" "$VEC_DST"
cp "$I18N_TOOL_SRC" "$I18N_TOOL"
cp "$UI_GATE_SRC" "$UI_GATE"
cp "$UPD_SRC" "$UPD"
for f in $WINDOW; do cp "$WINDOW_SRC/$f" "$TOP/src/$f"; done
rm -rf "$DST/fonts"
for f in $(font_files); do mkdir -p "$DST/$(dirname "$f")"; cp "$SRC/$f" "$DST/$f"; done
fonts_css > "$DST/fonts/fonts.css"
# wersja źródła – CI pobiera ten stan CG System do --check
git -C "$CG" rev-parse HEAD > "$DST/CG_SYSTEM"
echo "Skopiowano z CG System $(git -C "$CG" describe --tags --always 2>/dev/null || echo '?') – sprawdź: git diff --stat web/"
