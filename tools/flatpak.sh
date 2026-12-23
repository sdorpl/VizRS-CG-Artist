#!/bin/sh
# Paczka Flatpak z gotowej paczki .deb (LUKI #5): tools/flatpak.sh PACZKA.deb WYNIK.flatpak
# Sam program `flatpak`, bez flatpak-builder i bez SDK: nic się tu nie kompiluje, więc wystarczy ułożyć pliki z .deb w /app.
# Runtime org.gnome.Platform (WebKitGTK 4.1) musi być zainstalowany przy budowie (stoi też w miejscu SDK); u użytkownika instaluje się z Flathuba razem z paczką (--runtime-repo).
# Dane programu leżą w ~/.var/app/pl.vizrs.CgArtist/ (osobno od .deb i AppImage). Opis: docs/DOKUMENTACJA.md §11.
set -eu
[ $# -eq 2 ] && [ -f "$1" ] || { echo "użycie: $0 PACZKA.deb WYNIK.flatpak" >&2; exit 2; }
deb=$(realpath "$1"); out=$(realpath -m "$2")
id=pl.vizrs.CgArtist; bin=vizrs-cg-artist; runtime=${VIZRS_FLATPAK_RUNTIME:-50}
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
mkdir "$t/deb"
if command -v dpkg-deb >/dev/null; then dpkg-deb -x "$deb" "$t/deb"
else (cd "$t" && ar x "$deb" && tar -xf data.tar.* -C deb); fi

flatpak build-init "$t/b" "$id" org.gnome.Platform org.gnome.Platform "$runtime"
app="$t/b/files"; share="$app/share"
install -Dm755 "$t/deb/usr/bin/$bin" "$app/bin/$bin"
# eksportowane pliki muszą mieć nazwę programu Flatpak
desktop=$(find "$t/deb/usr/share/applications" -name '*.desktop' | head -1)
[ -n "$desktop" ] || { echo "brak wpisu menu w $1" >&2; exit 1; }
install -d "$share/applications"
sed "s/^Icon=.*/Icon=$id/" "$desktop" > "$share/applications/$id.desktop"
for i in "$t"/deb/usr/share/icons/hicolor/*/apps/"$bin".png; do
  size=$(basename "$(dirname "$(dirname "$i")")")
  install -Dm644 "$i" "$share/icons/hicolor/$size/apps/$id.png"
done
install -Dm644 "$t/deb/usr/share/mime/packages/$id.xml" "$share/mime/packages/$id.xml"

# sieć: serwery vizrs; katalog domowy: import z wiersza poleceń i przez przeciągnięcie, zapis paczek, dane serwera (§12)
flatpak build-finish "$t/b" --command="$bin" --share=network --share=ipc \
  --socket=wayland --socket=fallback-x11 --device=dri --filesystem=home
arch=$(flatpak --default-arch)
flatpak build-export --arch="$arch" "$t/repo" "$t/b" stable >/dev/null
flatpak build-bundle --arch="$arch" --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
  "$t/repo" "$out" "$id" stable
ls -la "$out"
