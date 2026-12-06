#!/bin/sh
# Bramka języków interfejsu (VizRS CG Artist: strona i okno): każdy słownik `i18n-<język>.js` ma przekład każdego tekstu z polską literą
# (tools/i18n-extract.mjs check), a `data-langs` stron = polski + języki słowników. Plan: sdorpl/VizRS PLAN-i18n.md.
# Nowy język: słownik (i18n-extract.mjs missing / merge) i kod w data-langs stron.
set -e
cd "$(dirname "$0")/.."
DICTS="$(ls web/i18n-*.js | grep -v '/i18n\.js$')"
want="pl $(for d in $DICTS; do basename "$d" .js | sed 's/^i18n-//'; done | sort | tr '\n' ' ')"
bad=0
for d in $DICTS; do
  node tools/i18n-extract.mjs check "$d" web/artist.html web/editor web/motion.js web/renderer.js web/native.js web/pack-ui.js web/color-picker.js web/ticker-items.js web/dialogs.js src/menu.rs src ui/connect.html || bad=1
done
for p in web/artist.html; do
  got="$(sed -n 's/.*<script src="\/i18n.js" data-langs="\([^"]*\)".*/\1/p' "$p")"
  got="pl $(echo "$got" | tr ' ' '\n' | grep -v '^pl$' | sort | tr '\n' ' ')"
  [ "$got" = "$want" ] || { echo "$p: data-langs=\"$got\" – słowniki: $want" >&2; bad=1; }
done
exit $bad
